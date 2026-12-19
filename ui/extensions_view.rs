use crate::models::ai::{default_skills, AiSkill};
use crate::models::mcp::{
    connect_server_async, default_mcp_servers, import_mcp_servers_json, test_tool_async,
    McpConnectionStatus, McpServerConfig, McpServerRuntime, McpToolDef, McpTransport,
    McpWorkerEvent,
};
use crate::models::skills::{
    export_skill_to_local_dir, install_skill_from_file, install_skill_from_url,
    scan_local_skill_dirs, SKILL_CATALOG,
};
use crate::ui::theme::{
    card_frame, pill_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use egui::{Color32, RichText, Ui};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionsTab {
    Skills,
    McpServers,
}

pub struct ExtensionsState {
    pub tab: ExtensionsTab,
    // Skills Installer
    pub selected_skill_idx: usize,
    pub skill_url_input: String,
    pub skill_file_input: String,
    pub scanned_skills: Vec<(String, AiSkill)>,
    pub custom_instructions: String,
    // MCP Servers
    pub mcp_servers: Vec<McpServerConfig>,
    pub selected_mcp_idx: usize,
    pub mcp_runtime: HashMap<String, McpServerRuntime>,
    pub mcp_args_buf: String,
    pub mcp_env_buf: String,
    pub mcp_import_json: String,
    pub show_mcp_import: bool,
    pub test_tool_name: String,
    pub test_tool_args_json: String,
    pub test_tool_output: Option<(bool, String)>,
    pub banner: Option<(bool, String)>,
    tx: Sender<McpWorkerEvent>,
    rx: Receiver<McpWorkerEvent>,
}

impl ExtensionsState {
    pub fn new(mcp_servers: Vec<McpServerConfig>, custom_instructions: String) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut st = Self {
            tab: ExtensionsTab::McpServers,
            selected_skill_idx: 0,
            skill_url_input: String::new(),
            skill_file_input: String::new(),
            scanned_skills: Vec::new(),
            custom_instructions,
            mcp_servers: if mcp_servers.is_empty() {
                default_mcp_servers()
            } else {
                mcp_servers
            },
            selected_mcp_idx: 0,
            mcp_runtime: HashMap::new(),
            mcp_args_buf: String::new(),
            mcp_env_buf: String::new(),
            mcp_import_json: r#"{
  "mcpServers": {
    "my-materials-mcp": {
      "command": "python",
      "args": ["materials_server.py"]
    }
  }
}"#
            .to_string(),
            show_mcp_import: false,
            test_tool_name: String::new(),
            test_tool_args_json: "{}".to_string(),
            test_tool_output: None,
            banner: None,
            tx,
            rx,
        };
        st.sync_buffers_from_selected();
        st
    }

    pub fn sync_buffers_from_selected(&mut self) {
        if let Some(srv) = self.mcp_servers.get(self.selected_mcp_idx) {
            match &srv.transport {
                McpTransport::Stdio { args, env, .. } => {
                    self.mcp_args_buf = args.join(" ");
                    self.mcp_env_buf = env
                        .iter()
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect::<Vec<_>>()
                        .join("\n");
                }
                McpTransport::Http { .. } => {
                    self.mcp_args_buf.clear();
                    self.mcp_env_buf.clear();
                }
            }
        }
    }

    pub fn all_active_tools(&self) -> Vec<McpToolDef> {
        let mut out = Vec::new();
        for srv in &self.mcp_servers {
            if srv.enabled {
                if let Some(rt) = self.mcp_runtime.get(&srv.id) {
                    out.extend(rt.tools.clone());
                }
            }
        }
        out
    }

    pub fn connected_server_count(&self) -> usize {
        self.mcp_servers
            .iter()
            .filter(|s| {
                s.enabled
                    && matches!(
                        self.mcp_runtime.get(&s.id).map(|r| &r.status),
                        Some(McpConnectionStatus::Connected(_))
                    )
            })
            .count()
    }

    pub fn poll_events(&mut self) -> bool {
        let mut changed = false;
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                McpWorkerEvent::ToolsDiscovered { server_id, result } => {
                    let rt = self.mcp_runtime.entry(server_id.clone()).or_default();
                    match result {
                        Ok(tools) => {
                            let n = tools.len();
                            if self.test_tool_name.is_empty() {
                                if let Some(first) = tools.first() {
                                    self.test_tool_name = first.name.clone();
                                }
                            }
                            rt.status = McpConnectionStatus::Connected(n);
                            rt.tools = tools;
                            self.banner = Some((false, format!("Connected: discovered {n} MCP tool(s).")));
                        }
                        Err(e) => {
                            rt.status = McpConnectionStatus::Error(e.clone());
                            rt.tools.clear();
                            self.banner = Some((true, e));
                        }
                    }
                    changed = true;
                }
                McpWorkerEvent::TestCallResult {
                    server_id,
                    tool_name,
                    result,
                } => {
                    match result {
                        Ok(out) => {
                            self.test_tool_output =
                                Some((false, format!("[{server_id} / {tool_name}]\n{out}")));
                        }
                        Err(e) => {
                            self.test_tool_output =
                                Some((true, format!("[{server_id} / {tool_name} Error]\n{e}")));
                        }
                    }
                    changed = true;
                }
            }
        }
        changed
    }
}

pub enum ExtensionsAction {
    None,
    SaveRequested,
}

pub fn show_extensions_view(
    ui: &mut Ui,
    state: &mut ExtensionsState,
    skills: &mut Vec<AiSkill>,
) -> ExtensionsAction {
    let mut action = ExtensionsAction::None;
    let ctx = ui.ctx().clone();

    if skills.is_empty() {
        *skills = default_skills();
    }

    let active_tool_count = state.all_active_tools().len();
    // Header bar
    card_frame(ui).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            section_heading(ui, "Extensions Hub — Custom MCP Servers & Skills Installer");
            ui.separator();
            ui.selectable_value(
                &mut state.tab,
                ExtensionsTab::McpServers,
                format!("🔌 Custom MCP ({active_tool_count} tools)"),
            );
            ui.selectable_value(
                &mut state.tab,
                ExtensionsTab::Skills,
                format!(
                    "🧩 Skills ({}/{})",
                    skills.iter().filter(|s| s.enabled).count(),
                    skills.len()
                ),
            );
        });
        if let Some((is_err, msg)) = &state.banner {
            ui.add_space(3.0);
            ui.label(
                RichText::new(msg)
                    .small()
                    .color(if *is_err { CORAL_ALERT } else { EMERALD_OK }),
            );
        }
    });
    ui.add_space(6.0);

    match state.tab {
        ExtensionsTab::McpServers => show_mcp_tab(ui, state, &ctx, &mut action),
        ExtensionsTab::Skills => show_skills_tab(ui, state, skills, &mut action),
    }

    action
}

fn show_mcp_tab(
    ui: &mut Ui,
    state: &mut ExtensionsState,
    ctx: &egui::Context,
    action: &mut ExtensionsAction,
) {
    if state.mcp_servers.is_empty() {
        state.mcp_servers = default_mcp_servers();
        state.selected_mcp_idx = 0;
        state.sync_buffers_from_selected();
    }
    if state.selected_mcp_idx >= state.mcp_servers.len() {
        state.selected_mcp_idx = state.mcp_servers.len() - 1;
        state.sync_buffers_from_selected();
    }

    ui.columns(2, |cols| {
        // Left: Server List & JSON Import
        let left = &mut cols[0];
        card_frame(left).show(left, |ui| {
            ui.horizontal_wrapped(|ui| {
                section_heading(ui, "Configured MCP Servers");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Import JSON").clicked() {
                        state.show_mcp_import = !state.show_mcp_import;
                    }
                    if ui.small_button("+ HTTP MCP").clicked() {
                        let n = state.mcp_servers.len() + 1;
                        state.mcp_servers.push(McpServerConfig {
                            id: format!("mcp-http-{n}"),
                            name: format!("Custom HTTP MCP {n}"),
                            enabled: true,
                            description: "Custom HTTP JSON-RPC MCP endpoint".to_string(),
                            transport: McpTransport::Http {
                                url: "http://localhost:3001/mcp".to_string(),
                                bearer_token: String::new(),
                            },
                        });
                        state.selected_mcp_idx = state.mcp_servers.len() - 1;
                        state.sync_buffers_from_selected();
                        *action = ExtensionsAction::SaveRequested;
                    }
                    if ui.small_button("+ Stdio MCP").clicked() {
                        let n = state.mcp_servers.len() + 1;
                        state.mcp_servers.push(McpServerConfig {
                            id: format!("mcp-stdio-{n}"),
                            name: format!("Custom Stdio MCP {n}"),
                            enabled: true,
                            description: "Local subprocess MCP server".to_string(),
                            transport: McpTransport::Stdio {
                                command: "python".to_string(),
                                args: vec!["server.py".to_string()],
                                env: BTreeMap::new(),
                            },
                        });
                        state.selected_mcp_idx = state.mcp_servers.len() - 1;
                        state.sync_buffers_from_selected();
                        *action = ExtensionsAction::SaveRequested;
                    }
                });
            });

            if state.show_mcp_import {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Paste standard `mcpServers` JSON (Claude Desktop / Cursor / OpenCode format):")
                        .small()
                        .weak(),
                );
                ui.add(
                    egui::TextEdit::multiline(&mut state.mcp_import_json)
                        .desired_rows(6)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                if ui.button("Parse & Add MCP Servers").clicked() {
                    match import_mcp_servers_json(&state.mcp_import_json) {
                        Ok(list) => {
                            let count = list.len();
                            for item in list {
                                if let Some(existing) =
                                    state.mcp_servers.iter_mut().find(|s| s.id == item.id)
                                {
                                    *existing = item;
                                } else {
                                    state.mcp_servers.push(item);
                                }
                            }
                            state.selected_mcp_idx = state.mcp_servers.len().saturating_sub(1);
                            state.sync_buffers_from_selected();
                            state.show_mcp_import = false;
                            state.banner = Some((false, format!("Imported {count} MCP server(s).")));
                            *action = ExtensionsAction::SaveRequested;
                        }
                        Err(e) => {
                            state.banner = Some((true, e));
                        }
                    }
                }
                ui.separator();
            }

            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                let mut del_idx = None;
                let mut new_selected_idx = None;
                let total = state.mcp_servers.len();
                for (idx, srv) in state.mcp_servers.iter_mut().enumerate() {
                    let selected = idx == state.selected_mcp_idx;
                    let rt_status = state
                        .mcp_runtime
                        .get(&srv.id)
                        .map(|r| r.status.clone())
                        .unwrap_or(McpConnectionStatus::Disconnected);

                    egui::Frame::new()
                        .fill(if selected {
                            Color32::from_rgba_unmultiplied(56, 189, 248, 28)
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(egui::Stroke::new(
                            1.0,
                            if selected {
                                CYAN_ACCENT
                            } else {
                                Color32::from_rgb(44, 54, 72)
                            },
                        ))
                        .corner_radius(8)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut srv.enabled, "").changed() {
                                    *action = ExtensionsAction::SaveRequested;
                                }
                                if ui
                                    .selectable_label(selected, RichText::new(&srv.name).strong())
                                    .clicked()
                                {
                                    new_selected_idx = Some(idx);
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if total > 1 && ui.small_button("✕").clicked() {
                                        del_idx = Some(idx);
                                    }
                                    match &rt_status {
                                        McpConnectionStatus::Disconnected => {
                                            pill_badge(ui, "Idle", Color32::from_rgb(148, 163, 184));
                                        }
                                        McpConnectionStatus::Connecting => {
                                            pill_badge(ui, "Connecting…", AMBER_FURNACE);
                                        }
                                        McpConnectionStatus::Connected(n) => {
                                            pill_badge(ui, &format!("{n} tools"), EMERALD_OK);
                                        }
                                        McpConnectionStatus::Error(_) => {
                                            pill_badge(ui, "Error", CORAL_ALERT);
                                        }
                                    }
                                });
                            });
                            let kind_str = match &srv.transport {
                                McpTransport::Stdio { command, .. } => format!("Stdio: {command}"),
                                McpTransport::Http { url, .. } => format!("HTTP: {url}"),
                            };
                            ui.label(RichText::new(format!("  {kind_str}")).small().weak());
                        });
                    ui.add_space(4.0);
                }
                if let Some(ns) = new_selected_idx {
                    state.selected_mcp_idx = ns;
                    state.sync_buffers_from_selected();
                }
                if let Some(di) = del_idx {
                    state.mcp_servers.remove(di);
                    if state.selected_mcp_idx >= state.mcp_servers.len() {
                        state.selected_mcp_idx = state.mcp_servers.len().saturating_sub(1);
                    }
                    state.sync_buffers_from_selected();
                    *action = ExtensionsAction::SaveRequested;
                }
            });
        });

        // Right: Selected Server Editor + Discovered Tools + Test Runner
        let right = &mut cols[1];
        egui::ScrollArea::vertical().show(right, |ui| {
            let srv = &mut state.mcp_servers[state.selected_mcp_idx];
            card_frame(ui).show(ui, |ui| {
                ui.horizontal(|ui| {
                    section_heading(ui, "MCP Server Configuration");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("🔌 Connect & Discover Tools").clicked() {
                            // Apply buffers before connecting
                            if let McpTransport::Stdio { args, env, .. } = &mut srv.transport {
                                *args = state
                                    .mcp_args_buf
                                    .split_whitespace()
                                    .map(|s| s.to_string())
                                    .collect();
                                env.clear();
                                for line in state.mcp_env_buf.lines() {
                                    if let Some((k, v)) = line.split_once('=') {
                                        if !k.trim().is_empty() {
                                            env.insert(k.trim().to_string(), v.trim().to_string());
                                        }
                                    }
                                }
                            }
                            let rt = state.mcp_runtime.entry(srv.id.clone()).or_default();
                            rt.status = McpConnectionStatus::Connecting;
                            connect_server_async(srv.clone(), state.tx.clone(), ctx.clone());
                            *action = ExtensionsAction::SaveRequested;
                        }
                    });
                });

                egui::Grid::new("mcp_cfg_grid")
                    .num_columns(2)
                    .spacing([10.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Server Name:");
                        ui.text_edit_singleline(&mut srv.name);
                        ui.end_row();

                        ui.label("Description:");
                        ui.text_edit_singleline(&mut srv.description);
                        ui.end_row();

                        match &mut srv.transport {
                            McpTransport::Stdio { command, .. } => {
                                ui.label("Command:");
                                ui.text_edit_singleline(command);
                                ui.end_row();

                                ui.label("Args (space-sep):");
                                ui.text_edit_singleline(&mut state.mcp_args_buf);
                                ui.end_row();

                                ui.label("Env (KEY=VAL/line):");
                                ui.add(
                                    egui::TextEdit::multiline(&mut state.mcp_env_buf)
                                        .desired_rows(2)
                                        .desired_width(240.0),
                                );
                                ui.end_row();
                            }
                            McpTransport::Http { url, bearer_token } => {
                                ui.label("Endpoint URL:");
                                ui.text_edit_singleline(url);
                                ui.end_row();

                                ui.label("Bearer Token:");
                                ui.add(
                                    egui::TextEdit::singleline(bearer_token)
                                        .password(true)
                                        .hint_text("Optional API token"),
                                );
                                ui.end_row();
                            }
                        }
                    });

                if ui.button("Save MCP Config").clicked() {
                    if let McpTransport::Stdio { args, env, .. } = &mut srv.transport {
                        *args = state
                            .mcp_args_buf
                            .split_whitespace()
                            .map(|s| s.to_string())
                            .collect();
                        env.clear();
                        for line in state.mcp_env_buf.lines() {
                            if let Some((k, v)) = line.split_once('=') {
                                if !k.trim().is_empty() {
                                    env.insert(k.trim().to_string(), v.trim().to_string());
                                }
                            }
                        }
                    }
                    state.banner = Some((false, "Saved MCP server settings.".to_string()));
                    *action = ExtensionsAction::SaveRequested;
                }
            });

            ui.add_space(6.0);
            let srv_clone = state.mcp_servers[state.selected_mcp_idx].clone();
            let rt_opt = state.mcp_runtime.get(&srv_clone.id).cloned();
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Discovered Tools & Live Tester");
                if let Some(rt) = rt_opt {
                    match &rt.status {
                        McpConnectionStatus::Error(e) => {
                            ui.label(RichText::new(e).color(CORAL_ALERT).small());
                        }
                        McpConnectionStatus::Connected(_) => {
                            if rt.tools.is_empty() {
                                ui.label(RichText::new("Server connected, but exposes 0 tools.").weak());
                            } else {
                                for t in &rt.tools {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .selectable_label(
                                                state.test_tool_name == t.name,
                                                RichText::new(&t.name).strong().color(CYAN_ACCENT),
                                            )
                                            .clicked()
                                        {
                                            state.test_tool_name = t.name.clone();
                                        }
                                        ui.label(RichText::new(&t.description).small().weak());
                                    });
                                }
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label("Test Tool:");
                                    ui.add(egui::TextEdit::singleline(&mut state.test_tool_name).desired_width(150.0));
                                    if ui.button("▶ Run Tool").clicked() {
                                        let args_val = serde_json::from_str(&state.test_tool_args_json)
                                            .unwrap_or_else(|_| serde_json::json!({}));
                                        test_tool_async(
                                            srv_clone.clone(),
                                            state.test_tool_name.clone(),
                                            args_val,
                                            state.tx.clone(),
                                            ctx.clone(),
                                        );
                                    }
                                });
                                ui.label(RichText::new("Arguments JSON:").small().weak());
                                ui.add(
                                    egui::TextEdit::multiline(&mut state.test_tool_args_json)
                                        .desired_rows(2)
                                        .desired_width(f32::INFINITY)
                                        .code_editor(),
                                );
                                if let Some((is_err, out)) = &state.test_tool_output {
                                    ui.label(
                                        RichText::new(out)
                                            .monospace()
                                            .small()
                                            .color(if *is_err { CORAL_ALERT } else { EMERALD_OK }),
                                    );
                                }
                            }
                        }
                        _ => {
                            ui.label(RichText::new("Click 'Connect & Discover Tools' above to inspect tools and make them available to AI Chat.").weak());
                        }
                    }
                } else {
                    ui.label(RichText::new("Not connected yet. Enabled & connected MCP tools automatically appear as callable tools in AI Chat!").weak());
                }
            });
        });
    });
}

fn show_skills_tab(
    ui: &mut Ui,
    state: &mut ExtensionsState,
    skills: &mut Vec<AiSkill>,
    action: &mut ExtensionsAction,
) {
    if state.selected_skill_idx >= skills.len() {
        state.selected_skill_idx = skills.len().saturating_sub(1);
    }

    ui.columns(2, |cols| {
        // Left: Installed Skills + Custom Instructions
        let left = &mut cols[0];
        card_frame(left).show(left, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Installed AI Skills");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Reset Built-ins").clicked() {
                        *skills = default_skills();
                        state.selected_skill_idx = 0;
                        *action = ExtensionsAction::SaveRequested;
                    }
                    if ui.small_button("+ Blank Skill").clicked() {
                        let n = skills.len() + 1;
                        skills.push(AiSkill {
                            id: format!("custom-skill-{n}"),
                            name: format!("Custom Skill {n}"),
                            description: "User-defined metallurgy skill".to_string(),
                            enabled: true,
                            instructions: "Provide step-by-step calculations with SI units.".to_string(),
                        });
                        state.selected_skill_idx = skills.len() - 1;
                        *action = ExtensionsAction::SaveRequested;
                    }
                });
            });

            egui::ScrollArea::vertical().max_height(265.0).show(ui, |ui| {
                let mut remove_idx = None;
                let count = skills.len();
                for (idx, sk) in skills.iter_mut().enumerate() {
                    let sel = idx == state.selected_skill_idx;
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut sk.enabled, "").changed() {
                            *action = ExtensionsAction::SaveRequested;
                        }
                        if ui
                            .selectable_label(sel, RichText::new(&sk.name).strong())
                            .clicked()
                        {
                            state.selected_skill_idx = idx;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if count > 1 && idx >= 5 && ui.small_button("✕").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    });
                    ui.label(RichText::new(format!("   {}", sk.description)).small().weak());
                }
                if let Some(ri) = remove_idx {
                    skills.remove(ri);
                    if state.selected_skill_idx >= skills.len() {
                        state.selected_skill_idx = skills.len().saturating_sub(1);
                    }
                    *action = ExtensionsAction::SaveRequested;
                }
            });

            ui.separator();
            let sel = &mut skills[state.selected_skill_idx];
            ui.horizontal(|ui| {
                section_heading(ui, &format!("Edit: {}", sel.name));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Export SKILL.md").clicked() {
                        match export_skill_to_local_dir(sel) {
                            Ok(p) => state.banner = Some((false, format!("Exported to {}", p.display()))),
                            Err(e) => state.banner = Some((true, e)),
                        }
                    }
                });
            });
            ui.add(egui::TextEdit::singleline(&mut sel.name).desired_width(f32::INFINITY));
            ui.add(
                egui::TextEdit::multiline(&mut sel.instructions)
                    .desired_rows(4)
                    .desired_width(f32::INFINITY),
            );
            ui.label(RichText::new("Global Custom Instructions (Always Active):").small().strong());
            ui.add(
                egui::TextEdit::multiline(&mut state.custom_instructions)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            if ui.button("Save Skills & Custom Instructions").clicked() {
                *action = ExtensionsAction::SaveRequested;
                state.banner = Some((false, "Saved skills and instructions.".to_string()));
            }
        });

        // Right: Skill Installer (URL, Local File/Dir Scan, Curated Metallurgy Registry)
        let right = &mut cols[1];
        egui::ScrollArea::vertical().show(right, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Install Skill from URL or Local SKILL.md");
                ui.horizontal(|ui| {
                    ui.label("SKILL.md URL:");
                    ui.add(
                        egui::TextEdit::singleline(&mut state.skill_url_input)
                            .desired_width(230.0)
                            .hint_text("https://raw.githubusercontent.com/.../SKILL.md"),
                    );
                    if ui.button("Install URL").clicked() {
                        match install_skill_from_url(&state.skill_url_input) {
                            Ok(sk) => {
                                let name = sk.name.clone();
                                upsert_skill(skills, sk);
                                state.skill_url_input.clear();
                                state.banner = Some((false, format!("Installed skill '{name}' from URL.")));
                                *action = ExtensionsAction::SaveRequested;
                            }
                            Err(e) => state.banner = Some((true, e)),
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Local File:");
                    ui.add(
                        egui::TextEdit::singleline(&mut state.skill_file_input)
                            .desired_width(230.0)
                            .hint_text("C:\\path\\to\\SKILL.md or skill.json"),
                    );
                    if ui.button("Install File").clicked() {
                        match install_skill_from_file(Path::new(state.skill_file_input.trim())) {
                            Ok(sk) => {
                                let name = sk.name.clone();
                                upsert_skill(skills, sk);
                                state.skill_file_input.clear();
                                state.banner = Some((false, format!("Installed skill '{name}' from file.")));
                                *action = ExtensionsAction::SaveRequested;
                            }
                            Err(e) => state.banner = Some((true, e)),
                        }
                    }
                });

                ui.horizontal(|ui| {
                    if ui.button("🔍 Scan ./skills, ~/.agents/skills & ~/.config/opencode/skills").clicked() {
                        state.scanned_skills = scan_local_skill_dirs()
                            .into_iter()
                            .map(|(p, sk)| (p.display().to_string(), sk))
                            .collect();
                        if state.scanned_skills.is_empty() {
                            state.banner = Some((false, "No external SKILL.md files found in local skill folders yet.".to_string()));
                        } else {
                            state.banner = Some((false, format!("Found {} local skill(s).", state.scanned_skills.len())));
                        }
                    }
                });

                for (path_str, sk) in &state.scanned_skills {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&sk.name).strong().color(CYAN_ACCENT));
                        ui.label(RichText::new(path_str).small().weak());
                        if ui.small_button("Install").clicked() {
                            upsert_skill(skills, sk.clone());
                            *action = ExtensionsAction::SaveRequested;
                        }
                    });
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Curated Metallurgy & Engineering Skill Registry");
                for entry in SKILL_CATALOG {
                    let already = skills.iter().any(|s| s.id == entry.id);
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 6))
                        .corner_radius(7)
                        .inner_margin(8)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(entry.name).strong());
                                pill_badge(ui, entry.category, VIOLET_PHASE);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if already {
                                        pill_badge(ui, "Installed", EMERALD_OK);
                                    } else if ui.small_button("+ Install").clicked() {
                                        skills.push(AiSkill {
                                            id: entry.id.to_string(),
                                            name: entry.name.to_string(),
                                            description: entry.description.to_string(),
                                            enabled: true,
                                            instructions: entry.instructions.to_string(),
                                        });
                                        state.banner = Some((false, format!("Installed '{}' skill!", entry.name)));
                                        *action = ExtensionsAction::SaveRequested;
                                    }
                                });
                            });
                            ui.label(RichText::new(entry.description).small().weak());
                        });
                    ui.add_space(4.0);
                }
            });
        });
    });
}

fn upsert_skill(skills: &mut Vec<AiSkill>, sk: AiSkill) {
    if let Some(existing) = skills.iter_mut().find(|s| s.id == sk.id) {
        *existing = sk;
    } else {
        skills.push(sk);
    }
}
