use crate::models::calculators::hollomon_jaffe_parameter;
use crate::models::curves::{get_curve_bundle, EngineeringCurveKind};
use crate::models::ttt::{
    get_spec, simulate_cooling, DiagramKineticMode, QuenchMedium, SteelTttId,
};
use crate::ui::theme::{
    card_frame, metric_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use egui::{Color32, RichText, Ui};
use egui_plot::{Legend, Line, LineStyle, Plot, PlotPoint, PlotPoints, Points, Text};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurvesSubMode {
    TttCct,
    MoreCurve(EngineeringCurveKind),
}

pub struct TttViewState {
    pub sub_mode: CurvesSubMode,
    pub steel: SteelTttId,
    pub kinetic_mode: DiagramKineticMode,
    pub austenitize_c: f64,
    pub medium: QuenchMedium,
    pub austemper_temp_c: f64,
    pub austemper_hold_s: f64,
    // Interactive Jominy Bar-Size
    pub jominy_bar_diam_mm: f64,
    pub jominy_quench_h: f64,
    // Interactive S-N Basquin Fatigue
    pub sn_target_stress_mpa: f64,
    pub sn_sigma_f_prime: f64,
    pub sn_exponent_b: f64,
    // Interactive Tempering
    pub temper_temp_c: f64,
    pub temper_time_hr: f64,
    // Interactive Norton Creep
    pub creep_stress_mpa: f64,
    pub creep_temp_c: f64,
    pub creep_n_exp: f64,
    pub creep_q_kj: f64,
    // Interactive Age Hardening
    pub aging_temp_c: f64,
}

impl Default for TttViewState {
    fn default() -> Self {
        Self {
            sub_mode: CurvesSubMode::TttCct,
            steel: SteelTttId::Aisi4140,
            kinetic_mode: DiagramKineticMode::OverlayBoth,
            austenitize_c: 845.0,
            medium: QuenchMedium::OilQuench,
            austemper_temp_c: 370.0,
            austemper_hold_s: 900.0,
            jominy_bar_diam_mm: 50.0,
            jominy_quench_h: 0.50,
            sn_target_stress_mpa: 450.0,
            sn_sigma_f_prime: 1150.0,
            sn_exponent_b: -0.085,
            temper_temp_c: 420.0,
            temper_time_hr: 1.0,
            creep_stress_mpa: 160.0,
            creep_temp_c: 680.0,
            creep_n_exp: 4.8,
            creep_q_kj: 260.0,
            aging_temp_c: 175.0,
        }
    }
}

pub enum TttAction {
    None,
    SendToAi(String),
}

pub fn show_ttt_view(ui: &mut Ui, state: &mut TttViewState) -> TttAction {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Curves & Kinetics:").strong());
        if ui
            .selectable_label(state.sub_mode == CurvesSubMode::TttCct, "TTT & CCT Diagrams")
            .clicked()
        {
            state.sub_mode = CurvesSubMode::TttCct;
        }
        for kind in EngineeringCurveKind::ALL {
            if ui
                .selectable_label(
                    state.sub_mode == CurvesSubMode::MoreCurve(kind),
                    kind.label(),
                )
                .clicked()
            {
                state.sub_mode = CurvesSubMode::MoreCurve(kind);
            }
        }
    });
    ui.add_space(4.0);

    match state.sub_mode {
        CurvesSubMode::TttCct => show_ttt_cct_panel(ui, state),
        CurvesSubMode::MoreCurve(kind) => show_more_curve_panel(ui, state, kind),
    }
}

fn show_ttt_cct_panel(ui: &mut Ui, state: &mut TttViewState) -> TttAction {
    let mut action = TttAction::None;

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Steel:").strong());
        for s in SteelTttId::ALL {
            if ui.selectable_label(state.steel == s, s.name()).clicked() {
                state.steel = s;
                let spec = get_spec(s);
                state.austenitize_c = spec.a3_c + 50.0;
            }
        }
        ui.separator();
        ui.label(RichText::new("Mode:").strong());
        for m in DiagramKineticMode::ALL {
            if ui
                .selectable_label(state.kinetic_mode == m, m.label())
                .clicked()
            {
                state.kinetic_mode = m;
            }
        }
    });

    ui.add_space(4.0);
    let spec = get_spec(state.steel);
    let pred = simulate_cooling(
        state.steel,
        state.kinetic_mode,
        state.austenitize_c,
        state.medium,
        state.austemper_temp_c,
        state.austemper_hold_s,
    );

    ui.columns(2, |cols| {
        let plot_ui = &mut cols[0];
        card_frame(plot_ui).show(plot_ui, |ui| {
            section_heading(
                ui,
                &format!(
                    "{} — {}",
                    state.kinetic_mode.label(),
                    state.steel.name()
                ),
            );

            let plot = Plot::new("ttt_cct_diagram_plot")
                .height(470.0)
                .x_axis_label("Time (seconds, log₁₀ scale)")
                .y_axis_label("Temperature (°C)")
                .x_axis_formatter(|mark, _range| {
                    let v = mark.value;
                    if (v - v.round()).abs() < 0.05 {
                        let exp = v.round() as i32;
                        match exp {
                            -1 => "0.1 s".to_string(),
                            0 => "1 s".to_string(),
                            1 => "10 s".to_string(),
                            2 => "100 s".to_string(),
                            3 => "10³ s".to_string(),
                            4 => "10⁴ s".to_string(),
                            5 => "10⁵ s".to_string(),
                            _ => format!("10^{exp} s"),
                        }
                    } else {
                        String::new()
                    }
                })
                .include_x(-1.0)
                .include_x(5.2)
                .include_y(0.0)
                .include_y(920.0)
                .legend(Legend::default());

            plot.show(ui, |plot_ui| {
                let horiz = [
                    ("A1", spec.a1_c, Color32::from_rgb(148, 163, 184), true),
                    ("A3", spec.a3_c, Color32::from_rgb(203, 213, 225), true),
                    ("Bs (Bainite Start)", spec.bs_c, VIOLET_PHASE, true),
                    ("Ms (Martensite Start)", spec.ms_c, CORAL_ALERT, false),
                    ("M50", spec.m50_c, Color32::from_rgb(251, 146, 60), true),
                    ("Mf (Martensite Finish)", spec.mf_c, CORAL_ALERT, true),
                ];

                for (name, temp, color, dashed) in horiz {
                    let mut line = Line::new(vec![[-1.0, temp], [5.2, temp]])
                        .name(name)
                        .color(color)
                        .width(if dashed { 1.3 } else { 2.0 });
                    if dashed {
                        line = line.style(LineStyle::dashed_dense());
                    }
                    plot_ui.line(line);
                    plot_ui.text(
                        Text::new(
                            PlotPoint::new(-0.88, temp + 10.0),
                            RichText::new(format!("{name}: {temp:.0}°C"))
                                .size(10.0)
                                .color(color),
                        )
                        .anchor(egui::Align2::LEFT_BOTTOM),
                    );
                }

                if matches!(
                    state.kinetic_mode,
                    DiagramKineticMode::TttIsothermal | DiagramKineticMode::OverlayBoth
                ) {
                    plot_ui.line(
                        Line::new(PlotPoints::from(spec.start_curve.clone()))
                            .name("TTT Start (Ps / Bs)")
                            .color(CYAN_ACCENT)
                            .width(2.5),
                    );
                    plot_ui.line(
                        Line::new(PlotPoints::from(spec.finish_curve.clone()))
                            .name("TTT Finish (Pf / Bf)")
                            .color(EMERALD_OK)
                            .width(2.3),
                    );
                }

                if matches!(
                    state.kinetic_mode,
                    DiagramKineticMode::CctContinuous | DiagramKineticMode::OverlayBoth
                ) {
                    let cct_s = Line::new(PlotPoints::from(spec.cct_start_curve.clone()))
                        .name("CCT Start (Shifted)")
                        .color(Color32::from_rgb(244, 114, 182))
                        .width(2.5);
                    let cct_f = Line::new(PlotPoints::from(spec.cct_finish_curve.clone()))
                        .name("CCT Finish (Shifted)")
                        .color(Color32::from_rgb(192, 132, 252))
                        .width(2.3);
                    if state.kinetic_mode == DiagramKineticMode::OverlayBoth {
                        plot_ui.line(cct_s.style(LineStyle::dashed_loose()));
                        plot_ui.line(cct_f.style(LineStyle::dashed_loose()));
                    } else {
                        plot_ui.line(cct_s);
                        plot_ui.line(cct_f);
                    }
                }

                plot_ui.line(
                    Line::new(PlotPoints::from(pred.curve_points.clone()))
                        .name("Active Cooling Path")
                        .color(AMBER_FURNACE)
                        .width(3.0),
                );

                plot_ui.text(Text::new(
                    PlotPoint::new(0.25, 835.0),
                    RichText::new("Stable γ-Austenite").size(11.5).color(Color32::LIGHT_GRAY),
                ));
                plot_ui.text(Text::new(
                    PlotPoint::new(2.2, 625.0),
                    RichText::new("Pearlite (α + Fe₃C)").size(11.5).color(CYAN_ACCENT),
                ));
                plot_ui.text(Text::new(
                    PlotPoint::new(2.15, 420.0),
                    RichText::new("Bainite").size(11.5).color(VIOLET_PHASE),
                ));
                plot_ui.text(Text::new(
                    PlotPoint::new(0.35, 130.0),
                    RichText::new("Martensite (BCT)").size(11.5).color(CORAL_ALERT),
                ));
            });
        });

        let ctrl_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(ctrl_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Quench & Cooling Parameters");
                ui.add(
                    egui::Slider::new(&mut state.austenitize_c, (spec.a3_c + 15.0)..=960.0)
                        .text("Austenitizing Temp (°C)"),
                );

                ui.add_space(4.0);
                ui.label(RichText::new("Cooling / Quench Medium:").strong());
                for m in QuenchMedium::ALL {
                    ui.radio_value(&mut state.medium, m, m.label());
                }

                if state.medium == QuenchMedium::AustemperHold {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Slider::new(
                            &mut state.austemper_temp_c,
                            (spec.ms_c + 20.0)..=(spec.bs_c - 20.0),
                        )
                        .text("Salt Bath Hold Temp (°C)"),
                    );
                    ui.add(
                        egui::Slider::new(&mut state.austemper_hold_s, 30.0..=7200.0)
                            .logarithmic(true)
                            .text("Salt Bath Hold Time (s)"),
                    );
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Transformation & Hardenability Prediction");
                ui.horizontal_wrapped(|ui| {
                    metric_badge(
                        ui,
                        "Est. Hardness",
                        &format!("{:.0} HRC", pred.estimated_hrc),
                        AMBER_FURNACE,
                    );
                    ui.add_space(14.0);
                    metric_badge(
                        ui,
                        "Cooling Rate (700→400°C)",
                        &format!("{:.1} °C/s", pred.cooling_rate_700_400),
                        CYAN_ACCENT,
                    );
                    ui.add_space(14.0);
                    metric_badge(
                        ui,
                        "Critical Cooling Rate",
                        &format!("{:.1} °C/s", pred.critical_cooling_rate_c_s),
                        if pred.missed_nose { EMERALD_OK } else { CORAL_ALERT },
                    );
                });

                ui.add_space(6.0);
                ui.label(RichText::new("Predicted Microstructure:").strong());
                ui.label(
                    RichText::new(&pred.predicted_microstructure).color(if pred.missed_nose {
                        EMERALD_OK
                    } else {
                        Color32::from_rgb(226, 232, 240)
                    }),
                );

                ui.add_space(4.0);
                ui.label(format!(
                    "TTT Nose: {:.1} s @ {:.0} °C   |   CCT Nose: {:.1} s @ {:.0} °C   |   Ms = {:.0} °C, Mf = {:.0} °C",
                    spec.nose_time_s, spec.nose_temp_c, spec.cct_nose_time_s, spec.cct_nose_temp_c, spec.ms_c, spec.mf_c
                ));
                ui.label(RichText::new(spec.notes).weak());

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Ask AI About This Cooling Path").clicked() {
                        let msg = format!(
                            "{} Simulation for {}\nAustenitizing: {:.0} °C\nMedium: {}\nCooling Rate (700->400 °C): {:.1} °C/s (Critical Rate: {:.1} °C/s)\nMissed Nose: {}\nPredicted Microstructure: {}\nEstimated Hardness: {:.0} HRC",
                            state.kinetic_mode.label(),
                            state.steel.name(),
                            state.austenitize_c,
                            state.medium.label(),
                            pred.cooling_rate_700_400,
                            pred.critical_cooling_rate_c_s,
                            pred.missed_nose,
                            pred.predicted_microstructure,
                            pred.estimated_hrc
                        );
                        action = TttAction::SendToAi(msg);
                    }
                    if ui.button("Ask AI to Generate Custom CCT").clicked() {
                        action = TttAction::SendToAi(format!(
                            "Create a custom CCT diagram (`ferrum_diagram`) comparing Water Quench, Oil Quench, and Air Cool cooling paths for {} and explain the resulting microstructures.",
                            state.steel.name()
                        ));
                    }
                });
            });
        });
    });

    action
}

fn interp_curve_y(pts: &[[f64; 2]], x: f64) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    if x <= pts[0][0] {
        return pts[0][1];
    }
    for w in pts.windows(2) {
        if x >= w[0][0] && x <= w[1][0] {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-9);
            return w[0][1] + t * (w[1][1] - w[0][1]);
        }
    }
    pts.last().unwrap()[1]
}

fn show_more_curve_panel(
    ui: &mut Ui,
    state: &mut TttViewState,
    kind: EngineeringCurveKind,
) -> TttAction {
    let mut action = TttAction::None;
    let bundle = get_curve_bundle(kind);

    ui.columns(2, |cols| {
        let plot_ui = &mut cols[0];
        card_frame(plot_ui).show(plot_ui, |ui| {
            section_heading(ui, bundle.title);
            let palette = [CYAN_ACCENT, AMBER_FURNACE, EMERALD_OK, VIOLET_PHASE, CORAL_ALERT];
            let mut plot = Plot::new("more_eng_curves_plot")
                .height(470.0)
                .x_axis_label(bundle.x_label)
                .y_axis_label(bundle.y_label)
                .legend(Legend::default());
            if bundle.x_is_log10 {
                plot = plot.x_axis_formatter(|mark, _range| {
                    let v = mark.value;
                    if (v - v.round()).abs() < 0.05 {
                        format!("10^{}", v.round() as i32)
                    } else {
                        String::new()
                    }
                });
            }
            plot.show(ui, |plot_ui| {
                for (idx, s) in bundle.series.iter().enumerate() {
                    let col = palette[idx % palette.len()];
                    let mut line = Line::new(PlotPoints::from(s.points.clone()))
                        .name(s.name)
                        .color(col)
                        .width(2.4);
                    if s.dashed {
                        line = line.style(LineStyle::dashed_dense());
                    }
                    plot_ui.line(line);
                }

                // Dynamic overlays per interactive curve mode
                match kind {
                    EngineeringCurveKind::JominyHardenability => {
                        let d_in = state.jominy_bar_diam_mm / 25.4;
                        let h = state.jominy_quench_h.max(0.15);
                        // Lamont-style pedagogical approximation of equivalent Jominy distance (mm)
                        let j_surf = (1.5 + 3.2 * (d_in / h).powf(0.55)).clamp(1.5, 48.0);
                        let j_center = (2.5 + 11.5 * (d_in / h.powf(0.65))).clamp(2.0, 50.0);
                        let hrc_4140_s = interp_curve_y(&bundle.series[1].points, j_surf);
                        let hrc_4140_c = interp_curve_y(&bundle.series[1].points, j_center);
                        plot_ui.points(
                            Points::new(vec![[j_surf, hrc_4140_s], [j_center, hrc_4140_c]])
                                .name("4140 Bar Surface vs Center")
                                .radius(6.0)
                                .color(Color32::WHITE),
                        );
                    }
                    EngineeringCurveKind::SnFatigue => {
                        // Basquin curve: sigma_a = sigma_f' * (2 Nf)^b
                        let mut basquin = Vec::new();
                        for i in 0..=40 {
                            let log_nf = 3.0 + (i as f64) * (5.0 / 40.0);
                            let nf = 10f64.powf(log_nf);
                            let s = state.sn_sigma_f_prime * (2.0 * nf).powf(state.sn_exponent_b);
                            basquin.push([log_nf, s]);
                        }
                        plot_ui.line(
                            Line::new(PlotPoints::from(basquin))
                                .name("Your Basquin Model")
                                .color(Color32::WHITE)
                                .width(2.8),
                        );
                        plot_ui.line(
                            Line::new(vec![
                                [3.0, state.sn_target_stress_mpa],
                                [8.0, state.sn_target_stress_mpa],
                            ])
                            .name("Applied Stress σa")
                            .color(CORAL_ALERT)
                            .style(LineStyle::dashed_loose()),
                        );
                    }
                    EngineeringCurveKind::TemperingResponse => {
                        let p_hj = hollomon_jaffe_parameter(
                            state.temper_temp_c,
                            state.temper_time_hr,
                            20.0,
                        );
                        let est_hrc = (72.0 - 0.0021 * (p_hj - 9000.0)).clamp(20.0, 62.0);
                        plot_ui.points(
                            Points::new(vec![[state.temper_temp_c, est_hrc]])
                                .name("Your Temper Operating Point")
                                .radius(7.0)
                                .color(Color32::WHITE),
                        );
                    }
                    EngineeringCurveKind::CreepStages => {
                        // Norton law: eps_dot_s = A * sigma^n * exp(-Q/RT)
                        let r = 8.31446;
                        let t_k = (state.creep_temp_c + 273.15).max(300.0);
                        let rate = 1.2e4
                            * (state.creep_stress_mpa / 100.0).powf(state.creep_n_exp)
                            * (-state.creep_q_kj * 1000.0 / (r * t_k)).exp();
                        let mut sim = Vec::new();
                        let t_rupture = (0.04 / rate.max(1e-7)).clamp(8.0, 220.0);
                        for i in 0..=45 {
                            let t = (i as f64 / 45.0) * t_rupture.min(200.0);
                            let primary = 0.35 * (1.0 - (-t / 8.0).exp());
                            let steady = (rate * 100.0) * t;
                            let tertiary = if t > 0.72 * t_rupture {
                                3.8 * ((t - 0.72 * t_rupture) / (0.28 * t_rupture)).powi(3)
                            } else {
                                0.0
                            };
                            sim.push([t, (0.1 + primary + steady + tertiary).min(12.0)]);
                        }
                        plot_ui.line(
                            Line::new(PlotPoints::from(sim))
                                .name("Parameterized Norton Creep Curve")
                                .color(Color32::WHITE)
                                .width(2.8),
                        );
                    }
                    EngineeringCurveKind::AgeHardening => {
                        // Arrhenius peak shift around 175 C (448 K)
                        let r = 8.314;
                        let q_age = 95_000.0;
                        let shift_log = ((q_age / r) * (1.0 / (state.aging_temp_c + 273.15) - 1.0 / 448.15))
                            / std::f64::consts::LN_10;
                        let mut aged = Vec::new();
                        for [x, y] in &bundle.series[0].points {
                            aged.push([x + shift_log, *y]);
                        }
                        plot_ui.line(
                            Line::new(PlotPoints::from(aged))
                                .name("Shifted Curve at Your Aging T")
                                .color(Color32::WHITE)
                                .width(2.8),
                        );
                    }
                }
            });
        });

        let info_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(info_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Interactive Parameters & Solver");
                match kind {
                    EngineeringCurveKind::JominyHardenability => {
                        ui.add(egui::Slider::new(&mut state.jominy_bar_diam_mm, 12.0..=150.0).text("Round Bar Diameter (mm)"));
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Quench Severity (H):");
                            for (lbl, h) in [
                                ("Still Oil (0.25)", 0.25),
                                ("Agitated Oil (0.50)", 0.50),
                                ("Water (1.0)", 1.0),
                                ("Brine (2.0)", 2.0),
                            ] {
                                if ui.selectable_label((state.jominy_quench_h - h).abs() < 0.05, lbl).clicked() {
                                    state.jominy_quench_h = h;
                                }
                            }
                        });
                        let d_in = state.jominy_bar_diam_mm / 25.4;
                        let h = state.jominy_quench_h.max(0.15);
                        let j_surf = (1.5 + 3.2 * (d_in / h).powf(0.55)).clamp(1.5, 48.0);
                        let j_center = (2.5 + 11.5 * (d_in / h.powf(0.65))).clamp(2.0, 50.0);
                        let h4140_s = interp_curve_y(&bundle.series[1].points, j_surf);
                        let h4140_c = interp_curve_y(&bundle.series[1].points, j_center);
                        let h4340_c = interp_curve_y(&bundle.series[0].points, j_center);
                        ui.label(format!(
                            "Equivalent Jominy Position → Surface ≈ {j_surf:.1} mm | Core ≈ {j_center:.1} mm\nAISI 4140 Core: {h4140_c:.1} HRC (Rim {h4140_s:.1} HRC)  |  AISI 4340 Core: {h4340_c:.1} HRC"
                        ));
                    }
                    EngineeringCurveKind::SnFatigue => {
                        ui.add(egui::Slider::new(&mut state.sn_target_stress_mpa, 150.0..=900.0).text("Cyclic Stress σa (MPa)"));
                        ui.add(egui::Slider::new(&mut state.sn_sigma_f_prime, 600.0..=1600.0).text("Fatigue Strength Coeff σ'f (MPa)"));
                        ui.add(egui::Slider::new(&mut state.sn_exponent_b, -0.14..=-0.05).text("Basquin Exponent b"));
                        let nf = 0.5 * (state.sn_target_stress_mpa / state.sn_sigma_f_prime).powf(1.0 / state.sn_exponent_b);
                        ui.label(format!("Predicted Basquin Fatigue Life: Nf ≈ {nf:.2e} cycles (log₁₀ Nf = {:.2})", nf.max(1.0).log10()));
                    }
                    EngineeringCurveKind::TemperingResponse => {
                        ui.add(egui::Slider::new(&mut state.temper_temp_c, 150.0..=650.0).text("Tempering Temp (°C)"));
                        ui.add(egui::Slider::new(&mut state.temper_time_hr, 0.25..=12.0).text("Hold Time (hr)"));
                        let p_hj = hollomon_jaffe_parameter(state.temper_temp_c, state.temper_time_hr, 20.0);
                        let est_hrc = (72.0 - 0.0021 * (p_hj - 9000.0)).clamp(20.0, 62.0);
                        ui.label(format!("Hollomon–Jaffe P = {p_hj:.0}  →  Est. Tempered Hardness ≈ {est_hrc:.1} HRC"));
                        if state.temper_temp_c >= 260.0 && state.temper_temp_c <= 370.0 {
                            ui.label(RichText::new("⚠ Warning: Inside 260–370 °C Tempered Martensite Embrittlement (TME) danger zone!").color(CORAL_ALERT));
                        }
                    }
                    EngineeringCurveKind::CreepStages => {
                        ui.add(egui::Slider::new(&mut state.creep_stress_mpa, 60.0..=320.0).text("Applied Stress σ (MPa)"));
                        ui.add(egui::Slider::new(&mut state.creep_temp_c, 520.0..=850.0).text("Service Temp (°C)"));
                        ui.add(egui::Slider::new(&mut state.creep_n_exp, 3.0..=7.0).text("Stress Exponent n"));
                        let r = 8.31446;
                        let t_k = state.creep_temp_c + 273.15;
                        let rate = 1.2e4 * (state.creep_stress_mpa / 100.0).powf(state.creep_n_exp) * (-state.creep_q_kj * 1000.0 / (r * t_k)).exp();
                        let t_rup = (0.04 / rate.max(1e-7)).clamp(8.0, 5000.0);
                        ui.label(format!("Norton Steady-State Creep Rate ε̇_s ≈ {rate:.2e} /hr  |  Est. Rupture Life ≈ {t_rup:.0} hr"));
                    }
                    EngineeringCurveKind::AgeHardening => {
                        ui.add(egui::Slider::new(&mut state.aging_temp_c, 120.0..=240.0).text("Aging Oven Temp (°C)"));
                        let q_age = 95_000.0;
                        let shift_log = ((q_age / 8.314) * (1.0 / (state.aging_temp_c + 273.15) - 1.0 / 448.15)) / std::f64::consts::LN_10;
                        let peak_hr = 10f64.powf(0.95 + shift_log);
                        ui.label(format!("Estimated Time to Peak T6 Hardness: {peak_hr:.1} hours at {:.0} °C", state.aging_temp_c));
                    }
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Physical & Metallurgical Mechanisms");
                ui.label(bundle.key_mechanisms);
                ui.add_space(8.0);
                section_heading(ui, "Key Exam & Lab Takeaways");
                ui.label(bundle.exam_takeaways);

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Ask AI to Explain This Curve Deeper").clicked() {
                        action = TttAction::SendToAi(format!(
                            "Explain the metallurgical theory, governing equations, and practical engineering applications behind: {}",
                            bundle.title
                        ));
                    }
                    if ui.button("Ask AI to Generate Custom Variant Diagram").clicked() {
                        action = TttAction::SendToAi(format!(
                            "Generate a new interactive `ferrum_diagram` plot for {} comparing two additional alloys or processing conditions, and explain the differences.",
                            bundle.title
                        ));
                    }
                });
            });
        });
    });

    action
}
