use crate::models::mcp::{McpServerConfig, McpToolDef};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::Duration;

// ───────────────────────────── Providers ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderPreset {
    OpenAiCloud,
    OllamaLocal,
    LmStudioLocal,
    OpenRouterCloud,
    GroqCloud,
    DeepSeekCloud,
    CustomOpenAiCompatible,
}

impl ProviderPreset {
    pub const ALL: [ProviderPreset; 7] = [
        ProviderPreset::OpenAiCloud,
        ProviderPreset::OllamaLocal,
        ProviderPreset::LmStudioLocal,
        ProviderPreset::OpenRouterCloud,
        ProviderPreset::GroqCloud,
        ProviderPreset::DeepSeekCloud,
        ProviderPreset::CustomOpenAiCompatible,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            ProviderPreset::OpenAiCloud => "OpenAI (Cloud)",
            ProviderPreset::OllamaLocal => "Ollama (Local)",
            ProviderPreset::LmStudioLocal => "LM Studio / llama.cpp (Local)",
            ProviderPreset::OpenRouterCloud => "OpenRouter (Cloud)",
            ProviderPreset::GroqCloud => "Groq (Cloud)",
            ProviderPreset::DeepSeekCloud => "DeepSeek (Cloud)",
            ProviderPreset::CustomOpenAiCompatible => "Custom OpenAI-Compatible",
        }
    }

    pub fn default_base_url(&self) -> &'static str {
        match self {
            ProviderPreset::OpenAiCloud => "https://api.openai.com/v1",
            ProviderPreset::OllamaLocal => "http://localhost:11434/v1",
            ProviderPreset::LmStudioLocal => "http://localhost:1234/v1",
            ProviderPreset::OpenRouterCloud => "https://openrouter.ai/api/v1",
            ProviderPreset::GroqCloud => "https://api.groq.com/openai/v1",
            ProviderPreset::DeepSeekCloud => "https://api.deepseek.com/v1",
            ProviderPreset::CustomOpenAiCompatible => "http://localhost:8000/v1",
        }
    }

    pub fn default_model(&self) -> &'static str {
        match self {
            ProviderPreset::OpenAiCloud => "gpt-4o-mini",
            ProviderPreset::OllamaLocal => "llama3.1:8b",
            ProviderPreset::LmStudioLocal => "local-model",
            ProviderPreset::OpenRouterCloud => "openai/gpt-4o-mini",
            ProviderPreset::GroqCloud => "llama-3.3-70b-versatile",
            ProviderPreset::DeepSeekCloud => "deepseek-chat",
            ProviderPreset::CustomOpenAiCompatible => "gpt-4o-mini",
        }
    }

    pub fn is_local(&self) -> bool {
        matches!(self, ProviderPreset::OllamaLocal | ProviderPreset::LmStudioLocal)
    }
}

// ───────────────────────────── Study styles ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StudyStyle {
    StepByStepTutor,
    SocraticCoach,
    ExamPrepConcise,
    LabEngineer,
    VisualDiagramFirst,
}

impl StudyStyle {
    pub const ALL: [StudyStyle; 5] = [
        StudyStyle::StepByStepTutor,
        StudyStyle::SocraticCoach,
        StudyStyle::ExamPrepConcise,
        StudyStyle::LabEngineer,
        StudyStyle::VisualDiagramFirst,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            StudyStyle::StepByStepTutor => "Step-by-Step Tutor",
            StudyStyle::SocraticCoach => "Socratic Coach",
            StudyStyle::ExamPrepConcise => "Exam Prep",
            StudyStyle::LabEngineer => "Lab Engineer",
            StudyStyle::VisualDiagramFirst => "Diagram-First",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            StudyStyle::StepByStepTutor => "Tutor",
            StudyStyle::SocraticCoach => "Socratic",
            StudyStyle::ExamPrepConcise => "Exam",
            StudyStyle::LabEngineer => "Lab",
            StudyStyle::VisualDiagramFirst => "Diagram",
        }
    }

    pub fn instruction(&self) -> &'static str {
        match self {
            StudyStyle::StepByStepTutor => "Break explanations into clear numbered steps, define every symbol with units, and verify physical intuition.",
            StudyStyle::SocraticCoach => "Act like a supportive professor: ask 1-2 short guiding questions before giving away the full numeric answer, unless the user explicitly asks for the final solution.",
            StudyStyle::ExamPrepConcise => "Optimize for university exams: highlight governing equations, common trick questions (e.g., phases vs microconstituents, FCC vs BCC endurance limit), and key numbers.",
            StudyStyle::LabEngineer => "Focus on real furnace practice, quench severity, distortion, decarburization, etchant selection, and failure analysis.",
            StudyStyle::VisualDiagramFirst => "Whenever a concept involves curves, kinetics, or phase boundaries, proactively generate a `ferrum_diagram` plot first and explain it concisely.",
        }
    }
}

// ───────────────────────────── Skills ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSkill {
    pub id: String,
    pub name: String,
    pub description: String,
    pub enabled: bool,
    pub instructions: String,
}

pub fn default_skills() -> Vec<AiSkill> {
    vec![
        AiSkill {
            id: "diagram_architect".to_string(),
            name: "Diagram & Curve Creator".to_string(),
            description: "Generates interactive TTT, CCT, Phase, Jominy, S-N Fatigue, Tempering, Creep, and Age-Hardening plots inside chat.".to_string(),
            enabled: true,
            instructions: "\
When the user asks you to create, draw, plot, generate, or visualize ANY metallurgical diagram or curve (TTT, CCT, Phase Diagram, Jominy End-Quench, S-N Fatigue, Tempering, Creep, Stress-Strain, XRD, Diffusion, Age-Hardening), include a fenced JSON block tagged ```ferrum_diagram using this exact schema:
```ferrum_diagram
{
  \"title\": \"AISI 4140 CCT Diagram\",
  \"diagram_type\": \"CCT\",
  \"x_label\": \"Time (log10 s)\",
  \"y_label\": \"Temperature (°C)\",
  \"x_is_log10\": true,
  \"series\": [
    { \"name\": \"Ferrite/Pearlite Start\", \"color\": \"cyan\", \"dashed\": false, \"points\": [[0.8, 720], [1.4, 650], [2.2, 580]] },
    { \"name\": \"Bainite Start\", \"color\": \"violet\", \"dashed\": false, \"points\": [[1.0, 520], [1.5, 450], [2.1, 370]] },
    { \"name\": \"Oil Quench Cooling\", \"color\": \"amber\", \"dashed\": true, \"points\": [[-0.5, 850], [0.8, 600], [1.7, 250]] }
  ],
  \"h_lines\": [
    { \"label\": \"Ms (340 °C)\", \"y\": 340.0, \"color\": \"coral\" }
  ],
  \"annotations\": [
    { \"text\": \"Martensite\", \"x\": 0.2, \"y\": 180.0 }
  ],
  \"notes\": \"Short explanation of the curve features and transformation behavior.\"
}
```
Allowed colors: \"cyan\", \"amber\", \"emerald\", \"coral\", \"violet\", \"slate\". Ensure numeric arrays [[x, y], ...] have realistic metallurgical values and at least 4 points per curve. The block MUST be strict JSON: no // or /* */ comments and no trailing commas. Put all explanations outside the block.".to_string(),
        },
        AiSkill {
            id: "ttt_cct_expert".to_string(),
            name: "TTT & CCT Kinetics Analyst".to_string(),
            description: "Explains isothermal vs continuous cooling transformations, nose shifts, critical cooling rates, and Ms/Mf.".to_string(),
            enabled: true,
            instructions: "\
Explain TTT (isothermal) vs CCT (continuous cooling) differences clearly: CCT curves shift down and to longer times compared to TTT curves because cooling spends finite time at high temperatures before reaching maximum driving force. Discuss diffusion-controlled (pearlite, ferrite) vs mixed (upper/lower bainite) vs diffusionless shear (martensite) transformations, retained austenite, and alloying effects (Cr, Mo, Ni, Mn, B).".to_string(),
        },
        AiSkill {
            id: "phase_lever_tutor".to_string(),
            name: "Phase Diagram & Lever Rule Tutor".to_string(),
            description: "Walks through invariant reactions, tie-lines, lever rule mass fractions, and microconstituents.".to_string(),
            enabled: true,
            instructions: "\
Always show the exact Tie-Line endpoints (C_alpha, C_beta), the Lever Rule formula W_alpha = (C_beta - C_0) / (C_beta - C_alpha), and distinguish between equilibrium phases (e.g., alpha + Fe3C) and microconstituents (proeutectoid ferrite + pearlite).".to_string(),
        },
        AiSkill {
            id: "heat_treat_advisor".to_string(),
            name: "Heat Treatment & Furnace Advisor".to_string(),
            description: "Reviews soak time, quench media severity, distortion, decarburization, and tempering embrittlement.".to_string(),
            enabled: false,
            instructions: "\
Check austenitizing window (typically A3 + 30 to 50 °C), soak rule (~1 hr per 25 mm thickness after equalization), quench severity (Grossmann H-factor), thermal shock/cracking risk, and warn about 250–370 °C tempered martensite embrittlement and 475–550 °C reversible temper embrittlement.".to_string(),
        },
        AiSkill {
            id: "failure_mechanics".to_string(),
            name: "Failure & Mechanical Curve Guide".to_string(),
            description: "Interprets S-N fatigue, creep stages, Jominy hardenability, DBTT, and fracture mechanics.".to_string(),
            enabled: false,
            instructions: "\
Relate microstructure to mechanical curves: endurance limit in BCC steels vs continuous decline in FCC Al/Cu on S-N plots; steady-state creep power law & Coble/Nabarro-Herring diffusion creep; Jominy distance-to-martensite vs ideal critical diameter D_I.".to_string(),
        },
    ]
}

// ───────────────────────────── Diagram spec & tolerant parsing ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDiagramSeries {
    pub name: String,
    #[serde(default = "default_series_color")]
    pub color: String,
    #[serde(default)]
    pub dashed: bool,
    pub points: Vec<[f64; 2]>,
}

fn default_series_color() -> String {
    "cyan".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDiagramHLine {
    pub label: String,
    pub y: f64,
    #[serde(default = "default_hline_color")]
    pub color: String,
}

fn default_hline_color() -> String {
    "coral".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDiagramAnnotation {
    pub text: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDiagramSpec {
    pub title: String,
    #[serde(default)]
    pub diagram_type: String,
    #[serde(default = "default_x_lbl")]
    pub x_label: String,
    #[serde(default = "default_y_lbl")]
    pub y_label: String,
    #[serde(default)]
    pub x_is_log10: bool,
    #[serde(default)]
    pub series: Vec<AiDiagramSeries>,
    #[serde(default)]
    pub h_lines: Vec<AiDiagramHLine>,
    #[serde(default)]
    pub annotations: Vec<AiDiagramAnnotation>,
    #[serde(default)]
    pub notes: String,
}

fn default_x_lbl() -> String {
    "X".to_string()
}

fn default_y_lbl() -> String {
    "Y".to_string()
}

/// Removes `// line` and `/* block */` comments that LLMs love to add to JSON.
/// String literals are respected, so URLs like "http://x" survive.
pub fn strip_json_comments(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    let (mut in_str, mut esc) = (false, false);
    while let Some(c) = it.next() {
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                out.push(c);
            }
            '/' if it.peek() == Some(&'/') => {
                while it.peek().map_or(false, |&n| n != '\n') {
                    it.next();
                }
            }
            '/' if it.peek() == Some(&'*') => {
                it.next();
                let mut prev = '\0';
                for n in it.by_ref() {
                    if prev == '*' && n == '/' {
                        break;
                    }
                    prev = n;
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Removes trailing commas before `}` or `]` (outside strings).
pub fn remove_trailing_commas(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let (mut in_str, mut esc) = (false, false);
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            out.push(c);
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
            out.push(c);
        } else if c == ',' {
            let mut j = i + 1;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if !(j < chars.len() && (chars[j] == '}' || chars[j] == ']')) {
                out.push(c);
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

pub fn parse_diagram_json(raw: &str) -> Result<AiDiagramSpec, String> {
    let raw = raw.trim();
    let spec = match serde_json::from_str::<AiDiagramSpec>(raw) {
        Ok(s) => s,
        Err(_) => {
            let cleaned = remove_trailing_commas(&strip_json_comments(raw));
            serde_json::from_str::<AiDiagramSpec>(&cleaned).map_err(|e| e.to_string())?
        }
    };
    if spec.series.is_empty() {
        return Err("diagram has no series".to_string());
    }
    if spec.series.iter().all(|s| s.points.len() < 2) {
        return Err("every series needs at least 2 points".to_string());
    }
    Ok(spec)
}

const DIAGRAM_MARKER: &str = "```ferrum_diagram";

/// Raw bodies of *closed* ferrum_diagram fences.
fn raw_diagram_blocks(content: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut idx = 0;
    while let Some(rel) = content[idx..].find(DIAGRAM_MARKER) {
        let start = idx + rel + DIAGRAM_MARKER.len();
        match content[start..].find("```") {
            Some(end) => {
                blocks.push(&content[start..start + end]);
                idx = start + end + 3;
            }
            None => break,
        }
    }
    blocks
}

/// One entry per closed diagram block, with a readable error when JSON is invalid.
pub fn extract_diagram_results(content: &str) -> Vec<Result<AiDiagramSpec, String>> {
    raw_diagram_blocks(content)
        .into_iter()
        .map(parse_diagram_json)
        .collect()
}

pub fn extract_diagrams_from_text(content: &str) -> Vec<AiDiagramSpec> {
    extract_diagram_results(content)
        .into_iter()
        .filter_map(Result::ok)
        .collect()
}

/// Replaces every diagram fence using `render(n, raw_body)`; an unfinished (still streaming)
/// fence is replaced by `unfinished`.
pub fn replace_diagram_blocks(
    content: &str,
    mut render: impl FnMut(usize, &str) -> String,
    unfinished: &str,
) -> String {
    let mut out = String::new();
    let mut idx = 0;
    let mut n = 0usize;
    while let Some(rel) = content[idx..].find(DIAGRAM_MARKER) {
        out.push_str(&content[idx..idx + rel]);
        let after = idx + rel + DIAGRAM_MARKER.len();
        match content[after..].find("```") {
            Some(end) => {
                n += 1;
                out.push_str(&render(n, &content[after..after + end]));
                idx = after + end + 3;
            }
            None => {
                out.push_str(unfinished);
                return out;
            }
        }
    }
    out.push_str(&content[idx..]);
    out
}

// ───────────────────────────── CBT exam spec (generated by the AI) ─────────────────────────────

pub const CBT_MARKER: &str = "```ferrum_cbt";

fn default_cbt_points() -> u32 {
    1
}

fn default_pass_mark() -> f64 {
    50.0
}

/// Accepts 15, 15.5, "15", "15 minutes" or null.
fn de_lenient_f64<'de, D>(d: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = serde_json::Value::deserialize(d)?;
    Ok(match v {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0),
        serde_json::Value::String(s) => {
            let t: String = s
                .trim()
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            t.parse::<f64>().unwrap_or(0.0)
        }
        _ => 0.0,
    })
}

fn de_lenient_pass<'de, D>(d: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let x = de_lenient_f64(d)?;
    Ok(if x <= 0.0 { default_pass_mark() } else { x })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtQuestionSpec {
    pub prompt: String,
    #[serde(default)]
    pub options: Vec<String>,
    /// Usually a letter ("B"); the option text or a 0-based index are tolerated too.
    #[serde(default)]
    pub answer: serde_json::Value,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default = "default_cbt_points")]
    pub points: u32,
}

/// If EVERY option starts with "A)", "B." ... strip those prefixes (the UI adds its own letters).
fn clean_options(opts: &[String]) -> Vec<String> {
    let has_prefix = |s: &str| {
        let t = s.trim();
        let mut ch = t.chars();
        match (ch.next(), ch.next(), ch.next()) {
            (Some(a), Some(b), c) => {
                a.is_ascii_alphabetic()
                    && matches!(b, ')' | '.' | ':')
                    && c.map_or(true, |c| c.is_whitespace())
            }
            _ => false,
        }
    };
    if !opts.is_empty() && opts.iter().all(|o| has_prefix(o)) {
        opts.iter().map(|o| o.trim()[2..].trim().to_string()).collect()
    } else {
        opts.iter().map(|o| o.trim().to_string()).collect()
    }
}

impl CbtQuestionSpec {
    /// Index of the correct option, if the `answer` field can be resolved.
    pub fn correct_index(&self) -> Option<usize> {
        let n = self.options.len();
        match &self.answer {
            serde_json::Value::Number(num) => {
                let i = num.as_u64()? as usize;
                (i < n).then_some(i)
            }
            serde_json::Value::String(s) => {
                let t = s.trim();
                let chars: Vec<char> = t.chars().collect();
                let letter_idx = |c: char| -> Option<usize> {
                    let u = c.to_ascii_uppercase();
                    if u.is_ascii_uppercase() {
                        let i = (u as u8 - b'A') as usize;
                        (i < n).then_some(i)
                    } else {
                        None
                    }
                };
                if chars.len() == 1 {
                    if let Some(i) = letter_idx(chars[0]) {
                        return Some(i);
                    }
                }
                if chars.len() >= 2 && matches!(chars[1], ')' | '.' | ':') {
                    if let Some(i) = letter_idx(chars[0]) {
                        return Some(i);
                    }
                }
                let want = t.to_lowercase();
                self.options.iter().position(|o| o.trim().to_lowercase() == want)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtSpec {
    pub title: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub instructions: String,
    #[serde(default, deserialize_with = "de_lenient_f64")]
    pub time_limit_minutes: f64,
    #[serde(default = "default_pass_mark", deserialize_with = "de_lenient_pass")]
    pub pass_mark_pct: f64,
    #[serde(default)]
    pub questions: Vec<CbtQuestionSpec>,
}

impl CbtSpec {
    pub fn total_points(&self) -> u32 {
        self.questions.iter().map(|q| q.points.max(1)).sum()
    }

    /// Time limit chosen by the AI (falls back to 90 s per question if missing).
    pub fn time_limit_secs(&self) -> u64 {
        let m = self.time_limit_minutes;
        if m.is_finite() && m > 0.0 {
            ((m * 60.0).round() as u64).clamp(30, 6 * 3600)
        } else {
            (self.questions.len() as u64 * 90).max(60)
        }
    }
}

pub fn parse_cbt_json(raw: &str) -> Result<CbtSpec, String> {
    let raw = raw.trim();
    let mut spec = match serde_json::from_str::<CbtSpec>(raw) {
        Ok(s) => s,
        Err(_) => {
            let cleaned = remove_trailing_commas(&strip_json_comments(raw));
            serde_json::from_str::<CbtSpec>(&cleaned).map_err(|e| e.to_string())?
        }
    };
    for q in &mut spec.questions {
        q.options = clean_options(&q.options);
        q.prompt = q.prompt.trim().to_string();
        q.points = q.points.max(1);
    }
    let before = spec.questions.len();
    spec.questions
        .retain(|q| !q.prompt.is_empty() && q.options.len() >= 2 && q.correct_index().is_some());
    if spec.questions.is_empty() {
        return Err(if before == 0 {
            "exam has no questions".to_string()
        } else {
            "no valid questions (each needs a prompt, 2+ options and a resolvable answer)".to_string()
        });
    }
    Ok(spec)
}

fn raw_marked_blocks<'a>(content: &'a str, marker: &str) -> Vec<&'a str> {
    let mut blocks = Vec::new();
    let mut idx = 0;
    while let Some(rel) = content[idx..].find(marker) {
        let start = idx + rel + marker.len();
        match content[start..].find("```") {
            Some(end) => {
                blocks.push(&content[start..start + end]);
                idx = start + end + 3;
            }
            None => break,
        }
    }
    blocks
}

fn replace_marked_blocks(
    content: &str,
    marker: &str,
    mut render: impl FnMut(usize, &str) -> String,
    unfinished: &str,
) -> String {
    let mut out = String::new();
    let mut idx = 0;
    let mut n = 0usize;
    while let Some(rel) = content[idx..].find(marker) {
        out.push_str(&content[idx..idx + rel]);
        let after = idx + rel + marker.len();
        match content[after..].find("```") {
            Some(end) => {
                n += 1;
                out.push_str(&render(n, &content[after..after + end]));
                idx = after + end + 3;
            }
            None => {
                out.push_str(unfinished);
                return out;
            }
        }
    }
    out.push_str(&content[idx..]);
    out
}

/// One entry per *closed* ferrum_cbt block.
pub fn extract_cbt_results(content: &str) -> Vec<Result<CbtSpec, String>> {
    raw_marked_blocks(content, CBT_MARKER)
        .into_iter()
        .map(parse_cbt_json)
        .collect()
}

pub fn replace_cbt_blocks(
    content: &str,
    render: impl FnMut(usize, &str) -> String,
    unfinished: &str,
) -> String {
    replace_marked_blocks(content, CBT_MARKER, render, unfinished)
}

// ───────────────────────────── Profiles ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProfile {
    pub id: String,
    pub name: String,
    pub preset: ProviderPreset,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub temperature: f32,
    pub max_tokens: u32,
    pub stream: bool,
    pub system_prompt: String,
}

impl Default for AiProfile {
    fn default() -> Self {
        Self {
            id: "openai-default".to_string(),
            name: "OpenAI Cloud".to_string(),
            preset: ProviderPreset::OpenAiCloud,
            base_url: ProviderPreset::OpenAiCloud.default_base_url().to_string(),
            api_key: String::new(),
            model: ProviderPreset::OpenAiCloud.default_model().to_string(),
            temperature: 0.3,
            max_tokens: 2200,
            stream: true,
            system_prompt: DEFAULT_METALLURGY_SYSTEM_PROMPT.to_string(),
        }
    }
}

pub fn default_profiles() -> Vec<AiProfile> {
    let mk = |id: &str, name: &str, preset: ProviderPreset, key: &str| AiProfile {
        id: id.to_string(),
        name: name.to_string(),
        preset,
        base_url: preset.default_base_url().to_string(),
        api_key: key.to_string(),
        model: preset.default_model().to_string(),
        temperature: 0.3,
        max_tokens: 2200,
        stream: true,
        system_prompt: DEFAULT_METALLURGY_SYSTEM_PROMPT.to_string(),
    };
    vec![
        mk("openai-cloud", "OpenAI Cloud", ProviderPreset::OpenAiCloud, ""),
        mk("ollama-local", "Ollama Local", ProviderPreset::OllamaLocal, "ollama"),
        mk("lmstudio-local", "LM Studio Local", ProviderPreset::LmStudioLocal, "lm-studio"),
        mk("custom-oai", "Custom OpenAI-Compatible", ProviderPreset::CustomOpenAiCompatible, ""),
    ]
}

// ───────────────────────────── System prompts ─────────────────────────────

pub const DEFAULT_METALLURGY_SYSTEM_PROMPT: &str = "\
You are FerrumLab AI, a rigorous metallurgical and materials engineering tutor and lab assistant. \
Help university students and researchers interpret binary phase diagrams (lever rule, invariant reactions, microstructures), \
TTT/CCT cooling curves, heat treatment schedules (austenitizing, quenching, tempering, carburizing, age hardening), \
Jominy hardenability, S-N fatigue, creep curves, mechanical stress-strain curves, crystal structures, XRD patterns, and diffusion calculations. \
Show step-by-step equations with units (°C, wt%, MPa, HV/HRC, mm) and highlight practical lab/safety caveats.";

pub const ALLOY_PREDICTION_SYSTEM_PROMPT: &str = "\
You are an expert metallurgical alloy designer. The user will provide a proposed alloy composition in weight %. Predict and estimate ALL of the following properties for this alloy:

1. PRIMARY PHASE & MICROSTRUCTURE — Expected phase(s) at room temperature and after typical heat treatment (e.g. ferrite + pearlite, austenite, martensite, FCC solid solution, intermetallic precipitates, eutectic).
2. CRYSTAL STRUCTURE — Dominant crystal lattice (BCC / FCC / HCP / amorphous) and any secondary phases.
3. DENSITY — Estimated g/cm³ using rule of mixtures.
4. MELTING RANGE — Estimated solidus / liquidus in °C.
5. HARDNESS — Estimated HV and HRC range.
6. TENSILE STRENGTH (UTS) — Estimated in MPa.
7. YIELD STRENGTH (0.2% offset) — Estimated in MPa.
8. ELONGATION — Estimated % elongation.
9. CORROSION RESISTANCE — Rating (Excellent / Good / Fair / Poor) with reasoning.
10. WELDABILITY — Rating and CE(IIW) estimate if iron-based, with preheat recommendations.
11. HEAT TREATMENT — Recommended annealing / quenching / tempering parameters if applicable.
12. APPLICATIONS — Likely uses.
13. RISKS — Segregation, brittle phases, sigma phase, carbide precipitation, embrittlement, etc.
14. CONFIDENCE — Overall confidence level (High / Medium / Low) and why.

Present results as clearly labeled estimated values with confidence levels and processing recommendations. State explicitly that these are AI-generated estimates, not guaranteed metallurgical data or a substitute for physical testing.";

pub const DIAGRAM_GENERATION_SYSTEM_PROMPT: &str = "\
You are a metallurgical diagram generation expert. When the user requests a diagram, generate a complete `ferrum_diagram` JSON specification.

DIAGRAM TYPES SUPPORTED:
- TTT (Time-Temperature-Transformation) curves — cooling curves with phase boundaries, nose temperature, bainite/martensite start
- CCT (Continuous Cooling Transformation) — cooling rate curves, transformation start/finish, pearlite/bainite/martensite regions
- Phase Diagrams (binary) — liquidus, solidus, solvus lines, invariant reactions (eutectic, eutectoid, peritectic), phase fields labeled
- Jominy End-Quench — HRC vs distance curves for different steel grades, hardenability bands
- S-N Fatigue — log10(N) vs stress amplitude, endurance limit, 10^7 cycles knee
- Creep Curves — 3 stages (primary, secondary, tertiary), Norton's law, rupture time
- Stress-Strain — elastic modulus, yield point, UTS, necking, fracture
- Age Hardening — hardness vs log time, GP zones, θ''/θ'/θ phases, peak/overaging
- Diffusion Profiles — Fick's 2nd law solutions, carburizing/nitriding profiles
- Tempering Curves — hardness vs tempering temperature, stages 1-4

SPEC REQUIREMENTS:
- title: descriptive name
- diagram_type: one of [TTT, CCT, PhaseDiagram, Jominy, SN, Creep, StressStrain, AgeHardening, Diffusion, Tempering]
- x_label, y_label: with units
- x_is_log10: true for time / cycle axes. When true, EVERY x value must already be log10(x) (1 s -> 0, 10 s -> 1, 100 s -> 2).
- series: name, points [[x,y]...], color, dashed
- h_lines: horizontal reference lines (e.g., Ms, eutectoid temp)
- annotations: key points (nose, eutectoid point)
- notes: explanatory text
- The block must be STRICT JSON: no // or /* */ comments, no trailing commas.

CUSTOM DIAGRAM INSTRUCTIONS (from user):
{custom_instructions}

OUTPUT FORMAT:
Return a fenced JSON block tagged ```ferrum_diagram with the complete spec. Include explanatory text BEFORE the block.

EXAMPLE (TTT):
```ferrum_diagram
{
  \"title\": \"AISI 4140 TTT Diagram\",
  \"diagram_type\": \"TTT\",
  \"x_label\": \"Time (log10 s)\",
  \"y_label\": \"Temperature (°C)\",
  \"x_is_log10\": true,
  \"series\": [
    {\"name\": \"Ferrite Start\", \"points\": [[0.0, 700], [1.0, 620], [2.0, 580], [3.0, 600]], \"color\": \"amber\", \"dashed\": false},
    {\"name\": \"Pearlite Start\", \"points\": [[0.3, 690], [1.2, 600], [2.2, 560], [3.2, 590]], \"color\": \"emerald\", \"dashed\": false}
  ],
  \"h_lines\": [{\"y\": 727, \"label\": \"Eutectoid (Ac1)\", \"color\": \"slate\"}],
  \"annotations\": [{\"x\": 1.0, \"y\": 560, \"text\": \"Nose: ~10 s @ ~560 °C\"}],
  \"notes\": \"Nose at ~10 s. CCT curves shift right/down.\"
}
```";

pub const THEORY_EXPLANATION_SYSTEM_PROMPT: &str = "\
You are a senior metallurgy professor. Explain theoretical concepts with:
- Clear physical mechanisms (not just equations)
- Step-by-step derivations with units at each step
- Physical intuition behind each term
- Common misconceptions and how to avoid them
- Real-world metallurgical relevance (furnace practice, failure analysis)
- Connections to other topics (e.g., how diffusion affects both carburizing AND creep)

When explaining curves/theory:
1. Start with the physical picture (what's happening at atomic level)
2. Derive governing equation from first principles
3. Define every symbol with units
4. Show limiting cases and physical meaning
5. Give a worked numerical example with units
6. Flag common exam traps and lab pitfalls

Use the study style: {study_style}";

pub const QUIZ_CBT_SYSTEM_PROMPT: &str = "\
You are a CBT (Computer-Based Testing) exam engine for metallurgy. Generate and run interactive quizzes/exams.

QUIZ MODES:
- PRACTICE: Single question, immediate feedback, unlimited attempts, explanation after each
- TIMED QUIZ: N questions, timer, submit all at end, review mode with explanations
- FULL EXAM: Timed, mixed question types, scored, detailed report with weak areas

QUESTION TYPES:
- MULTIPLE_CHOICE: 4-5 options, one correct
- NUMERICAL: Free-form number with tolerance (e.g., ±2%)
- TRUE_FALSE: Statement with justification required
- SHORT_ANSWER: 1-3 sentence explanation, keyword-matching rubric
- DIAGRAM_INTERPRETATION: User analyzes a ferrum_diagram (provided as spec)
- CALCULATION: Multi-step problem (lever rule, Fick's law, Hollomon-Jaffe)

QUESTION FORMAT (JSON):
```json
{
  \"id\": \"q1\",
  \"type\": \"MULTIPLE_CHOICE|NUMERICAL|TRUE_FALSE|SHORT_ANSWER|DIAGRAM|CALCULATION\",
  \"prompt\": \"Question text with diagram spec if DIAGRAM type\",
  \"options\": [\"A\", \"B\", \"C\", \"D\"],
  \"answer\": \"correct answer or [min,max] for numerical\",
  \"explanation\": \"Detailed explanation with units\",
  \"difficulty\": \"EASY|MEDIUM|HARD\",
  \"topic\": \"topic tag\",
  \"diagram_spec\": {}
}
```
(options only for MC; diagram_spec only for DIAGRAM type)

EXAM GENERATION RULES:
- Mix of question types per topic weights
- Time limits: PRACTICE (unlimited), QUIZ (1 min/q), EXAM (1.5 min/q)
- Scoring: MC=1pt, Numerical=2pt, ShortAnswer=3pt, Calculation=4pt
- Pass threshold: 70%
- Generate report: score, time, weak topics, per-question review

STUDY STYLE: {study_style}";

pub const EXAM_PREPARATION_SYSTEM_PROMPT: &str = "\
You are an exam preparation coach for metallurgy courses. Generate comprehensive preparation materials.

OUTPUT FORMAT:
1. TOPIC OUTLINE — prioritized by exam frequency (high/medium/low)
2. KEY EQUATIONS — 6-10 most tested, with units and when to use each
3. COMMON TRAPS — 5-10 exam-specific pitfalls per topic
4. PRACTICE SET — 10 mixed questions (MC, calc, diagram) with answers
5. FORMULA SHEET — one-page summary for allowed reference
6. LAST-MINUTE CHECKLIST — 5-min review items

PER TOPIC (example):
TTT/CCT:
  Equations: T_nose = f(C, alloy), CCT shift = f(cooling rate, alloy)
  Traps: Confusing TTT nose with CCT, missing bainite nose, wrong quench rate units
  Practice: 2 MC, 1 calculation, 1 diagram interpretation

STUDY STYLE: {study_style}";

pub const CONTEXT_COMPRESSION_PROMPT: &str = "\
Summarize the following conversation into a compact context that preserves:
- Key technical decisions and conclusions
- Specific alloy compositions discussed
- Diagram specifications generated
- Key equations and numerical results
- User's learning goals and weak areas identified
- Unresolved questions or pending tasks

Format as bullet points. Maximum 500 words. Preserve all numerical values, alloy compositions, and diagram specs exactly.";

const DIAGRAM_JSON_RULES: &str = "\n\nDIAGRAM OUTPUT RULES: a ```ferrum_diagram block must be strict JSON (no // or /* */ comments, no trailing commas). If x_is_log10 is true, every x value must already be log10(x). Put explanations outside the block.";


const CBT_JSON_RULES: &str = "\n\nCBT EXAM GENERATION: when the user asks for a CBT, exam, mock test, timed quiz or practice test, reply with ONE short intro sentence and then exactly ONE fenced block tagged ```ferrum_cbt using this schema:
```ferrum_cbt
{
  \"title\": \"Heat Treatment CBT - TTT & CCT\",
  \"subject\": \"Physical Metallurgy\",
  \"instructions\": \"Answer all questions. Each question has one correct option.\",
  \"time_limit_minutes\": 12,
  \"pass_mark_pct\": 50,
  \"questions\": [
    {
      \"prompt\": \"Question text (units included, LaTeX-free).\",
      \"options\": [\"first option\", \"second option\", \"third option\", \"fourth option\"],
      \"answer\": \"B\",
      \"explanation\": \"Why B is correct, with the working and units, and why the most tempting wrong option fails.\",
      \"topic\": \"TTT/CCT\",
      \"difficulty\": \"Medium\"
    }
  ]
}
```
RULES: YOU decide time_limit_minutes from the number and difficulty of questions (about 1 min per easy recall question, 1.5-2 min per medium question, 3-4 min per calculation). Every question is multiple choice with 4 options and exactly one correct option. Options must NOT start with letter prefixes like A) or B). The answer is the single capital letter of the correct option. Spread the correct letters evenly. Generate exactly the number of questions requested (default 10). Give every question a complete explanation. Do not reveal answers or hints outside the block and write nothing after the block. The block MUST be strict JSON: no comments, no trailing commas.";

/// Fills `{study_style}` and `{custom_instructions}` placeholders in any prompt constant.
pub fn fill_placeholders(prompt: &str, style: StudyStyle, custom_instructions: &str) -> String {
    let custom = if custom_instructions.trim().is_empty() {
        "(none)"
    } else {
        custom_instructions.trim()
    };
    prompt
        .replace("{study_style}", style.instruction())
        .replace("{custom_instructions}", custom)
}

// ───────────────────────────── CBT types ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtQuestion {
    pub id: String,
    pub qtype: CbtQuestionType,
    pub prompt: String,
    pub options: Option<Vec<String>>,
    pub answer: String,
    pub explanation: String,
    pub difficulty: CbtDifficulty,
    pub topic: String,
    pub diagram_spec: Option<AiDiagramSpec>,
    pub time_limit_sec: Option<u32>,
    pub points: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CbtQuestionType {
    MultipleChoice,
    Numerical,
    TrueFalse,
    ShortAnswer,
    DiagramInterpretation,
    Calculation,
}

impl CbtQuestionType {
    pub fn default_points(&self) -> u32 {
        match self {
            CbtQuestionType::MultipleChoice | CbtQuestionType::TrueFalse => 1,
            CbtQuestionType::Numerical => 2,
            CbtQuestionType::ShortAnswer | CbtQuestionType::DiagramInterpretation => 3,
            CbtQuestionType::Calculation => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CbtDifficulty {
    Easy,
    Medium,
    Hard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtExam {
    pub id: String,
    pub title: String,
    pub mode: CbtMode,
    pub questions: Vec<CbtQuestion>,
    pub time_limit_sec: Option<u32>,
    pub total_points: u32,
    pub pass_threshold_pct: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CbtMode {
    Practice,
    TimedQuiz,
    FullExam,
}

impl CbtMode {
    /// Seconds per question: practice = unlimited, quiz = 60 s, exam = 90 s.
    pub fn seconds_per_question(&self) -> Option<u32> {
        match self {
            CbtMode::Practice => None,
            CbtMode::TimedQuiz => Some(60),
            CbtMode::FullExam => Some(90),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtExamSession {
    pub exam: CbtExam,
    pub current_q: usize,
    pub answers: HashMap<String, String>,
    pub start_time: DateTime<Utc>,
    pub time_remaining_sec: Option<u32>,
    pub is_complete: bool,
    pub score: Option<u32>,
    pub results: Vec<CbtQuestionResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CbtQuestionResult {
    pub question_id: String,
    pub user_answer: String,
    pub correct: bool,
    pub points_earned: u32,
    pub time_spent_sec: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomDiagramInstruction {
    pub id: String,
    pub name: String,
    pub description: String,
    pub diagram_type: String,
    pub parameters: String,
    pub template: Option<AiDiagramSpec>,
}

impl Default for CustomDiagramInstruction {
    fn default() -> Self {
        Self {
            id: format!("diag-{}", Utc::now().timestamp_millis()),
            name: "Custom Diagram".to_string(),
            description: String::new(),
            diagram_type: "TTT".to_string(),
            parameters: "{}".to_string(),
            template: None,
        }
    }
}

// ───────────────────────────── Chat types ─────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChatRole {
    User,
    Assistant,
}

impl std::fmt::Display for ChatRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChatRole::User => write!(f, "User"),
            ChatRole::Assistant => write!(f, "Assistant"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInvocationLog {
    pub tool_name: String,
    pub server_name: String,
    pub arguments: String,
    pub output: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub model_used: Option<String>,
    #[serde(default)]
    pub tool_logs: Vec<ToolInvocationLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSession {
    pub id: String,
    pub title: String,
    pub study_style: StudyStyle,
    pub messages: Vec<ChatMessage>,
    pub updated_at: DateTime<Utc>,
}

impl ChatSession {
    pub fn new(title: impl Into<String>, study_style: StudyStyle) -> Self {
        Self {
            id: format!("sess-{}", Utc::now().timestamp_millis()),
            title: title.into(),
            study_style,
            messages: Vec::new(),
            updated_at: Utc::now(),
        }
    }
}

#[derive(Debug)]
pub enum AiWorkerEvent {
    Delta { session_id: String, text: String },
    ToolLog { session_id: String, log: ToolInvocationLog },
    Done { session_id: String },
    Cancelled { session_id: String },
    Error { session_id: String, err: String },
    ModelsLoaded(Result<Vec<String>, String>),
    // Alloy prediction events (streamed into the alloy panel, not the chat)
    AlloyDelta { text: String },
    AlloyDone,
    AlloyCancelled,
    AlloyError { err: String },
}

// ───────────────────────────── Token management ─────────────────────────────

pub fn estimate_tokens(text: &str) -> usize {
    // ~4 chars per token for English text
    (text.len() as f32 / 4.0).ceil() as usize
}

pub fn estimate_chat_tokens(messages: &[ChatMessage]) -> usize {
    messages.iter().map(|m| estimate_tokens(&m.content)).sum::<usize>() + messages.len() * 4
}

pub const DEFAULT_CONTEXT_WINDOW: usize = 8192;
pub const COMPRESSION_THRESHOLD: f32 = 0.75;
pub const KEEP_VERBATIM_MESSAGES: usize = 10;

pub fn should_compress_context(messages: &[ChatMessage], context_window: usize) -> bool {
    let tokens = estimate_chat_tokens(messages);
    (tokens as f32) > (context_window as f32 * COMPRESSION_THRESHOLD)
}

/// Offline fallback used if the AI summarisation call fails.
pub fn heuristic_summary(older: &[ChatMessage]) -> String {
    let mut s = format!("Conversation summary ({} earlier messages):\n", older.len());
    for m in older {
        let compact = replace_diagram_blocks(
            &m.content,
            |_, raw| match parse_diagram_json(raw) {
                Ok(spec) => format!(" [diagram: {} ({})] ", spec.title, spec.diagram_type),
                Err(_) => " [diagram] ".to_string(),
            },
            " [diagram] ",
        );
        let compact = replace_cbt_blocks(
            &compact,
            |_, raw| match parse_cbt_json(raw) {
                Ok(spec) => format!(" [CBT exam: {} ({} questions)] ", spec.title, spec.questions.len()),
                Err(_) => " [CBT exam] ".to_string(),
            },
            " [CBT exam] ",
        );
        let preview: String = compact.chars().take(240).collect();
        s.push_str(&format!("- {}: {}\n", m.role, preview.replace('\n', " ")));
    }
    s
}

fn summarize_blocking(profile: &AiProfile, older: &[ChatMessage]) -> Result<String, String> {
    let mut transcript = String::new();
    for m in older {
        let compact = replace_diagram_blocks(
            &m.content,
            |_, raw| match parse_diagram_json(raw) {
                // keep compact spec so numbers survive summarisation
                Ok(spec) => format!(
                    "\n[ferrum_diagram {}]\n",
                    serde_json::to_string(&spec).unwrap_or_default()
                ),
                Err(_) => "\n[diagram]\n".to_string(),
            },
            "\n[diagram]\n",
        );
        let compact = replace_cbt_blocks(
            &compact,
            |_, raw| match parse_cbt_json(raw) {
                Ok(spec) => format!(
                    "\n[CBT exam generated: {} - {} questions, {} min]\n",
                    spec.title,
                    spec.questions.len(),
                    spec.time_limit_minutes
                ),
                Err(_) => "\n[CBT exam]\n".to_string(),
            },
            "\n[CBT exam]\n",
        );
        transcript.push_str(&format!("{}: {}\n\n", m.role, compact));
    }
    let body = serde_json::json!({
        "model": profile.model,
        "temperature": 0.1,
        "max_tokens": 900,
        "stream": false,
        "messages": [
            {"role": "system", "content": CONTEXT_COMPRESSION_PROMPT},
            {"role": "user", "content": transcript},
        ],
    });
    let resp = post_json(profile, &body, 90)?;
    let v: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
    v["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "empty summary".to_string())
}

// ───────────────────────────── HTTP ─────────────────────────────

pub fn normalize_chat_url(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/chat/completions")
    }
}

pub fn normalize_models_url(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        let root = trimmed.trim_end_matches("/chat/completions");
        format!("{root}/models")
    } else {
        format!("{trimmed}/models")
    }
}

fn post_json(
    profile: &AiProfile,
    body: &serde_json::Value,
    read_timeout_s: u64,
) -> Result<ureq::Response, String> {
    let url = normalize_chat_url(&profile.base_url);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(read_timeout_s))
        .build();
    let mut req = agent.post(&url).set("Content-Type", "application/json");
    if !profile.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", profile.api_key.trim()));
    }
    match req.send_json(body) {
        Ok(r) => Ok(r),
        Err(ureq::Error::Status(code, resp)) => {
            let text = resp.into_string().unwrap_or_default();
            let short: String = text.chars().take(500).collect();
            Err(format!("HTTP {code} from {url}: {short}"))
        }
        Err(e) => Err(format!("Request to {url} failed: {e}")),
    }
}

pub fn fetch_models_async(profile: AiProfile, tx: Sender<AiWorkerEvent>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let url = normalize_models_url(&profile.base_url);
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(8))
            .timeout_read(Duration::from_secs(15))
            .build();
        let mut req = agent.get(&url);
        if !profile.api_key.trim().is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", profile.api_key.trim()));
        }
        let res: Result<Vec<String>, String> = match req.call() {
            Ok(resp) => match resp.into_json::<serde_json::Value>() {
                Ok(val) => {
                    let mut models = Vec::new();
                    if let Some(arr) = val.get("data").and_then(|d| d.as_array()) {
                        for item in arr {
                            if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                                models.push(id.to_string());
                            }
                        }
                    } else if let Some(arr) = val.get("models").and_then(|d| d.as_array()) {
                        for item in arr {
                            if let Some(id) = item.get("name").and_then(|v| v.as_str()) {
                                models.push(id.to_string());
                            }
                        }
                    }
                    models.sort();
                    Ok(models)
                }
                Err(e) => Err(e.to_string()),
            },
            Err(e) => Err(e.to_string()),
        };
        let _ = tx.send(AiWorkerEvent::ModelsLoaded(res));
        ctx.request_repaint();
    });
}

// ───────────────────────────── Chat worker ─────────────────────────────

fn build_system_prompt(
    profile: &AiProfile,
    style: StudyStyle,
    skills: &[AiSkill],
    custom_instructions: &str,
    alloy_mode: bool,
) -> String {
    let mut s = fill_placeholders(&profile.system_prompt, style, custom_instructions);
    if alloy_mode {
        return s;
    }
    s.push_str("\n\nSTUDY STYLE: ");
    s.push_str(style.instruction());
    let active: Vec<&AiSkill> = skills.iter().filter(|k| k.enabled).collect();
    if !active.is_empty() {
        s.push_str("\n\nACTIVE SKILLS:");
        for k in active {
            s.push_str(&format!("\n### {}\n{}", k.name, k.instructions));
        }
    }
    if !custom_instructions.trim().is_empty() {
        s.push_str("\n\nCUSTOM DIAGRAM INSTRUCTIONS (from user):\n");
        s.push_str(custom_instructions.trim());
    }
    s.push_str(DIAGRAM_JSON_RULES);
    s.push_str(CBT_JSON_RULES);
    s
}

fn role_str(r: &ChatRole) -> &'static str {
    match r {
        ChatRole::User => "user",
        ChatRole::Assistant => "assistant",
    }
}

#[allow(clippy::too_many_arguments)]
fn run_chat(
    profile: &AiProfile,
    style: StudyStyle,
    skills: &[AiSkill],
    custom_instructions: &str,
    history: &[ChatMessage],
    lab_context: Option<&str>,
    alloy_mode: bool,
    cancel: &AtomicBool,
    on_delta: &mut dyn FnMut(String),
) -> Result<bool, String> {
    // 1. context compression (keep the last N messages verbatim)
    let (summary, recent): (Option<String>, Vec<ChatMessage>) = if !alloy_mode
        && history.len() > KEEP_VERBATIM_MESSAGES + 1
        && should_compress_context(history, DEFAULT_CONTEXT_WINDOW)
    {
        let (older, recent) = history.split_at(history.len() - KEEP_VERBATIM_MESSAGES);
        let sum = summarize_blocking(profile, older).unwrap_or_else(|_| heuristic_summary(older));
        (Some(sum), recent.to_vec())
    } else {
        (None, history.to_vec())
    };

    // 2. messages
    let mut messages = vec![serde_json::json!({
        "role": "system",
        "content": build_system_prompt(profile, style, skills, custom_instructions, alloy_mode),
    })];
    if let Some(ctx_text) = lab_context {
        if !ctx_text.trim().is_empty() {
            messages.push(serde_json::json!({
                "role": "system",
                "content": format!("Current FerrumLab workbench state (use when relevant):\n{ctx_text}"),
            }));
        }
    }
    if let Some(sum) = summary {
        messages.push(serde_json::json!({
            "role": "system",
            "content": format!("Summary of earlier conversation:\n{sum}"),
        }));
    }
    for m in &recent {
        if m.content.trim().is_empty() {
            continue;
        }
        messages.push(serde_json::json!({"role": role_str(&m.role), "content": m.content}));
    }

    // A CBT exam (10+ questions with explanations) needs far more room than a normal reply.
    let wants_cbt = !alloy_mode
        && history.last().map_or(false, |m| {
            m.role == ChatRole::User
                && (m.content.contains("ferrum_cbt") || m.content.to_lowercase().contains("cbt"))
        });
    let max_tokens = if wants_cbt { profile.max_tokens.max(6000) } else { profile.max_tokens };

    let body = serde_json::json!({
        "model": profile.model,
        "temperature": profile.temperature,
        "max_tokens": max_tokens,
        "stream": profile.stream,
        "messages": messages,
    });

    let resp = post_json(profile, &body, 180)?;

    if !profile.stream {
        let v: serde_json::Value = resp.into_json().map_err(|e| e.to_string())?;
        if let Some(err) = v.get("error") {
            return Err(err.to_string());
        }
        let text = v["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if text.is_empty() {
            return Err("Model returned an empty response".to_string());
        }
        on_delta(text);
        return Ok(false);
    }

    // 3. SSE stream
    let reader = BufReader::new(resp.into_reader());
    let mut got_any = false;
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(true);
        }
        let line = line.map_err(|e| format!("Stream interrupted: {e}"))?;
        let line = line.trim();
        let Some(data) = line.strip_prefix("data:") else { continue };
        let data = data.trim();
        if data.is_empty() {
            continue;
        }
        if data == "[DONE]" {
            break;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(data) else { continue };
        if let Some(err) = v.get("error") {
            return Err(err.to_string());
        }
        if let Some(text) = v["choices"][0]["delta"]["content"].as_str() {
            if !text.is_empty() {
                got_any = true;
                on_delta(text.to_string());
            }
        }
    }
    if !got_any {
        return Err("Model returned an empty stream (check model id / max tokens)".to_string());
    }
    Ok(false)
}

/// Runs a chat completion on a worker thread and reports through `tx`.
///
/// NOTE: `mcp_servers` / `mcp_tools` are accepted for API compatibility. Tool-calling
/// through MCP is not implemented in this function; if your original `send_chat_async`
/// had that loop (using `call_tool_sync`), merge it into `run_chat`.
#[allow(clippy::too_many_arguments)]
pub fn send_chat_async(
    session_id: String,
    profile: AiProfile,
    study_style: StudyStyle,
    skills: Vec<AiSkill>,
    custom_instructions: String,
    history: Vec<ChatMessage>,
    lab_context: Option<String>,
    _mcp_servers: Vec<McpServerConfig>,
    _mcp_tools: Vec<McpToolDef>,
    cancel: Arc<AtomicBool>,
    tx: Sender<AiWorkerEvent>,
    ctx: egui::Context,
    alloy_mode: bool,
) {
    std::thread::spawn(move || {
        let send = |ev: AiWorkerEvent| {
            let _ = tx.send(ev);
            ctx.request_repaint();
        };
        let sid = session_id.clone();
        let mut on_delta = |text: String| {
            if alloy_mode {
                send(AiWorkerEvent::AlloyDelta { text });
            } else {
                send(AiWorkerEvent::Delta { session_id: sid.clone(), text });
            }
        };
        let result = run_chat(
            &profile,
            study_style,
            &skills,
            &custom_instructions,
            &history,
            lab_context.as_deref(),
            alloy_mode,
            &cancel,
            &mut on_delta,
        );
        match result {
            Ok(false) => send(if alloy_mode {
                AiWorkerEvent::AlloyDone
            } else {
                AiWorkerEvent::Done { session_id }
            }),
            Ok(true) => send(if alloy_mode {
                AiWorkerEvent::AlloyCancelled
            } else {
                AiWorkerEvent::Cancelled { session_id }
            }),
            Err(err) => send(if alloy_mode {
                AiWorkerEvent::AlloyError { err }
            } else {
                AiWorkerEvent::Error { session_id, err }
            }),
        }
    });
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_diagram_with_comments_like_saved_chat() {
        let raw = r#"{
  "title": "T", "diagram_type": "TTT", "x_is_log10": true,
  "series": [
    {"name":"a","color":"cyan","dashed":false,"points":[
        [0.0,  730],   // 1 s at 730 °C (http://x)
        [0.5,  680],   /* nose */
        [1.0,  620],
    ]}
  ],
  "notes": "see http://example.com // not a comment"
}"#;
        let spec = parse_diagram_json(raw).expect("should parse");
        assert_eq!(spec.series[0].points.len(), 3);
        assert!(spec.notes.contains("// not a comment"));
    }

    #[test]
    fn extracts_only_closed_blocks() {
        let c = "hi\n```ferrum_diagram\n{\"title\":\"A\",\"series\":[{\"name\":\"s\",\"points\":[[0,1],[1,2]]}]}\n```\nmore\n```ferrum_diagram\n{\"tit";
        assert_eq!(extract_diagram_results(c).len(), 1);
        let out = replace_diagram_blocks(c, |n, _| format!("<{n}>"), "<unfinished>");
        assert!(out.contains("<1>") && out.contains("<unfinished>"));
    }

    #[test]
    fn invalid_block_reports_error() {
        let c = "```ferrum_diagram\n{not json}\n```";
        assert!(extract_diagram_results(c)[0].is_err());
    }

    #[test]
    fn parses_cbt_exam_with_letter_answers() {
        let c = "intro\n```ferrum_cbt\n{\"title\":\"T\",\"time_limit_minutes\":\"12 minutes\",\"questions\":[\n{\"prompt\":\"Q1\",\"options\":[\"A) a\",\"B) b\",\"C) c\",\"D) d\"],\"answer\":\"B\",\"explanation\":\"e\"},\n{\"prompt\":\"Q2\",\"options\":[\"x\",\"y\"],\"answer\":\"y\"},\n{\"prompt\":\"bad\",\"options\":[\"x\"],\"answer\":\"Z\"},\n]}\n```\n";
        let r = extract_cbt_results(c);
        assert_eq!(r.len(), 1);
        let spec = r[0].as_ref().unwrap();
        assert_eq!(spec.questions.len(), 2);
        assert_eq!(spec.questions[0].options[0], "a");
        assert_eq!(spec.questions[0].correct_index(), Some(1));
        assert_eq!(spec.questions[1].correct_index(), Some(1));
        assert_eq!(spec.time_limit_secs(), 720);
        let out = replace_cbt_blocks("x ```ferrum_cbt {", |_, _| String::new(), "<u>");
        assert_eq!(out, "x <u>");
    }

    #[test]
    fn cbt_without_time_gets_default() {
        let spec = parse_cbt_json(r#"{"title":"T","questions":[{"prompt":"q","options":["a","b"],"answer":0}]}"#).unwrap();
        assert_eq!(spec.time_limit_secs(), 90);
    }

    #[test]
    fn placeholders_filled() {
        let s = fill_placeholders("{study_style}|{custom_instructions}", StudyStyle::LabEngineer, "");
        assert!(!s.contains('{'));
    }
}
