use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhaseSystemId {
    FeC,
    CuNi,
    AlSi,
    PbSn,
}

impl PhaseSystemId {
    pub const ALL: [PhaseSystemId; 4] = [
        PhaseSystemId::FeC,
        PhaseSystemId::CuNi,
        PhaseSystemId::AlSi,
        PhaseSystemId::PbSn,
    ];

    pub fn title(&self) -> &'static str {
        match self {
            PhaseSystemId::FeC => "Fe–Fe₃C (Iron–Carbon Metastable)",
            PhaseSystemId::CuNi => "Cu–Ni (Isomorphous Solid Solution)",
            PhaseSystemId::AlSi => "Al–Si (Eutectic Casting System)",
            PhaseSystemId::PbSn => "Pb–Sn (Eutectic Solder System)",
        }
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            PhaseSystemId::FeC => "Fe–Fe₃C",
            PhaseSystemId::CuNi => "Cu–Ni",
            PhaseSystemId::AlSi => "Al–Si",
            PhaseSystemId::PbSn => "Pb–Sn",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DiagramCurve {
    pub name: &'static str,
    pub points: Vec<[f64; 2]>,
    pub dashed: bool,
}

#[derive(Debug, Clone)]
pub struct DiagramLabel {
    pub text: &'static str,
    pub comp: f64,
    pub temp: f64,
}

#[derive(Debug, Clone)]
pub struct InvariantPoint {
    pub name: &'static str,
    pub reaction: &'static str,
    pub comp: f64,
    pub temp: f64,
}

#[derive(Debug, Clone)]
pub struct PhaseEvaluation {
    pub system: PhaseSystemId,
    pub comp: f64,
    pub temp: f64,
    pub region_name: String,
    pub phases_present: String,
    pub tie_line: Option<([f64; 2], [f64; 2])>,
    pub left_phase_name: Option<String>,
    pub left_comp: Option<f64>,
    pub left_fraction_pct: Option<f64>,
    pub right_phase_name: Option<String>,
    pub right_comp: Option<f64>,
    pub right_fraction_pct: Option<f64>,
    pub microconstituents: Option<String>,
    pub notes: String,
}

pub fn x_bounds(id: PhaseSystemId) -> (f64, f64) {
    match id {
        PhaseSystemId::FeC => (0.0, 6.67),
        PhaseSystemId::CuNi | PhaseSystemId::AlSi | PhaseSystemId::PbSn => (0.0, 100.0),
    }
}

pub fn y_bounds(id: PhaseSystemId) -> (f64, f64) {
    match id {
        PhaseSystemId::FeC => (400.0, 1620.0),
        PhaseSystemId::CuNi => (1000.0, 1500.0),
        PhaseSystemId::AlSi => (400.0, 1500.0),
        PhaseSystemId::PbSn => (100.0, 360.0),
    }
}

pub fn x_axis_label(id: PhaseSystemId) -> &'static str {
    match id {
        PhaseSystemId::FeC => "Carbon Composition (wt% C)",
        PhaseSystemId::CuNi => "Nickel Composition (wt% Ni)",
        PhaseSystemId::AlSi => "Silicon Composition (wt% Si)",
        PhaseSystemId::PbSn => "Tin Composition (wt% Sn)",
    }
}

pub fn curves(id: PhaseSystemId) -> Vec<DiagramCurve> {
    match id {
        PhaseSystemId::FeC => vec![
            DiagramCurve {
                name: "Liquidus",
                points: vec![
                    [0.0, 1538.0],
                    [0.53, 1493.0],
                    [2.14, 1345.0],
                    [4.30, 1147.0],
                    [5.50, 1340.0],
                    [6.67, 1520.0],
                ],
                dashed: false,
            },
            DiagramCurve {
                name: "Peritectic / δ-Solidus",
                points: vec![[0.0, 1538.0], [0.09, 1493.0], [0.53, 1493.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "δ-Solvus & δ/γ",
                points: vec![[0.0, 1394.0], [0.09, 1493.0], [0.17, 1493.0], [0.0, 1394.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "γ-Solidus",
                points: vec![[0.17, 1493.0], [2.14, 1147.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "Eutectic Line (1147 °C)",
                points: vec![[2.14, 1147.0], [6.67, 1147.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "A3 (α+γ / γ)",
                points: vec![[0.0, 912.0], [0.35, 800.0], [0.76, 727.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "Acm (γ / γ+Fe₃C)",
                points: vec![[0.76, 727.0], [1.45, 950.0], [2.14, 1147.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "A1 Eutectoid Line (727 °C)",
                points: vec![[0.022, 727.0], [6.67, 727.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "α-Ferrite Solvus",
                points: vec![[0.0, 912.0], [0.022, 727.0], [0.008, 400.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "A2 Curie Temp (770 °C)",
                points: vec![[0.0, 770.0], [0.48, 770.0]],
                dashed: true,
            },
            DiagramCurve {
                name: "Fe₃C Boundary (6.67%)",
                points: vec![[6.67, 400.0], [6.67, 1520.0]],
                dashed: false,
            },
        ],
        PhaseSystemId::CuNi => vec![
            DiagramCurve {
                name: "Liquidus",
                points: vec![
                    [0.0, 1085.0],
                    [20.0, 1195.0],
                    [40.0, 1278.0],
                    [60.0, 1345.0],
                    [80.0, 1403.0],
                    [100.0, 1455.0],
                ],
                dashed: false,
            },
            DiagramCurve {
                name: "Solidus",
                points: vec![
                    [0.0, 1085.0],
                    [20.0, 1140.0],
                    [40.0, 1212.0],
                    [60.0, 1290.0],
                    [80.0, 1372.0],
                    [100.0, 1455.0],
                ],
                dashed: false,
            },
        ],
        PhaseSystemId::AlSi => vec![
            DiagramCurve {
                name: "Liquidus",
                points: vec![
                    [0.0, 660.0],
                    [6.0, 622.0],
                    [12.6, 577.0],
                    [30.0, 815.0],
                    [60.0, 1145.0],
                    [100.0, 1414.0],
                ],
                dashed: false,
            },
            DiagramCurve {
                name: "α-Solidus & Solvus",
                points: vec![[0.0, 660.0], [1.65, 577.0], [0.1, 400.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "Eutectic Line (577 °C)",
                points: vec![[1.65, 577.0], [99.8, 577.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "β-Si Boundary",
                points: vec![[100.0, 1414.0], [99.8, 577.0], [99.9, 400.0]],
                dashed: false,
            },
        ],
        PhaseSystemId::PbSn => vec![
            DiagramCurve {
                name: "Liquidus",
                points: vec![
                    [0.0, 327.0],
                    [30.0, 260.0],
                    [61.9, 183.0],
                    [80.0, 206.0],
                    [100.0, 232.0],
                ],
                dashed: false,
            },
            DiagramCurve {
                name: "α-Solidus & Solvus",
                points: vec![[0.0, 327.0], [18.3, 183.0], [2.0, 100.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "Eutectic Line (183 °C)",
                points: vec![[18.3, 183.0], [97.8, 183.0]],
                dashed: false,
            },
            DiagramCurve {
                name: "β-Solidus & Solvus",
                points: vec![[100.0, 232.0], [97.8, 183.0], [99.5, 100.0]],
                dashed: false,
            },
        ],
    }
}

pub fn labels(id: PhaseSystemId) -> Vec<DiagramLabel> {
    match id {
        PhaseSystemId::FeC => vec![
            DiagramLabel { text: "L (Liquid)", comp: 3.1, temp: 1450.0 },
            DiagramLabel { text: "γ (Austenite)", comp: 0.95, temp: 1050.0 },
            DiagramLabel { text: "γ + L", comp: 2.3, temp: 1230.0 },
            DiagramLabel { text: "L + Fe₃C", comp: 5.5, temp: 1240.0 },
            DiagramLabel { text: "α + γ", comp: 0.32, temp: 775.0 },
            DiagramLabel { text: "γ + Fe₃C", comp: 1.55, temp: 850.0 },
            DiagramLabel { text: "α + Fe₃C (Hypoeutectoid)", comp: 0.42, temp: 560.0 },
            DiagramLabel { text: "α + Fe₃C (Hypereutectoid)", comp: 1.45, temp: 560.0 },
            DiagramLabel { text: "γ + Fe₃C (Cast Iron)", comp: 4.3, temp: 940.0 },
            DiagramLabel { text: "α + Fe₃C (Cast Iron)", comp: 4.3, temp: 560.0 },
        ],
        PhaseSystemId::CuNi => vec![
            DiagramLabel { text: "L (Liquid)", comp: 45.0, temp: 1400.0 },
            DiagramLabel { text: "L + α", comp: 48.0, temp: 1275.0 },
            DiagramLabel { text: "α (FCC Solid Solution)", comp: 55.0, temp: 1120.0 },
        ],
        PhaseSystemId::AlSi => vec![
            DiagramLabel { text: "L (Liquid)", comp: 35.0, temp: 1250.0 },
            DiagramLabel { text: "α + L", comp: 6.0, temp: 600.0 },
            DiagramLabel { text: "L + Si", comp: 72.0, temp: 900.0 },
            DiagramLabel { text: "α + Si (Eutectic Matrix)", comp: 50.0, temp: 480.0 },
        ],
        PhaseSystemId::PbSn => vec![
            DiagramLabel { text: "L (Liquid)", comp: 55.0, temp: 295.0 },
            DiagramLabel { text: "α + L", comp: 18.0, temp: 245.0 },
            DiagramLabel { text: "L + β", comp: 85.0, temp: 198.0 },
            DiagramLabel { text: "α (Pb-rich)", comp: 5.0, temp: 150.0 },
            DiagramLabel { text: "α + β", comp: 55.0, temp: 140.0 },
        ],
    }
}

pub fn invariants(id: PhaseSystemId) -> Vec<InvariantPoint> {
    match id {
        PhaseSystemId::FeC => vec![
            InvariantPoint {
                name: "Peritectic",
                reaction: "δ (0.09%) + L (0.53%) ⇌ γ (0.17%)",
                comp: 0.17,
                temp: 1493.0,
            },
            InvariantPoint {
                name: "Eutectic (Ledeburite)",
                reaction: "L (4.30%) ⇌ γ (2.14%) + Fe₃C (6.67%)",
                comp: 4.30,
                temp: 1147.0,
            },
            InvariantPoint {
                name: "Eutectoid (Pearlite)",
                reaction: "γ (0.76%) ⇌ α (0.022%) + Fe₃C (6.67%)",
                comp: 0.76,
                temp: 727.0,
            },
        ],
        PhaseSystemId::CuNi => vec![],
        PhaseSystemId::AlSi => vec![InvariantPoint {
            name: "Eutectic",
            reaction: "L (12.6% Si) ⇌ α-Al (1.65% Si) + β-Si (99.8% Si)",
            comp: 12.6,
            temp: 577.0,
        }],
        PhaseSystemId::PbSn => vec![InvariantPoint {
            name: "Eutectic",
            reaction: "L (61.9% Sn) ⇌ α (18.3% Sn) + β (97.8% Sn)",
            comp: 61.9,
            temp: 183.0,
        }],
    }
}

fn interp_piecewise(pts: &[[f64; 2]], y: f64) -> Option<f64> {
    for w in pts.windows(2) {
        let (x0, y0) = (w[0][0], w[0][1]);
        let (x1, y1) = (w[1][0], w[1][1]);
        let min_y = y0.min(y1);
        let max_y = y0.max(y1);
        if y >= min_y - 1e-6 && y <= max_y + 1e-6 {
            if (y1 - y0).abs() < 1e-9 {
                return Some(0.5 * (x0 + x1));
            }
            let t = (y - y0) / (y1 - y0);
            return Some(x0 + t * (x1 - x0));
        }
    }
    None
}

fn interp_y_at_x(pts: &[[f64; 2]], x: f64) -> Option<f64> {
    for w in pts.windows(2) {
        let (x0, y0) = (w[0][0], w[0][1]);
        let (x1, y1) = (w[1][0], w[1][1]);
        let min_x = x0.min(x1);
        let max_x = x0.max(x1);
        if x >= min_x - 1e-6 && x <= max_x + 1e-6 {
            if (x1 - x0).abs() < 1e-9 {
                return Some(0.5 * (y0 + y1));
            }
            let t = (x - x0) / (x1 - x0);
            return Some(y0 + t * (y1 - y0));
        }
    }
    None
}

fn lever(c0: f64, c_left: f64, c_right: f64) -> (f64, f64) {
    let span = (c_right - c_left).max(1e-6);
    let w_left = ((c_right - c0) / span).clamp(0.0, 1.0) * 100.0;
    let w_right = ((c0 - c_left) / span).clamp(0.0, 1.0) * 100.0;
    (w_left, w_right)
}

pub fn evaluate_point(id: PhaseSystemId, comp: f64, temp: f64) -> PhaseEvaluation {
    let (xmin, xmax) = x_bounds(id);
    let (ymin, ymax) = y_bounds(id);
    let c = comp.clamp(xmin, xmax);
    let t = temp.clamp(ymin, ymax);

    match id {
        PhaseSystemId::FeC => eval_fec(c, t),
        PhaseSystemId::CuNi => eval_cuni(c, t),
        PhaseSystemId::AlSi => eval_alsi(c, t),
        PhaseSystemId::PbSn => eval_pbsn(c, t),
    }
}

fn make_two_phase(
    system: PhaseSystemId,
    comp: f64,
    temp: f64,
    region_name: &str,
    phases_present: &str,
    left_name: &str,
    c_left: f64,
    right_name: &str,
    c_right: f64,
    microconstituents: Option<String>,
    notes: &str,
) -> PhaseEvaluation {
    let (wl, wr) = lever(comp, c_left, c_right);
    PhaseEvaluation {
        system,
        comp,
        temp,
        region_name: region_name.to_string(),
        phases_present: phases_present.to_string(),
        tie_line: Some(([c_left, temp], [c_right, temp])),
        left_phase_name: Some(left_name.to_string()),
        left_comp: Some(c_left),
        left_fraction_pct: Some(wl),
        right_phase_name: Some(right_name.to_string()),
        right_comp: Some(c_right),
        right_fraction_pct: Some(wr),
        microconstituents,
        notes: notes.to_string(),
    }
}

fn make_single_phase(
    system: PhaseSystemId,
    comp: f64,
    temp: f64,
    region_name: &str,
    phases_present: &str,
    notes: &str,
) -> PhaseEvaluation {
    PhaseEvaluation {
        system,
        comp,
        temp,
        region_name: region_name.to_string(),
        phases_present: phases_present.to_string(),
        tie_line: None,
        left_phase_name: Some(phases_present.to_string()),
        left_comp: Some(comp),
        left_fraction_pct: Some(100.0),
        right_phase_name: None,
        right_comp: None,
        right_fraction_pct: None,
        microconstituents: None,
        notes: notes.to_string(),
    }
}

fn eval_fec(c: f64, t: f64) -> PhaseEvaluation {
    let liquidus_hypo = [[0.0, 1538.0], [0.53, 1493.0], [2.14, 1345.0], [4.30, 1147.0]];
    let liquidus_hyper = [[4.30, 1147.0], [5.50, 1340.0], [6.67, 1520.0]];
    let delta_solvus_l = [[0.0, 1538.0], [0.09, 1493.0]];
    let delta_solvus_g = [[0.0, 1394.0], [0.09, 1493.0]];
    let gamma_peritectic_g = [[0.0, 1394.0], [0.17, 1493.0]];
    let gamma_solidus = [[0.17, 1493.0], [2.14, 1147.0]];
    let a3 = [[0.0, 912.0], [0.35, 800.0], [0.76, 727.0]];
    let acm = [[0.76, 727.0], [1.45, 950.0], [2.14, 1147.0]];
    let alpha_solvus = [[0.0, 912.0], [0.022, 727.0], [0.008, 400.0]];

    let t_liq = if c <= 4.30 {
        interp_y_at_x(&liquidus_hypo, c).unwrap_or(1147.0)
    } else {
        interp_y_at_x(&liquidus_hyper, c).unwrap_or(1520.0)
    };

    if t > t_liq {
        return make_single_phase(
            PhaseSystemId::FeC,
            c,
            t,
            "Liquid (L)",
            "100% Liquid Fe–C Melt",
            "Fully molten iron-carbon solution above the liquidus temperature.",
        );
    }

    // Above peritectic 1493 °C
    if t > 1493.0 {
        let c_delta = interp_piecewise(&delta_solvus_l, t).unwrap_or(0.0);
        let c_liq = interp_piecewise(&[[0.0, 1538.0], [0.53, 1493.0]], t).unwrap_or(0.53);
        if c <= c_delta {
            return make_single_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "δ-Ferrite",
                "100% δ-Ferrite (BCC)",
                "High-temperature BCC iron phase stable between 1394 °C and 1538 °C.",
            );
        }
        return make_two_phase(
            PhaseSystemId::FeC,
            c,
            t,
            "δ + L Mushy Zone",
            "δ-Ferrite (BCC) + Liquid",
            "δ-Ferrite",
            c_delta,
            "Liquid",
            c_liq,
            None,
            "High-temperature solidification range prior to the peritectic reaction at 1493 °C.",
        );
    }

    // Between 1394 °C and 1493 °C: check delta, delta+gamma, gamma, gamma+L
    if t > 1394.0 {
        let c_d = interp_piecewise(&delta_solvus_g, t).unwrap_or(0.0);
        let c_g_left = interp_piecewise(&gamma_peritectic_g, t).unwrap_or(0.17);
        let c_g_right = interp_piecewise(&gamma_solidus, t).unwrap_or(0.5);

        if c <= c_d {
            return make_single_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "δ-Ferrite",
                "100% δ-Ferrite (BCC)",
                "Single-phase high-temperature BCC δ-ferrite.",
            );
        } else if c < c_g_left {
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "δ + γ Two-Phase Field",
                "δ-Ferrite (BCC) + γ-Austenite (FCC)",
                "δ-Ferrite",
                c_d,
                "γ-Austenite",
                c_g_left,
                None,
                "Transition from high-temperature BCC δ-ferrite to FCC γ-austenite.",
            );
        } else if c <= c_g_right {
            return make_single_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "γ-Austenite",
                "100% γ-Austenite (FCC)",
                "Single-phase FCC austenite; high carbon solubility and good hot workability.",
            );
        }
    }

    // Between 1147 °C and 1493 °C
    if t > 1147.0 {
        if c <= 4.30 {
            let c_g = interp_piecewise(&gamma_solidus, t).unwrap_or(2.14);
            let c_liq = interp_piecewise(&liquidus_hypo, t).unwrap_or(4.30);
            if c <= c_g {
                return make_single_phase(
                    PhaseSystemId::FeC,
                    c,
                    t,
                    "γ-Austenite",
                    "100% γ-Austenite (FCC)",
                    "Single-phase FCC austenite field — ideal austenitizing region for steels.",
                );
            }
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "γ + L (Hypoeutectic Solidification)",
                "γ-Austenite (FCC) + Liquid",
                "γ-Austenite",
                c_g,
                "Liquid",
                c_liq,
                None,
                "Primary austenite dendrites solidifying in liquid iron-carbon melt.",
            );
        } else {
            let c_liq = interp_piecewise(&liquidus_hyper, t).unwrap_or(4.30);
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "L + Fe₃C (Hypereutectic Solidification)",
                "Liquid + Cementite (Fe₃C)",
                "Liquid",
                c_liq,
                "Fe₃C",
                6.67,
                None,
                "Primary proeutectic cementite needles precipitating from hypereutectic melt.",
            );
        }
    }

    // Between 727 °C (A1) and 1147 °C (Eutectic)
    if t >= 727.0 {
        let c_alpha_max = interp_piecewise(&alpha_solvus, t).unwrap_or(0.022);
        let c_a3 = interp_piecewise(&a3, t).unwrap_or(0.76);
        let c_acm = interp_piecewise(&acm, t).unwrap_or(2.14);

        if t <= 912.0 && c <= c_alpha_max {
            return make_single_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "α-Ferrite",
                "100% α-Ferrite (BCC)",
                "Soft, ductile BCC iron phase. Magnetic below A2 (770 °C).",
            );
        } else if t <= 912.0 && c < c_a3 {
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "α + γ (Intercritical Region)",
                "α-Ferrite (BCC) + γ-Austenite (FCC)",
                "α-Ferrite",
                c_alpha_max,
                "γ-Austenite",
                c_a3,
                None,
                "Intercritical annealing region (used for Dual-Phase steels and partial austenitizing).",
            );
        } else if c <= c_acm {
            return make_single_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "γ-Austenite",
                "100% γ-Austenite (FCC)",
                "Uniform FCC austenite. Target window for full annealing, normalizing, and austenitizing prior to quenching.",
            );
        } else if c <= 2.14 {
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "γ + Fe₃C (Hypereutectoid Steel)",
                "γ-Austenite (FCC) + Proeutectoid Cementite (Fe₃C)",
                "γ-Austenite",
                c_acm,
                "Fe₃C",
                6.67,
                None,
                "Proeutectoid cementite forms along austenite grain boundaries upon slow cooling below Acm.",
            );
        } else {
            return make_two_phase(
                PhaseSystemId::FeC,
                c,
                t,
                "γ + Fe₃C (White Cast Iron above A1)",
                "γ-Austenite + Cementite (Fe₃C) + Transformed Ledeburite",
                "γ-Austenite",
                c_acm,
                "Fe₃C",
                6.67,
                None,
                "Cast iron composition (>2.14 wt% C): austenite dendrites + ledeburite eutectic matrix.",
            );
        }
    }

    // Below 727 °C (A1)
    let c_alpha_low = interp_piecewise(&alpha_solvus, t).unwrap_or(0.008);
    if c <= c_alpha_low {
        return make_single_phase(
            PhaseSystemId::FeC,
            c,
            t,
            "α-Ferrite",
            "100% α-Ferrite (BCC)",
            "Ultra-low carbon ferrite (interstitial-free / ingot iron); very ductile and soft.",
        );
    }

    let micro = if c < 0.76 {
        let (w_pro_alpha, w_pearlite) = lever(c, c_alpha_low, 0.76);
        Some(format!(
            "Hypoeutectoid Steel: {:.1}% Proeutectoid α-Ferrite + {:.1}% Pearlite (α+Fe₃C lamellae)",
            w_pro_alpha, w_pearlite
        ))
    } else if (c - 0.76).abs() < 0.02 {
        Some("Eutectoid Steel (~100% Pearlite: alternating α-Ferrite & Fe₃C lamellae)".to_string())
    } else if c <= 2.14 {
        let (w_pearlite, w_pro_cem) = lever(c, 0.76, 6.67);
        Some(format!(
            "Hypereutectoid Steel: {:.1}% Pearlite + {:.1}% Proeutectoid Cementite (Fe₃C)",
            w_pearlite, w_pro_cem
        ))
    } else {
        Some("Cast Iron (>2.14 wt% C): Pearlite + Proeutectic/Eutectic Fe₃C (White Cast Iron under metastable equilibrium)".to_string())
    };

    let region = if c < 0.76 {
        "α + Fe₃C (Hypoeutectoid Steel)"
    } else if c <= 2.14 {
        "α + Fe₃C (Hypereutectoid Steel)"
    } else {
        "α + Fe₃C (Cast Iron)"
    };

    make_two_phase(
        PhaseSystemId::FeC,
        c,
        t,
        region,
        "α-Ferrite (BCC) + Cementite (Fe₃C)",
        "α-Ferrite",
        c_alpha_low,
        "Fe₃C",
        6.67,
        micro,
        "Equilibrium room-temperature phases: soft ductile α-ferrite and hard brittle orthorhombic Fe₃C (6.67 wt% C).",
    )
}

fn eval_cuni(c: f64, t: f64) -> PhaseEvaluation {
    let liq = [[0.0, 1085.0], [20.0, 1195.0], [40.0, 1278.0], [60.0, 1345.0], [80.0, 1403.0], [100.0, 1455.0]];
    let sol = [[0.0, 1085.0], [20.0, 1140.0], [40.0, 1212.0], [60.0, 1290.0], [80.0, 1372.0], [100.0, 1455.0]];
    let t_liq = interp_y_at_x(&liq, c).unwrap_or(1455.0);
    let t_sol = interp_y_at_x(&sol, c).unwrap_or(1085.0);

    if t > t_liq {
        make_single_phase(
            PhaseSystemId::CuNi,
            c,
            t,
            "Liquid (L)",
            "100% Liquid Cu–Ni Alloy",
            "Complete miscibility in liquid state.",
        )
    } else if t < t_sol {
        make_single_phase(
            PhaseSystemId::CuNi,
            c,
            t,
            "α (FCC Solid Solution)",
            "100% Substitutional α-Solid Solution (FCC)",
            "Hume-Rothery rules satisfied: both FCC, similar atomic radii (~2.5%), electronegativity, and valence — complete solid solubility (e.g., Monel/Cupronickel).",
        )
    } else {
        let c_s = interp_piecewise(&sol, t).unwrap_or(c);
        let c_l = interp_piecewise(&liq, t).unwrap_or(c);
        make_two_phase(
            PhaseSystemId::CuNi,
            c,
            t,
            "L + α (Mushy Solidification Zone)",
            "Liquid + α-FCC Solid Solution",
            "Liquid",
            c_l,
            "α-Solid",
            c_s,
            None,
            "Under non-equilibrium fast cooling, coring (microsegregation) occurs between Ni-rich dendrite cores and Cu-rich interdendritic regions.",
        )
    }
}

fn eval_alsi(c: f64, t: f64) -> PhaseEvaluation {
    let liq_left = [[0.0, 660.0], [6.0, 622.0], [12.6, 577.0]];
    let liq_right = [[12.6, 577.0], [30.0, 815.0], [60.0, 1145.0], [100.0, 1414.0]];
    let alpha_bound = [[0.0, 660.0], [1.65, 577.0], [0.1, 400.0]];
    let beta_bound = [[100.0, 1414.0], [99.8, 577.0], [99.9, 400.0]];

    let t_liq = if c <= 12.6 {
        interp_y_at_x(&liq_left, c).unwrap_or(577.0)
    } else {
        interp_y_at_x(&liq_right, c).unwrap_or(1414.0)
    };

    if t > t_liq {
        return make_single_phase(
            PhaseSystemId::AlSi,
            c,
            t,
            "Liquid (L)",
            "100% Liquid Al–Si Melt",
            "Molten aluminum-silicon casting alloy.",
        );
    }

    if t >= 577.0 {
        if c <= 12.6 {
            let c_a = interp_piecewise(&alpha_bound, t).unwrap_or(1.65);
            let c_l = interp_piecewise(&liq_left, t).unwrap_or(12.6);
            if c <= c_a {
                return make_single_phase(
                    PhaseSystemId::AlSi,
                    c,
                    t,
                    "α-Al Solid Solution",
                    "100% α-Al (FCC)",
                    "Ductile aluminum-rich FCC solid solution.",
                );
            }
            return make_two_phase(
                PhaseSystemId::AlSi,
                c,
                t,
                "α-Al + L (Hypoeutectic)",
                "α-Al (FCC) + Liquid",
                "α-Al",
                c_a,
                "Liquid",
                c_l,
                None,
                "Primary α-Al dendrites in Si-enriched liquid (e.g., A356 / 3xx casting alloys at ~7% Si).",
            );
        } else {
            let c_l = interp_piecewise(&liq_right, t).unwrap_or(12.6);
            let c_b = interp_piecewise(&beta_bound, t).unwrap_or(99.8);
            if c >= c_b {
                return make_single_phase(
                    PhaseSystemId::AlSi,
                    c,
                    t,
                    "β-Si (Diamond Cubic)",
                    "100% Silicon Phase",
                    "Nearly pure diamond-cubic silicon.",
                );
            }
            return make_two_phase(
                PhaseSystemId::AlSi,
                c,
                t,
                "L + β-Si (Hypereutectic)",
                "Liquid + Primary Silicon (β-Si)",
                "Liquid",
                c_l,
                "β-Si",
                c_b,
                None,
                "Primary faceted Si particles form first — prized for wear resistance in engine blocks (e.g., A390 ~17% Si).",
            );
        }
    }

    let c_a = interp_piecewise(&alpha_bound, t).unwrap_or(0.5);
    let c_b = interp_piecewise(&beta_bound, t).unwrap_or(99.85);
    if c <= c_a {
        return make_single_phase(
            PhaseSystemId::AlSi,
            c,
            t,
            "α-Al Solid Solution",
            "100% α-Al (FCC)",
            "Single-phase wrought Al alloy range.",
        );
    }
    if c >= c_b {
        return make_single_phase(
            PhaseSystemId::AlSi,
            c,
            t,
            "β-Si",
            "100% β-Si",
            "Pure silicon phase.",
        );
    }

    let micro = if c < 12.6 {
        let (wp, we) = lever(c, c_a, 12.6);
        Some(format!("Hypoeutectic Al–Si: {:.1}% Primary α-Al + {:.1}% Eutectic (α-Al + Si)", wp, we))
    } else {
        let (we, wp) = lever(c, 12.6, c_b);
        Some(format!("Hypereutectic Al–Si: {:.1}% Eutectic (α-Al + Si) + {:.1}% Primary β-Si", we, wp))
    };

    make_two_phase(
        PhaseSystemId::AlSi,
        c,
        t,
        "α-Al + β-Si",
        "α-Al (FCC) + β-Si (Diamond Cubic)",
        "α-Al",
        c_a,
        "β-Si",
        c_b,
        micro,
        "Na or Sr modification refines eutectic Si plates into fine fibrous morphology for superior ductility.",
    )
}

fn eval_pbsn(c: f64, t: f64) -> PhaseEvaluation {
    let liq_left = [[0.0, 327.0], [30.0, 260.0], [61.9, 183.0]];
    let liq_right = [[61.9, 183.0], [80.0, 206.0], [100.0, 232.0]];
    let alpha_bound = [[0.0, 327.0], [18.3, 183.0], [2.0, 100.0]];
    let beta_bound = [[100.0, 232.0], [97.8, 183.0], [99.5, 100.0]];

    let t_liq = if c <= 61.9 {
        interp_y_at_x(&liq_left, c).unwrap_or(183.0)
    } else {
        interp_y_at_x(&liq_right, c).unwrap_or(232.0)
    };

    if t > t_liq {
        return make_single_phase(
            PhaseSystemId::PbSn,
            c,
            t,
            "Liquid (L)",
            "100% Liquid Pb–Sn Solder",
            "Molten solder alloy above liquidus.",
        );
    }

    if t >= 183.0 {
        if c <= 61.9 {
            let c_a = interp_piecewise(&alpha_bound, t).unwrap_or(18.3);
            let c_l = interp_piecewise(&liq_left, t).unwrap_or(61.9);
            if c <= c_a {
                return make_single_phase(
                    PhaseSystemId::PbSn,
                    c,
                    t,
                    "α (Pb-rich FCC)",
                    "100% α-Solid Solution",
                    "Lead-rich FCC solid solution.",
                );
            }
            return make_two_phase(
                PhaseSystemId::PbSn,
                c,
                t,
                "α + L (Hypoeutectic)",
                "α (Pb-rich) + Liquid",
                "α",
                c_a,
                "Liquid",
                c_l,
                None,
                "Pasty solidification range (used in wiping solders like 70Pb-30Sn).",
            );
        } else {
            let c_l = interp_piecewise(&liq_right, t).unwrap_or(61.9);
            let c_b = interp_piecewise(&beta_bound, t).unwrap_or(97.8);
            if c >= c_b {
                return make_single_phase(
                    PhaseSystemId::PbSn,
                    c,
                    t,
                    "β (Sn-rich BCT)",
                    "100% β-Solid Solution",
                    "Tin-rich BCT solid solution.",
                );
            }
            return make_two_phase(
                PhaseSystemId::PbSn,
                c,
                t,
                "L + β (Hypereutectic)",
                "Liquid + β (Sn-rich)",
                "Liquid",
                c_l,
                "β",
                c_b,
                None,
                "Primary β-Sn crystals solidifying prior to the 183 °C eutectic.",
            );
        }
    }

    let c_a = interp_piecewise(&alpha_bound, t).unwrap_or(5.0);
    let c_b = interp_piecewise(&beta_bound, t).unwrap_or(99.0);
    if c <= c_a {
        return make_single_phase(
            PhaseSystemId::PbSn,
            c,
            t,
            "α (Pb-rich)",
            "100% α-Solid Solution",
            "Single-phase lead-rich FCC solid solution.",
        );
    }
    if c >= c_b {
        return make_single_phase(
            PhaseSystemId::PbSn,
            c,
            t,
            "β (Sn-rich)",
            "100% β-Solid Solution",
            "Single-phase tin-rich BCT solid solution.",
        );
    }

    let micro = if c < 61.9 {
        let (wp, we) = lever(c, c_a, 61.9);
        Some(format!("Hypoeutectic Pb–Sn: {:.1}% Primary α + {:.1}% Eutectic (α + β)", wp, we))
    } else {
        let (we, wp) = lever(c, 61.9, c_b);
        Some(format!("Hypereutectic Pb–Sn: {:.1}% Eutectic (α + β) + {:.1}% Primary β", we, wp))
    };

    make_two_phase(
        PhaseSystemId::PbSn,
        c,
        t,
        "α + β Two-Phase Solid",
        "α (Pb-rich FCC) + β (Sn-rich BCT)",
        "α",
        c_a,
        "β",
        c_b,
        micro,
        "Classic 63Sn-37Pb eutectic solder melts/freezes sharply at 183 °C with zero pasty range.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eutectoid_steel_lever_rule() {
        let ev = evaluate_point(PhaseSystemId::FeC, 0.40, 700.0);
        assert!(ev.left_fraction_pct.unwrap() > 90.0);
        assert!(ev.microconstituents.unwrap().contains("Proeutectoid"));
    }

    #[test]
    fn cuni_lever_rule_sums_to_100() {
        let ev = evaluate_point(PhaseSystemId::CuNi, 50.0, 1280.0);
        let sum = ev.left_fraction_pct.unwrap() + ev.right_fraction_pct.unwrap();
        assert!((sum - 100.0).abs() < 1e-4);
    }
}
