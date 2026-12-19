use crate::models::ai::{
    default_profiles, default_skills, extract_cbt_results, extract_diagram_results,
    fetch_models_async, replace_cbt_blocks, replace_diagram_blocks, send_chat_async,
    AiDiagramSpec, AiProfile, AiSkill, AiWorkerEvent, CbtSpec, ChatMessage, ChatRole, ChatSession,
    ProviderPreset, StudyStyle, ToolInvocationLog,
};
use crate::models::mcp::{McpServerConfig, McpToolDef};
use crate::ui::theme::{
    card_frame, pill_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use chrono::Utc;
use egui::text::LayoutJob;
use egui::{vec2, Align, Color32, FontFamily, FontId, Layout, Margin, RichText, Sense, Stroke, TextFormat, Ui};
use egui_plot::{Legend, Line, LineStyle, Plot, PlotPoint, PlotPoints, Text};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptCategory {
    DrawDiagrams,
    ExplainCurves,
    StudyAndQuiz,
    Cbt,
}

type DiagramResults = Arc<Vec<Result<AiDiagramSpec, String>>>;
type CbtResults = Arc<Vec<Result<CbtSpec, String>>>;

pub struct AiViewState {
    pub show_connection_drawer: bool,
    pub show_sessions_sidebar: bool,
    pub prompt_category: PromptCategory,
    pub profiles: Vec<AiProfile>,
    pub active_profile_idx: usize,
    pub skills: Vec<AiSkill>,
    pub custom_instructions: String,
    pub sessions: Vec<ChatSession>,
    pub active_session_idx: usize,
    pub input_text: String,
    pub show_api_key: bool,
    pub show_raw_diagram_json: bool,
    pub expanded_diagram: Option<AiDiagramSpec>,
    pub attach_lab_context: bool,
    pub pending_context_snippet: Option<String>,
    pub discovered_models: Vec<String>,
    pub status_banner: Option<(String, bool)>,
    pub is_generating: bool,
    pub is_fetching_models: bool,
    pub stream_chars: usize,
    /// CBT builder dialog
    pub show_cbt_builder: bool,
    pub cbt_topic: String,
    pub cbt_count: u32,
    pub cbt_difficulty: usize,
    pub cbt_include_calc: bool,
    /// exam attempts keyed by "session:message:block" (in memory only)
    cbt_runs: HashMap<String, CbtRun>,
    open_cbt: Option<String>,
    cbt_cache: HashMap<(String, usize), (usize, CbtResults)>,
    /// (session id, message idx) -> (content length when parsed, parsed diagrams)
    diagram_cache: HashMap<(String, usize), (usize, DiagramResults)>,
    cancel_flag: Arc<AtomicBool>,
    tx: Sender<AiWorkerEvent>,
    rx: Receiver<AiWorkerEvent>,
}

impl AiViewState {
    pub fn new(
        profiles: Vec<AiProfile>,
        skills: Vec<AiSkill>,
        custom_instructions: String,
        sessions: Vec<ChatSession>,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let sessions = if sessions.is_empty() {
            vec![ChatSession::new("Metallurgy Study", StudyStyle::StepByStepTutor)]
        } else {
            sessions
        };
        Self {
            show_connection_drawer: false,
            show_sessions_sidebar: true,
            prompt_category: PromptCategory::DrawDiagrams,
            profiles,
            active_profile_idx: 0,
            skills,
            custom_instructions,
            sessions,
            active_session_idx: 0,
            input_text: String::new(),
            show_api_key: false,
            show_raw_diagram_json: false,
            expanded_diagram: None,
            attach_lab_context: true,
            pending_context_snippet: None,
            discovered_models: Vec::new(),
            status_banner: None,
            is_generating: false,
            is_fetching_models: false,
            stream_chars: 0,
            show_cbt_builder: false,
            cbt_topic: String::new(),
            cbt_count: 10,
            cbt_difficulty: 1,
            cbt_include_calc: false,
            cbt_runs: HashMap::new(),
            open_cbt: None,
            cbt_cache: HashMap::new(),
            diagram_cache: HashMap::new(),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            tx,
            rx,
        }
    }

    pub fn active_session(&self) -> &ChatSession {
        &self.sessions[self.active_session_idx.min(self.sessions.len() - 1)]
    }

    pub fn active_session_mut(&mut self) -> &mut ChatSession {
        let idx = self.active_session_idx.min(self.sessions.len() - 1);
        &mut self.sessions[idx]
    }

    pub fn poll_events(&mut self) -> bool {
        let mut changed = false;
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                AiWorkerEvent::Delta { session_id, text } => {
                    self.stream_chars += text.len();
                    if let Some(sess) = self.sessions.iter_mut().find(|s| s.id == session_id) {
                        sess.updated_at = Utc::now();
                        if let Some(last) = sess.messages.last_mut() {
                            if last.role == ChatRole::Assistant {
                                last.content.push_str(&text);
                                changed = true;
                                continue;
                            }
                        }
                        sess.messages.push(ChatMessage {
                            role: ChatRole::Assistant,
                            content: text,
                            timestamp: Utc::now(),
                            model_used: self
                                .profiles
                                .get(self.active_profile_idx)
                                .map(|p| p.model.clone()),
                            tool_logs: Vec::new(),
                        });
                        changed = true;
                    }
                }
                AiWorkerEvent::ToolLog { session_id, log } => {
                    if let Some(sess) = self.sessions.iter_mut().find(|s| s.id == session_id) {
                        if let Some(last) = sess.messages.last_mut() {
                            if last.role == ChatRole::Assistant {
                                last.tool_logs.push(log);
                                changed = true;
                            }
                        }
                    }
                }
                AiWorkerEvent::Done { session_id } => {
                    if self.active_session().id == session_id {
                        self.status_banner = Some(("Stream complete".to_string(), false));
                    }
                    self.is_generating = false;
                    changed = true;
                }
                AiWorkerEvent::Cancelled { session_id } => {
                    if self.active_session().id == session_id {
                        self.status_banner = Some(("Generation stopped".to_string(), false));
                    }
                    self.is_generating = false;
                    changed = true;
                }
                AiWorkerEvent::Error { session_id, err } => {
                    self.is_generating = false;
                    // drop the empty assistant placeholder left by a failed request
                    if let Some(sess) = self.sessions.iter_mut().find(|s| s.id == session_id) {
                        if sess
                            .messages
                            .last()
                            .map_or(false, |m| m.role == ChatRole::Assistant && m.content.is_empty())
                        {
                            sess.messages.pop();
                        }
                    }
                    self.status_banner = Some((err, true));
                    changed = true;
                }
                AiWorkerEvent::ModelsLoaded(res) => {
                    self.is_fetching_models = false;
                    match res {
                        Ok(models) => {
                            self.status_banner = Some((
                                format!("Loaded {} model(s) from endpoint", models.len()),
                                false,
                            ));
                            self.discovered_models = models;
                        }
                        Err(e) => {
                            self.status_banner = Some((e, true));
                        }
                    }
                }
                _ => {}
            }
        }
        changed
    }

    pub fn trigger_prompt(
        &mut self,
        prompt: String,
        lab_context: String,
        mcp_servers: Vec<McpServerConfig>,
        mcp_tools: Vec<McpToolDef>,
        ctx: &egui::Context,
    ) {
        if self.is_generating || self.profiles.is_empty() {
            return;
        }
        let profile = self.profiles[self.active_profile_idx.min(self.profiles.len() - 1)].clone();
        let sess_idx = self.active_session_idx.min(self.sessions.len() - 1);
        let sess = &mut self.sessions[sess_idx];
        if sess.messages.is_empty()
            && (sess.title.starts_with("New Chat") || sess.title == "Metallurgy Study")
        {
            let short: String = prompt.chars().take(28).collect();
            sess.title = if prompt.chars().count() > 28 {
                format!("{short}…")
            } else {
                short
            };
        }
        sess.messages.push(ChatMessage {
            role: ChatRole::User,
            content: prompt,
            timestamp: Utc::now(),
            model_used: None,
            tool_logs: Vec::new(),
        });
        sess.messages.push(ChatMessage {
            role: ChatRole::Assistant,
            content: String::new(),
            timestamp: Utc::now(),
            model_used: Some(profile.model.clone()),
            tool_logs: Vec::new(),
        });

        let session_id = sess.id.clone();
        let study_style = sess.study_style;
        let history = sess.messages[..sess.messages.len() - 1].to_vec();

        self.is_generating = true;
        self.stream_chars = 0;
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        self.status_banner = Some((
            format!("Streaming from {} ({})…", profile.name, profile.model),
            false,
        ));

        let ctx_opt = if self.attach_lab_context { Some(lab_context) } else { None };
        send_chat_async(
            session_id,
            profile,
            study_style,
            self.skills.clone(),
            self.custom_instructions.clone(),
            history,
            ctx_opt,
            mcp_servers,
            mcp_tools,
            self.cancel_flag.clone(),
            self.tx.clone(),
            ctx.clone(),
            false,
        );
    }

    pub fn stop_streaming(&mut self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    /// Advances every running exam clock; auto-submits expired attempts.
    fn tick_cbt(&mut self, ctx: &egui::Context) {
        let mut running = false;
        for r in self.cbt_runs.values_mut() {
            r.tick();
            if !r.submitted {
                running = true;
            }
        }
        if running {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    fn cbts_for(&mut self, session_id: &str, m_idx: usize, content: &str) -> CbtResults {
        let key = (session_id.to_string(), m_idx);
        if let Some((len, cached)) = self.cbt_cache.get(&key) {
            if *len == content.len() {
                return cached.clone();
            }
        }
        let parsed: CbtResults = Arc::new(extract_cbt_results(content));
        self.cbt_cache.insert(key, (content.len(), parsed.clone()));
        parsed
    }

    fn diagrams_for(&mut self, session_id: &str, m_idx: usize, content: &str) -> DiagramResults {
        let key = (session_id.to_string(), m_idx);
        if let Some((len, cached)) = self.diagram_cache.get(&key) {
            if *len == content.len() {
                return cached.clone();
            }
        }
        let parsed: DiagramResults = Arc::new(extract_diagram_results(content));
        self.diagram_cache.insert(key, (content.len(), parsed.clone()));
        parsed
    }
}

pub enum AiViewAction {
    None,
    SaveRequested,
    OpenExtensionsHub,
}

fn map_diagram_color(name: &str) -> Color32 {
    match name.to_ascii_lowercase().as_str() {
        "amber" | "orange" | "yellow" => AMBER_FURNACE,
        "emerald" | "green" => EMERALD_OK,
        "coral" | "red" => CORAL_ALERT,
        "violet" | "purple" | "magenta" => VIOLET_PHASE,
        "slate" | "gray" | "grey" => Color32::from_rgb(148, 163, 184),
        _ => CYAN_ACCENT,
    }
}

fn strip_diagram_blocks(content: &str, results: &[Result<AiDiagramSpec, String>]) -> String {
    replace_diagram_blocks(
        content,
        |n, _| match results.get(n - 1) {
            Some(Ok(_)) => format!("\n> 📊 **Interactive Diagram #{n} rendered below**\n"),
            Some(Err(e)) => format!("\n> ⚠ **Diagram #{n} could not be parsed:** {e}\n"),
            None => format!("\n> 📊 **Diagram #{n}**\n"),
        },
        "\n> ⏳ *Generating interactive diagram data…*\n",
    )
}


/// Replaces diagram AND CBT fences with short placeholders; both render as widgets below the text.
fn strip_blocks(
    content: &str,
    diagrams: &[Result<AiDiagramSpec, String>],
    cbts: &[Result<CbtSpec, String>],
) -> String {
    let s = strip_diagram_blocks(content, diagrams);
    replace_cbt_blocks(
        &s,
        |n, _| match cbts.get(n - 1) {
            Some(Ok(_)) => "\n> 📝 **CBT exam ready — see the card below**\n".to_string(),
            Some(Err(e)) => format!("\n> ⚠ **CBT exam could not be parsed:** {e}\n"),
            None => "\n> 📝 **CBT exam**\n".to_string(),
        },
        "\n> ⏳ *Generating CBT exam (questions, timer, answers)…*\n",
    )
}

// ───────────────────────────── Markdown ─────────────────────────────

fn take_group(s: &str, open_idx: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    for (i, &c) in b.iter().enumerate().skip(open_idx) {
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((s[open_idx + 1..i].to_string(), i + 1));
                }
            }
            _ => {}
        }
    }
    None
}

/// Very small LaTeX -> plain-text/unicode converter so equations are readable in egui.
pub fn simplify_latex(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_string();
    }
    let mut t = s.to_string();
    // \frac{a}{b} -> (a)/(b)
    loop {
        let Some(p) = t.find("\\frac{") else { break };
        let rep = (|| {
            let (a, e1) = take_group(&t, p + 5)?;
            if !t[e1..].starts_with('{') {
                return None;
            }
            let (b, e2) = take_group(&t, e1)?;
            Some((format!("({a})/({b})"), e2))
        })();
        match rep {
            Some((r, e2)) => t = format!("{}{}{}", &t[..p], r, &t[e2..]),
            None => break,
        }
    }
    // \text{..}, \mathrm{..} ... -> content
    for cmd in ["\\text{", "\\mathrm{", "\\mathbf{", "\\mathit{", "\\operatorname{", "\\boxed{"] {
        loop {
            let Some(p) = t.find(cmd) else { break };
            match take_group(&t, p + cmd.len() - 1) {
                Some((inner, e)) => t = format!("{}{}{}", &t[..p], inner, &t[e..]),
                None => break,
            }
        }
    }
    const MAP: &[(&str, &str)] = &[
        ("\\[", ""), ("\\]", ""), ("\\(", ""), ("\\)", ""),
        ("\\left", ""), ("\\right", ""), ("\\;", " "), ("\\,", " "), ("\\!", ""), ("\\quad", "  "),
        ("\\\\", " "),
        ("\\approx", "≈"), ("\\times", "×"), ("\\cdot", "·"), ("\\pm", "±"), ("\\leq", "≤"),
        ("\\geq", "≥"), ("\\neq", "≠"), ("\\rightarrow", "→"), ("\\to", "→"), ("\\infty", "∞"),
        ("\\degree", "°"), ("\\circ", "°"), ("\\sqrt", "√"), ("\\sum", "Σ"), ("\\Delta", "Δ"),
        ("\\alpha", "α"), ("\\beta", "β"), ("\\gamma", "γ"), ("\\delta", "δ"), ("\\epsilon", "ε"),
        ("\\theta", "θ"), ("\\lambda", "λ"), ("\\mu", "μ"), ("\\pi", "π"), ("\\rho", "ρ"),
        ("\\sigma", "σ"), ("\\tau", "τ"), ("\\phi", "φ"), ("\\omega", "ω"),
    ];
    for (from, to) in MAP {
        t = t.replace(from, to);
    }
    t
}

fn split_table_row(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn is_table_separator(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' '))
}

fn render_table(ui: &mut Ui, rows: &[Vec<String>], text_color: Color32, code_bg: Color32, id: usize) {
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(1);
    egui::Frame::new()
        .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
        .corner_radius(6)
        .inner_margin(6)
        .show(ui, |ui| {
            egui::Grid::new(("md_table", id))
                .num_columns(ncols)
                .striped(true)
                .spacing([14.0, 5.0])
                .show(ui, |ui| {
                    for (ri, row) in rows.iter().enumerate() {
                        for ci in 0..ncols {
                            let cell = row.get(ci).map(|s| simplify_latex(s)).unwrap_or_default();
                            if ri == 0 {
                                ui.label(RichText::new(cell).strong().color(CYAN_ACCENT));
                            } else {
                                ui.add(
                                    egui::Label::new(inline_markdown_job(&cell, text_color, code_bg))
                                        .wrap(),
                                );
                            }
                        }
                        ui.end_row();
                    }
                });
        });
    ui.add_space(6.0);
}

pub fn render_markdown(ui: &mut Ui, text: &str, dark: bool) {
    let text_color = if dark {
        Color32::from_rgb(228, 234, 244)
    } else {
        Color32::from_rgb(24, 30, 40)
    };
    let code_bg = if dark {
        Color32::from_rgb(13, 17, 25)
    } else {
        Color32::from_rgb(232, 237, 245)
    };

    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_buf = String::new();
    let mut pending_para: Vec<String> = Vec::new();
    let mut table_id = 0usize;

    let flush_para = |ui: &mut Ui, parts: &mut Vec<String>, text_color: Color32, code_bg: Color32| {
        if parts.is_empty() {
            return;
        }
        let line = parts.join(" ");
        parts.clear();
        let tr = line.trim();
        if tr.is_empty() {
            return;
        }
        let job = inline_markdown_job(&simplify_latex(tr), text_color, code_bg);
        ui.add(egui::Label::new(job).wrap());
        ui.add_space(2.0);
    };

    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        i += 1;
        let trimmed = line.trim_end();

        if let Some(rest) = trimmed.trim_start().strip_prefix("```") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            if !in_code {
                in_code = true;
                code_lang = rest.trim().to_string();
                code_buf.clear();
            } else {
                in_code = false;
                egui::Frame::new()
                    .fill(code_bg)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(46, 58, 78)))
                    .corner_radius(6)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        if !code_lang.is_empty() {
                            ui.label(RichText::new(&code_lang).small().color(CYAN_ACCENT));
                        }
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(code_buf.trim_end())
                                .monospace()
                                .size(12.0)
                                .color(text_color),
                        );
                    });
                ui.add_space(6.0);
            }
            continue;
        }

        if in_code {
            code_buf.push_str(trimmed);
            code_buf.push('\n');
            continue;
        }

        let tr = trimmed.trim_start();

        // ---- tables ----
        if tr.starts_with('|') && tr.matches('|').count() >= 2 {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            let mut rows: Vec<Vec<String>> = Vec::new();
            let mut j = i - 1;
            while j < lines.len() && lines[j].trim_start().starts_with('|') {
                let cells = split_table_row(lines[j]);
                if !is_table_separator(&cells) {
                    rows.push(cells);
                }
                j += 1;
            }
            i = j;
            if !rows.is_empty() {
                render_table(ui, &rows, text_color, code_bg, table_id);
                table_id += 1;
            }
            continue;
        }

        if tr.is_empty() {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.add_space(4.0);
        } else if tr == "---" || tr == "***" {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.separator();
            ui.add_space(4.0);
        } else if let Some(h) = tr.strip_prefix("#### ") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.label(RichText::new(h).strong().size(13.0).color(text_color));
            ui.add_space(4.0);
        } else if let Some(h) = tr.strip_prefix("### ") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.label(RichText::new(h).strong().size(14.0).color(CYAN_ACCENT));
            ui.add_space(4.0);
        } else if let Some(h) = tr.strip_prefix("## ") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.add_space(2.0);
            ui.label(RichText::new(h).strong().size(16.0).color(CYAN_ACCENT));
            ui.add_space(6.0);
        } else if let Some(h) = tr.strip_prefix("# ") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            ui.add_space(2.0);
            ui.label(RichText::new(h).strong().size(18.0).color(AMBER_FURNACE));
            ui.add_space(6.0);
        } else if let Some(q) = tr.strip_prefix("> ") {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(56, 189, 248, 14))
                .stroke(Stroke::new(0.8, Color32::from_rgba_unmultiplied(56, 189, 248, 90)))
                .corner_radius(5)
                .inner_margin(6)
                .show(ui, |ui| {
                    ui.label(inline_markdown_job(q, text_color, code_bg));
                });
            ui.add_space(4.0);
        } else if let Some(rest) = tr.strip_prefix("- ").or_else(|| tr.strip_prefix("* ")) {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            let rest = simplify_latex(rest);
            ui.horizontal_top(|ui| {
                ui.add_space(2.0);
                ui.label(RichText::new("•").strong().color(CYAN_ACCENT));
                ui.add_space(4.0);
                ui.add(egui::Label::new(inline_markdown_job(&rest, text_color, code_bg)).wrap());
            });
        } else if let Some(rest) = strip_prefix_match_digit_list(tr) {
            flush_para(ui, &mut pending_para, text_color, code_bg);
            let body = simplify_latex(&rest.1);
            ui.horizontal_top(|ui| {
                ui.add_space(2.0);
                ui.label(RichText::new(rest.0).strong().color(AMBER_FURNACE));
                ui.add_space(4.0);
                ui.add(egui::Label::new(inline_markdown_job(&body, text_color, code_bg)).wrap());
            });
        } else {
            pending_para.push(tr.to_string());
        }
    }
    flush_para(ui, &mut pending_para, text_color, code_bg);

    if in_code && !code_buf.is_empty() {
        egui::Frame::new()
            .fill(code_bg)
            .corner_radius(6)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.label(RichText::new(code_buf.trim_end()).monospace().size(12.0).color(text_color));
            });
    }
}

fn strip_prefix_match_digit_list(s: &str) -> Option<(String, String)> {
    let trimmed = s.trim_start();
    let idx = trimmed.find('.')?;
    let num_part = &trimmed[..idx];
    if !num_part.is_empty() && num_part.chars().all(|c| c.is_ascii_digit()) {
        let rest = trimmed[idx + 1..].trim_start();
        Some((num_part.to_string() + ".", rest.to_string()))
    } else {
        None
    }
}

fn inline_markdown_job(line: &str, base_color: Color32, code_bg: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let base_fmt = TextFormat {
        font_id: FontId::new(13.5, FontFamily::Proportional),
        color: base_color,
        ..Default::default()
    };
    let bold_fmt = TextFormat {
        font_id: FontId::new(13.5, FontFamily::Proportional),
        color: Color32::WHITE,
        ..Default::default()
    };
    let code_fmt = TextFormat {
        font_id: FontId::new(12.5, FontFamily::Monospace),
        color: CYAN_ACCENT,
        background: code_bg,
        ..Default::default()
    };

    let mut i = 0;
    let bytes = line.as_bytes();
    while i < bytes.len() {
        if line[i..].starts_with("**") {
            if let Some(end) = line[i + 2..].find("**") {
                job.append(&line[i + 2..i + 2 + end], 0.0, bold_fmt.clone());
                i += 2 + end + 2;
                continue;
            }
        }
        if bytes[i] == b'`' {
            if let Some(end) = line[i + 1..].find('`') {
                job.append(&line[i + 1..i + 1 + end], 0.0, code_fmt.clone());
                i += 1 + end + 1;
                continue;
            }
        }
        let next_ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        job.append(&line[i..i + next_ch_len], 0.0, base_fmt.clone());
        i += next_ch_len;
    }
    job
}

fn render_tool_log_card(ui: &mut Ui, log: &ToolInvocationLog, idx: usize) {
    let col = if log.is_error { CORAL_ALERT } else { VIOLET_PHASE };
    egui::Frame::new()
        .fill(Color32::from_rgba_unmultiplied(167, 139, 250, 14))
        .stroke(Stroke::new(0.8, Color32::from_rgba_unmultiplied(167, 139, 250, 80)))
        .corner_radius(6)
        .inner_margin(6)
        .show(ui, |ui| {
            egui::CollapsingHeader::new(
                RichText::new(format!("🔌 MCP Tool: {} / {}", log.server_name, log.tool_name))
                    .small()
                    .strong()
                    .color(col),
            )
            .id_salt(format!("tool_log_{idx}_{}", log.tool_name))
            .default_open(false)
            .show(ui, |ui| {
                ui.label(RichText::new(format!("Args: {}", log.arguments)).small().monospace().weak());
                ui.label(RichText::new(&log.output).small().monospace());
            });
        });
}

fn render_diagram_error(ui: &mut Ui, idx: usize, err: &str) {
    egui::Frame::new()
        .fill(CORAL_ALERT.linear_multiply(0.12))
        .stroke(Stroke::new(1.0, CORAL_ALERT))
        .corner_radius(6)
        .inner_margin(8)
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("Diagram #{} could not be rendered: {err}", idx + 1))
                    .small()
                    .color(CORAL_ALERT),
            );
            ui.label(RichText::new("Click ↻ Retry, or ask the model to resend the diagram as strict JSON.").small().weak());
        });
}

fn render_ai_diagram(
    ui: &mut Ui,
    spec: &AiDiagramSpec,
    plot_id: &str,
    height: f32,
    expanded_target: &mut Option<AiDiagramSpec>,
    status_banner: &mut Option<(String, bool)>,
) {
    card_frame(ui).show(ui, |ui| {
        ui.horizontal(|ui| {
            let badge = if spec.diagram_type.is_empty() { "AI Diagram" } else { &spec.diagram_type };
            section_heading(ui, &format!("{} [{}]", spec.title, badge));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Export JSON").clicked() {
                    if let Ok(json) = serde_json::to_string_pretty(spec) {
                        let safe: String = spec
                            .title
                            .chars()
                            .map(|c| if c.is_alphanumeric() { c } else { '_' })
                            .collect();
                        let fname = format!("diagram_{safe}.json");
                        match std::fs::write(&fname, json) {
                            Ok(_) => *status_banner = Some((format!("Saved diagram to {fname}"), false)),
                            Err(e) => *status_banner = Some((format!("Export failed: {e}"), true)),
                        }
                    }
                }
                if height < 350.0 && ui.small_button("Expand View").clicked() {
                    *expanded_target = Some(spec.clone());
                }
            });
        });

        let mut plot = Plot::new(plot_id)
            .height(height)
            .x_axis_label(&spec.x_label)
            .y_axis_label(&spec.y_label)
            .legend(Legend::default());

        if spec.x_is_log10 {
            plot = plot.x_axis_formatter(|mark, _range| {
                let v = mark.value;
                if (v - v.round()).abs() < 0.05 {
                    format!("10^{}", v.round() as i32)
                } else {
                    String::new()
                }
            });
        }

        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        for s in &spec.series {
            for p in &s.points {
                min_x = min_x.min(p[0]);
                max_x = max_x.max(p[0]);
            }
        }
        if !min_x.is_finite() || !max_x.is_finite() {
            min_x = 0.0;
            max_x = 10.0;
        }

        plot.show(ui, |plot_ui| {
            for s in &spec.series {
                let col = map_diagram_color(&s.color);
                let mut line = Line::new(PlotPoints::from(s.points.clone()))
                    .name(&s.name)
                    .color(col)
                    .width(2.5);
                if s.dashed {
                    line = line.style(LineStyle::dashed_dense());
                }
                plot_ui.line(line);
            }
            for hl in &spec.h_lines {
                let col = map_diagram_color(&hl.color);
                plot_ui.line(
                    Line::new(vec![[min_x, hl.y], [max_x, hl.y]])
                        .name(&hl.label)
                        .color(col)
                        .style(LineStyle::dashed_loose())
                        .width(1.6),
                );
                plot_ui.text(
                    Text::new(
                        PlotPoint::new(min_x, hl.y),
                        RichText::new(&hl.label).size(10.5).color(col),
                    )
                    .anchor(egui::Align2::LEFT_BOTTOM),
                );
            }
            for ann in &spec.annotations {
                plot_ui.text(
                    Text::new(
                        PlotPoint::new(ann.x, ann.y),
                        RichText::new(&ann.text).size(11.0).color(Color32::LIGHT_GRAY),
                    )
                    .anchor(egui::Align2::CENTER_CENTER),
                );
            }
        });

        if !spec.notes.trim().is_empty() {
            ui.label(RichText::new(&spec.notes).small().weak());
        }
    });
}

struct Pal {
    side: Color32,
    user_bubble: Color32,
    composer: Color32,
    composer_stroke: Color32,
    text: Color32,
    muted: Color32,
    card: Color32,
    card_stroke: Color32,
}

fn pal(dark: bool) -> Pal {
    if dark {
        Pal {
            side: Color32::from_rgb(15, 19, 26),
            user_bubble: Color32::from_rgb(44, 52, 66),
            composer: Color32::from_rgb(30, 36, 46),
            composer_stroke: Color32::from_rgb(58, 68, 86),
            text: Color32::from_rgb(228, 234, 244),
            muted: Color32::from_rgb(148, 163, 184),
            card: Color32::from_rgb(24, 30, 40),
            card_stroke: Color32::from_rgb(46, 58, 78),
        }
    } else {
        Pal {
            side: Color32::from_rgb(244, 245, 247),
            user_bubble: Color32::from_rgb(232, 236, 242),
            composer: Color32::from_rgb(255, 255, 255),
            composer_stroke: Color32::from_rgb(206, 212, 222),
            text: Color32::from_rgb(24, 30, 40),
            muted: Color32::from_rgb(100, 112, 130),
            card: Color32::from_rgb(250, 251, 252),
            card_stroke: Color32::from_rgb(214, 220, 230),
        }
    }
}

// ───────────────────────────── CBT exam runtime ─────────────────────────────

/// One attempt at an AI-generated exam (kept in memory while the app is open).
pub struct CbtRun {
    spec: CbtSpec,
    answers: Vec<Option<usize>>,
    flagged: Vec<bool>,
    current: usize,
    started: Instant,
    total_secs: u64,
    submitted: bool,
    used_secs: u64,
    timed_out: bool,
    confirming: bool,
    wrong_only: bool,
}

impl CbtRun {
    fn new(spec: CbtSpec) -> Self {
        let n = spec.questions.len();
        let total_secs = spec.time_limit_secs();
        Self {
            spec,
            answers: vec![None; n],
            flagged: vec![false; n],
            current: 0,
            started: Instant::now(),
            total_secs,
            submitted: false,
            used_secs: 0,
            timed_out: false,
            confirming: false,
            wrong_only: false,
        }
    }

    fn restart(&mut self) {
        let spec = self.spec.clone();
        *self = CbtRun::new(spec);
    }

    fn remaining(&self) -> u64 {
        if self.submitted {
            return 0;
        }
        let el = self.started.elapsed().as_secs_f64();
        (self.total_secs as f64 - el).ceil().max(0.0) as u64
    }

    fn submit(&mut self, timed_out: bool) {
        if self.submitted {
            return;
        }
        self.used_secs = self.started.elapsed().as_secs().min(self.total_secs);
        self.submitted = true;
        self.timed_out = timed_out;
        self.confirming = false;
    }

    /// Auto-submits when the clock hits zero (even if the exam window is closed).
    fn tick(&mut self) {
        if !self.submitted && self.remaining() == 0 {
            self.submit(true);
        }
    }

    fn answered(&self) -> usize {
        self.answers.iter().filter(|a| a.is_some()).count()
    }

    fn is_correct(&self, i: usize) -> bool {
        self.answers[i].is_some() && self.answers[i] == self.spec.questions[i].correct_index()
    }

    fn score(&self) -> (u32, u32) {
        let mut earned = 0;
        for (i, q) in self.spec.questions.iter().enumerate() {
            if self.is_correct(i) {
                earned += q.points.max(1);
            }
        }
        (earned, self.spec.total_points())
    }

    fn pct(&self) -> f64 {
        let (e, t) = self.score();
        if t == 0 {
            0.0
        } else {
            e as f64 * 100.0 / t as f64
        }
    }

    fn passed(&self) -> bool {
        self.pct() >= self.spec.pass_mark_pct
    }
}

fn fmt_clock(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

fn fmt_limit(secs: u64) -> String {
    if secs % 60 == 0 {
        format!("{} min", secs / 60)
    } else {
        format!("{}m {}s", secs / 60, secs % 60)
    }
}

fn difficulty_color(d: &str) -> Color32 {
    match d.to_ascii_lowercase().as_str() {
        "easy" => EMERALD_OK,
        "hard" => CORAL_ALERT,
        _ => AMBER_FURNACE,
    }
}

/// A rounded option row. Returns a clickable response.
fn option_card(
    ui: &mut Ui,
    letter: char,
    text: &str,
    fill: Color32,
    stroke: Color32,
    badge: Color32,
    tag: Option<(&str, Color32)>,
    clickable: bool,
) -> egui::Response {
    let inner = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.2, stroke))
        .corner_radius(10)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{letter}.")).strong().monospace().color(badge));
                ui.add(
                    egui::Label::new(RichText::new(simplify_latex(text)).size(13.5))
                        .wrap()
                        .selectable(false),
                );
                if let Some((t, c)) = tag {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(t).small().strong().color(c));
                    });
                }
            });
        });
    ui.add_space(6.0);
    let resp = inner.response.interact(Sense::click());
    if clickable && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

fn show_cbt_window(ctx: &egui::Context, key: &str, run: &mut CbtRun, open: &mut bool, dark: bool) {
    let title = format!("📝 {}", run.spec.title);
    // FIXED-size exam window. A resizable egui window grows to fit any content that
    // is even 1px too wide/tall, and every mouse move (repaint) lets it creep again.
    // A fixed size can never change by itself, whatever the content does.
    let screen = ctx.screen_rect();
    let max_w = (screen.width() - 40.0).max(480.0);
    let max_h = (screen.height() - 60.0).max(360.0);
    let win_w = (screen.width() * 0.85).clamp(720.0, 1100.0).min(max_w);
    let win_h = (screen.height() * 0.86).clamp(460.0, 760.0).min(max_h);
    egui::Window::new(title)
        .id(egui::Id::new(("cbt_window", key)))
        .open(open)
        .collapsible(false)
        .fixed_size([win_w, win_h])
        .constrain(true)
        .show(ctx, |ui| {
            ui.set_max_width(ui.available_width());
            ui.set_max_height(ui.available_height());
            run.tick();
            if run.submitted {
                show_cbt_results(ui, run, dark);
            } else {
                show_cbt_exam(ui, run, dark);
            }
        });
}

fn show_cbt_exam(ui: &mut Ui, run: &mut CbtRun, dark: bool) {
    let p = pal(dark);
    let n = run.spec.questions.len();
    let remaining = run.remaining();
    let frac = (remaining as f32 / run.total_secs.max(1) as f32).clamp(0.0, 1.0);
    let tcol = if remaining <= 60 {
        CORAL_ALERT
    } else if remaining <= 300 || frac < 0.2 {
        AMBER_FURNACE
    } else {
        CYAN_ACCENT
    };
    ui.ctx().request_repaint_after(Duration::from_millis(250));

    ui.horizontal(|ui| {
        if !run.spec.subject.trim().is_empty() {
            ui.label(RichText::new(run.spec.subject.trim()).weak());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::Frame::new()
                .fill(tcol.linear_multiply(0.15))
                .stroke(Stroke::new(1.0, tcol))
                .corner_radius(16)
                .inner_margin(Margin::symmetric(14, 4))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("⏱ {}", fmt_clock(remaining)))
                            .monospace()
                            .strong()
                            .size(17.0)
                            .color(tcol),
                    );
                });
            ui.label(
                RichText::new(format!("Answered {}/{}", run.answered(), n))
                    .small()
                    .color(p.muted),
            );
        });
    });
    ui.add(egui::ProgressBar::new(frac).desired_height(5.0).fill(tcol));
    ui.add_space(6.0);

    let body_h = (ui.available_height() - 70.0).max(220.0);
    ui.horizontal_top(|ui| {
        // ---- question navigator ----
        ui.vertical(|ui| {
            ui.set_width(166.0);
            ui.label(RichText::new("Questions").strong().small());
            ui.add_space(2.0);
            egui::ScrollArea::vertical()
                .id_salt("cbt_nav")
                .max_height((body_h - 60.0).max(80.0))
                .show(ui, |ui| {
                    ui.set_width(156.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for i in 0..n {
                            let answered = run.answers[i].is_some();
                            let flagged = run.flagged[i];
                            let fill = if i == run.current {
                                CYAN_ACCENT.linear_multiply(0.5)
                            } else if flagged {
                                AMBER_FURNACE.linear_multiply(0.4)
                            } else if answered {
                                EMERALD_OK.linear_multiply(0.32)
                            } else {
                                Color32::TRANSPARENT
                            };
                            let b = egui::Button::new(RichText::new(format!("{}", i + 1)).size(12.0))
                                .fill(fill)
                                .min_size(vec2(32.0, 26.0));
                            if ui.add(b).clicked() {
                                run.current = i;
                            }
                        }
                    });
                });
            ui.add_space(4.0);
            ui.label(RichText::new("■ answered  ■ flagged  ■ current").small().color(p.muted));
            ui.label(
                RichText::new("Closing this window does not pause the timer.")
                    .small()
                    .color(p.muted),
            );
        });

        ui.separator();

        // ---- current question ----
        ui.vertical(|ui| {
            let qi = run.current.min(n - 1);
            run.current = qi;
            let q = run.spec.questions[qi].clone();
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Question {} of {}", qi + 1, n)).strong().size(15.5));
                if !q.topic.trim().is_empty() {
                    pill_badge(ui, q.topic.trim(), VIOLET_PHASE);
                }
                if !q.difficulty.trim().is_empty() {
                    pill_badge(ui, q.difficulty.trim(), difficulty_color(&q.difficulty));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let lbl = if run.flagged[qi] { "🚩 Flagged" } else { "⚑ Flag for review" };
                    if ui.small_button(lbl).clicked() {
                        run.flagged[qi] = !run.flagged[qi];
                    }
                });
            });
            ui.add_space(6.0);
            egui::ScrollArea::vertical()
                .id_salt(("cbt_q", qi))
                .max_height((body_h - 40.0).max(120.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if qi == 0 && !run.spec.instructions.trim().is_empty() {
                        ui.label(RichText::new(run.spec.instructions.trim()).small().italics().color(p.muted));
                        ui.add_space(6.0);
                    }
                    render_markdown(ui, &q.prompt, dark);
                    ui.add_space(10.0);
                    for (oi, opt) in q.options.iter().enumerate() {
                        let selected = run.answers[qi] == Some(oi);
                        let (fill, stroke, badge) = if selected {
                            (CYAN_ACCENT.linear_multiply(0.18), CYAN_ACCENT, CYAN_ACCENT)
                        } else {
                            (p.card, p.card_stroke, p.muted)
                        };
                        let letter = (b'A' + oi as u8) as char;
                        if option_card(ui, letter, opt, fill, stroke, badge, None, true).clicked() {
                            run.answers[qi] = if selected { None } else { Some(oi) };
                        }
                    }
                });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(qi > 0, egui::Button::new("← Previous")).clicked() {
                    run.current = qi - 1;
                }
                if ui.add_enabled(qi + 1 < n, egui::Button::new("Next →")).clicked() {
                    run.current = qi + 1;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let submit = egui::Button::new(RichText::new("Submit exam ✔").strong().color(Color32::BLACK))
                        .fill(AMBER_FURNACE)
                        .corner_radius(8);
                    if ui.add(submit).clicked() {
                        run.confirming = true;
                    }
                });
            });
        });
    });

    // ---- submit confirmation ----
    if run.confirming {
        let unanswered = n - run.answered();
        let flagged = run.flagged.iter().filter(|f| **f).count();
        let (mut yes, mut no) = (false, false);
        egui::Window::new("Submit exam?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.label(format!("You answered {} of {} questions.", run.answered(), n));
                if unanswered > 0 {
                    ui.label(
                        RichText::new(format!("{unanswered} unanswered question(s) will be marked wrong."))
                            .color(CORAL_ALERT),
                    );
                }
                if flagged > 0 {
                    ui.label(RichText::new(format!("{flagged} question(s) are flagged for review.")).color(AMBER_FURNACE));
                }
                ui.label(format!("Time left: {}", fmt_clock(run.remaining())));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("Yes, submit").strong().color(Color32::BLACK)).fill(AMBER_FURNACE))
                        .clicked()
                    {
                        yes = true;
                    }
                    if ui.button("Keep working").clicked() {
                        no = true;
                    }
                });
            });
        if yes {
            run.submit(false);
        } else if no {
            run.confirming = false;
        }
    }
}

fn show_cbt_results(ui: &mut Ui, run: &mut CbtRun, dark: bool) {
    let p = pal(dark);
    let n = run.spec.questions.len();
    let (earned, total) = run.score();
    let pct = run.pct();
    let passed = run.passed();
    let col = if passed { EMERALD_OK } else { CORAL_ALERT };
    let correct = (0..n).filter(|&i| run.is_correct(i)).count();
    let skipped = run.answers.iter().filter(|a| a.is_none()).count();
    let wrong = n - correct - skipped;

    egui::Frame::new()
        .fill(col.linear_multiply(0.10))
        .stroke(Stroke::new(1.0, col))
        .corner_radius(12)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{pct:.0}%")).size(40.0).strong().color(col));
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(if passed { "PASSED" } else { "NOT PASSED" })
                            .strong()
                            .size(16.0)
                            .color(col),
                    );
                    ui.label(format!(
                        "Score {earned}/{total} pts · pass mark {:.0}%",
                        run.spec.pass_mark_pct
                    ));
                    ui.label(format!("✔ {correct} correct · ✘ {wrong} wrong · — {skipped} skipped"));
                    let extra = if run.timed_out { "  (time expired, auto-submitted)" } else { "" };
                    ui.label(
                        RichText::new(format!(
                            "Time used {} of {}{extra}",
                            fmt_clock(run.used_secs),
                            fmt_clock(run.total_secs)
                        ))
                        .small()
                        .color(p.muted),
                    );
                });
            });
        });
    ui.add_space(6.0);

    // per-topic breakdown
    let mut topics: Vec<(String, u32, u32)> = Vec::new();
    for (i, q) in run.spec.questions.iter().enumerate() {
        let t = if q.topic.trim().is_empty() { "General".to_string() } else { q.topic.trim().to_string() };
        let ok = run.is_correct(i) as u32;
        if let Some(e) = topics.iter_mut().find(|e| e.0 == t) {
            e.1 += ok;
            e.2 += 1;
        } else {
            topics.push((t, ok, 1));
        }
    }
    if topics.len() > 1 {
        egui::CollapsingHeader::new(RichText::new("Performance by topic").strong())
            .default_open(true)
            .show(ui, |ui| {
                egui::Grid::new("cbt_topic_grid").num_columns(3).spacing([12.0, 4.0]).show(ui, |ui| {
                    for (t, c, tot) in &topics {
                        let f = *c as f32 / (*tot).max(1) as f32;
                        let weak = f < 0.5;
                        ui.label(t);
                        ui.label(format!("{c}/{tot}"));
                        ui.add(
                            egui::ProgressBar::new(f)
                                .desired_width(140.0)
                                .desired_height(8.0)
                                .fill(if weak { CORAL_ALERT } else { EMERALD_OK }),
                        );
                        if weak {
                            ui.label(RichText::new("focus here").small().color(CORAL_ALERT));
                        }
                        ui.end_row();
                    }
                });
            });
        ui.add_space(4.0);
    }

    ui.horizontal(|ui| {
        if ui
            .add(egui::Button::new(RichText::new("↻ Retake exam").strong()))
            .clicked()
        {
            run.restart();
        }
        ui.checkbox(&mut run.wrong_only, "Show only wrong / skipped");
    });
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("cbt_review")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for i in 0..n {
                let ok = run.is_correct(i);
                if run.wrong_only && ok {
                    continue;
                }
                let q = &run.spec.questions[i];
                let ua = run.answers[i];
                let ci = q.correct_index().unwrap_or(0);
                let (icon, icol) = if ok {
                    ("✔", EMERALD_OK)
                } else if ua.is_none() {
                    ("—", AMBER_FURNACE)
                } else {
                    ("✘", CORAL_ALERT)
                };
                egui::Frame::new()
                    .fill(p.card)
                    .stroke(Stroke::new(1.0, p.card_stroke))
                    .corner_radius(12)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{icon} Q{}", i + 1)).strong().color(icol));
                            if !q.topic.trim().is_empty() {
                                pill_badge(ui, q.topic.trim(), VIOLET_PHASE);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let got = if ok { q.points.max(1) } else { 0 };
                                ui.label(RichText::new(format!("{got}/{} pt", q.points.max(1))).small().color(p.muted));
                            });
                        });
                        ui.add_space(4.0);
                        render_markdown(ui, &q.prompt, dark);
                        ui.add_space(6.0);
                        for (oi, opt) in q.options.iter().enumerate() {
                            let letter = (b'A' + oi as u8) as char;
                            let (fill, stroke, badge, tag) = if oi == ci {
                                (
                                    EMERALD_OK.linear_multiply(0.14),
                                    EMERALD_OK,
                                    EMERALD_OK,
                                    Some(if ua == Some(oi) { ("✔ Your answer · correct", EMERALD_OK) } else { ("✔ Correct answer", EMERALD_OK) }),
                                )
                            } else if ua == Some(oi) {
                                (CORAL_ALERT.linear_multiply(0.14), CORAL_ALERT, CORAL_ALERT, Some(("✘ Your answer", CORAL_ALERT)))
                            } else {
                                (Color32::TRANSPARENT, p.card_stroke, p.muted, None)
                            };
                            option_card(ui, letter, opt, fill, stroke, badge, tag, false);
                        }
                        if ua.is_none() {
                            ui.label(RichText::new("You skipped this question.").small().color(AMBER_FURNACE));
                        }
                        if !q.explanation.trim().is_empty() {
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(Color32::from_rgba_unmultiplied(56, 189, 248, 14))
                                .stroke(Stroke::new(0.8, Color32::from_rgba_unmultiplied(56, 189, 248, 90)))
                                .corner_radius(8)
                                .inner_margin(10)
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(RichText::new("💡 Explanation").strong().color(CYAN_ACCENT));
                                    ui.add_space(2.0);
                                    render_markdown(ui, &q.explanation, dark);
                                });
                        }
                    });
                ui.add_space(8.0);
            }
        });
}

/// The compact card shown inside the chat; click to expand into the full exam window.
fn render_cbt_card(
    ui: &mut Ui,
    spec: &CbtSpec,
    key: &str,
    runs: &mut HashMap<String, CbtRun>,
    open_cbt: &mut Option<String>,
    dark: bool,
) {
    let p = pal(dark);
    let status = runs
        .get(key)
        .map(|r| (r.submitted, r.remaining(), r.pct(), r.passed()));
    let limit = spec.time_limit_secs();

    egui::Frame::new()
        .fill(AMBER_FURNACE.linear_multiply(0.07))
        .stroke(Stroke::new(1.0, AMBER_FURNACE.linear_multiply(0.7)))
        .corner_radius(14)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("📝").size(20.0));
                ui.vertical(|ui| {
                    ui.label(RichText::new(&spec.title).strong().size(15.0));
                    if !spec.subject.trim().is_empty() {
                        ui.label(RichText::new(spec.subject.trim()).small().color(p.muted));
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                pill_badge(ui, &format!("{} questions", spec.questions.len()), CYAN_ACCENT);
                pill_badge(ui, &format!("⏱ {} (set by AI)", fmt_limit(limit)), AMBER_FURNACE);
                pill_badge(ui, &format!("{} pts", spec.total_points()), VIOLET_PHASE);
                pill_badge(ui, &format!("pass {:.0}%", spec.pass_mark_pct), EMERALD_OK);
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| match status {
                None => {
                    let b = egui::Button::new(RichText::new("▶ Start exam").strong().color(Color32::BLACK))
                        .fill(AMBER_FURNACE)
                        .corner_radius(8);
                    if ui.add(b).on_hover_text("Opens the exam. The timer starts now.").clicked() {
                        runs.insert(key.to_string(), CbtRun::new(spec.clone()));
                        *open_cbt = Some(key.to_string());
                    }
                }
                Some((false, rem, _, _)) => {
                    let b = egui::Button::new(
                        RichText::new(format!("▶ Resume exam · {} left", fmt_clock(rem)))
                            .strong()
                            .color(Color32::BLACK),
                    )
                    .fill(AMBER_FURNACE)
                    .corner_radius(8);
                    if ui.add(b).clicked() {
                        *open_cbt = Some(key.to_string());
                    }
                }
                Some((true, _, pct, passed)) => {
                    let col = if passed { EMERALD_OK } else { CORAL_ALERT };
                    let b = egui::Button::new(
                        RichText::new(format!("📊 View results · {pct:.0}%")).strong().color(col),
                    )
                    .corner_radius(8);
                    if ui.add(b).clicked() {
                        *open_cbt = Some(key.to_string());
                    }
                    if ui.button("↻ Retake").clicked() {
                        if let Some(r) = runs.get_mut(key) {
                            r.restart();
                        }
                        *open_cbt = Some(key.to_string());
                    }
                }
            });
        });
}

const CBT_DIFFICULTIES: [&str; 4] = ["Easy", "Medium", "Hard", "Mixed (easy to hard)"];

// ───────────────────────────── Main view ─────────────────────────────

pub fn show_ai_view(
    ui: &mut Ui,
    state: &mut AiViewState,
    full_lab_context: &str,
    mcp_servers: &[McpServerConfig],
    mcp_tools: &[McpToolDef],
) -> AiViewAction {
    let mut action = AiViewAction::None;
    let ctx = ui.ctx().clone();
    let dark = ui.visuals().dark_mode;

    if state.profiles.is_empty() {
        state.profiles = default_profiles();
    }
    if state.skills.is_empty() {
        state.skills = default_skills();
    }
    if state.sessions.is_empty() {
        state.sessions
            .push(ChatSession::new("Metallurgy Study", StudyStyle::StepByStepTutor));
    }
    if state.active_profile_idx >= state.profiles.len() {
        state.active_profile_idx = 0;
    }
    if state.active_session_idx >= state.sessions.len() {
        state.active_session_idx = 0;
    }

    // Snippets routed from other tabs ("Send to AI") land in the composer.
    if let Some(snippet) = state.pending_context_snippet.take() {
        let existing = std::mem::take(&mut state.input_text);
        state.input_text = if existing.trim().is_empty() {
            format!("Please review and explain the following data from my lab workbench:\n\n{snippet}")
        } else {
            format!("{existing}\n\n{snippet}")
        };
        state.status_banner = Some(("Added workbench data to the message box — press Send.".into(), false));
    }

    // Exam clocks keep running (and auto-submit) even when the exam window is closed.
    state.tick_cbt(&ctx);

    if let Some(key) = state.open_cbt.clone() {
        let mut open = true;
        match state.cbt_runs.get_mut(&key) {
            Some(run) => show_cbt_window(&ctx, &key, run, &mut open, dark),
            None => open = false,
        }
        if !open {
            state.open_cbt = None;
        }
    }

    if state.show_cbt_builder {
        let pc = pal(dark);
        let mut open = true;
        let mut prompt: Option<String> = None;
        let generating = state.is_generating;
        egui::Window::new("📝 Generate CBT exam")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(430.0)
            .show(&ctx, |ui| {
                ui.label(
                    RichText::new("The AI writes the questions, sets the time limit, and adds answers with full explanations.")
                        .small()
                        .color(pc.muted),
                );
                ui.add_space(8.0);
                ui.label(RichText::new("Topic").strong());
                ui.add(
                    egui::TextEdit::singleline(&mut state.cbt_topic)
                        .desired_width(f32::INFINITY)
                        .hint_text("e.g. TTT & CCT diagrams, Fe-C lever rule, Jominy hardenability"),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Questions").strong());
                    ui.add(egui::Slider::new(&mut state.cbt_count, 5..=40));
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Difficulty").strong());
                    egui::ComboBox::from_id_salt("cbt_diff_cb")
                        .selected_text(CBT_DIFFICULTIES[state.cbt_difficulty.min(3)])
                        .show_ui(ui, |ui| {
                            for (i, d) in CBT_DIFFICULTIES.iter().enumerate() {
                                ui.selectable_value(&mut state.cbt_difficulty, i, *d);
                            }
                        });
                });
                ui.checkbox(&mut state.cbt_include_calc, "Include calculation questions");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let go = egui::Button::new(RichText::new("Generate exam").strong().color(Color32::BLACK))
                        .fill(AMBER_FURNACE)
                        .corner_radius(8);
                    if ui.add_enabled(!generating, go).clicked() {
                        let topic = if state.cbt_topic.trim().is_empty() {
                            "the topics covered in this chat".to_string()
                        } else {
                            state.cbt_topic.trim().to_string()
                        };
                        let calc = if state.cbt_include_calc { ", including some calculation questions" } else { "" };
                        prompt = Some(format!(
                            "Generate a CBT exam on {topic}: {} questions, {} difficulty{calc}. You set the time limit and explain every answer.",
                            state.cbt_count,
                            CBT_DIFFICULTIES[state.cbt_difficulty.min(3)].to_lowercase()
                        ));
                    }
                    if generating {
                        ui.label(RichText::new("Wait for the current reply to finish…").small().color(pc.muted));
                    }
                });
            });
        state.show_cbt_builder = open && prompt.is_none();
        if let Some(pr) = prompt {
            state.trigger_prompt(pr, full_lab_context.to_string(), mcp_servers.to_vec(), mcp_tools.to_vec(), &ctx);
            action = AiViewAction::SaveRequested;
        }
    }

    // Expanded diagram modal (closable)
    if let Some(diag) = state.expanded_diagram.clone() {
        let mut open = true;
        egui::Window::new("Expanded Diagram")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([900.0, 600.0])
            .show(&ctx, |ui| {
                let mut unused: Option<AiDiagramSpec> = None;
                render_ai_diagram(ui, &diag, "expanded_diag", 500.0, &mut unused, &mut state.status_banner);
            });
        if !open {
            state.expanded_diagram = None;
        }
    }

    // Top bar
    ui.horizontal(|ui| {
        ui.heading(RichText::new(&state.active_session().title).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("⚙ Settings").clicked() {
                state.show_connection_drawer = !state.show_connection_drawer;
            }
            ui.add_space(8.0);
            if ui.small_button("+ New Chat").clicked() && !state.is_generating {
                let n = state.sessions.len() + 1;
                let style = state.active_session().study_style;
                state.sessions.push(ChatSession::new(format!("New Chat {n}"), style));
                state.active_session_idx = state.sessions.len() - 1;
                action = AiViewAction::SaveRequested;
            }
            ui.add_space(8.0);
            ui.checkbox(&mut state.show_raw_diagram_json, "Raw JSON");
        });
    });
    ui.separator();

    if state.show_connection_drawer {
        ui.add_space(4.0);
        card_frame(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Provider Connection, Local Server & API Key");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Close").clicked() {
                        state.show_connection_drawer = false;
                        action = AiViewAction::SaveRequested;
                    }
                });
            });
            ui.separator();
            show_connection_drawer(ui, state, &ctx, &mut action);
        });
        ui.add_space(4.0);
    }

    // IMPORTANT: ui.horizontal() shrinks available_height() to a single row, so
    // measure the real remaining window height BEFORE entering it.
    // Host-independent: use the bottom of the VISIBLE area (works inside panels and
    // scroll areas alike) minus where this row starts, so both columns reach the
    // bottom of the window instead of stopping half way.
    let body_h = {
        let visible_bottom = ui.clip_rect().bottom().min(ctx.screen_rect().bottom());
        (visible_bottom - ui.next_widget_position().y - 14.0).max(320.0)
    };
    let body_w = ui.available_width();
    ui.allocate_ui_with_layout(vec2(body_w, body_h), Layout::left_to_right(Align::Min), |ui| {
        ui.set_min_height(body_h);
        ui.set_max_height(body_h);
        // ---- Left sidebar ----
        ui.vertical(|ui| {
            ui.set_min_width(250.0);
            ui.set_max_width(250.0);
            ui.set_min_height(body_h);

            ui.heading(RichText::new("Chats").strong());
            ui.add_space(6.0);

            egui::ScrollArea::vertical()
                .id_salt("sessions_scroll")
                .max_height((body_h - 250.0).max(120.0))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut del_idx = None;
                    for (idx, sess) in state.sessions.iter().enumerate() {
                        let selected = idx == state.active_session_idx;
                        let bg = if selected {
                            Color32::from_rgba_unmultiplied(56, 189, 248, 30)
                        } else {
                            Color32::TRANSPARENT
                        };
                        egui::Frame::new().fill(bg).corner_radius(6).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(selected, RichText::new(&sess.title).strong())
                                    .on_hover_text(sess.title.as_str())
                                    .clicked()
                                    && !state.is_generating
                                {
                                    state.active_session_idx = idx;
                                }
                                if state.sessions.len() > 1 {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("✕").clicked() && !state.is_generating {
                                            del_idx = Some(idx);
                                        }
                                    });
                                }
                            });
                            ui.label(RichText::new(format!("  {} msgs", sess.messages.len())).small().weak());
                            ui.add_space(2.0);
                        });
                    }
                    if let Some(di) = del_idx {
                        state.sessions.remove(di);
                        state.diagram_cache.clear();
                        state.cbt_cache.clear();
                        if state.active_session_idx >= state.sessions.len() {
                            state.active_session_idx = state.sessions.len().saturating_sub(1);
                        }
                        action = AiViewAction::SaveRequested;
                    }
                });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            if let Some((msg, is_err)) = &state.status_banner {
                egui::Frame::new()
                    .fill(if *is_err { CORAL_ALERT.linear_multiply(0.15) } else { CYAN_ACCENT.linear_multiply(0.12) })
                    .stroke(Stroke::new(1.0, if *is_err { CORAL_ALERT } else { CYAN_ACCENT }))
                    .corner_radius(6)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(msg)
                                .small()
                                .color(if *is_err { CORAL_ALERT } else { CYAN_ACCENT }),
                        );
                    });
                ui.add_space(4.0);
            }

            ui.heading(RichText::new("Starters").strong().size(13.0));
            ui.horizontal_wrapped(|ui| {
                for (cat, lbl) in [
                    (PromptCategory::DrawDiagrams, "Diagrams"),
                    (PromptCategory::ExplainCurves, "Explain"),
                    (PromptCategory::StudyAndQuiz, "Study"),
                    (PromptCategory::Cbt, "CBT"),
                ] {
                    ui.selectable_value(&mut state.prompt_category, cat, lbl);
                }
            });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("starters_scroll")
                .max_height(100.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if state.prompt_category == PromptCategory::Cbt
                            && ui.small_button("⚙ Custom CBT…").on_hover_text("Choose topic, count, difficulty").clicked()
                        {
                            state.show_cbt_builder = true;
                        }
                        let chips: &[(&str, &str)] = match state.prompt_category {
                            PromptCategory::DrawDiagrams => &[
                                ("TTT/CCT", "Create a TTT vs CCT diagram for AISI 4140 with quench curves."),
                                ("Jominy", "Create a Jominy End-Quench hardness diagram for 1040, 4140, 4340."),
                                ("S-N Fatigue", "Create an S-N fatigue curve comparison diagram."),
                                ("Creep", "Create a creep curve diagram showing 3 stages."),
                                ("Age Hardening", "Create an Al-Cu age hardening diagram."),
                            ],
                            PromptCategory::ExplainCurves => &[
                                ("CCT vs TTT", "Explain why CCT curves shift vs TTT curves."),
                                ("Phases vs Micro", "Explain phases vs microconstituents in Fe-C."),
                                ("FCC vs BCC", "Why FCC dissolves more carbon than BCC."),
                                ("Tempering", "Explain the 4 stages of tempering martensite."),
                            ],
                            PromptCategory::StudyAndQuiz => &[
                                ("Lever Rule Quiz", "Medium-difficulty Lever Rule problem."),
                                ("TTT Quiz", "TTT/CCT heat treatment failure diagnosis."),
                                ("Flashcards", "6 most tested Physical Metallurgy equations."),
                                ("Lab Review", "Review attached lab data for issues."),
                            ],
                            PromptCategory::Cbt => &[
                                ("TTT/CCT CBT", "Generate a CBT exam on TTT and CCT diagrams: 10 questions, medium difficulty. You set the time limit and explain every answer."),
                                ("Phase CBT", "Generate a CBT exam on Fe-C phase diagrams and the lever rule: 10 questions, medium difficulty, including some calculation questions. You set the time limit and explain every answer."),
                                ("Heat Treat CBT", "Generate a CBT exam on heat treatment (quenching, tempering, hardenability): 10 questions, medium difficulty. You set the time limit and explain every answer."),
                                ("Full mock exam", "Generate a CBT exam covering all metallurgy topics we studied: 20 questions, mixed difficulty. You set the time limit and explain every answer."),
                            ],
                        };
                        for (lbl, q) in chips {
                            if ui.small_button(*lbl).clicked() && !state.is_generating {
                                state.trigger_prompt(
                                    (*q).to_string(),
                                    full_lab_context.to_string(),
                                    mcp_servers.to_vec(),
                                    mcp_tools.to_vec(),
                                    &ctx,
                                );
                                action = AiViewAction::SaveRequested;
                            }
                        }
                    });
                });
        });

        ui.separator();

        // ---- Center chat (modern style) ----
        ui.vertical(|ui| {
            let avail_w = ui.available_width();
            let col_w = avail_w.min(780.0);
            let pad = ((avail_w - col_w) / 2.0).max(0.0);
            let muted = Color32::from_rgb(148, 163, 184);
            let mut retry = false;

            // Reserve only the composer's real height (pill + model row) so the
            // chat area fills the window and the input bar sits at the bottom.
            let comp_rows = (state.input_text.lines().count() + state.input_text.ends_with('\n') as usize).clamp(1, 7);
            let composer_reserve = 84.0 + (comp_rows as f32 - 1.0) * 18.0;
            let scroll_h = (body_h - composer_reserve - 12.0).max(240.0);
            egui::ScrollArea::vertical()
                .id_salt("chat_scroll")
                .max_height(scroll_h)
                .stick_to_bottom(true)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.set_width(col_w);
                            let session_id = state.active_session().id.clone();
                            let msgs = state.active_session().messages.clone();
                            ui.add_space(10.0);

                            if msgs.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(60.0);
                                    ui.label(RichText::new("What are we studying today?").strong().size(26.0));
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("Ask a question or generate TTT/CCT/Phase/Jominy/S–N diagrams.")
                                            .size(13.5)
                                            .color(muted),
                                    );
                                });
                            }

                            for (m_idx, m) in msgs.iter().enumerate() {
                                let is_user = m.role == ChatRole::User;
                                let is_last = m_idx == msgs.len() - 1;
                                let is_last_streaming = state.is_generating && !is_user && is_last;

                                ui.push_id((session_id.as_str(), m_idx), |ui| {
                                    if is_user {
                                        // soft right-aligned bubble, no border
                                        ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                                            egui::Frame::new()
                                                .fill(if dark {
                                                    Color32::from_rgb(44, 52, 66)
                                                } else {
                                                    Color32::from_rgb(232, 236, 242)
                                                })
                                                .corner_radius(18)
                                                .inner_margin(egui::Margin::symmetric(14, 10))
                                                .show(ui, |ui| {
                                                    ui.set_max_width((col_w * 0.80).max(220.0));
                                                    ui.add(
                                                        egui::Label::new(RichText::new(&m.content).size(14.0)).wrap(),
                                                    );
                                                });
                                        });
                                    } else {
                                        // assistant: avatar + plain text, no card
                                        ui.horizontal_top(|ui| {
                                            let (rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                                            ui.painter().circle_filled(rect.center(), 13.0, AMBER_FURNACE);
                                            ui.painter().text(
                                                rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                "F",
                                                FontId::proportional(14.0),
                                                Color32::BLACK,
                                            );
                                            ui.add_space(6.0);
                                            ui.vertical(|ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new("FerrumLab AI").strong().size(12.0).color(AMBER_FURNACE));
                                                    if let Some(model) = &m.model_used {
                                                        ui.label(RichText::new(model).small().color(muted));
                                                    }
                                                });
                                                ui.add_space(4.0);

                                                if is_last_streaming && m.content.is_empty() {
                                                    ui.horizontal(|ui| {
                                                        ui.spinner();
                                                        ui.label(RichText::new("Thinking…").color(muted));
                                                    });
                                                } else {
                                                    let diagrams = state.diagrams_for(&session_id, m_idx, &m.content);
                                                    let cbts = state.cbts_for(&session_id, m_idx, &m.content);
                                                    let mut full_text = if state.show_raw_diagram_json {
                                                        m.content.clone()
                                                    } else {
                                                        strip_blocks(&m.content, &diagrams, &cbts)
                                                    };
                                                    if is_last_streaming {
                                                        full_text.push_str(" ▍");
                                                    }
                                                    render_markdown(ui, &full_text, dark);

                                                    for (d_idx, d) in diagrams.iter().enumerate() {
                                                        ui.add_space(10.0);
                                                        match d {
                                                            Ok(diag) => render_ai_diagram(
                                                                ui,
                                                                diag,
                                                                &format!("chat_diag_{}_{}_{}", session_id, m_idx, d_idx),
                                                                320.0,
                                                                &mut state.expanded_diagram,
                                                                &mut state.status_banner,
                                                            ),
                                                            Err(e) => render_diagram_error(ui, d_idx, e),
                                                        }
                                                    }
                                                    for (c_idx, c) in cbts.iter().enumerate() {
                                                        ui.add_space(10.0);
                                                        match c {
                                                            Ok(spec) => {
                                                                let key = format!("{session_id}:{m_idx}:{c_idx}");
                                                                render_cbt_card(ui, spec, &key, &mut state.cbt_runs, &mut state.open_cbt, dark);
                                                            }
                                                            Err(e) => {
                                                                ui.label(
                                                                    RichText::new(format!("CBT exam could not be built: {e} — press Retry."))
                                                                        .small()
                                                                        .color(CORAL_ALERT),
                                                                );
                                                            }
                                                        }
                                                    }
                                                    for (t_idx, log) in m.tool_logs.iter().enumerate() {
                                                        ui.add_space(6.0);
                                                        render_tool_log_card(ui, log, t_idx);
                                                    }
                                                }

                                                if !is_last_streaming && !m.content.is_empty() {
                                                    ui.horizontal(|ui| {
                                                        let small = |t: &str| {
                                                            egui::Button::new(RichText::new(t).small().color(muted)).frame(false)
                                                        };
                                                        if ui.add(small("📋 Copy")).clicked() {
                                                            ui.ctx().copy_text(m.content.clone());
                                                        }
                                                        if is_last && !state.is_generating && ui.add(small("↻ Retry")).clicked() {
                                                            retry = true;
                                                        }
                                                    });
                                                }
                                            });
                                        });
                                    }
                                });
                                ui.add_space(16.0);
                            }
                        });
                    });
                });

            if retry {
                let last_user = state
                    .active_session()
                    .messages
                    .iter()
                    .rev()
                    .find(|m| m.role == ChatRole::User)
                    .map(|m| m.content.clone());
                if let Some(q) = last_user {
                    let sess = state.active_session_mut();
                    while let Some(last) = sess.messages.pop() {
                        if last.role == ChatRole::User {
                            break;
                        }
                    }
                    state.diagram_cache.clear();
                        state.cbt_cache.clear();
                    state.trigger_prompt(q, full_lab_context.to_string(), mcp_servers.to_vec(), mcp_tools.to_vec(), &ctx);
                    action = AiViewAction::SaveRequested;
                }
            }

            ui.add_space(6.0);

            // ---- Composer (rounded pill, Enter sends, Shift+Enter = new line) ----
            ui.horizontal(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(col_w);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(10.0, 4.0);
                        let cur_prof_name = state.profiles[state.active_profile_idx].name.clone();
                        egui::ComboBox::from_id_salt("composer_prof_cb")
                            .selected_text(format!("⚡ {}", cur_prof_name))
                            .show_ui(ui, |ui| {
                                for (idx, p) in state.profiles.iter().enumerate() {
                                    if ui.selectable_label(idx == state.active_profile_idx, p.name.clone()).clicked() {
                                        state.active_profile_idx = idx;
                                        action = AiViewAction::SaveRequested;
                                    }
                                }
                            });
                        let cur_style = state.active_session().study_style;
                        egui::ComboBox::from_id_salt("composer_style_cb")
                            .selected_text(format!("🎓 {}", cur_style.short_label()))
                            .show_ui(ui, |ui| {
                                for st in StudyStyle::ALL {
                                    if ui.selectable_label(cur_style == st, st.label()).clicked() {
                                        state.active_session_mut().study_style = st;
                                        action = AiViewAction::SaveRequested;
                                    }
                                }
                            });
                        ui.checkbox(&mut state.attach_lab_context, "📎 Lab");
                    });
                    ui.add_space(4.0);

                    let input_id = egui::Id::new("ai_input_box");
                    let mut send_now = false;
                    if ui.memory(|m| m.has_focus(input_id)) {
                        let pressed = ui.input_mut(|i| {
                            !i.modifiers.shift && i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                        });
                        if pressed && !state.is_generating && !state.input_text.trim().is_empty() {
                            send_now = true;
                        }
                    }

                    egui::Frame::new()
                        .fill(if dark { Color32::from_rgb(30, 36, 46) } else { Color32::WHITE })
                        .stroke(Stroke::new(1.0, if dark { Color32::from_rgb(58, 68, 86) } else { Color32::from_rgb(206, 212, 222) }))
                        .corner_radius(24)
                        .inner_margin(egui::Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Max), |ui| {
                                let rows = (state.input_text.lines().count() + state.input_text.ends_with('\n') as usize).clamp(1, 7);
                                ui.add(
                                    egui::TextEdit::multiline(&mut state.input_text)
                                        .id(input_id)
                                        .desired_rows(rows)
                                        .desired_width((ui.available_width() - 44.0).max(120.0))
                                        .frame(false)
                                        .hint_text("Message FerrumLab AI…  (Enter to send, Shift+Enter for new line)"),
                                );
                                if state.is_generating {
                                    let stop = egui::Button::new(RichText::new("■").color(Color32::WHITE))
                                        .fill(CORAL_ALERT)
                                        .corner_radius(16)
                                        .min_size(egui::vec2(32.0, 32.0));
                                    if ui.add(stop).on_hover_text("Stop generating").clicked() {
                                        state.stop_streaming();
                                    }
                                } else {
                                    let can_send = !state.input_text.trim().is_empty();
                                    let send = egui::Button::new(RichText::new("↑").strong().size(17.0).color(Color32::BLACK))
                                        .fill(if can_send { CYAN_ACCENT } else { Color32::from_rgb(70, 80, 98) })
                                        .corner_radius(16)
                                        .min_size(egui::vec2(32.0, 32.0));
                                    if ui.add_enabled(can_send, send).on_hover_text("Send").clicked() {
                                        send_now = true;
                                    }
                                }
                            });
                        });

                    if send_now && !state.is_generating && !state.input_text.trim().is_empty() {
                        let prompt = std::mem::take(&mut state.input_text);
                        state.trigger_prompt(prompt, full_lab_context.to_string(), mcp_servers.to_vec(), mcp_tools.to_vec(), &ctx);
                        ui.memory_mut(|m| m.request_focus(input_id));
                        action = AiViewAction::SaveRequested;
                    }
                });
            });
        });
    });

    action
}

fn show_connection_drawer(ui: &mut Ui, state: &mut AiViewState, ctx: &egui::Context, action: &mut AiViewAction) {
    ui.horizontal_wrapped(|ui| {
        for (idx, prof) in state.profiles.iter().enumerate() {
            let tag = if prof.preset.is_local() { "[Local]" } else { "[Cloud/API]" };
            if ui
                .selectable_label(idx == state.active_profile_idx, format!("{} {}", prof.name, tag))
                .clicked()
            {
                state.active_profile_idx = idx;
                state.discovered_models.clear();
            }
        }
        if ui.small_button("+ Add Profile").clicked() {
            let n = state.profiles.len() + 1;
            state.profiles.push(AiProfile {
                id: format!("custom-{n}"),
                name: format!("Custom Endpoint {n}"),
                preset: ProviderPreset::CustomOpenAiCompatible,
                ..Default::default()
            });
            state.active_profile_idx = state.profiles.len() - 1;
            *action = AiViewAction::SaveRequested;
        }
    });

    ui.add_space(4.0);
    let prof = &mut state.profiles[state.active_profile_idx];

    ui.columns(2, |cols| {
        egui::Grid::new("ai_cfg_grid_drawer")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(&mut cols[0], |ui| {
                ui.label("Profile Name:");
                ui.text_edit_singleline(&mut prof.name);
                ui.end_row();

                ui.label("Provider Preset:");
                let prev_preset = prof.preset;
                egui::ComboBox::from_id_salt("ai_preset_cb")
                    .selected_text(prof.preset.label())
                    .show_ui(ui, |ui| {
                        for p in ProviderPreset::ALL {
                            ui.selectable_value(&mut prof.preset, p, p.label());
                        }
                    });
                if prof.preset != prev_preset {
                    prof.base_url = prof.preset.default_base_url().to_string();
                    prof.model = prof.preset.default_model().to_string();
                    if prof.preset == ProviderPreset::OllamaLocal && prof.api_key.is_empty() {
                        prof.api_key = "ollama".to_string();
                    }
                }
                ui.end_row();

                ui.label("Base URL (/v1):");
                ui.add(egui::TextEdit::singleline(&mut prof.base_url).desired_width(250.0));
                ui.end_row();

                ui.label("API Key:");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut prof.api_key)
                            .password(!state.show_api_key)
                            .desired_width(195.0)
                            .hint_text(if prof.preset.is_local() {
                                "Optional for local (e.g. ollama)"
                            } else {
                                "sk-..."
                            }),
                    );
                    if ui.small_button(if state.show_api_key { "Hide" } else { "Show" }).clicked() {
                        state.show_api_key = !state.show_api_key;
                    }
                });
                ui.end_row();
            });

        let right = &mut cols[1];
        right.horizontal(|ui| {
            ui.label("Model ID:");
            ui.add(egui::TextEdit::singleline(&mut prof.model).desired_width(190.0));
            if ui
                .add_enabled(!state.is_fetching_models, egui::Button::new("Fetch /v1/models"))
                .clicked()
            {
                state.is_fetching_models = true;
                state.status_banner = Some(("Fetching /v1/models…".to_string(), false));
                fetch_models_async(prof.clone(), state.tx.clone(), ctx.clone());
            }
        });
        if !state.discovered_models.is_empty() {
            egui::ComboBox::from_label("Discovered Models")
                .selected_text(&prof.model)
                .show_ui(right, |ui| {
                    for m in &state.discovered_models {
                        ui.selectable_value(&mut prof.model, m.clone(), m);
                    }
                });
        }
        right.horizontal_wrapped(|ui| {
            ui.add(egui::Slider::new(&mut prof.temperature, 0.0..=1.5).text("Temp"));
            ui.add(
                egui::DragValue::new(&mut prof.max_tokens)
                    .speed(50)
                    .range(128..=8192)
                    .prefix("Max tokens: "),
            );
            ui.checkbox(&mut prof.stream, "Live Streaming");
        });
        if right.button("Save Connection Settings").clicked() {
            *action = AiViewAction::SaveRequested;
            state.status_banner = Some(("Saved endpoint & API key locally.".to_string(), false));
        }
    });
}
