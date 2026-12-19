use crate::models::ai::{
    default_profiles, default_skills, AiProfile, AiSkill, ChatMessage, ChatSession, StudyStyle,
};
use crate::models::alloy_design::AlloyComposition;
use crate::models::heat_treatment::{default_batches, HeatTreatmentBatch};
use crate::models::mcp::{default_mcp_servers, McpServerConfig};
use crate::models::phase::{evaluate_point, PhaseSystemId};
use crate::models::ttt::simulate_cooling;
use crate::ui::ai_view::{show_ai_view, AiViewAction, AiViewState};
use crate::ui::alloy_design_view::{show_alloy_design_view, AlloyDesignAction, AlloyDesignState};
use crate::ui::extensions_view::{
    show_extensions_view, ExtensionsAction, ExtensionsState, ExtensionsTab,
};
use crate::ui::heat_tracker_view::{
    format_batch_context, show_heat_tracker_view, HeatTrackerAction, HeatTrackerState,
};
use crate::ui::mechanics_view::{show_mechanics_view, LabAction, MechanicsLabState};
use crate::ui::phase_view::{
    format_phase_context, show_phase_view, PhaseAction, PhaseDiagramState,
};
use crate::ui::quiz_view::{show_quiz_view, QuizAction, QuizState};
use crate::ui::theme::{
    apply_theme, pill_badge, AMBER_FURNACE, CYAN_ACCENT, EMERALD_OK, OC_BORDER_DARK, OC_RAIL_DARK,
    VIOLET_PHASE,
};
use crate::ui::ttt_view::{show_ttt_view, TttAction, TttViewState};
use crate::ui::visuals_view::{show_visuals_view, VisualsAction, VisualsState};
use eframe::egui;
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// While streaming, the state file is written at most this often.
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    AiTutor,
    PhaseDiagrams,
    TttCooling,
    MicroAndCrystal,
    HeatTracker,
    MaterialsLab,
    ExamPractice,
    ExtensionsHub,
    AlloyDesign,
}

impl MainTab {
    pub const ALL: [(MainTab, &'static str, &'static str, &'static str); 9] = [
        (MainTab::AiTutor, "💬", "AI Studio", "AI Chat, Live Diagrams & MCP Tools"),
        (MainTab::PhaseDiagrams, "📈", "Phases", "Binary Phase Diagrams & Lever Rule"),
        (MainTab::TttCooling, "🌀", "Curves", "TTT, CCT, Jominy, S-N, Tempering, Creep"),
        (MainTab::MicroAndCrystal, "🔬", "Micro/3D", "2D Microstructure & 3D Crystal Lattice"),
        (MainTab::HeatTracker, "🔥", "Heat Treat", "Heat Treatment Batch & Timer Tracker"),
        (MainTab::MaterialsLab, "🧪", "Lab Calc", "Tensile, XRD, Fick Diffusion, CE & Hardness"),
        (MainTab::ExamPractice, "📝", "Exam Quiz", "Practice Problem Generator & Hints"),
        (MainTab::ExtensionsHub, "🧩", "MCP/Skills", "Custom MCP Servers & Skills Installer"),
        (MainTab::AlloyDesign, "⚗", "Alloy Design", "Design New Alloys & Predict Properties"),
    ];

    pub fn title(&self) -> &'static str {
        match self {
            MainTab::AiTutor => "AI Chat & Diagram Studio",
            MainTab::PhaseDiagrams => "Binary Phase Diagrams",
            MainTab::TttCooling => "TTT, CCT & Engineering Curves",
            MainTab::MicroAndCrystal => "2D Microstructure & 3D Crystal Lattice",
            MainTab::HeatTracker => "Heat Treatment Tracker",
            MainTab::MaterialsLab => "Tensile, XRD & Metallurgy Calculators",
            MainTab::ExamPractice => "Exam Practice & Problem Generator",
            MainTab::ExtensionsHub => "Extensions Hub — Custom MCP & Skills",
            MainTab::AlloyDesign => "Alloy Designer & Property Predictor",
        }
    }
}

#[derive(Serialize, Deserialize)]
struct PersistedState {
    dark_mode: bool,
    batches: Vec<HeatTreatmentBatch>,
    ai_profiles: Vec<AiProfile>,
    active_profile_idx: usize,
    #[serde(default = "default_skills")]
    ai_skills: Vec<AiSkill>,
    #[serde(default)]
    custom_instructions: String,
    #[serde(default)]
    chat_sessions: Vec<ChatSession>,
    #[serde(default)]
    active_session_idx: usize,
    #[serde(default = "default_mcp_servers")]
    mcp_servers: Vec<McpServerConfig>,
    #[serde(default)]
    chat_history: Vec<ChatMessage>,
    // new: alloy designer persistence (old state files still load thanks to #[serde(default)])
    #[serde(default)]
    alloy_compositions: Vec<AlloyComposition>,
    #[serde(default)]
    alloy_editing: Option<AlloyComposition>,
}

pub struct FerrumLabApp {
    pub active_tab: MainTab,
    pub dark_mode: bool,
    pub theme_applied: bool,
    pub show_cmd_palette: bool,
    pub cmd_query: String,
    pub phase_state: PhaseDiagramState,
    pub ttt_state: TttViewState,
    pub visuals_state: VisualsState,
    pub heat_state: HeatTrackerState,
    pub mechanics_state: MechanicsLabState,
    pub quiz_state: QuizState,
    pub ai_state: AiViewState,
    pub ext_state: ExtensionsState,
    pub alloy_state: AlloyDesignState,
    pub state_path: PathBuf,
    dirty: bool,
    last_save: Instant,
}

impl FerrumLabApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let state_path = PathBuf::from("ferrum_lab_state.json");
        let persisted = std::fs::read_to_string(&state_path)
            .ok()
            .and_then(|s| serde_json::from_str::<PersistedState>(&s).ok());

        let (
            dark_mode,
            batches,
            profiles,
            active_idx,
            skills,
            custom_instr,
            sessions,
            active_sess_idx,
            mcp_servers,
            alloy_saved,
            alloy_editing,
        ) = match persisted {
            Some(p) => {
                let sess = if !p.chat_sessions.is_empty() {
                    p.chat_sessions
                } else if !p.chat_history.is_empty() {
                    let mut s = ChatSession::new("Imported Chat", StudyStyle::StepByStepTutor);
                    s.messages = p.chat_history;
                    vec![s]
                } else {
                    vec![ChatSession::new("Metallurgy Study", StudyStyle::StepByStepTutor)]
                };
                (
                    p.dark_mode,
                    if p.batches.is_empty() { default_batches() } else { p.batches },
                    if p.ai_profiles.is_empty() { default_profiles() } else { p.ai_profiles },
                    p.active_profile_idx,
                    if p.ai_skills.is_empty() { default_skills() } else { p.ai_skills },
                    p.custom_instructions,
                    sess,
                    p.active_session_idx,
                    if p.mcp_servers.is_empty() { default_mcp_servers() } else { p.mcp_servers },
                    p.alloy_compositions,
                    p.alloy_editing,
                )
            }
            None => (
                true,
                default_batches(),
                default_profiles(),
                0,
                default_skills(),
                String::new(),
                vec![ChatSession::new("Metallurgy Study", StudyStyle::StepByStepTutor)],
                0,
                default_mcp_servers(),
                Vec::new(),
                None,
            ),
        };

        let mut ai_state = AiViewState::new(profiles, skills, custom_instr.clone(), sessions);
        ai_state.active_profile_idx = active_idx.min(ai_state.profiles.len().saturating_sub(1));
        ai_state.active_session_idx = active_sess_idx.min(ai_state.sessions.len().saturating_sub(1));

        let ext_state = ExtensionsState::new(mcp_servers, custom_instr);

        let mut alloy_state = AlloyDesignState::new();
        alloy_state.load_persisted(alloy_saved, alloy_editing);

        Self {
            active_tab: MainTab::PhaseDiagrams,
            dark_mode,
            theme_applied: false,
            show_cmd_palette: false,
            cmd_query: String::new(),
            phase_state: PhaseDiagramState::default(),
            ttt_state: TttViewState::default(),
            visuals_state: VisualsState::default(),
            heat_state: HeatTrackerState {
                batches,
                selected_idx: 0,
                export_notice: None,
            },
            mechanics_state: MechanicsLabState::default(),
            quiz_state: QuizState::default(),
            ai_state,
            ext_state,
            alloy_state,
            state_path,
            dirty: false,
            last_save: Instant::now(),
        }
    }

    pub fn save_state(&self) {
        let data = PersistedState {
            dark_mode: self.dark_mode,
            batches: self.heat_state.batches.clone(),
            ai_profiles: self.ai_state.profiles.clone(),
            active_profile_idx: self.ai_state.active_profile_idx,
            ai_skills: self.ai_state.skills.clone(),
            custom_instructions: self.ai_state.custom_instructions.clone(),
            chat_sessions: self.ai_state.sessions.clone(),
            active_session_idx: self.ai_state.active_session_idx,
            mcp_servers: self.ext_state.mcp_servers.clone(),
            chat_history: Vec::new(),
            alloy_compositions: self.alloy_state.persisted_compositions(),
            alloy_editing: Some(self.alloy_state.editing.clone()),
        };
        if let Ok(json) = serde_json::to_string_pretty(&data) {
            // atomic write (tmp + rename) so a crash can never leave a half-written state file
            let tmp = self.state_path.with_extension("json.tmp");
            if std::fs::write(&tmp, &json).is_ok() {
                // the file contains API keys: keep it private to the current user on unix
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
                }
                if std::fs::rename(&tmp, &self.state_path).is_err() {
                    let _ = std::fs::write(&self.state_path, &json);
                }
            }
        }
    }

    fn build_full_lab_context(&self) -> String {
        let phase_ev = evaluate_point(
            self.phase_state.system,
            self.phase_state.comp,
            self.phase_state.temp,
        );
        let ttt_pred = simulate_cooling(
            self.ttt_state.steel,
            self.ttt_state.kinetic_mode,
            self.ttt_state.austenitize_c,
            self.ttt_state.medium,
            self.ttt_state.austemper_temp_c,
            self.ttt_state.austemper_hold_s,
        );
        let batch_str = self
            .heat_state
            .batches
            .get(self.heat_state.selected_idx)
            .map(format_batch_context)
            .unwrap_or_default();

        format!(
            "[1] {}\n\n[2] {} Simulation ({}): Medium={}, CoolingRate={:.1}°C/s, Microstructure={}, EstHRC={:.0}\n\n[3] {}",
            format_phase_context(&phase_ev),
            self.ttt_state.kinetic_mode.label(),
            self.ttt_state.steel.name(),
            self.ttt_state.medium.label(),
            ttt_pred.cooling_rate_700_400,
            ttt_pred.predicted_microstructure,
            ttt_pred.estimated_hrc,
            batch_str
        )
    }

    fn route_to_ai(&mut self, snippet: String) {
        self.ai_state.pending_context_snippet = Some(snippet);
        self.active_tab = MainTab::AiTutor;
    }

    fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

impl eframe::App for FerrumLabApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.theme_applied {
            apply_theme(ctx, self.dark_mode);
            self.theme_applied = true;
        }

        // Ctrl+K Command Palette shortcut
        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::K)) {
            self.show_cmd_palette = !self.show_cmd_palette;
            self.cmd_query.clear();
        }
        if self.show_cmd_palette && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_cmd_palette = false;
        }

        let dt = ctx.input(|i| i.stable_dt as f64);
        self.heat_state.tick_timers(dt, ctx);
        let ai_changed = self.ai_state.poll_events();
        let ext_changed = self.ext_state.poll_events();
        let alloy_changed = self.alloy_state.poll_alloy_events();
        if ai_changed || ext_changed || alloy_changed {
            self.mark_dirty();
        }
        // Debounced save: streaming no longer rewrites the whole JSON for every token.
        if self.dirty {
            let streaming = self.ai_state.is_generating || self.alloy_state.is_predicting;
            if !streaming || self.last_save.elapsed() >= SAVE_DEBOUNCE {
                self.save_state();
                self.dirty = false;
                self.last_save = Instant::now();
            } else {
                ctx.request_repaint_after(SAVE_DEBOUNCE);
            }
        }
        // Keep custom_instructions synced between Extensions Hub and AI State
        self.ai_state.custom_instructions = self.ext_state.custom_instructions.clone();

        // 1. Slim top title / breadcrumb bar
        egui::TopBottomPanel::top("opencode_top_bar")
            .frame(
                egui::Frame::new()
                    .fill(if self.dark_mode { OC_RAIL_DARK } else { Color32::from_rgb(241, 244, 249) })
                    .stroke(Stroke::new(
                        1.0,
                        if self.dark_mode { OC_BORDER_DARK } else { Color32::from_rgb(218, 224, 234) },
                    ))
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    // Logo badge: amber rounded square with a dark "F"
                    let (logo_rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
                    ui.painter().rect_filled(logo_rect, 7.0, AMBER_FURNACE);
                    ui.painter().text(
                        logo_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "F",
                        egui::FontId::proportional(17.0),
                        Color32::from_rgb(17, 24, 39),
                    );
                    ui.label(RichText::new("FerrumLab").strong().size(16.0).color(AMBER_FURNACE));
                    ui.label(RichText::new("/").weak());
                    ui.label(RichText::new(self.active_tab.title()).strong().size(14.5));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(if self.dark_mode { "☀" } else { "🌙" })
                            .on_hover_text("Toggle Dark / Light Theme")
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                            apply_theme(ctx, self.dark_mode);
                            self.save_state();
                        }

                        if ui.small_button("⌘ Ctrl+K").on_hover_text("Open Command Palette").clicked() {
                            self.show_cmd_palette = !self.show_cmd_palette;
                            self.cmd_query.clear();
                        }

                        let mcp_count = self.ext_state.all_active_tools().len();
                        let mcp_srvs = self.ext_state.connected_server_count();
                        if ui
                            .selectable_label(
                                self.active_tab == MainTab::ExtensionsHub,
                                RichText::new(format!("🔌 MCP: {mcp_srvs} ({mcp_count} tools)"))
                                    .small()
                                    .color(if mcp_count > 0 { EMERALD_OK } else { Color32::GRAY }),
                            )
                            .clicked()
                        {
                            self.ext_state.tab = ExtensionsTab::McpServers;
                            self.active_tab = MainTab::ExtensionsHub;
                        }

                        let active_skills = self.ai_state.skills.iter().filter(|s| s.enabled).count();
                        pill_badge(ui, &format!("🧩 {active_skills} Skills"), VIOLET_PHASE);

                        if let Some(prof) = self.ai_state.profiles.get(self.ai_state.active_profile_idx) {
                            pill_badge(ui, &format!("{} • {}", prof.name, prof.model), CYAN_ACCENT);
                        }
                    });
                });
            });

        // 2. Far-left vertical icon rail
        egui::SidePanel::left("opencode_icon_rail")
            .exact_width(68.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(if self.dark_mode { OC_RAIL_DARK } else { Color32::from_rgb(236, 240, 246) })
                    .stroke(Stroke::new(
                        1.0,
                        if self.dark_mode { OC_BORDER_DARK } else { Color32::from_rgb(218, 224, 234) },
                    ))
                    .inner_margin(Margin::symmetric(6, 10)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    for (tab, icon, short_lbl, tooltip) in MainTab::ALL {
                        let active = self.active_tab == tab;
                        let bg = if active {
                            Color32::from_rgba_unmultiplied(56, 189, 248, 30)
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if active { Stroke::new(1.0, CYAN_ACCENT) } else { Stroke::NONE };

                        let resp = egui::Frame::new()
                            .fill(bg)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(4, 6))
                            .show(ui, |ui| {
                                ui.set_width(50.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(RichText::new(icon).size(18.0));
                                    ui.label(RichText::new(short_lbl).size(9.5).color(if active {
                                        CYAN_ACCENT
                                    } else {
                                        Color32::from_rgb(148, 163, 184)
                                    }));
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_text(tooltip);

                        if resp.clicked() {
                            self.active_tab = tab;
                        }
                        ui.add_space(4.0);
                    }
                });
            });

        // 3. Central workspace
        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            MainTab::PhaseDiagrams => {
                if let PhaseAction::SendToAi(snippet) = show_phase_view(ui, &mut self.phase_state) {
                    self.route_to_ai(snippet);
                }
            }
            MainTab::TttCooling => {
                if let TttAction::SendToAi(snippet) = show_ttt_view(ui, &mut self.ttt_state) {
                    self.route_to_ai(snippet);
                }
            }
            MainTab::MicroAndCrystal => match show_visuals_view(ui, &mut self.visuals_state) {
                VisualsAction::SendToAi(snippet) => self.route_to_ai(snippet),
                VisualsAction::SyncFromPhaseTab => {
                    if self.phase_state.system == PhaseSystemId::FeC {
                        self.visuals_state.carbon_wt_pct = self.phase_state.comp.clamp(0.02, 1.50);
                    } else {
                        self.visuals_state.carbon_wt_pct = 0.45;
                    }
                }
                VisualsAction::None => {}
            },
            MainTab::HeatTracker => match show_heat_tracker_view(ui, &mut self.heat_state) {
                HeatTrackerAction::SendToAi(snippet) => self.route_to_ai(snippet),
                HeatTrackerAction::SaveRequested => self.save_state(),
                HeatTrackerAction::None => {}
            },
            MainTab::MaterialsLab => {
                if let LabAction::SendToAi(snippet) = show_mechanics_view(ui, &mut self.mechanics_state) {
                    self.route_to_ai(snippet);
                }
            }
            MainTab::ExamPractice => {
                if let QuizAction::SendToAi(snippet) = show_quiz_view(ui, &mut self.quiz_state) {
                    self.route_to_ai(snippet);
                }
            }
            MainTab::ExtensionsHub => {
                if let ExtensionsAction::SaveRequested =
                    show_extensions_view(ui, &mut self.ext_state, &mut self.ai_state.skills)
                {
                    self.ai_state.custom_instructions = self.ext_state.custom_instructions.clone();
                    self.save_state();
                }
            }
            MainTab::AlloyDesign => match show_alloy_design_view(ui, &mut self.alloy_state) {
                AlloyDesignAction::SaveRequested => self.save_state(),
                AlloyDesignAction::SendToAi(snippet) => self.route_to_ai(snippet),
                AlloyDesignAction::PredictAlloy(comp) => {
                    if let Some(profile) = self
                        .ai_state
                        .profiles
                        .get(self.ai_state.active_profile_idx)
                        .cloned()
                    {
                        let mcp_tools = self.ext_state.all_active_tools();
                        let mcp_servers = self.ext_state.mcp_servers.clone();
                        self.alloy_state
                            .start_prediction(comp, profile, mcp_servers, mcp_tools, ctx.clone());
                    }
                }
                AlloyDesignAction::None => {}
            },
            MainTab::AiTutor => {
                let full_ctx = self.build_full_lab_context();
                let mcp_tools = self.ext_state.all_active_tools();
                let mcp_servers = self.ext_state.mcp_servers.clone();
                match show_ai_view(ui, &mut self.ai_state, &full_ctx, &mcp_servers, &mcp_tools) {
                    AiViewAction::SaveRequested => self.save_state(),
                    AiViewAction::OpenExtensionsHub => self.active_tab = MainTab::ExtensionsHub,
                    AiViewAction::None => {}
                }
            }
        });

        // 4. Ctrl+K command palette
        if self.show_cmd_palette {
            let mut open = self.show_cmd_palette;
            egui::Window::new("Command Palette (Ctrl+K)")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 64.0))
                .fixed_size(Vec2::new(460.0, 340.0))
                .show(ctx, |ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.cmd_query)
                            .desired_width(f32::INFINITY)
                            .hint_text("Type to jump to view, switch AI model, open MCP/Skills…"),
                    );
                    resp.request_focus();
                    ui.separator();

                    let q = self.cmd_query.to_ascii_lowercase();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for (tab, icon, _, desc) in MainTab::ALL {
                            let label = format!("{icon} Go to {} — {desc}", tab.title());
                            if (q.is_empty() || label.to_ascii_lowercase().contains(&q))
                                && ui.selectable_label(self.active_tab == tab, label).clicked()
                            {
                                self.active_tab = tab;
                                self.show_cmd_palette = false;
                            }
                        }
                        ui.separator();
                        for (idx, p) in self.ai_state.profiles.iter().enumerate() {
                            let label = format!("⚡ Switch AI: {} ({})", p.name, p.model);
                            if (q.is_empty() || label.to_ascii_lowercase().contains(&q))
                                && ui
                                    .selectable_label(self.ai_state.active_profile_idx == idx, label)
                                    .clicked()
                            {
                                self.ai_state.active_profile_idx = idx;
                                self.show_cmd_palette = false;
                                self.dirty = true;
                            }
                        }
                        ui.separator();
                        if (q.is_empty() || "install skills".contains(&q))
                            && ui.selectable_label(false, "🧩 Open Skills Installer & Store").clicked()
                        {
                            self.ext_state.tab = ExtensionsTab::Skills;
                            self.active_tab = MainTab::ExtensionsHub;
                            self.show_cmd_palette = false;
                        }
                        if (q.is_empty() || "custom mcp server".contains(&q))
                            && ui.selectable_label(false, "🔌 Open Custom MCP Servers").clicked()
                        {
                            self.ext_state.tab = ExtensionsTab::McpServers;
                            self.active_tab = MainTab::ExtensionsHub;
                            self.show_cmd_palette = false;
                        }
                    });
                });
            if !open {
                self.show_cmd_palette = false;
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_state();
    }
}
