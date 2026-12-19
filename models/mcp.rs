use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpTransport {
    Stdio {
        command: String,
        args: Vec<String>,
        #[serde(default)]
        env: BTreeMap<String, String>,
    },
    Http {
        url: String,
        #[serde(default)]
        bearer_token: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub transport: McpTransport,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolDef {
    pub server_id: String,
    pub server_name: String,
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

#[derive(Debug, Clone)]
pub enum McpConnectionStatus {
    Disconnected,
    Connecting,
    Connected(usize),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct McpServerRuntime {
    pub status: McpConnectionStatus,
    pub tools: Vec<McpToolDef>,
}

impl Default for McpServerRuntime {
    fn default() -> Self {
        Self {
            status: McpConnectionStatus::Disconnected,
            tools: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub enum McpWorkerEvent {
    ToolsDiscovered {
        server_id: String,
        result: Result<Vec<McpToolDef>, String>,
    },
    TestCallResult {
        server_id: String,
        tool_name: String,
        result: Result<String, String>,
    },
}

pub fn default_mcp_servers() -> Vec<McpServerConfig> {
    vec![
        McpServerConfig {
            id: "mcp-filesystem-example".to_string(),
            name: "Local Lab Filesystem (Template)".to_string(),
            enabled: false,
            description: "Official MCP filesystem server via npx (requires Node.js/npx). Enable & set your lab folder path.".to_string(),
            transport: McpTransport::Stdio {
                command: "npx".to_string(),
                args: vec![
                    "-y".to_string(),
                    "@modelcontextprotocol/server-filesystem".to_string(),
                    ".".to_string(),
                ],
                env: BTreeMap::new(),
            },
        },
        McpServerConfig {
            id: "mcp-python-materials".to_string(),
            name: "Custom Python / FastMCP Server (Template)".to_string(),
            enabled: false,
            description: "Connect to a local Python FastMCP or custom stdio tool server (e.g., pymatgen / Materials Project wrapper).".to_string(),
            transport: McpTransport::Stdio {
                command: "python".to_string(),
                args: vec!["my_metallurgy_mcp.py".to_string()],
                env: BTreeMap::new(),
            },
        },
        McpServerConfig {
            id: "mcp-remote-http".to_string(),
            name: "Remote HTTP MCP Endpoint (Template)".to_string(),
            enabled: false,
            description: "Streamable HTTP JSON-RPC 2.0 MCP server endpoint with optional Bearer API token.".to_string(),
            transport: McpTransport::Http {
                url: "http://localhost:3001/mcp".to_string(),
                bearer_token: String::new(),
            },
        },
    ]
}

/// Parse standard Claude/Cursor/OpenCode `{"mcpServers": { "name": { "command": ..., "args": [...] } }}` JSON.
pub fn import_mcp_servers_json(raw: &str) -> Result<Vec<McpServerConfig>, String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;

    let map = val
        .get("mcpServers")
        .or_else(|| val.get("mcp"))
        .and_then(|v| v.as_object())
        .or_else(|| val.as_object())
        .ok_or_else(|| "Expected an object or `mcpServers` map".to_string())?;

    let mut imported = Vec::new();
    for (key, cfg) in map {
        if let Some(url) = cfg.get("url").and_then(|u| u.as_str()) {
            let token = cfg
                .get("bearer_token")
                .or_else(|| cfg.get("token"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            imported.push(McpServerConfig {
                id: format!("mcp-{}", key.to_lowercase().replace(' ', "-")),
                name: key.clone(),
                enabled: true,
                description: "Imported HTTP MCP server".to_string(),
                transport: McpTransport::Http {
                    url: url.to_string(),
                    bearer_token: token,
                },
            });
        } else if let Some(cmd) = cfg.get("command").and_then(|c| c.as_str()) {
            let args: Vec<String> = cfg
                .get("args")
                .and_then(|a| a.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let mut env = BTreeMap::new();
            if let Some(env_obj) = cfg.get("env").and_then(|e| e.as_object()) {
                for (ek, ev) in env_obj {
                    if let Some(sv) = ev.as_str() {
                        env.insert(ek.clone(), sv.to_string());
                    }
                }
            }
            imported.push(McpServerConfig {
                id: format!("mcp-{}", key.to_lowercase().replace(' ', "-")),
                name: key.clone(),
                enabled: true,
                description: "Imported Stdio MCP server".to_string(),
                transport: McpTransport::Stdio {
                    command: cmd.to_string(),
                    args,
                    env,
                },
            });
        }
    }

    if imported.is_empty() {
        Err("No valid MCP server definitions (`command` or `url`) found in JSON.".to_string())
    } else {
        Ok(imported)
    }
}

fn send_http_jsonrpc(
    url: &str,
    bearer: &str,
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(20))
        .build();
    let mut req = agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("Accept", "application/json, text/event-stream");
    if !bearer.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", bearer.trim()));
    }
    let resp = req.send_json(payload.clone()).map_err(|e| match e {
        ureq::Error::Status(code, r) => {
            format!("HTTP {code}: {}", r.into_string().unwrap_or_default())
        }
        other => format!("HTTP error: {other}"),
    })?;

    let ct = resp.header("Content-Type").unwrap_or("").to_ascii_lowercase();
    if ct.contains("text/event-stream") {
        let reader = BufReader::new(resp.into_reader());
        for line in reader.lines().map_while(Result::ok) {
            let tr = line.trim();
            if let Some(rest) = tr.strip_prefix("data:") {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(rest.trim()) {
                    return Ok(v);
                }
            }
        }
        Err("SSE stream closed without JSON-RPC payload".to_string())
    } else {
        resp.into_json::<serde_json::Value>()
            .map_err(|e| format!("Invalid JSON response: {e}"))
    }
}

fn run_stdio_session<F, R>(
    command: &str,
    args: &[String],
    env: &BTreeMap<String, String>,
    op: F,
) -> Result<R, String>
where
    F: FnOnce(&mut dyn Write, &mut BufReader<std::process::ChildStdout>) -> Result<R, String>,
{
    let mut cmd = Command::new(command);
    cmd.args(args)
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW so stdio MCP subprocesses don't flash console windows
        cmd.creation_flags(0x08000000);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn '{command}': {e}"))?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "Failed to open MCP stdin".to_string())?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "Failed to open MCP stdout".to_string())?;
    let mut reader = BufReader::new(stdout);

    // 1. initialize
    let init_req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "FerrumLab", "version": "0.1.0" }
        }
    });
    let init_line = serde_json::to_string(&init_req).unwrap() + "\n";
    stdin
        .write_all(init_line.as_bytes())
        .and_then(|_| stdin.flush())
        .map_err(|e| format!("Write initialize failed: {e}"))?;

    let _init_resp = read_jsonrpc_response(&mut reader, 1)?;

    // 2. notifications/initialized
    let notif = serde_json::json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });
    let notif_line = serde_json::to_string(&notif).unwrap() + "\n";
    let _ = stdin.write_all(notif_line.as_bytes()).and_then(|_| stdin.flush());

    let res = op(&mut stdin, &mut reader);
    let _ = child.kill();
    let _ = child.wait();
    res
}

fn read_jsonrpc_response(
    reader: &mut BufReader<std::process::ChildStdout>,
    expected_id: u64,
) -> Result<serde_json::Value, String> {
    for _ in 0..64 {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("Read MCP stdout failed: {e}"))?;
        if n == 0 {
            return Err("MCP server closed stdout unexpectedly".to_string());
        }
        let tr = line.trim();
        if tr.is_empty() {
            continue;
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(tr) {
            if v.get("id").and_then(|i| i.as_u64()) == Some(expected_id) {
                if let Some(err) = v.get("error") {
                    return Err(format!("MCP JSON-RPC Error: {err}"));
                }
                return Ok(v);
            }
        }
    }
    Err("Timed out waiting for MCP JSON-RPC response".to_string())
}

pub fn list_tools_sync(cfg: &McpServerConfig) -> Result<Vec<McpToolDef>, String> {
    let tools_val = match &cfg.transport {
        McpTransport::Stdio { command, args, env } => {
            run_stdio_session(command, args, env, |stdin, reader| {
                let req = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 2,
                    "method": "tools/list",
                    "params": {}
                });
                let line = serde_json::to_string(&req).unwrap() + "\n";
                stdin
                    .write_all(line.as_bytes())
                    .and_then(|_| stdin.flush())
                    .map_err(|e| format!("Write tools/list failed: {e}"))?;
                read_jsonrpc_response(reader, 2)
            })?
        }
        McpTransport::Http { url, bearer_token } => {
            let init_req = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {},
                    "clientInfo": { "name": "FerrumLab", "version": "0.1.0" }
                }
            });
            let _ = send_http_jsonrpc(url, bearer_token, &init_req);
            let req = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/list",
                "params": {}
            });
            let resp = send_http_jsonrpc(url, bearer_token, &req)?;
            if let Some(err) = resp.get("error") {
                return Err(format!("MCP error: {err}"));
            }
            resp
        }
    };

    let arr = tools_val["result"]["tools"]
        .as_array()
        .ok_or_else(|| "MCP response missing `result.tools` array".to_string())?;

    let mut out = Vec::new();
    for item in arr {
        let name = item["name"].as_str().unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        let desc = item["description"].as_str().unwrap_or("").to_string();
        let schema = item
            .get("inputSchema")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({ "type": "object", "properties": {} }));
        out.push(McpToolDef {
            server_id: cfg.id.clone(),
            server_name: cfg.name.clone(),
            name,
            description: desc,
            input_schema: schema,
        });
    }
    Ok(out)
}

pub fn call_tool_sync(
    cfg: &McpServerConfig,
    tool_name: &str,
    arguments: serde_json::Value,
) -> Result<String, String> {
    let resp = match &cfg.transport {
        McpTransport::Stdio { command, args, env } => {
            run_stdio_session(command, args, env, |stdin, reader| {
                let req = serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 3,
                    "method": "tools/call",
                    "params": {
                        "name": tool_name,
                        "arguments": arguments
                    }
                });
                let line = serde_json::to_string(&req).unwrap() + "\n";
                stdin
                    .write_all(line.as_bytes())
                    .and_then(|_| stdin.flush())
                    .map_err(|e| format!("Write tools/call failed: {e}"))?;
                read_jsonrpc_response(reader, 3)
            })?
        }
        McpTransport::Http { url, bearer_token } => {
            let req = serde_json::json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": tool_name,
                    "arguments": arguments
                }
            });
            let r = send_http_jsonrpc(url, bearer_token, &req)?;
            if let Some(err) = r.get("error") {
                return Err(format!("MCP tool error: {err}"));
            }
            r
        }
    };

    if let Some(content) = resp["result"]["content"].as_array() {
        let texts: Vec<String> = content
            .iter()
            .filter_map(|c| {
                c.get("text")
                    .and_then(|t| t.as_str())
                    .map(|s| s.to_string())
                    .or_else(|| Some(c.to_string()))
            })
            .collect();
        Ok(texts.join("\n"))
    } else {
        Ok(serde_json::to_string_pretty(&resp["result"]).unwrap_or_else(|_| resp.to_string()))
    }
}

pub fn connect_server_async(cfg: McpServerConfig, tx: Sender<McpWorkerEvent>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let server_id = cfg.id.clone();
        let res = list_tools_sync(&cfg);
        let _ = tx.send(McpWorkerEvent::ToolsDiscovered {
            server_id,
            result: res,
        });
        ctx.request_repaint();
    });
}

pub fn test_tool_async(
    cfg: McpServerConfig,
    tool_name: String,
    arguments: serde_json::Value,
    tx: Sender<McpWorkerEvent>,
    ctx: egui::Context,
) {
    std::thread::spawn(move || {
        let server_id = cfg.id.clone();
        let res = call_tool_sync(&cfg, &tool_name, arguments);
        let _ = tx.send(McpWorkerEvent::TestCallResult {
            server_id,
            tool_name,
            result: res,
        });
        ctx.request_repaint();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_standard_mcp_servers_json() {
        let json = r#"{
            "mcpServers": {
                "materials-fs": {
                    "command": "npx",
                    "args": ["-y", "@modelcontextprotocol/server-filesystem", "C:/labs"]
                },
                "remote-calc": {
                    "url": "https://mcp.example.com/v1",
                    "bearer_token": "tok_123"
                }
            }
        }"#;
        let list = import_mcp_servers_json(json).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|s| s.name == "materials-fs"));
        assert!(list.iter().any(|s| s.name == "remote-calc"));
    }
}
