use crate::models::heat_treatment::{
    BatchStatus, HeatTreatmentBatch, ThermalStage, TreatmentProcess,
};
use crate::ui::theme::{
    card_frame, metric_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use chrono::Utc;
use egui::{Color32, RichText, Ui};
use egui_plot::{Legend, Line, MarkerShape, Plot, PlotPoints, Points};

pub struct HeatTrackerState {
    pub batches: Vec<HeatTreatmentBatch>,
    pub selected_idx: usize,
    pub export_notice: Option<String>,
}

impl HeatTrackerState {
    pub fn tick_timers(&mut self, dt_sec: f64, ctx: &egui::Context) {
        let mut any_running = false;
        for b in &mut self.batches {
            if b.timer_running {
                any_running = true;
                b.stage_elapsed_sec += dt_sec;
                if let Some(stage) = b.stages.get(b.active_stage_idx) {
                    let target_sec = stage.hold_minutes * 60.0;
                    if target_sec > 0.0 && b.stage_elapsed_sec >= target_sec {
                        if b.active_stage_idx + 1 < b.stages.len() {
                            b.active_stage_idx += 1;
                            b.stage_elapsed_sec = 0.0;
                        } else {
                            b.timer_running = false;
                            b.status = BatchStatus::Completed;
                        }
                    }
                } else {
                    b.timer_running = false;
                }
            }
        }
        if any_running {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

pub enum HeatTrackerAction {
    None,
    SendToAi(String),
    SaveRequested,
}

fn status_color(status: BatchStatus) -> Color32 {
    match status {
        BatchStatus::Planned => Color32::from_rgb(148, 163, 184),
        BatchStatus::InFurnace => AMBER_FURNACE,
        BatchStatus::Quenched => CYAN_ACCENT,
        BatchStatus::Tempering => VIOLET_PHASE,
        BatchStatus::Completed => EMERALD_OK,
    }
}

pub fn show_heat_tracker_view(ui: &mut Ui, state: &mut HeatTrackerState) -> HeatTrackerAction {
    let mut action = HeatTrackerAction::None;

    if state.batches.is_empty() {
        state.batches.push(new_template_batch(TreatmentProcess::QuenchAndTemper, 1));
        state.selected_idx = 0;
    }
    if state.selected_idx >= state.batches.len() {
        state.selected_idx = state.batches.len() - 1;
    }

    ui.horizontal_wrapped(|ui| {
        if ui.button("+ New Q&T Batch").clicked() {
            let n = state.batches.len() + 1;
            state.batches.push(new_template_batch(TreatmentProcess::QuenchAndTemper, n));
            state.selected_idx = state.batches.len() - 1;
            action = HeatTrackerAction::SaveRequested;
        }
        if ui.button("+ New Anneal").clicked() {
            let n = state.batches.len() + 1;
            state.batches.push(new_template_batch(TreatmentProcess::Annealing, n));
            state.selected_idx = state.batches.len() - 1;
            action = HeatTrackerAction::SaveRequested;
        }
        if ui.button("+ New Al Age-Harden").clicked() {
            let n = state.batches.len() + 1;
            state.batches.push(new_template_batch(TreatmentProcess::SolutionAndAging, n));
            state.selected_idx = state.batches.len() - 1;
            action = HeatTrackerAction::SaveRequested;
        }
        if ui.button("Export Log JSON").clicked() {
            if let Ok(json) = serde_json::to_string_pretty(&state.batches) {
                let path = "heat_treatment_export.json";
                match std::fs::write(path, json) {
                    Ok(_) => state.export_notice = Some(format!("Exported to {path}")),
                    Err(e) => state.export_notice = Some(format!("Export error: {e}")),
                }
            }
        }
        if let Some(msg) = &state.export_notice {
            ui.label(RichText::new(msg).small().color(EMERALD_OK));
        }
    });

    ui.add_space(4.0);

    ui.columns(3, |cols| {
        // Col 0: Batch List
        let list_ui = &mut cols[0];
        card_frame(list_ui).show(list_ui, |ui| {
            section_heading(ui, "Heat Treatment Batches");
            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                let mut delete_idx = None;
                for (idx, b) in state.batches.iter().enumerate() {
                    let selected = idx == state.selected_idx;
                    let frame = egui::Frame::new()
                        .fill(if selected {
                            Color32::from_rgba_unmultiplied(56, 189, 248, 35)
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(egui::Stroke::new(
                            1.0,
                            if selected {
                                CYAN_ACCENT
                            } else {
                                Color32::from_rgb(50, 62, 80)
                            },
                        ))
                        .corner_radius(6)
                        .inner_margin(8);

                    frame.show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(selected, RichText::new(&b.sample_code).strong())
                                .clicked()
                            {
                                state.selected_idx = idx;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if state.batches.len() > 1 && ui.small_button("✕").clicked() {
                                    delete_idx = Some(idx);
                                }
                                ui.label(
                                    RichText::new(b.status.label())
                                        .small()
                                        .color(status_color(b.status)),
                                );
                            });
                        });
                        ui.label(RichText::new(&b.alloy_grade).small());
                        ui.label(
                            RichText::new(format!(
                                "{}  •  Peak {:.0} °C  •  {:.0} min",
                                b.process.label(),
                                b.max_temp_c(),
                                b.total_duration_minutes()
                            ))
                            .small()
                            .weak(),
                        );
                        if b.timer_running {
                            ui.label(RichText::new("● Timer Running").small().color(AMBER_FURNACE));
                        }
                    });
                    ui.add_space(4.0);
                }
                if let Some(d) = delete_idx {
                    state.batches.remove(d);
                    if state.selected_idx >= state.batches.len() {
                        state.selected_idx = state.batches.len().saturating_sub(1);
                    }
                    action = HeatTrackerAction::SaveRequested;
                }
            });
        });

        // Col 1 & 2 merged look via 2 sub-cards in Col 1 and Plot+Timer in Col 2
        let batch = &mut state.batches[state.selected_idx];

        let editor_ui = &mut cols[1];
        card_frame(editor_ui).show(editor_ui, |ui| {
            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                section_heading(ui, "Sample & Metallurgy Parameters");
                egui::Grid::new("ht_meta_grid")
                    .num_columns(2)
                    .spacing([8.0, 5.0])
                    .show(ui, |ui| {
                        ui.label("Sample Code:");
                        ui.text_edit_singleline(&mut batch.sample_code);
                        ui.end_row();

                        ui.label("Alloy Grade:");
                        ui.text_edit_singleline(&mut batch.alloy_grade);
                        ui.end_row();

                        ui.label("Process:");
                        egui::ComboBox::from_id_salt("ht_process_cb")
                            .selected_text(batch.process.label())
                            .show_ui(ui, |ui| {
                                for p in TreatmentProcess::ALL {
                                    ui.selectable_value(&mut batch.process, p, p.label());
                                }
                            });
                        ui.end_row();

                        ui.label("Status:");
                        egui::ComboBox::from_id_salt("ht_status_cb")
                            .selected_text(batch.status.label())
                            .show_ui(ui, |ui| {
                                for s in BatchStatus::ALL {
                                    ui.selectable_value(&mut batch.status, s, s.label());
                                }
                            });
                        ui.end_row();

                        ui.label("Section (mm):");
                        ui.add(egui::DragValue::new(&mut batch.section_thickness_mm).speed(0.5).range(1.0..=500.0));
                        ui.end_row();

                        ui.label("Target HRC:");
                        ui.add(egui::DragValue::new(&mut batch.target_hardness_hrc).speed(0.5).range(5.0..=70.0));
                        ui.end_row();

                        ui.label("Measured HRC:");
                        ui.horizontal(|ui| {
                            let mut has_meas = batch.measured_hardness_hrc.is_some();
                            if ui.checkbox(&mut has_meas, "").changed() {
                                batch.measured_hardness_hrc = if has_meas {
                                    Some(batch.target_hardness_hrc)
                                } else {
                                    None
                                };
                            }
                            if let Some(val) = &mut batch.measured_hardness_hrc {
                                ui.add(egui::DragValue::new(val).speed(0.2).range(5.0..=70.0));
                            } else {
                                ui.label(RichText::new("Not tested yet").small().weak());
                            }
                        });
                        ui.end_row();

                        ui.label("Etchant:");
                        ui.text_edit_singleline(&mut batch.etchant);
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    section_heading(ui, "Thermal Stages");
                    if ui.small_button("+ Add Stage").clicked() {
                        batch.stages.push(ThermalStage {
                            name: format!("Stage {}", batch.stages.len() + 1),
                            target_temp_c: 400.0,
                            ramp_rate_c_min: 10.0,
                            hold_minutes: 30.0,
                            medium_or_atmosphere: "Air".to_string(),
                        });
                    }
                });

                let mut remove_stage = None;
                let stage_count = batch.stages.len();
                for (s_idx, st) in batch.stages.iter_mut().enumerate() {
                    let is_active = s_idx == batch.active_stage_idx;
                    egui::Frame::new()
                        .fill(if is_active {
                            Color32::from_rgba_unmultiplied(245, 158, 11, 22)
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 6)
                        })
                        .corner_radius(5)
                        .inner_margin(6)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(format!("#{}", s_idx + 1)).strong().color(AMBER_FURNACE));
                                ui.add(egui::TextEdit::singleline(&mut st.name).desired_width(120.0));
                                if stage_count > 1 && ui.small_button("✕").clicked() {
                                    remove_stage = Some(s_idx);
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label("T(°C):");
                                ui.add(egui::DragValue::new(&mut st.target_temp_c).speed(2.0).range(20.0..=1400.0));
                                ui.label("Ramp(°C/m):");
                                ui.add(egui::DragValue::new(&mut st.ramp_rate_c_min).speed(1.0).range(0.5..=2000.0));
                                ui.label("Hold(min):");
                                ui.add(egui::DragValue::new(&mut st.hold_minutes).speed(1.0).range(0.0..=2880.0));
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Medium:").small().weak());
                                ui.add(egui::TextEdit::singleline(&mut st.medium_or_atmosphere).desired_width(180.0));
                            });
                        });
                    ui.add_space(3.0);
                }
                if let Some(ri) = remove_stage {
                    batch.stages.remove(ri);
                    if batch.active_stage_idx >= batch.stages.len() {
                        batch.active_stage_idx = batch.stages.len().saturating_sub(1);
                    }
                }

                ui.add_space(4.0);
                ui.label(RichText::new("Expected Microstructure:").small().strong());
                ui.text_edit_singleline(&mut batch.expected_microstructure);
                ui.label(RichText::new("Lab Observations / Notes:").small().strong());
                ui.add(egui::TextEdit::multiline(&mut batch.lab_notes).desired_rows(3).desired_width(f32::INFINITY));
            });
        });

        // Col 2: Thermal Profile Plot + Live Timer + AI Analysis
        let right_ui = &mut cols[2];
        card_frame(right_ui).show(right_ui, |ui| {
            section_heading(ui, "Furnace Time–Temperature Profile");
            let pts = batch.profile_points();
            let total_min = batch.total_duration_minutes();

            ui.horizontal_wrapped(|ui| {
                metric_badge(ui, "Total Cycle", &format!("{total_min:.1} min"), CYAN_ACCENT);
                ui.add_space(10.0);
                metric_badge(ui, "Peak Temp", &format!("{:.0} °C", batch.max_temp_c()), AMBER_FURNACE);
                ui.add_space(10.0);
                let hrc_text = match batch.measured_hardness_hrc {
                    Some(m) => format!("{m:.1} / {:.1}", batch.target_hardness_hrc),
                    None => format!("Target {:.1}", batch.target_hardness_hrc),
                };
                metric_badge(ui, "Hardness (HRC)", &hrc_text, EMERALD_OK);
            });

            ui.add_space(4.0);
            Plot::new("ht_profile_plot")
                .height(250.0)
                .x_axis_label("Cumulative Time (minutes)")
                .y_axis_label("Temperature (°C)")
                .include_y(0.0)
                .include_y((batch.max_temp_c() + 80.0).max(300.0))
                .legend(Legend::default())
                .show(ui, |plot_ui| {
                    plot_ui.line(
                        Line::new(PlotPoints::from(pts.clone()))
                            .name("Thermal Cycle")
                            .color(AMBER_FURNACE)
                            .width(2.6),
                    );
                    plot_ui.points(
                        Points::new(PlotPoints::from(pts))
                            .name("Stage Waypoints")
                            .radius(4.0)
                            .shape(MarkerShape::Circle)
                            .color(CYAN_ACCENT),
                    );
                });

            ui.add_space(8.0);
            section_heading(ui, "Live Stage Timer");
            if let Some(active_stage) = batch.stages.get(batch.active_stage_idx) {
                let target_sec = (active_stage.hold_minutes * 60.0).max(1.0);
                let frac = (batch.stage_elapsed_sec / target_sec).clamp(0.0, 1.0) as f32;
                let elapsed_min = batch.stage_elapsed_sec / 60.0;

                ui.label(format!(
                    "Stage #{}/{}: {} ({:.0} °C, {:.1} / {:.1} min)",
                    batch.active_stage_idx + 1,
                    batch.stages.len(),
                    active_stage.name,
                    active_stage.target_temp_c,
                    elapsed_min,
                    active_stage.hold_minutes
                ));
                ui.add(egui::ProgressBar::new(frac).show_percentage());

                ui.horizontal_wrapped(|ui| {
                    let toggle_lbl = if batch.timer_running { "⏸ Pause" } else { "▶ Start Soak Timer" };
                    if ui.button(toggle_lbl).clicked() {
                        batch.timer_running = !batch.timer_running;
                        if batch.timer_running && batch.status == BatchStatus::Planned {
                            batch.status = BatchStatus::InFurnace;
                        }
                    }
                    if ui.button("⏭ Next Stage").clicked() {
                        if batch.active_stage_idx + 1 < batch.stages.len() {
                            batch.active_stage_idx += 1;
                            batch.stage_elapsed_sec = 0.0;
                        }
                    }
                    if ui.button("↺ Reset").clicked() {
                        batch.timer_running = false;
                        batch.stage_elapsed_sec = 0.0;
                    }
                });
            } else {
                ui.label(RichText::new("No stages defined.").color(CORAL_ALERT));
            }

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Save Changes").clicked() {
                    action = HeatTrackerAction::SaveRequested;
                }
                if ui.button("Analyze Schedule with AI").clicked() {
                    action = HeatTrackerAction::SendToAi(format_batch_context(batch));
                }
            });
        });
    });

    action
}

pub fn format_batch_context(b: &HeatTreatmentBatch) -> String {
    let mut s = format!(
        "Heat Treatment Batch: {} ({})\nAlloy: {}\nProcess: {}\nStatus: {}\nSection Thickness: {:.1} mm\nTarget Hardness: {:.1} HRC (Measured: {})\nExpected Microstructure: {}\nStages:",
        b.sample_code,
        b.id,
        b.alloy_grade,
        b.process.label(),
        b.status.label(),
        b.section_thickness_mm,
        b.target_hardness_hrc,
        b.measured_hardness_hrc.map(|v| format!("{v:.1} HRC")).unwrap_or_else(|| "Pending".to_string()),
        b.expected_microstructure
    );
    for (i, st) in b.stages.iter().enumerate() {
        s.push_str(&format!(
            "\n  {}. {} -> {:.0} °C @ {:.1} °C/min, hold {:.0} min ({})",
            i + 1,
            st.name,
            st.target_temp_c,
            st.ramp_rate_c_min,
            st.hold_minutes,
            st.medium_or_atmosphere
        ));
    }
    if !b.lab_notes.trim().is_empty() {
        s.push_str(&format!("\nNotes: {}", b.lab_notes));
    }
    s
}

fn new_template_batch(process: TreatmentProcess, index: usize) -> HeatTreatmentBatch {
    let stages = match process {
        TreatmentProcess::Annealing => vec![
            ThermalStage {
                name: "Austenitize".to_string(),
                target_temp_c: 850.0,
                ramp_rate_c_min: 10.0,
                hold_minutes: 45.0,
                medium_or_atmosphere: "Furnace Air".to_string(),
            },
            ThermalStage {
                name: "Slow Furnace Cool".to_string(),
                target_temp_c: 300.0,
                ramp_rate_c_min: 1.5,
                hold_minutes: 10.0,
                medium_or_atmosphere: "Closed Furnace".to_string(),
            },
        ],
        TreatmentProcess::SolutionAndAging => vec![
            ThermalStage {
                name: "Solutionize".to_string(),
                target_temp_c: 530.0,
                ramp_rate_c_min: 15.0,
                hold_minutes: 40.0,
                medium_or_atmosphere: "Air".to_string(),
            },
            ThermalStage {
                name: "Water Quench".to_string(),
                target_temp_c: 25.0,
                ramp_rate_c_min: 1200.0,
                hold_minutes: 2.0,
                medium_or_atmosphere: "Cold Water".to_string(),
            },
            ThermalStage {
                name: "Artificial Age".to_string(),
                target_temp_c: 175.0,
                ramp_rate_c_min: 8.0,
                hold_minutes: 360.0,
                medium_or_atmosphere: "Aging Oven".to_string(),
            },
        ],
        _ => vec![
            ThermalStage {
                name: "Austenitize".to_string(),
                target_temp_c: 845.0,
                ramp_rate_c_min: 12.0,
                hold_minutes: 30.0,
                medium_or_atmosphere: "Neutral Atmosphere".to_string(),
            },
            ThermalStage {
                name: "Quench".to_string(),
                target_temp_c: 50.0,
                ramp_rate_c_min: 800.0,
                hold_minutes: 3.0,
                medium_or_atmosphere: "Agitated Oil".to_string(),
            },
            ThermalStage {
                name: "Temper".to_string(),
                target_temp_c: 400.0,
                ramp_rate_c_min: 10.0,
                hold_minutes: 60.0,
                medium_or_atmosphere: "Still Air".to_string(),
            },
        ],
    };

    HeatTreatmentBatch {
        id: format!("HT-{:03}", index),
        sample_code: format!("SAMPLE-{:03}", index),
        alloy_grade: if process == TreatmentProcess::SolutionAndAging {
            "AA 6061 Aluminum".to_string()
        } else {
            "AISI 4140 Steel".to_string()
        },
        process,
        status: BatchStatus::Planned,
        section_thickness_mm: 16.0,
        stages,
        target_hardness_hrc: 42.0,
        measured_hardness_hrc: None,
        etchant: if process == TreatmentProcess::SolutionAndAging {
            "Keller's Reagent".to_string()
        } else {
            "2% Nital".to_string()
        },
        expected_microstructure: "To be verified via optical metallography".to_string(),
        lab_notes: String::new(),
        created_at: Utc::now(),
        active_stage_idx: 0,
        stage_elapsed_sec: 0.0,
        timer_running: false,
    }
}
