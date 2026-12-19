use crate::models::ai::{
    send_chat_async, AiProfile, AiWorkerEvent, ChatMessage, ChatRole, StudyStyle,
    ALLOY_PREDICTION_SYSTEM_PROMPT,
};
use crate::models::alloy_design::{default_presets, AlloyComposition};
use crate::models::mcp::{McpServerConfig, McpToolDef};
use crate::ui::ai_view::render_markdown;
use crate::ui::theme::{
    card_frame, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
};
use egui::{RichText, Ui};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

#[derive(Debug, Default)]
pub struct AlloyDesignState {
    pub compositions: Vec<AlloyComposition>,
    pub active_idx: usize,
    pub editing: AlloyComposition,
    pub prediction_text: String,
    pub prediction_time: Option<String>,
    pub is_predicting: bool,
    pub prediction_error: Option<String>,
    pub importing: bool,
    pub import_json: String,
    pub notice: Option<String>,
    alloy_tx: Option<mpsc::Sender<AiWorkerEvent>>,
    alloy_rx: Option<mpsc::Receiver<AiWorkerEvent>>,
    alloy_cancel: Arc<AtomicBool>,
}

impl AlloyDesignState {
    pub fn new() -> Self {
        let compositions = default_presets();
        let editing = compositions.first().cloned().unwrap_or_default();
        let (tx, rx) = mpsc::channel();
        Self {
            compositions,
            active_idx: 0,
            editing,
            prediction_text: String::new(),
            prediction_time: None,
            is_predicting: false,
            prediction_error: None,
            importing: false,
            import_json: String::new(),
            notice: None,
            alloy_tx: Some(tx),
            alloy_rx: Some(rx),
            alloy_cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Merge compositions loaded from `ferrum_lab_state.json` into the built-in presets.
    pub fn load_persisted(&mut self, saved: Vec<AlloyComposition>, editing: Option<AlloyComposition>) {
        for c in saved {
            self.upsert(c);
        }
        if let Some(e) = editing {
            self.editing = e;
        }
    }

    pub fn persisted_compositions(&self) -> Vec<AlloyComposition> {
        self.compositions.clone()
    }

    fn upsert(&mut self, comp: AlloyComposition) {
        if let Some(pos) = self.compositions.iter().position(|c| c.name == comp.name) {
            self.compositions[pos] = comp;
            self.active_idx = pos;
        } else {
            self.compositions.push(comp);
            self.active_idx = self.compositions.len() - 1;
        }
    }

    /// Save the composition currently being edited into the list (persisted by the app).
    pub fn save_editing(&mut self) {
        let mut comp = self.editing.clone();
        if comp.created_at.is_none() {
            comp.created_at = Some(chrono::Utc::now().to_rfc3339());
        }
        self.upsert(comp);
        self.notice = Some(format!("Saved '{}' to FerrumLab state.", self.editing.name));
    }

    pub fn active(&self) -> Option<&AlloyComposition> {
        self.compositions
            .get(self.active_idx.min(self.compositions.len().saturating_sub(1)))
    }

    pub fn add_ingredient(&mut self, symbol: &str) {
        if self.editing.has_element(symbol) {
            return;
        }
        let default_wt = match symbol.to_ascii_uppercase().as_str() {
            "FE" => 70.0,
            "AL" | "TI" | "CU" => 85.0,
            _ => 5.0,
        };
        self.editing.set_element(symbol, default_wt);
    }

    pub fn remove_ingredient(&mut self, symbol: &str) {
        self.editing.remove_element(symbol);
    }

    pub fn stop_prediction(&mut self) {
        self.alloy_cancel.store(true, Ordering::Relaxed);
    }

    fn ensure_channel(&mut self) {
        if self.alloy_tx.is_none() || self.alloy_rx.is_none() {
            let (tx, rx) = mpsc::channel();
            self.alloy_tx = Some(tx);
            self.alloy_rx = Some(rx);
        }
    }

    pub fn start_prediction(
        &mut self,
        composition: AlloyComposition,
        profile: AiProfile,
        mcp_servers: Vec<McpServerConfig>,
        mcp_tools: Vec<McpToolDef>,
        ctx: egui::Context,
    ) {
        if self.is_predicting {
            return;
        }
        self.ensure_channel();
        self.prediction_text = String::new();
        self.prediction_error = None;
        self.is_predicting = true;
        // a fresh flag per run so an old "stop" can never cancel a new prediction
        self.alloy_cancel = Arc::new(AtomicBool::new(false));

        let mut p = profile;
        p.system_prompt = ALLOY_PREDICTION_SYSTEM_PROMPT.to_string();
        let session_id = format!(
            "alloy-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        );
        let history = vec![ChatMessage {
            role: ChatRole::User,
            content: format!(
                "Alloy name: {}\n\nComposition:\n{}",
                composition.name,
                composition.to_summary()
            ),
            timestamp: chrono::Utc::now(),
            model_used: None,
            tool_logs: Vec::new(),
        }];

        // Clone (not take) the sender so every later prediction works too.
        let tx = self.alloy_tx.as_ref().expect("alloy tx").clone();

        // send_chat_async spawns its own worker thread.
        send_chat_async(
            session_id,
            p,
            StudyStyle::StepByStepTutor,
            Vec::new(),
            String::new(),
            history,
            None,
            mcp_servers,
            mcp_tools,
            self.alloy_cancel.clone(),
            tx,
            ctx,
            true,
        );
    }

    pub fn poll_alloy_events(&mut self) -> bool {
        let mut changed = false;
        let Some(rx) = self.alloy_rx.as_ref() else { return false };
        while let Ok(ev) = rx.try_recv() {
            match ev {
                AiWorkerEvent::AlloyDelta { text } => {
                    self.prediction_text.push_str(&text);
                    changed = true;
                }
                AiWorkerEvent::AlloyDone => {
                    self.is_predicting = false;
                    self.prediction_time = Some(chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string());
                    changed = true;
                }
                AiWorkerEvent::AlloyCancelled => {
                    self.is_predicting = false;
                    self.prediction_text.push_str("\n\n[Prediction stopped by user.]");
                    changed = true;
                }
                AiWorkerEvent::AlloyError { err } => {
                    self.is_predicting = false;
                    self.prediction_error = Some(err);
                    changed = true;
                }
                _ => {}
            }
        }
        changed
    }

    fn chat_snippet(&self) -> String {
        let mut s = format!(
            "Critique this alloy design.\n\nAlloy: {}\nComposition:\n{}\n",
            self.editing.name,
            self.editing.to_summary()
        );
        if !self.prediction_text.trim().is_empty() {
            s.push_str("\nAI property prediction to critique:\n");
            s.push_str(&self.prediction_text);
        }
        s
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum AlloyDesignAction {
    None,
    SaveRequested,
    PredictAlloy(AlloyComposition),
    SendToAi(String),
}

pub fn show_alloy_design_view(ui: &mut Ui, state: &mut AlloyDesignState) -> AlloyDesignAction {
    let mut action = AlloyDesignAction::None;
    let ctx = ui.ctx().clone();

    ui.horizontal_wrapped(|ui| {
        section_heading(ui, "Alloy Designer — AI Property Predictor");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("📄 Import JSON").clicked() {
                state.importing = true;
                state.import_json = String::new();
            }
            if ui.small_button("📤 Export JSON").clicked() {
                if let Ok(json) = state.editing.to_json_pretty() {
                    let fname = format!(
                        "alloy_{}.json",
                        state
                            .editing
                            .name
                            .chars()
                            .map(|c| if c.is_alphanumeric() { c } else { '_' })
                            .collect::<String>()
                    );
                    match std::fs::write(&fname, json) {
                        Ok(_) => state.notice = Some(format!("Exported to {fname}")),
                        Err(e) => state.prediction_error = Some(format!("Export failed: {e}")),
                    }
                }
            }
            if ui.small_button("📋 Copy JSON").clicked() {
                if let Ok(json) = state.editing.to_json_pretty() {
                    ui.ctx().copy_text(json);
                    state.notice = Some("Alloy JSON copied to clipboard.".to_string());
                }
            }
            if ui.small_button("💾 Save to FerrumLab state").clicked() {
                state.save_editing();
                action = AlloyDesignAction::SaveRequested;
            }
            if ui.small_button("✕ Clear").clicked() {
                state.editing = AlloyComposition::default();
                state.prediction_text = String::new();
                state.prediction_error = None;
                state.prediction_time = None;
            }
            if state.is_predicting
                && ui
                    .button(RichText::new("⏹ Stop Prediction").color(CORAL_ALERT).strong())
                    .clicked()
            {
                state.stop_prediction();
            }
        });
    });
    ui.add_space(4.0);

    if let Some(n) = &state.notice {
        ui.label(RichText::new(n).small().color(EMERALD_OK));
    }

    // Import dialog
    if state.importing {
        let mut open = true;
        let mut close = false;
        let mut json = std::mem::take(&mut state.import_json);
        egui::Window::new("Import Alloy from JSON")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(&ctx, |ui| {
                ui.label("Paste alloy JSON:");
                ui.add(
                    egui::TextEdit::multiline(&mut json)
                        .desired_rows(10)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                if let Some(e) = &state.prediction_error {
                    ui.label(RichText::new(e).small().color(CORAL_ALERT));
                }
                ui.horizontal(|ui| {
                    if ui.button("Import").clicked() {
                        match AlloyComposition::from_json(&json) {
                            Ok(comp) => {
                                state.editing = comp;
                                state.prediction_text = String::new();
                                state.prediction_error = None;
                                action = AlloyDesignAction::SaveRequested;
                                close = true;
                            }
                            Err(e) => state.prediction_error = Some(format!("Invalid JSON: {e}")),
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });
        if close || !open {
            state.importing = false;
            state.import_json = String::new();
        } else {
            state.import_json = json;
        }
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.columns(2, |cols| {
            let (ls, rs) = cols.split_at_mut(1);
            let left = &mut ls[0];
            let right = &mut rs[0];

            // ---- Left: composition builder ----
            card_frame(left).show(left, |ui| {
                section_heading(ui, "Composition");
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Alloy name:").strong().small());
                    ui.text_edit_singleline(&mut state.editing.name);
                });
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Add element:").strong().small());
                    egui::ComboBox::from_id_salt("alloy_element_cb")
                        .selected_text("Select element…")
                        .show_ui(ui, |ui| {
                            for sym in [
                                "Fe", "C", "Cr", "Ni", "Mn", "Mo", "Si", "Al", "Cu", "Ti", "V", "W",
                                "Co", "N", "B", "Nb", "Mg",
                            ] {
                                if ui.selectable_label(false, sym).clicked() {
                                    state.add_ingredient(sym);
                                }
                            }
                        });
                    if ui.small_button("Balance to 100%").clicked() {
                        // put the remainder into the largest element
                        let total = state.editing.total_wt();
                        if let Some(big) = state
                            .editing
                            .ingredients
                            .iter_mut()
                            .max_by(|a, b| a.weight_pct.total_cmp(&b.weight_pct))
                        {
                            big.weight_pct = (big.weight_pct + (100.0 - total)).max(0.01);
                        }
                    }
                });

                ui.add_space(4.0);
                let total = state.editing.total_wt();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Total:").strong());
                    ui.label(
                        RichText::new(format!("{total:.2} wt%"))
                            .color(if (total - 100.0).abs() > 1.0 { CORAL_ALERT } else { EMERALD_OK })
                            .strong(),
                    );
                });

                ui.add_space(6.0);
                egui::Grid::new("alloy_ingredients_grid")
                    .num_columns(3)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Element").strong());
                        ui.label(RichText::new("wt%").strong());
                        ui.label("");
                        ui.end_row();
                        let mut del_symbol: Option<String> = None;
                        for ing in state.editing.ingredients.iter_mut() {
                            ui.label(RichText::new(&ing.symbol).strong().color(CYAN_ACCENT));
                            ui.add(
                                egui::DragValue::new(&mut ing.weight_pct)
                                    .speed(0.05)
                                    .range(0.0..=100.0)
                                    .max_decimals(3)
                                    .suffix(" %"),
                            );
                            if ui.small_button("🗑").clicked() {
                                del_symbol = Some(ing.symbol.clone());
                            }
                            ui.end_row();
                        }
                        if let Some(sym) = del_symbol {
                            state.remove_ingredient(&sym);
                        }
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Notes:").strong().small());
                    ui.text_edit_singleline(&mut state.editing.notes);
                });

                ui.add_space(8.0);
                section_heading(ui, "Presets & Saved Alloys");
                let names: Vec<(usize, String)> = state
                    .compositions
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (i, c.name.clone()))
                    .collect();
                ui.horizontal_wrapped(|ui| {
                    for (i, name) in names {
                        if ui.small_button(&name).clicked() {
                            state.editing = state.compositions[i].clone();
                            state.active_idx = i;
                            state.prediction_text = String::new();
                            state.prediction_error = None;
                        }
                    }
                });
            });

            // ---- Right: prediction results ----
            card_frame(right).show(right, |ui| {
                section_heading(ui, "AI Prediction");
                let total = state.editing.total_wt();
                if state.editing.ingredients.is_empty() {
                    ui.label(RichText::new("Add elements and click 'Ask AI to Predict'.").weak().italics());
                } else if (total - 100.0).abs() > 1.0 {
                    ui.label(
                        RichText::new(format!("Weights sum to {total:.1}%, not 100%. Use 'Balance to 100%' or the AI will normalize."))
                            .small()
                            .color(AMBER_FURNACE),
                    );
                }

                if let Some(t) = state.prediction_time.as_ref() {
                    ui.label(RichText::new(format!("Last prediction: {t}")).small().weak());
                }
                if let Some(e) = &state.prediction_error {
                    ui.label(RichText::new(e).small().color(CORAL_ALERT));
                }

                ui.add_space(6.0);
                if !state.prediction_text.is_empty() {
                    egui::ScrollArea::vertical()
                        .id_salt("alloy_pred_scroll")
                        .max_height(460.0)
                        .show(ui, |inner| {
                            let mut txt = state.prediction_text.clone();
                            if state.is_predicting {
                                txt.push_str(" ▍");
                            }
                            render_markdown(inner, &txt, inner.visuals().dark_mode);
                        });
                } else if !state.is_predicting {
                    ui.label(RichText::new("No prediction yet. Click below to ask AI.").weak().italics());
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if state.is_predicting {
                        ui.label(RichText::new("Streaming from AI…").weak().italics());
                    } else {
                        if ui
                            .add_enabled(
                                !state.editing.ingredients.is_empty(),
                                egui::Button::new(
                                    RichText::new("🤖 Ask AI to Predict Properties").strong().color(CYAN_ACCENT),
                                ),
                            )
                            .clicked()
                        {
                            action = AlloyDesignAction::PredictAlloy(state.editing.clone());
                        }
                        if ui
                            .add_enabled(
                                !state.editing.ingredients.is_empty(),
                                egui::Button::new("💬 Send to AI Chat"),
                            )
                            .on_hover_text("Open the AI chat with this alloy (and prediction) ready to critique")
                            .clicked()
                        {
                            action = AlloyDesignAction::SendToAi(state.chat_snippet());
                        }
                    }
                });
            });
        });
    });

    action
}
