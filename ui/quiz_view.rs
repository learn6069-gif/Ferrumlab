use crate::models::quiz::{generate_problem, QuizProblem, QuizTopic};
use crate::ui::theme::{
    card_frame, metric_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use chrono::Utc;
use egui::{RichText, Ui};

pub struct QuizState {
    pub topic: QuizTopic,
    pub seed: u64,
    pub current: QuizProblem,
    pub user_answer: String,
    pub hints_revealed: usize,
    pub show_solution: bool,
    pub feedback: Option<(bool, String)>,
    pub attempted: u32,
    pub correct: u32,
    pub streak: u32,
}

impl Default for QuizState {
    fn default() -> Self {
        let mut seed = (Utc::now().timestamp_millis().unsigned_abs()).max(12345);
        let current = generate_problem(QuizTopic::All, &mut seed);
        Self {
            topic: QuizTopic::All,
            seed,
            current,
            user_answer: String::new(),
            hints_revealed: 0,
            show_solution: false,
            feedback: None,
            attempted: 0,
            correct: 0,
            streak: 0,
        }
    }
}

impl QuizState {
    pub fn next_problem(&mut self) {
        self.current = generate_problem(self.topic, &mut self.seed);
        self.user_answer.clear();
        self.hints_revealed = 0;
        self.show_solution = false;
        self.feedback = None;
    }
}

pub enum QuizAction {
    None,
    SendToAi(String),
}

pub fn show_quiz_view(ui: &mut Ui, state: &mut QuizState) -> QuizAction {
    let mut action = QuizAction::None;

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Exam Topic:").strong());
        for t in QuizTopic::ALL {
            if ui.selectable_label(state.topic == t, t.label()).clicked() {
                state.topic = t;
                state.next_problem();
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("🎲 New Problem").clicked() {
                state.next_problem();
            }
        });
    });

    ui.add_space(6.0);

    ui.columns(2, |cols| {
        let left_ui = &mut cols[0];
        card_frame(left_ui).show(left_ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, &state.current.title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(state.current.topic.label()).small().weak());
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new(&state.current.prompt).size(14.5));
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Your Answer:").strong());
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut state.user_answer)
                        .desired_width(140.0)
                        .hint_text("Enter number..."),
                );
                ui.label(RichText::new(&state.current.unit).strong().color(AMBER_FURNACE));
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if ui.button("Check Answer").clicked() || enter {
                    if let Ok(val) = state.user_answer.trim().parse::<f64>() {
                        state.attempted += 1;
                        let err_pct = ((val - state.current.expected_value).abs()
                            / state.current.expected_value.abs().max(1e-9))
                            * 100.0;
                        if err_pct <= state.current.tolerance_pct {
                            state.correct += 1;
                            state.streak += 1;
                            state.feedback = Some((
                                true,
                                format!(
                                    "Correct! Exact = {:.3} {} (within ±{:.1}% tolerance, your error {:.2}%).",
                                    state.current.expected_value,
                                    state.current.unit,
                                    state.current.tolerance_pct,
                                    err_pct
                                ),
                            ));
                            state.show_solution = true;
                        } else {
                            state.streak = 0;
                            state.feedback = Some((
                                false,
                                format!(
                                    "Not quite ({:.3} vs expected {:.3} {}, off by {:.1}%). Reveal a hint or check your units!",
                                    val, state.current.expected_value, state.current.unit, err_pct
                                ),
                            ));
                        }
                    } else {
                        state.feedback = Some((
                            false,
                            "Please enter a valid numeric value (e.g., 42.5).".to_string(),
                        ));
                    }
                }
            });

            if let Some((ok, msg)) = &state.feedback {
                ui.add_space(6.0);
                ui.label(RichText::new(msg).strong().color(if *ok { EMERALD_OK } else { CORAL_ALERT }));
            }

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if state.hints_revealed < 3 && ui.button(format!("Show Hint ({}/3)", state.hints_revealed + 1)).clicked() {
                    state.hints_revealed += 1;
                }
                if ui.button(if state.show_solution { "Hide Worked Solution" } else { "Reveal Worked Solution" }).clicked() {
                    state.show_solution = !state.show_solution;
                }
                if ui.button("Ask AI Tutor to Walk Me Through This").clicked() {
                    action = QuizAction::SendToAi(format!(
                        "Help me solve this metallurgy exam problem step-by-step:\n\n{}\n\nMy current attempt: '{}'. Please explain the physical concept and watch out for unit traps.",
                        state.current.prompt,
                        if state.user_answer.trim().is_empty() { "No attempt yet" } else { state.user_answer.trim() }
                    ));
                }
            });
        });

        let right_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(right_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Study Progress");
                let acc = if state.attempted == 0 {
                    0.0
                } else {
                    (state.correct as f64 / state.attempted as f64) * 100.0
                };
                ui.horizontal_wrapped(|ui| {
                    metric_badge(ui, "Solved", &format!("{}/{}", state.correct, state.attempted), CYAN_ACCENT);
                    ui.add_space(16.0);
                    metric_badge(ui, "Accuracy", &format!("{acc:.0}%"), EMERALD_OK);
                    ui.add_space(16.0);
                    metric_badge(ui, "Streak", &format!("🔥 {}", state.streak), AMBER_FURNACE);
                });
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Progressive Hints");
                if state.hints_revealed == 0 {
                    ui.label(RichText::new("Try solving first! Click 'Show Hint' if you get stuck.").weak());
                } else {
                    for i in 0..state.hints_revealed {
                        ui.label(
                            RichText::new(format!("Hint {}: {}", i + 1, state.current.hints[i]))
                                .color(VIOLET_PHASE),
                        );
                        ui.add_space(3.0);
                    }
                }
            });

            if state.show_solution {
                ui.add_space(6.0);
                card_frame(ui).show(ui, |ui| {
                    section_heading(ui, "Full Worked Solution");
                    ui.label(&state.current.worked_solution);
                });
            }
        });
    });

    action
}
