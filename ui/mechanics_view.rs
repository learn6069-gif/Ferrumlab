use crate::models::calculators::{
    analyze_tensile, astm_grain_diameter_um, carbon_equivalent_iiw, carburizing_profile,
    case_depth_mm, compute_theoretical_density_g_cm3, compute_xrd_peaks, diffusion_coeff_m2_s,
    hall_petch_mpa, hollomon_jaffe_parameter, hrc_to_hv_hb_uts, parse_strain_stress_csv,
    CrystalStructure, TensilePreset, XrdSource,
};
use crate::ui::theme::{
    card_frame, metric_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use egui::{RichText, Ui};
use egui_plot::{Bar, BarChart, Legend, Line, LineStyle, Plot, PlotPoints};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabSubTab {
    Tensile,
    CrystalXrd,
    DiffusionAndDesign,
}

pub struct MechanicsLabState {
    pub sub_tab: LabSubTab,
    // Tensile
    pub tensile_preset: TensilePreset,
    pub use_custom_csv: bool,
    pub custom_csv: String,
    // Crystal & XRD
    pub structure: CrystalStructure,
    pub element_label: String,
    pub a_nm: f64,
    pub c_over_a: f64,
    pub atomic_weight: f64,
    pub xrd_source: XrdSource,
    // Diffusion & Steel Design
    pub c_surface: f64,
    pub c_base: f64,
    pub c_target: f64,
    pub diff_temp_c: f64,
    pub diff_time_hr: f64,
    pub d0_m2_s: f64,
    pub q_kj_mol: f64,
    // Carbon Equivalent
    pub ce_c: f64,
    pub ce_mn: f64,
    pub ce_cr: f64,
    pub ce_mo: f64,
    pub ce_v: f64,
    pub ce_ni: f64,
    pub ce_cu: f64,
    // Hollomon-Jaffe & Hall-Petch & Hardness
    pub hj_temp_c: f64,
    pub hj_time_hr: f64,
    pub hj_c_const: f64,
    pub hp_sigma0: f64,
    pub hp_ky: f64,
    pub astm_n: f64,
    pub hrc_input: f64,
}

impl Default for MechanicsLabState {
    fn default() -> Self {
        Self {
            sub_tab: LabSubTab::Tensile,
            tensile_preset: TensilePreset::Aisi1018Annealed,
            use_custom_csv: false,
            custom_csv: "0.0, 0\n0.001, 200\n0.002, 320\n0.02, 360\n0.08, 430\n0.15, 455\n0.22, 410\n0.27, 345".to_string(),
            structure: CrystalStructure::Fcc,
            element_label: "Cu (Copper)".to_string(),
            a_nm: 0.3615,
            c_over_a: 1.633,
            atomic_weight: 63.546,
            xrd_source: XrdSource::CuKAlpha,
            c_surface: 0.95,
            c_base: 0.20,
            c_target: 0.50,
            diff_temp_c: 925.0,
            diff_time_hr: 4.0,
            d0_m2_s: 2.3e-5,
            q_kj_mol: 148.0,
            ce_c: 0.42,
            ce_mn: 0.85,
            ce_cr: 0.95,
            ce_mo: 0.20,
            ce_v: 0.0,
            ce_ni: 0.15,
            ce_cu: 0.10,
            hj_temp_c: 450.0,
            hj_time_hr: 1.5,
            hj_c_const: 20.0,
            hp_sigma0: 70.0,
            hp_ky: 18.0,
            astm_n: 8.0,
            hrc_input: 45.0,
        }
    }
}

pub enum LabAction {
    None,
    SendToAi(String),
}

pub fn show_mechanics_view(ui: &mut Ui, state: &mut MechanicsLabState) -> LabAction {
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut state.sub_tab, LabSubTab::Tensile, "Stress–Strain & Tensile");
        ui.selectable_value(&mut state.sub_tab, LabSubTab::CrystalXrd, "Crystal Lattice & XRD");
        ui.selectable_value(
            &mut state.sub_tab,
            LabSubTab::DiffusionAndDesign,
            "Carburizing, CE, Hall–Petch & Hardness",
        );
    });
    ui.add_space(4.0);

    match state.sub_tab {
        LabSubTab::Tensile => show_tensile_tab(ui, state),
        LabSubTab::CrystalXrd => show_crystal_tab(ui, state),
        LabSubTab::DiffusionAndDesign => show_diffusion_design_tab(ui, state),
    }
}

fn show_tensile_tab(ui: &mut Ui, state: &mut MechanicsLabState) -> LabAction {
    let mut action = LabAction::None;
    let pts = if state.use_custom_csv {
        parse_strain_stress_csv(&state.custom_csv)
    } else {
        state.tensile_preset.sample_points()
    };
    let metrics = analyze_tensile(&pts);

    ui.columns(2, |cols| {
        let plot_ui = &mut cols[0];
        card_frame(plot_ui).show(plot_ui, |ui| {
            section_heading(ui, "Engineering vs True Stress–Strain Curve");
            Plot::new("tensile_plot")
                .height(450.0)
                .x_axis_label("Strain (mm/mm)")
                .y_axis_label("Stress (MPa)")
                .legend(Legend::default())
                .show(ui, |plot_ui| {
                    if let Some(m) = &metrics {
                        plot_ui.line(
                            Line::new(PlotPoints::from(m.eng_curve.clone()))
                                .name("Engineering Stress–Strain")
                                .color(CYAN_ACCENT)
                                .width(2.6),
                        );
                        plot_ui.line(
                            Line::new(PlotPoints::from(m.true_curve.clone()))
                                .name("True Stress–Strain (up to UTS)")
                                .color(AMBER_FURNACE)
                                .width(2.3),
                        );
                        plot_ui.line(
                            Line::new(PlotPoints::from(m.offset_line.clone()))
                                .name("0.2% Offset Yield Line")
                                .color(EMERALD_OK)
                                .style(LineStyle::dashed_dense())
                                .width(1.8),
                        );
                    }
                });
        });

        let ctrl_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(ctrl_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Data Source");
                ui.checkbox(&mut state.use_custom_csv, "Paste Custom Lab Tensile CSV (strain, MPa)");
                if !state.use_custom_csv {
                    ui.horizontal_wrapped(|ui| {
                        for p in TensilePreset::ALL {
                            ui.selectable_value(&mut state.tensile_preset, p, p.name());
                        }
                    });
                } else {
                    ui.add(
                        egui::TextEdit::multiline(&mut state.custom_csv)
                            .desired_rows(6)
                            .desired_width(f32::INFINITY)
                            .code_editor(),
                    );
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Computed Mechanical Properties");
                if let Some(m) = &metrics {
                    egui::Grid::new("tensile_metrics_grid")
                        .num_columns(2)
                        .spacing([18.0, 8.0])
                        .show(ui, |ui| {
                            metric_badge(ui, "Young's Modulus (E)", &format!("{:.1} GPa", m.youngs_modulus_gpa), CYAN_ACCENT);
                            metric_badge(ui, "0.2% Yield Strength (σy)", &format!("{:.1} MPa", m.yield_strength_mpa), EMERALD_OK);
                            ui.end_row();
                            metric_badge(ui, "Ultimate Tensile (UTS)", &format!("{:.1} MPa", m.uts_mpa), AMBER_FURNACE);
                            metric_badge(ui, "Fracture Elongation", &format!("{:.1}%", m.fracture_elongation_pct), VIOLET_PHASE);
                            ui.end_row();
                            metric_badge(ui, "Resilience (Ur)", &format!("{:.3} MJ/m³", m.resilience_mj_m3), CYAN_ACCENT);
                            metric_badge(ui, "Toughness (UT)", &format!("{:.1} MJ/m³", m.toughness_mj_m3), EMERALD_OK);
                            ui.end_row();
                        });
                    ui.add_space(6.0);
                    ui.label(format!(
                        "Uniform Elongation (at UTS): {:.1}%  |  Hollomon Fit: σ_T = {:.0} · ε_T^{:.3} MPa (Considère necking at ε_T = n = {:.3})",
                        m.uts_strain * 100.0, m.hollomon_k_mpa, m.hollomon_n, m.hollomon_n
                    ));
                    ui.add_space(6.0);
                    if ui.button("Ask AI to Interpret Stress–Strain Results").clicked() {
                        let title = if state.use_custom_csv {
                            "Custom Tensile Dataset"
                        } else {
                            state.tensile_preset.name()
                        };
                        action = LabAction::SendToAi(format!(
                            "Tensile Analysis ({title}):\nE = {:.1} GPa, 0.2% Yield = {:.1} MPa, UTS = {:.1} MPa, Fracture Elongation = {:.1}%, Resilience = {:.3} MJ/m³, Toughness = {:.1} MJ/m³, Hollomon K = {:.0} MPa, n = {:.3}",
                            m.youngs_modulus_gpa, m.yield_strength_mpa, m.uts_mpa, m.fracture_elongation_pct, m.resilience_mj_m3, m.toughness_mj_m3, m.hollomon_k_mpa, m.hollomon_n
                        ));
                    }
                } else {
                    ui.label(RichText::new("Provide at least 3 valid (strain, stress_MPa) rows.").color(CORAL_ALERT));
                }
            });
        });
    });

    action
}

fn show_crystal_tab(ui: &mut Ui, state: &mut MechanicsLabState) -> LabAction {
    let mut action = LabAction::None;
    let density = compute_theoretical_density_g_cm3(
        state.structure,
        state.a_nm,
        state.c_over_a,
        state.atomic_weight,
    );
    let peaks = compute_xrd_peaks(
        state.structure,
        state.a_nm,
        state.c_over_a,
        state.xrd_source.wavelength_nm(),
    );

    ui.columns(2, |cols| {
        let left_ui = &mut cols[0];
        card_frame(left_ui).show(left_ui, |ui| {
            section_heading(ui, "Simulated XRD Pattern (Bragg's Law: nλ = 2d sinθ)");
            let bars: Vec<Bar> = peaks
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let rel = 100.0 / (1.0 + 0.32 * i as f64);
                    Bar::new(p.two_theta_deg, rel).name(&p.hkl).width(1.1)
                })
                .collect();
            let chart = BarChart::new(bars).color(CYAN_ACCENT).name("Diffraction Peaks");

            Plot::new("xrd_plot")
                .height(450.0)
                .x_axis_label("2θ (degrees)")
                .y_axis_label("Relative Intensity (a.u.)")
                .include_x(15.0)
                .include_x(110.0)
                .include_y(0.0)
                .include_y(115.0)
                .show(ui, |plot_ui| {
                    plot_ui.bar_chart(chart);
                });
        });

        let right_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(right_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Crystal & X-Ray Parameters");
                ui.horizontal_wrapped(|ui| {
                    ui.label("Presets:");
                    for (lbl, st, a, ca, aw) in [
                        ("Fe-α (BCC)", CrystalStructure::Bcc, 0.2866, 1.0, 55.845),
                        ("Fe-γ (FCC)", CrystalStructure::Fcc, 0.3571, 1.0, 55.845),
                        ("Al (FCC)", CrystalStructure::Fcc, 0.4049, 1.0, 26.982),
                        ("Cu (FCC)", CrystalStructure::Fcc, 0.3615, 1.0, 63.546),
                        ("Ti-α (HCP)", CrystalStructure::Hcp, 0.2951, 1.587, 47.867),
                        ("Si (DC)", CrystalStructure::DiamondCubic, 0.5431, 1.0, 28.085),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            state.element_label = lbl.to_string();
                            state.structure = st;
                            state.a_nm = a;
                            state.c_over_a = ca;
                            state.atomic_weight = aw;
                        }
                    }
                });

                ui.add_space(4.0);
                egui::ComboBox::from_label("Crystal Structure")
                    .selected_text(state.structure.name())
                    .show_ui(ui, |ui| {
                        for s in CrystalStructure::ALL {
                            ui.selectable_value(&mut state.structure, s, s.name());
                        }
                    });
                ui.add(egui::DragValue::new(&mut state.a_nm).speed(0.0005).range(0.2..=0.8).prefix("a (nm): "));
                if state.structure == CrystalStructure::Hcp {
                    ui.add(egui::DragValue::new(&mut state.c_over_a).speed(0.005).range(1.2..=2.0).prefix("c/a: "));
                }
                ui.add(egui::DragValue::new(&mut state.atomic_weight).speed(0.1).range(4.0..=240.0).prefix("Atomic Wt (g/mol): "));
                egui::ComboBox::from_label("X-Ray Target")
                    .selected_text(state.xrd_source.label())
                    .show_ui(ui, |ui| {
                        for src in XrdSource::ALL {
                            ui.selectable_value(&mut state.xrd_source, src, src.label());
                        }
                    });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    metric_badge(ui, "Theo. Density", &format!("{density:.3} g/cm³"), EMERALD_OK);
                    ui.add_space(12.0);
                    metric_badge(ui, "APF", &format!("{:.1}%", state.structure.apf() * 100.0), CYAN_ACCENT);
                    ui.add_space(12.0);
                    metric_badge(ui, "Coord. #", &format!("{}", state.structure.coordination_number()), AMBER_FURNACE);
                });
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Allowed Bragg Reflections (hkl)");
                egui::Grid::new("xrd_peaks_grid").striped(true).num_columns(3).spacing([24.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Plane (hkl)").strong());
                    ui.label(RichText::new("d-spacing (nm)").strong());
                    ui.label(RichText::new("2θ (deg)").strong());
                    ui.end_row();
                    for p in &peaks {
                        ui.label(&p.hkl);
                        ui.label(format!("{:.4}", p.d_nm));
                        ui.label(format!("{:.2}°", p.two_theta_deg));
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                if ui.button("Ask AI About XRD / Crystal Extinction Rules").clicked() {
                    let first_peaks: Vec<String> = peaks.iter().take(4).map(|p| format!("{}@{:.2}°", p.hkl, p.two_theta_deg)).collect();
                    action = LabAction::SendToAi(format!(
                        "Crystal & XRD Analysis ({} - {}): a = {:.4} nm, Theoretical Density = {:.3} g/cm³, Source = {}, First 4 Bragg Peaks: {}",
                        state.element_label,
                        state.structure.name(),
                        state.a_nm,
                        density,
                        state.xrd_source.label(),
                        first_peaks.join(", ")
                    ));
                }
            });
        });
    });

    action
}

fn show_diffusion_design_tab(ui: &mut Ui, state: &mut MechanicsLabState) -> LabAction {
    let mut action = LabAction::None;

    let d_val = diffusion_coeff_m2_s(state.d0_m2_s, state.q_kj_mol * 1000.0, state.diff_temp_c);
    let depth_mm = case_depth_mm(
        state.c_surface,
        state.c_base,
        state.c_target,
        d_val,
        state.diff_time_hr,
    );
    let max_plot_mm = (depth_mm * 2.4).max(1.5);
    let profile = carburizing_profile(state.c_surface, state.c_base, d_val, state.diff_time_hr, max_plot_mm);

    ui.columns(2, |cols| {
        let left_ui = &mut cols[0];
        card_frame(left_ui).show(left_ui, |ui| {
            section_heading(ui, "Fick's 2nd Law Carburizing / Diffusion Profile");
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("C in γ-Fe (FCC)").clicked() {
                    state.d0_m2_s = 2.3e-5;
                    state.q_kj_mol = 148.0;
                    state.diff_temp_c = 925.0;
                }
                if ui.small_button("C in α-Fe (BCC)").clicked() {
                    state.d0_m2_s = 6.2e-7;
                    state.q_kj_mol = 80.0;
                    state.diff_temp_c = 700.0;
                }
                if ui.small_button("N in α-Fe (Nitriding)").clicked() {
                    state.d0_m2_s = 3.0e-7;
                    state.q_kj_mol = 76.0;
                    state.diff_temp_c = 520.0;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::DragValue::new(&mut state.c_surface).speed(0.01).range(0.1..=2.0).prefix("Cs (wt%): "));
                ui.add(egui::DragValue::new(&mut state.c_base).speed(0.01).range(0.01..=1.0).prefix("C0 (wt%): "));
                ui.add(egui::DragValue::new(&mut state.c_target).speed(0.01).range(0.05..=1.5).prefix("Target C: "));
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Slider::new(&mut state.diff_temp_c, 450.0..=1100.0).text("Temp (°C)"));
                ui.add(egui::Slider::new(&mut state.diff_time_hr, 0.25..=24.0).text("Time (hr)"));
            });

            ui.horizontal_wrapped(|ui| {
                metric_badge(ui, "Diffusivity D", &format!("{d_val:.3e} m²/s"), CYAN_ACCENT);
                ui.add_space(12.0);
                metric_badge(ui, "Effective Case Depth", &format!("{depth_mm:.3} mm"), AMBER_FURNACE);
            });

            Plot::new("fick_plot")
                .height(280.0)
                .x_axis_label("Depth x (mm)")
                .y_axis_label("Concentration C(x) (wt%)")
                .legend(Legend::default())
                .show(ui, |plot_ui| {
                    plot_ui.line(
                        Line::new(PlotPoints::from(profile))
                            .name("C(x) Profile")
                            .color(AMBER_FURNACE)
                            .width(2.5),
                    );
                    plot_ui.line(
                        Line::new(vec![[0.0, state.c_target], [max_plot_mm, state.c_target]])
                            .name("Target Concentration")
                            .color(EMERALD_OK)
                            .style(LineStyle::dashed_dense()),
                    );
                });
        });

        let right_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(right_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Carbon Equivalent (IIW Weldability)");
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut state.ce_c).speed(0.01).range(0.0..=1.5).prefix("C: "));
                    ui.add(egui::DragValue::new(&mut state.ce_mn).speed(0.02).range(0.0..=2.5).prefix("Mn: "));
                    ui.add(egui::DragValue::new(&mut state.ce_cr).speed(0.02).range(0.0..=5.0).prefix("Cr: "));
                    ui.add(egui::DragValue::new(&mut state.ce_mo).speed(0.02).range(0.0..=2.0).prefix("Mo: "));
                    ui.add(egui::DragValue::new(&mut state.ce_ni).speed(0.02).range(0.0..=5.0).prefix("Ni: "));
                    ui.add(egui::DragValue::new(&mut state.ce_cu).speed(0.02).range(0.0..=2.0).prefix("Cu: "));
                    ui.add(egui::DragValue::new(&mut state.ce_v).speed(0.01).range(0.0..=1.0).prefix("V: "));
                });
                let ce = carbon_equivalent_iiw(
                    state.ce_c, state.ce_mn, state.ce_cr, state.ce_mo, state.ce_v, state.ce_ni, state.ce_cu,
                );
                let (weld_note, col) = if ce < 0.35 {
                    ("Excellent weldability — no preheat usually needed", EMERALD_OK)
                } else if ce < 0.45 {
                    ("Good/Fair weldability — mild preheat (100–150 °C) for thick plates", CYAN_ACCENT)
                } else if ce < 0.60 {
                    ("Moderate HAZ cracking risk — low-H electrodes + 150–250 °C preheat", AMBER_FURNACE)
                } else {
                    ("High HAZ martensite/cold-cracking risk — strict preheat + PWHT required", CORAL_ALERT)
                };
                ui.label(RichText::new(format!("CE(IIW) = {ce:.3}  —  {weld_note}")).strong().color(col));
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Hollomon–Jaffe Tempering & Hall–Petch");
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut state.hj_temp_c).speed(2.0).range(100.0..=700.0).prefix("Temper T (°C): "));
                    ui.add(egui::DragValue::new(&mut state.hj_time_hr).speed(0.1).range(0.05..=48.0).prefix("Time (hr): "));
                    ui.add(egui::DragValue::new(&mut state.hj_c_const).speed(0.5).range(14.0..=22.0).prefix("C: "));
                });
                let p_hj = hollomon_jaffe_parameter(state.hj_temp_c, state.hj_time_hr, state.hj_c_const);
                ui.label(format!("Hollomon–Jaffe Parameter P = {p_hj:.0}  (T_K · (C + log₁₀ t))"));

                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut state.astm_n).speed(0.2).range(1.0..=14.0).prefix("ASTM Grain # n: "));
                    ui.add(egui::DragValue::new(&mut state.hp_sigma0).speed(2.0).range(10.0..=400.0).prefix("σ₀ (MPa): "));
                    ui.add(egui::DragValue::new(&mut state.hp_ky).speed(0.5).range(1.0..=50.0).prefix("ky (MPa·√mm): "));
                });
                let d_um = astm_grain_diameter_um(state.astm_n);
                let sy_hp = hall_petch_mpa(state.hp_sigma0, state.hp_ky, d_um);
                ui.label(format!(
                    "Avg Grain Diameter d ≈ {d_um:.1} µm  |  Hall–Petch σy = {sy_hp:.1} MPa"
                ));
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Steel Hardness Converter (HRC ↔ HV ↔ HB ↔ UTS)");
                ui.add(egui::Slider::new(&mut state.hrc_input, 20.0..=68.0).text("Rockwell C (HRC)"));
                let (hv, hb, uts) = hrc_to_hv_hb_uts(state.hrc_input);
                ui.label(format!(
                    "{:.1} HRC  ≈  {hv:.0} HV  ≈  {hb:.0} HB  ≈  {uts:.0} MPa UTS",
                    state.hrc_input
                ));

                ui.add_space(4.0);
                if ui.button("Send Diffusion & Design Summary to AI").clicked() {
                    let ce_now = carbon_equivalent_iiw(
                        state.ce_c, state.ce_mn, state.ce_cr, state.ce_mo, state.ce_v, state.ce_ni, state.ce_cu,
                    );
                    let p_hj_now = hollomon_jaffe_parameter(state.hj_temp_c, state.hj_time_hr, state.hj_c_const);
                    let d_um_now = astm_grain_diameter_um(state.astm_n);
                    let sy_hp_now = hall_petch_mpa(state.hp_sigma0, state.hp_ky, d_um_now);
                    action = LabAction::SendToAi(format!(
                        "Diffusion & Steel Design Summary:\nCarburizing T={:.0}°C, t={:.2} hr, Cs={:.2}%, C0={:.2}%, Target={:.2}% -> D={d_val:.3e} m²/s, Case Depth={depth_mm:.3} mm\nCE(IIW)={ce_now:.3}\nHollomon-Jaffe P={p_hj_now:.0}\nASTM n={:.1} (d={d_um_now:.1} µm) -> Hall-Petch σy={sy_hp_now:.1} MPa",
                        state.diff_temp_c, state.diff_time_hr, state.c_surface, state.c_base, state.c_target, state.astm_n
                    ));
                }
            });
        });
    });

    action
}
