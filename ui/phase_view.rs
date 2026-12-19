use crate::models::phase::{
    curves, evaluate_point, invariants, labels, x_axis_label, x_bounds, y_bounds, PhaseEvaluation,
    PhaseSystemId,
};
use crate::ui::theme::{card_frame, metric_badge, section_heading, AMBER_FURNACE, CYAN_ACCENT, EMERALD_OK, VIOLET_PHASE};
use egui::{Color32, RichText, Ui};
use egui_plot::{Legend, Line, MarkerShape, Plot, PlotPoint, PlotPoints, Points, Text};

pub struct PhaseDiagramState {
    pub system: PhaseSystemId,
    pub comp: f64,
    pub temp: f64,
    pub show_labels: bool,
    pub show_invariants: bool,
}

impl Default for PhaseDiagramState {
    fn default() -> Self {
        Self {
            system: PhaseSystemId::FeC,
            comp: 0.45,
            temp: 680.0,
            show_labels: true,
            show_invariants: true,
        }
    }
}

pub enum PhaseAction {
    None,
    SendToAi(String),
}

pub fn show_phase_view(ui: &mut Ui, state: &mut PhaseDiagramState) -> PhaseAction {
    let mut action = PhaseAction::None;

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Binary System:").strong());
        for sys in PhaseSystemId::ALL {
            if ui
                .selectable_label(state.system == sys, sys.short_name())
                .clicked()
            {
                state.system = sys;
                match sys {
                    PhaseSystemId::FeC => {
                        state.comp = 0.45;
                        state.temp = 680.0;
                    }
                    PhaseSystemId::CuNi => {
                        state.comp = 45.0;
                        state.temp = 1265.0;
                    }
                    PhaseSystemId::AlSi => {
                        state.comp = 7.0;
                        state.temp = 595.0;
                    }
                    PhaseSystemId::PbSn => {
                        state.comp = 40.0;
                        state.temp = 210.0;
                    }
                }
            }
        }
        ui.separator();
        ui.checkbox(&mut state.show_labels, "Phase Labels");
        ui.checkbox(&mut state.show_invariants, "Invariant Points");
    });

    ui.add_space(4.0);
    let eval = evaluate_point(state.system, state.comp, state.temp);

    ui.columns(2, |cols| {
        // Left: Interactive Plot
        let plot_ui = &mut cols[0];
        card_frame(plot_ui).show(plot_ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, state.system.title());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Click anywhere on diagram to evaluate Lever Rule").small().weak());
                });
            });

            let (xmin, xmax) = x_bounds(state.system);
            let (ymin, ymax) = y_bounds(state.system);

            let plot = Plot::new("binary_phase_plot")
                .height(470.0)
                .x_axis_label(x_axis_label(state.system))
                .y_axis_label("Temperature (°C)")
                .include_x(xmin)
                .include_x(xmax)
                .include_y(ymin)
                .include_y(ymax)
                .legend(Legend::default());

            let resp = plot.show(ui, |plot_ui| {
                for c in curves(state.system) {
                    let pts: PlotPoints = c.points.iter().copied().collect();
                    let mut line = Line::new(pts)
                        .name(c.name)
                        .width(if c.dashed { 1.5 } else { 2.4 })
                        .color(if c.name.contains("Liquidus") {
                            AMBER_FURNACE
                        } else if c.dashed {
                            Color32::from_rgb(148, 163, 184)
                        } else {
                            CYAN_ACCENT
                        });
                    if c.dashed {
                        line = line.style(egui_plot::LineStyle::dashed_dense());
                    }
                    plot_ui.line(line);
                }

                if state.show_labels {
                    for lbl in labels(state.system) {
                        plot_ui.text(
                            Text::new(
                                PlotPoint::new(lbl.comp, lbl.temp),
                                RichText::new(lbl.text).size(11.0).color(Color32::from_rgb(185, 200, 220)),
                            )
                            .anchor(egui::Align2::CENTER_CENTER),
                        );
                    }
                }

                if state.show_invariants {
                    for inv in invariants(state.system) {
                        plot_ui.points(
                            Points::new(vec![[inv.comp, inv.temp]])
                                .name(inv.name)
                                .radius(5.0)
                                .shape(MarkerShape::Diamond)
                                .color(VIOLET_PHASE),
                        );
                    }
                }

                // Tie line if two-phase
                if let Some((p_left, p_right)) = eval.tie_line {
                    plot_ui.line(
                        Line::new(vec![p_left, p_right])
                            .name("Tie Line")
                            .width(2.5)
                            .color(EMERALD_OK),
                    );
                    plot_ui.points(
                        Points::new(vec![p_left, p_right])
                            .name("Tie Endpoints")
                            .radius(5.0)
                            .shape(MarkerShape::Circle)
                            .color(EMERALD_OK),
                    );
                }

                // Active Cursor Point
                plot_ui.points(
                    Points::new(vec![[eval.comp, eval.temp]])
                        .name("Selected Alloy (C₀, T)")
                        .radius(7.0)
                        .shape(MarkerShape::Cross)
                        .color(Color32::from_rgb(248, 113, 113)),
                );

                if plot_ui.response().clicked() {
                    if let Some(pos) = plot_ui.pointer_coordinate() {
                        state.comp = pos.x.clamp(xmin, xmax);
                        state.temp = pos.y.clamp(ymin, ymax);
                    }
                }
            });
            let _ = resp;
        });

        // Right: Controls & Lever Rule Results
        let info_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(info_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Operating Point & Alloy Presets");
                let (xmin, xmax) = x_bounds(state.system);
                let (ymin, ymax) = y_bounds(state.system);

                ui.add(
                    egui::Slider::new(&mut state.comp, xmin..=xmax)
                        .text("Composition (wt%)")
                        .step_by(if state.system == PhaseSystemId::FeC { 0.01 } else { 0.5 }),
                );
                ui.add(
                    egui::Slider::new(&mut state.temp, ymin..=ymax)
                        .text("Temperature (°C)")
                        .step_by(1.0),
                );

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Presets:").small().weak());
                    match state.system {
                        PhaseSystemId::FeC => {
                            for (lbl, c, t) in [
                                ("1018 (0.18% C)", 0.18, 700.0),
                                ("1045 (0.45% C)", 0.45, 760.0),
                                ("1080 Eutectoid", 0.76, 700.0),
                                ("52100 (1.0% C)", 1.00, 820.0),
                                ("Eutectic Iron (4.3%)", 4.30, 1200.0),
                            ] {
                                if ui.small_button(lbl).clicked() {
                                    state.comp = c;
                                    state.temp = t;
                                }
                            }
                        }
                        PhaseSystemId::CuNi => {
                            for (lbl, c, t) in [
                                ("Cupronickel 70/30", 30.0, 1215.0),
                                ("Monel (67% Ni)", 67.0, 1340.0),
                            ] {
                                if ui.small_button(lbl).clicked() {
                                    state.comp = c;
                                    state.temp = t;
                                }
                            }
                        }
                        PhaseSystemId::AlSi => {
                            for (lbl, c, t) in [
                                ("A356 (7% Si)", 7.0, 595.0),
                                ("Eutectic (12.6% Si)", 12.6, 560.0),
                                ("A390 (17% Si)", 17.0, 620.0),
                            ] {
                                if ui.small_button(lbl).clicked() {
                                    state.comp = c;
                                    state.temp = t;
                                }
                            }
                        }
                        PhaseSystemId::PbSn => {
                            for (lbl, c, t) in [
                                ("Eutectic 63Sn-37Pb", 61.9, 175.0),
                                ("Wiping 30Sn-70Pb", 30.0, 220.0),
                            ] {
                                if ui.small_button(lbl).clicked() {
                                    state.comp = c;
                                    state.temp = t;
                                }
                            }
                        }
                    }
                });
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Phase Identification & Lever Rule");
                ui.horizontal(|ui| {
                    metric_badge(ui, "Region", &eval.region_name, CYAN_ACCENT);
                });
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Phases Present: {}", eval.phases_present)).strong());

                if let (
                    Some(lname),
                    Some(lc),
                    Some(lf),
                    Some(rname),
                    Some(rc),
                    Some(rf),
                ) = (
                    &eval.left_phase_name,
                    eval.left_comp,
                    eval.left_fraction_pct,
                    &eval.right_phase_name,
                    eval.right_comp,
                    eval.right_fraction_pct,
                ) {
                    ui.add_space(6.0);
                    ui.label(format!(
                        "Tie-line Endpoints: {lname} = {lc:.3} wt%   |   {rname} = {rc:.3} wt%"
                    ));
                    ui.label(format!(
                        "Lever Rule Mass Fractions: W({lname}) = {lf:.1}%   |   W({rname}) = {rf:.1}%"
                    ));

                    // Visual stacked lever bar
                    let avail_w = ui.available_width().max(120.0);
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(avail_w, 22.0), egui::Sense::hover());
                    let split_x = rect.left() + rect.width() * (lf as f32 / 100.0);
                    let left_rect = egui::Rect::from_min_max(rect.min, egui::pos2(split_x, rect.max.y));
                    let right_rect = egui::Rect::from_min_max(egui::pos2(split_x, rect.min.y), rect.max);
                    ui.painter().rect_filled(left_rect, 3.0, CYAN_ACCENT);
                    ui.painter().rect_filled(right_rect, 3.0, AMBER_FURNACE);
                    ui.painter().text(
                        left_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{lf:.1}%"),
                        egui::FontId::proportional(11.0),
                        Color32::BLACK,
                    );
                    if rf > 12.0 {
                        ui.painter().text(
                            right_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{rf:.1}%"),
                            egui::FontId::proportional(11.0),
                            Color32::BLACK,
                        );
                    }
                } else {
                    ui.label("Single-phase field: 100% homogeneous phase at C₀.");
                }

                if let Some(micro) = &eval.microconstituents {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Microconstituents:").strong().color(EMERALD_OK));
                    ui.label(micro);
                }

                ui.add_space(6.0);
                ui.label(RichText::new(&eval.notes).weak());

                ui.add_space(8.0);
                if ui.button("Ask AI Tutor About This Point").clicked() {
                    action = PhaseAction::SendToAi(format_phase_context(&eval));
                }
            });

            if !invariants(state.system).is_empty() {
                ui.add_space(6.0);
                card_frame(ui).show(ui, |ui| {
                    section_heading(ui, "Invariant Reactions");
                    for inv in invariants(state.system) {
                        ui.label(
                            RichText::new(format!(
                                "• {} ({:.0} °C, {:.2} wt%): {}",
                                inv.name, inv.temp, inv.comp, inv.reaction
                            ))
                            .small(),
                        );
                    }
                });
            }
        });
    });

    action
}

pub fn format_phase_context(ev: &PhaseEvaluation) -> String {
    let mut s = format!(
        "Phase Diagram: {}\nPoint: C₀ = {:.3} wt%, T = {:.1} °C\nRegion: {}\nPhases: {}",
        ev.system.title(),
        ev.comp,
        ev.temp,
        ev.region_name,
        ev.phases_present
    );
    if let (Some(ln), Some(lc), Some(lf), Some(rn), Some(rc), Some(rf)) = (
        &ev.left_phase_name,
        ev.left_comp,
        ev.left_fraction_pct,
        &ev.right_phase_name,
        ev.right_comp,
        ev.right_fraction_pct,
    ) {
        s.push_str(&format!(
            "\nLever Rule: {ln} ({lc:.3} wt%) = {lf:.1}%, {rn} ({rc:.3} wt%) = {rf:.1}%"
        ));
    }
    if let Some(m) = &ev.microconstituents {
        s.push_str(&format!("\nMicroconstituents: {m}"));
    }
    s
}
