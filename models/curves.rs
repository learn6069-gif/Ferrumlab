use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineeringCurveKind {
    JominyHardenability,
    SnFatigue,
    TemperingResponse,
    CreepStages,
    AgeHardening,
}

impl EngineeringCurveKind {
    pub const ALL: [EngineeringCurveKind; 5] = [
        EngineeringCurveKind::JominyHardenability,
        EngineeringCurveKind::SnFatigue,
        EngineeringCurveKind::TemperingResponse,
        EngineeringCurveKind::CreepStages,
        EngineeringCurveKind::AgeHardening,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            EngineeringCurveKind::JominyHardenability => "Jominy End-Quench Hardenability",
            EngineeringCurveKind::SnFatigue => "S–N Fatigue (Wöhler) Curves",
            EngineeringCurveKind::TemperingResponse => "Tempering & Embrittlement Curves",
            EngineeringCurveKind::CreepStages => "Creep Strain–Time (3 Stages)",
            EngineeringCurveKind::AgeHardening => "Precipitation / Age-Hardening Curve",
        }
    }
}

pub struct CurveSeriesData {
    pub name: &'static str,
    pub points: Vec<[f64; 2]>,
    pub dashed: bool,
}

pub struct CurveBundle {
    pub title: &'static str,
    pub x_label: &'static str,
    pub y_label: &'static str,
    pub x_is_log10: bool,
    pub series: Vec<CurveSeriesData>,
    pub key_mechanisms: &'static str,
    pub exam_takeaways: &'static str,
}

pub fn get_curve_bundle(kind: EngineeringCurveKind) -> CurveBundle {
    match kind {
        EngineeringCurveKind::JominyHardenability => CurveBundle {
            title: "Jominy End-Quench Hardenability (ASTM A255)",
            x_label: "Distance from Water-Quenched End (mm)",
            y_label: "Hardness (HRC)",
            x_is_log10: false,
            series: vec![
                CurveSeriesData {
                    name: "AISI 4340 (High Hardenability)",
                    points: vec![[1.5, 57.0], [6.0, 56.5], [12.0, 56.0], [20.0, 55.0], [30.0, 53.5], [40.0, 51.5], [50.0, 49.5]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "AISI 4140 (Medium-High Hardenability)",
                    points: vec![[1.5, 57.0], [6.0, 55.0], [12.0, 50.0], [20.0, 43.0], [30.0, 38.0], [40.0, 35.0], [50.0, 33.5]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "AISI 8620 (Carburizing Core, 0.20% C)",
                    points: vec![[1.5, 45.0], [6.0, 38.0], [12.0, 29.0], [20.0, 24.0], [30.0, 21.0], [40.0, 19.5], [50.0, 18.5]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "AISI 1040 (Plain Carbon — Shallow)",
                    points: vec![[1.5, 56.0], [4.5, 44.0], [8.0, 31.0], [12.0, 26.0], [20.0, 23.0], [30.0, 21.0], [50.0, 19.0]],
                    dashed: true,
                },
            ],
            key_mechanisms: "The quenched end (J1.5 mm) cools fastest (~300 °C/s) producing maximum martensite hardness (governed mainly by % C). Moving away from the quenched end, cooling rate drops progressively, revealing alloy hardenability (Cr, Mo, Ni, Mn, B delay ferrite/pearlite nucleation).",
            exam_takeaways: "• Max hardness at x ≈ 0 depends almost solely on Carbon content.\n• Slope/depth of plateau depends on alloying elements (4340 > 4140 > 5140 > 1040).\n• Used with Grossman H-factor charts to size bar diameters for through-hardening.",
        },
        EngineeringCurveKind::SnFatigue => CurveBundle {
            title: "S–N Fatigue Curves (Stress Amplitude vs Cycles to Failure)",
            x_label: "Cycles to Failure Nf (log₁₀ scale)",
            y_label: "Stress Amplitude σa (MPa)",
            x_is_log10: true,
            series: vec![
                CurveSeriesData {
                    name: "AISI 4140 Steel (Q&T — Clear Endurance Limit)",
                    points: vec![[3.0, 820.0], [4.0, 720.0], [5.0, 610.0], [6.0, 520.0], [6.5, 505.0], [7.5, 505.0], [8.0, 505.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "AISI 1045 Normalized Steel (Endurance Limit ~310 MPa)",
                    points: vec![[3.0, 560.0], [4.0, 480.0], [5.0, 390.0], [6.0, 320.0], [6.5, 310.0], [8.0, 310.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "AA 6061-T6 Aluminum (No True Endurance Limit)",
                    points: vec![[3.0, 290.0], [4.0, 245.0], [5.0, 195.0], [6.0, 150.0], [7.0, 118.0], [8.0, 96.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "70-30 Brass (FCC — Continuous Decline)",
                    points: vec![[3.0, 320.0], [4.0, 270.0], [5.0, 220.0], [6.0, 175.0], [7.0, 145.0], [8.0, 125.0]],
                    dashed: true,
                },
            ],
            key_mechanisms: "BCC steels show a horizontal 'fatigue/endurance limit' (σe ≈ 0.45–0.50 × UTS) around 10⁶–10⁷ cycles due to interstitial C/N Cottrell atmospheres pinning dislocations. FCC alloys (Al, Cu, Ni) lack a true endurance limit and are rated at a finite fatigue strength (e.g., at 5×10⁸ cycles).",
            exam_takeaways: "• Low-Cycle Fatigue (< 10⁴ cycles): plastic strain dominated (Coffin–Manson).\n• High-Cycle Fatigue (> 10⁵ cycles): elastic stress dominated (Basquin law).\n• Shot peening, carburizing, and polished surfaces raise fatigue life dramatically.",
        },
        EngineeringCurveKind::TemperingResponse => CurveBundle {
            title: "Tempering Response: Hardness & Toughness vs Tempering Temperature",
            x_label: "Tempering Temperature (°C, 1 hr hold)",
            y_label: "Hardness (HRC) / Relative Toughness Index",
            x_is_log10: false,
            series: vec![
                CurveSeriesData {
                    name: "AISI 4340 Hardness (HRC)",
                    points: vec![[25.0, 57.0], [150.0, 56.0], [250.0, 52.0], [350.0, 48.0], [450.0, 43.0], [550.0, 37.0], [650.0, 29.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "H13 Tool Steel Hardness (Secondary Hardening Peak!)",
                    points: vec![[25.0, 55.0], [200.0, 53.0], [350.0, 50.0], [500.0, 54.0], [540.0, 55.5], [600.0, 46.0], [650.0, 36.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "4340 Charpy Toughness Index (Notice 350°C TME Dip)",
                    points: vec![[25.0, 8.0], [180.0, 22.0], [260.0, 24.0], [350.0, 15.0], [450.0, 34.0], [550.0, 54.0], [650.0, 68.0]],
                    dashed: true,
                },
            ],
            key_mechanisms: "Stage 1 (100–250°C): ε-carbide precipitation relieves tetragonal BCT strain. Stage 2 (200–300°C): retained austenite decomposes. Stage 3 (250–350°C): cementite films form at lath boundaries causing Tempered Martensite Embrittlement (TME — avoid 260–370°C!). Stage 4 (>400°C): carbide spheroidization; Mo/V/W tool steels show secondary hardening at 500–540°C.",
            exam_takeaways: "• Avoid tempering structural alloy steels in 260–370 °C (TME) and slow-cooling through 475–550 °C (reversible temper embrittlement from P/Sb/Sn segregation).\n• Secondary hardening in Cr-Mo-V steels replaces Fe₃C with fine coherent alloy carbides.",
        },
        EngineeringCurveKind::CreepStages => CurveBundle {
            title: "High-Temperature Creep Curves (T > 0.4 Tm): Strain vs Time",
            x_label: "Time (hours)",
            y_label: "Creep Strain ε (%)",
            x_is_log10: false,
            series: vec![
                CurveSeriesData {
                    name: "High Stress / High T (Short Rupture Life)",
                    points: vec![[0.0, 0.2], [5.0, 1.4], [15.0, 2.6], [30.0, 4.1], [42.0, 6.2], [48.0, 9.5]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "Medium Stress / Medium T (Clear 3 Stages)",
                    points: vec![[0.0, 0.15], [12.0, 1.0], [40.0, 1.6], [85.0, 2.4], [120.0, 3.2], [140.0, 4.8], [150.0, 7.5]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "Low Stress / Lower T (Long Steady-State)",
                    points: vec![[0.0, 0.1], [20.0, 0.65], [70.0, 0.95], [140.0, 1.25], [200.0, 1.55]],
                    dashed: true,
                },
            ],
            key_mechanisms: "Stage I (Primary): strain rate decreases as dislocation density & strain hardening build up. Stage II (Secondary / Steady-State): balance between work hardening and thermal recovery (dislocation climb); governed by Norton's law ε̇_s = A·σⁿ·exp(-Qc/RT). Stage III (Tertiary): necking, grain-boundary void cavitation, and rapid creep rupture.",
            exam_takeaways: "• Unlike room-temp design, COARSE grains (or single-crystal Ni superalloys!) IMPROVE creep resistance by reducing grain-boundary sliding.\n• Larson–Miller Parameter: P = T_K · (C + log₁₀ t_r) extrapolates rupture life.",
        },
        EngineeringCurveKind::AgeHardening => CurveBundle {
            title: "Precipitation / Age-Hardening Curve (Al–4% Cu / AA 6061)",
            x_label: "Aging Time at 175 °C (log₁₀ hours)",
            y_label: "Hardness (HV) / Yield Strength (MPa)",
            x_is_log10: true,
            series: vec![
                CurveSeriesData {
                    name: "Peak Aging at 175 °C (T6 Temper)",
                    points: vec![[-1.0, 68.0], [-0.3, 78.0], [0.2, 95.0], [0.7, 118.0], [0.95, 126.0], [1.3, 120.0], [1.8, 102.0], [2.4, 82.0]],
                    dashed: false,
                },
                CurveSeriesData {
                    name: "Higher Temp Overaging (220 °C — Faster Peak, Lower Max)",
                    points: vec![[-1.0, 68.0], [-0.5, 92.0], [0.0, 110.0], [0.4, 104.0], [1.0, 86.0], [1.8, 72.0]],
                    dashed: true,
                },
            ],
            key_mechanisms: "Precipitation sequence from Supersaturated Solid Solution (SSSS): GP Zones (coherent Cu/Mg-Si clusters) → θ'' (coherent strain fields, peak T6 hardness!) → θ' (semi-coherent) → θ (CuAl₂ / Mg₂Si incoherent coarse precipitates = Overaging, Orowan looping replaces dislocation shearing).",
            exam_takeaways: "• Underaged: dislocations shear coherent GP/θ'' precipitates (strength rises with precipitate size).\n• Peak Aged (T6): transition from shearing to Orowan bowing.\n• Overaged (T7): coarser incoherent particles lower strength but improve stress-corrosion cracking resistance.",
        },
    }
}
