use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SteelTttId {
    Aisi1080,
    Aisi1045,
    Aisi4140,
    Aisi4340,
    Aisi5140,
}

impl SteelTttId {
    pub const ALL: [SteelTttId; 5] = [
        SteelTttId::Aisi1080,
        SteelTttId::Aisi1045,
        SteelTttId::Aisi4140,
        SteelTttId::Aisi4340,
        SteelTttId::Aisi5140,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            SteelTttId::Aisi1080 => "AISI 1080 (0.80% C Eutectoid)",
            SteelTttId::Aisi1045 => "AISI 1045 (0.45% C Medium-C)",
            SteelTttId::Aisi4140 => "AISI 4140 (0.40% C, 1.0Cr-0.2Mo)",
            SteelTttId::Aisi4340 => "AISI 4340 (0.40% C, 1.8Ni-0.8Cr-0.25Mo)",
            SteelTttId::Aisi5140 => "AISI 5140 (0.40% C, 0.8Cr)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiagramKineticMode {
    TttIsothermal,
    CctContinuous,
    OverlayBoth,
}

impl DiagramKineticMode {
    pub const ALL: [DiagramKineticMode; 3] = [
        DiagramKineticMode::TttIsothermal,
        DiagramKineticMode::CctContinuous,
        DiagramKineticMode::OverlayBoth,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            DiagramKineticMode::TttIsothermal => "TTT (Isothermal)",
            DiagramKineticMode::CctContinuous => "CCT (Continuous Cooling)",
            DiagramKineticMode::OverlayBoth => "Overlay: TTT vs CCT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuenchMedium {
    FurnaceCool,
    AirCool,
    OilQuench,
    WaterQuench,
    BrineQuench,
    AustemperHold,
}

impl QuenchMedium {
    pub const ALL: [QuenchMedium; 6] = [
        QuenchMedium::FurnaceCool,
        QuenchMedium::AirCool,
        QuenchMedium::OilQuench,
        QuenchMedium::WaterQuench,
        QuenchMedium::BrineQuench,
        QuenchMedium::AustemperHold,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            QuenchMedium::FurnaceCool => "Furnace Cool (Annealing ~0.05 °C/s)",
            QuenchMedium::AirCool => "Still Air Cool (Normalizing ~1.5 °C/s)",
            QuenchMedium::OilQuench => "Agitated Oil Quench (~35 °C/s)",
            QuenchMedium::WaterQuench => "Water Quench (~120 °C/s)",
            QuenchMedium::BrineQuench => "Brine Quench (~250 °C/s)",
            QuenchMedium::AustemperHold => "Salt Bath Austempering (Isothermal Hold)",
        }
    }

    pub fn cooling_k(&self) -> f64 {
        match self {
            QuenchMedium::FurnaceCool => 0.00018,
            QuenchMedium::AirCool => 0.0035,
            QuenchMedium::OilQuench => 0.075,
            QuenchMedium::WaterQuench => 0.30,
            QuenchMedium::BrineQuench => 0.65,
            QuenchMedium::AustemperHold => 0.25,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TttSpec {
    pub a1_c: f64,
    pub a3_c: f64,
    pub bs_c: f64,
    pub ms_c: f64,
    pub m50_c: f64,
    pub mf_c: f64,
    pub nose_time_s: f64,
    pub nose_temp_c: f64,
    pub cct_nose_time_s: f64,
    pub cct_nose_temp_c: f64,
    /// [log10(time_s), temp_c]
    pub start_curve: Vec<[f64; 2]>,
    pub finish_curve: Vec<[f64; 2]>,
    pub cct_start_curve: Vec<[f64; 2]>,
    pub cct_finish_curve: Vec<[f64; 2]>,
    pub max_martensite_hrc: f64,
    pub pearlite_hrc: f64,
    pub notes: &'static str,
}

fn shift_to_cct(pts: &[[f64; 2]], dt_log: f64, dtemp: f64) -> Vec<[f64; 2]> {
    pts.iter()
        .map(|[x, y]| [x + dt_log, (y - dtemp).max(200.0)])
        .collect()
}

pub fn get_spec(id: SteelTttId) -> TttSpec {
    match id {
        SteelTttId::Aisi1080 => {
            let start = vec![
                [2.8, 705.0],
                [1.4, 675.0],
                [0.6, 635.0],
                [-0.05, 555.0],
                [0.35, 480.0],
                [1.0, 410.0],
                [2.1, 310.0],
                [2.8, 240.0],
            ];
            let finish = vec![
                [3.6, 705.0],
                [2.2, 675.0],
                [1.3, 635.0],
                [0.7, 555.0],
                [1.3, 480.0],
                [2.1, 410.0],
                [3.2, 310.0],
                [3.9, 240.0],
            ];
            TttSpec {
                a1_c: 727.0,
                a3_c: 727.0,
                bs_c: 540.0,
                ms_c: 220.0,
                m50_c: 155.0,
                mf_c: 80.0,
                nose_time_s: 0.9,
                nose_temp_c: 550.0,
                cct_nose_time_s: 1.8,
                cct_nose_temp_c: 515.0,
                cct_start_curve: shift_to_cct(&start, 0.30, 35.0),
                cct_finish_curve: shift_to_cct(&finish, 0.35, 35.0),
                start_curve: start,
                finish_curve: finish,
                max_martensite_hrc: 65.0,
                pearlite_hrc: 25.0,
                notes: "Very short nose (~0.9 s TTT, ~1.8 s CCT) — shallow hardenability; in CCT, bainite bay is largely suppressed in plain eutectoid carbon steel.",
            }
        }
        SteelTttId::Aisi1045 => {
            let start = vec![
                [2.4, 745.0],
                [1.3, 705.0],
                [0.5, 645.0],
                [0.15, 560.0],
                [0.55, 485.0],
                [1.15, 415.0],
                [1.8, 350.0],
            ];
            let finish = vec![
                [3.3, 710.0],
                [2.1, 670.0],
                [1.3, 615.0],
                [1.0, 555.0],
                [1.55, 485.0],
                [2.3, 415.0],
                [3.1, 350.0],
            ];
            TttSpec {
                a1_c: 727.0,
                a3_c: 785.0,
                bs_c: 560.0,
                ms_c: 335.0,
                m50_c: 270.0,
                mf_c: 195.0,
                nose_time_s: 1.4,
                nose_temp_c: 560.0,
                cct_nose_time_s: 2.8,
                cct_nose_temp_c: 525.0,
                cct_start_curve: shift_to_cct(&start, 0.30, 35.0),
                cct_finish_curve: shift_to_cct(&finish, 0.35, 35.0),
                start_curve: start,
                finish_curve: finish,
                max_martensite_hrc: 58.0,
                pearlite_hrc: 18.0,
                notes: "Medium-carbon shaft/gear steel. On continuous cooling, proeutectoid ferrite precipitates first along prior austenite grain boundaries unless cooled faster than ~75 °C/s.",
            }
        }
        SteelTttId::Aisi4140 => {
            let start = vec![
                [3.2, 715.0],
                [2.1, 670.0],
                [1.45, 615.0],
                [1.9, 555.0],
                [1.15, 500.0],
                [0.75, 445.0],
                [1.05, 385.0],
                [1.6, 345.0],
            ];
            let finish = vec![
                [4.2, 705.0],
                [3.2, 655.0],
                [2.7, 600.0],
                [3.1, 545.0],
                [2.3, 490.0],
                [1.95, 440.0],
                [2.4, 380.0],
                [3.1, 340.0],
            ];
            TttSpec {
                a1_c: 732.0,
                a3_c: 795.0,
                bs_c: 520.0,
                ms_c: 340.0,
                m50_c: 280.0,
                mf_c: 205.0,
                nose_time_s: 5.6,
                nose_temp_c: 445.0,
                cct_nose_time_s: 11.5,
                cct_nose_temp_c: 415.0,
                cct_start_curve: shift_to_cct(&start, 0.32, 30.0),
                cct_finish_curve: shift_to_cct(&finish, 0.36, 30.0),
                start_curve: start,
                finish_curve: finish,
                max_martensite_hrc: 57.0,
                pearlite_hrc: 22.0,
                notes: "Cr-Mo alloying creates a distinct split between upper pearlite bay and lower bainite bay ('bay' around 550 °C). Oil-hardening workhorse steel.",
            }
        }
        SteelTttId::Aisi4340 => {
            let start = vec![
                [3.8, 705.0],
                [2.9, 665.0],
                [2.7, 630.0],
                [3.4, 575.0],
                [2.2, 515.0],
                [1.25, 440.0],
                [1.45, 375.0],
                [2.05, 310.0],
            ];
            let finish = vec![
                [4.9, 695.0],
                [4.1, 650.0],
                [4.0, 615.0],
                [4.6, 560.0],
                [3.3, 495.0],
                [2.75, 435.0],
                [3.15, 370.0],
                [3.9, 305.0],
            ];
            TttSpec {
                a1_c: 724.0,
                a3_c: 775.0,
                bs_c: 495.0,
                ms_c: 290.0,
                m50_c: 225.0,
                mf_c: 145.0,
                nose_time_s: 18.0,
                nose_temp_c: 440.0,
                cct_nose_time_s: 38.0,
                cct_nose_temp_c: 410.0,
                cct_start_curve: shift_to_cct(&start, 0.33, 30.0),
                cct_finish_curve: shift_to_cct(&finish, 0.38, 30.0),
                start_curve: start,
                finish_curve: finish,
                max_martensite_hrc: 56.0,
                pearlite_hrc: 24.0,
                notes: "Ni-Cr-Mo shifts pearlite and bainite bays far right (~18 s TTT bainite nose, ~38 s CCT nose). Through-hardens in oil even in heavy aerospace landing-gear sections.",
            }
        }
        SteelTttId::Aisi5140 => {
            let start = vec![
                [3.0, 725.0],
                [1.9, 680.0],
                [1.15, 625.0],
                [0.65, 535.0],
                [0.85, 465.0],
                [1.4, 395.0],
                [2.1, 340.0],
            ];
            let finish = vec![
                [4.0, 715.0],
                [2.9, 665.0],
                [2.1, 610.0],
                [1.6, 535.0],
                [1.9, 465.0],
                [2.55, 395.0],
                [3.4, 340.0],
            ];
            TttSpec {
                a1_c: 730.0,
                a3_c: 790.0,
                bs_c: 530.0,
                ms_c: 325.0,
                m50_c: 260.0,
                mf_c: 175.0,
                nose_time_s: 4.5,
                nose_temp_c: 510.0,
                cct_nose_time_s: 9.2,
                cct_nose_temp_c: 480.0,
                cct_start_curve: shift_to_cct(&start, 0.31, 30.0),
                cct_finish_curve: shift_to_cct(&finish, 0.35, 30.0),
                start_curve: start,
                finish_curve: finish,
                max_martensite_hrc: 57.0,
                pearlite_hrc: 20.0,
                notes: "Chromium-alloyed medium carbon steel; moderate hardenability suitable for oil quenching automotive axles and spindles.",
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct CoolingPrediction {
    pub curve_points: Vec<[f64; 2]>,
    pub cooling_rate_700_400: f64,
    pub predicted_microstructure: String,
    pub estimated_hrc: f64,
    pub critical_cooling_rate_c_s: f64,
    pub missed_nose: bool,
}

pub fn simulate_cooling(
    id: SteelTttId,
    mode: DiagramKineticMode,
    austenitize_c: f64,
    medium: QuenchMedium,
    hold_temp_c: f64,
    hold_time_s: f64,
) -> CoolingPrediction {
    let spec = get_spec(id);
    let t_start = austenitize_c.max(spec.a3_c + 20.0);
    let k = medium.cooling_k();
    let t_env = if medium == QuenchMedium::AustemperHold {
        hold_temp_c.clamp(spec.ms_c + 20.0, spec.bs_c - 20.0)
    } else {
        25.0
    };

    let (active_nose_time, active_nose_temp) = match mode {
        DiagramKineticMode::TttIsothermal => (spec.nose_time_s, spec.nose_temp_c),
        DiagramKineticMode::CctContinuous | DiagramKineticMode::OverlayBoth => {
            (spec.cct_nose_time_s, spec.cct_nose_temp_c)
        }
    };

    let mut pts = Vec::new();
    let mut t_at_700 = None;
    let mut t_at_400 = None;
    let mut t_at_nose = None;

    for i in 0..=180 {
        let log_t = -1.0 + (i as f64) * (6.0 / 180.0);
        let t_sec = 10f64.powf(log_t);
        let mut temp = t_env + (t_start - t_env) * (-k * t_sec).exp();

        if medium == QuenchMedium::AustemperHold && t_sec > hold_time_s {
            let dt = t_sec - hold_time_s;
            temp = 25.0 + (t_env - 25.0) * (-0.08 * dt).exp();
        }

        if t_at_700.is_none() && temp <= 700.0 {
            t_at_700 = Some(t_sec);
        }
        if t_at_400.is_none() && temp <= 400.0 {
            t_at_400 = Some(t_sec);
        }
        if t_at_nose.is_none() && temp <= active_nose_temp {
            t_at_nose = Some(t_sec);
        }

        pts.push([log_t, temp]);
    }

    let rate = match (t_at_700, t_at_400) {
        (Some(t7), Some(t4)) if t4 > t7 => 300.0 / (t4 - t7),
        _ => k * (t_start - t_env) * 0.5,
    };

    let ccr = (spec.a1_c - active_nose_temp) / active_nose_time.max(0.1);
    let time_to_nose = t_at_nose.unwrap_or(1e6);
    let missed_nose = time_to_nose < active_nose_time;

    let (micro, hrc) = if medium == QuenchMedium::AustemperHold {
        if hold_time_s >= 600.0 && time_to_nose < spec.nose_time_s {
            (
                format!(
                    "100% Bainite (Isothermal Austempering at {:.0} °C for {:.0} s — high toughness, minimal quench distortion)",
                    t_env, hold_time_s
                ),
                48.0,
            )
        } else {
            (
                "Mixed Bainite + Martensite (extend salt-bath hold to cross Bf finish curve)".to_string(),
                54.0,
            )
        }
    } else if missed_nose {
        (
            format!(
                "~100% Untempered Martensite (missed {} nose at {:.1} s; reached nose temp in {:.2} s)",
                if mode == DiagramKineticMode::TttIsothermal { "TTT" } else { "CCT" },
                active_nose_time,
                time_to_nose
            ),
            spec.max_martensite_hrc,
        )
    } else if time_to_nose < active_nose_time * 5.0 {
        (
            "Mixed Fine Pearlite / Bainite + Martensite (partial hardening — core softer than rim)".to_string(),
            0.55 * spec.max_martensite_hrc + 0.45 * spec.pearlite_hrc,
        )
    } else if medium == QuenchMedium::AirCool {
        (
            "Normalized: Fine Pearlite (+ Proeutectoid Ferrite if hypoeutectoid) — uniform grain refinement".to_string(),
            spec.pearlite_hrc + 5.0,
        )
    } else {
        (
            "Full Annealed: Coarse Pearlite (+ Proeutectoid Ferrite) — lowest hardness, best machinability".to_string(),
            spec.pearlite_hrc,
        )
    };

    CoolingPrediction {
        curve_points: pts,
        cooling_rate_700_400: rate,
        predicted_microstructure: micro,
        estimated_hrc: hrc,
        critical_cooling_rate_c_s: ccr,
        missed_nose,
    }
}
