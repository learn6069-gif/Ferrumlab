use crate::models::calculators::{
    astm_grain_diameter_um, carbon_equivalent_iiw, case_depth_mm, diffusion_coeff_m2_s,
    hall_petch_mpa,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuizTopic {
    All,
    LeverRule,
    BraggXrd,
    DiffusionFick,
    TttHardenability,
    MechanicalDesign,
}

impl QuizTopic {
    pub const ALL: [QuizTopic; 6] = [
        QuizTopic::All,
        QuizTopic::LeverRule,
        QuizTopic::BraggXrd,
        QuizTopic::DiffusionFick,
        QuizTopic::TttHardenability,
        QuizTopic::MechanicalDesign,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            QuizTopic::All => "Mixed Exam Mode",
            QuizTopic::LeverRule => "Lever Rule & Fe–C",
            QuizTopic::BraggXrd => "Bragg's Law & XRD",
            QuizTopic::DiffusionFick => "Fick's 2nd Law Diffusion",
            QuizTopic::TttHardenability => "TTT / CCT & Quench",
            QuizTopic::MechanicalDesign => "Hall–Petch & Weld CE",
        }
    }
}

#[derive(Debug, Clone)]
pub struct QuizProblem {
    pub topic: QuizTopic,
    pub title: String,
    pub prompt: String,
    pub unit: String,
    pub expected_value: f64,
    pub tolerance_pct: f64,
    pub hints: [String; 3],
    pub worked_solution: String,
}

/// Deterministic fast LCG + time seed so we need no extra rand crate
pub fn next_seed(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

fn rand_range(seed: &mut u64, min: f64, max: f64) -> f64 {
    let r = (next_seed(seed) >> 11) as f64 / ((1u64 << 53) as f64);
    min + r * (max - min)
}

pub fn generate_problem(topic: QuizTopic, seed: &mut u64) -> QuizProblem {
    let chosen = if topic == QuizTopic::All {
        let idx = (next_seed(seed) % 5) as usize;
        [
            QuizTopic::LeverRule,
            QuizTopic::BraggXrd,
            QuizTopic::DiffusionFick,
            QuizTopic::TttHardenability,
            QuizTopic::MechanicalDesign,
        ][idx]
    } else {
        topic
    };

    match chosen {
        QuizTopic::LeverRule | QuizTopic::All => {
            let sub = next_seed(seed) % 2;
            if sub == 0 {
                // Hypoeutectoid steel pearlite fraction
                let c0 = (rand_range(seed, 0.18, 0.65) * 100.0).round() / 100.0;
                let c_alpha = 0.022;
                let c_eut = 0.76;
                let w_pearlite = ((c0 - c_alpha) / (c_eut - c_alpha)) * 100.0;
                let w_pro = 100.0 - w_pearlite;
                QuizProblem {
                    topic: QuizTopic::LeverRule,
                    title: "Fe–Fe₃C Microconstituent Lever Rule".to_string(),
                    prompt: format!(
                        "A hypoeutectoid plain-carbon steel with C₀ = {c0:.2} wt% C is slowly furnace-cooled from 900 °C to just below A₁ (726 °C).\nGiven α-ferrite solubility = 0.022 wt% C and eutectoid composition = 0.76 wt% C, calculate the weight percentage (%) of PEARLITE microconstituent."
                    ),
                    unit: "%".to_string(),
                    expected_value: w_pearlite,
                    tolerance_pct: 2.5,
                    hints: [
                        "Apply the Lever Rule just below 727 °C between α-ferrite (0.022 wt% C) and the eutectoid austenite point (0.76 wt% C) that transforms into Pearlite.".to_string(),
                        format!("W(Pearlite) = (C₀ - 0.022) / (0.76 - 0.022) × 100%, where C₀ = {c0:.2}."),
                        format!("Numerator = {:.3}, Denominator = {:.3} -> W(Pearlite) = {w_pearlite:.1}% (Proeutectoid α = {w_pro:.1}%).", c0 - c_alpha, c_eut - c_alpha),
                    ],
                    worked_solution: format!(
                        "1. Identify endpoints at 726 °C for microconstituents: C_α = 0.022 wt% C, C_eutectoid = 0.76 wt% C.\n\
                         2. Lever Rule for Pearlite (which forms from the 0.76% C γ phase):\n\
                            W_pearlite = (C₀ - C_α) / (C_eutectoid - C_α) × 100\n\
                            = ({c0:.2} - 0.022) / (0.76 - 0.022) × 100 = {w_pearlite:.2}%\n\
                         3. Remainder is proeutectoid α-ferrite = {w_pro:.2}%."
                    ),
                }
            } else {
                // Cu-Ni two-phase Lever Rule
                let c0 = (rand_range(seed, 35.0, 62.0) * 10.0).round() / 10.0;
                let c_alpha = 32.0;
                let c_liq = 65.0;
                let w_liq = ((c0 - c_alpha) / (c_liq - c_alpha)) * 100.0;
                QuizProblem {
                    topic: QuizTopic::LeverRule,
                    title: "Cu–Ni Isomorphous Solidification Lever Rule".to_string(),
                    prompt: format!(
                        "A Cu–Ni alloy of overall composition C₀ = {c0:.1} wt% Ni is held inside the (α + L) mushy zone at 1280 °C.\nIf the solidus at 1280 °C is C_α = 32.0 wt% Ni and the liquidus is C_L = 65.0 wt% Ni (or vice-versa across tie-line span 32 to 65), wait—in Cu-Ni, solid is Ni-rich: C_L = 32.0 wt% Ni and C_α = 65.0 wt% Ni.\nCalculate the weight percentage (%) of SOLID α phase at 1280 °C."
                    ),
                    unit: "%".to_string(),
                    expected_value: w_liq,
                    tolerance_pct: 2.0,
                    hints: [
                        "In Cu–Ni, Ni has the higher melting point (1455 °C vs 1085 °C), so α solid is richer in Ni (65%) than the liquid (32%).".to_string(),
                        format!("Use the opposite arm for α fraction: W_α = (C₀ - C_L) / (C_α - C_L) × 100% with C₀ = {c0:.1}."),
                        format!("W_α = ({c0:.1} - 32.0) / (65.0 - 32.0) × 100 = {w_liq:.1}%."),
                    ],
                    worked_solution: format!(
                        "1. Tie-line at 1280 °C spans C_L = 32.0 wt% Ni to C_α = 65.0 wt% Ni.\n\
                         2. W_α = (C₀ - C_L) / (C_α - C_L) × 100 = ({c0:.1} - 32.0) / (65.0 - 32.0) × 100 = {w_liq:.2}%."
                    ),
                }
            }
        }
        QuizTopic::BraggXrd => {
            let is_fcc = (next_seed(seed) % 2) == 0;
            let (label, a_nm, h, k, l, desc) = if is_fcc {
                ("FCC Copper (Cu)", 0.3615, 1, 1, 1, "first allowed FCC peak (111)")
            } else {
                ("BCC α-Iron (Fe)", 0.2866, 1, 1, 0, "first allowed BCC peak (110)")
            };
            let lambda = 0.15406;
            let d = a_nm / ((h * h + k * k + l * l) as f64).sqrt();
            let two_theta = 2.0 * (lambda / (2.0 * d)).asin().to_degrees();
            QuizProblem {
                topic: QuizTopic::BraggXrd,
                title: format!("Bragg's Law XRD Peak Position — {label}"),
                prompt: format!(
                    "An X-ray diffraction scan uses Cu Kα radiation (λ = 0.15406 nm) on {label} with lattice parameter a = {a_nm:.4} nm.\nCalculate the diffraction angle 2θ (in degrees) for the {desc} (first-order n = 1)."
                ),
                unit: "deg".to_string(),
                expected_value: two_theta,
                tolerance_pct: 1.5,
                hints: [
                    format!("First compute interplanar spacing d_hkl = a / √(h² + k² + l²) for ({h}{k}{l})."),
                    format!("d = {a_nm:.4} / √{} = {d:.5} nm. Then use Bragg's Law: sin(θ) = λ / (2d).", h*h + k*k + l*l),
                    format!("θ = arcsin({:.5}) = {:.2}°, so 2θ = {two_theta:.2}°.", lambda / (2.0 * d), two_theta / 2.0),
                ],
                worked_solution: format!(
                    "1. d_({h}{k}{l}) = a / √({h}²+{k}²+{l}²) = {a_nm:.4} / √{} = {d:.5} nm.\n\
                     2. Bragg's Law (n=1): sin(θ) = λ / (2d) = 0.15406 / (2 × {d:.5}) = {:.5}.\n\
                     3. θ = {:.2}° → 2θ = {two_theta:.2}°.",
                    h*h + k*k + l*l,
                    lambda / (2.0 * d),
                    two_theta / 2.0
                ),
            }
        }
        QuizTopic::DiffusionFick => {
            let temp_c = [900.0, 925.0, 950.0][(next_seed(seed) % 3) as usize];
            let time_hr = [2.0, 4.0, 6.0, 8.0][(next_seed(seed) % 4) as usize];
            let d0 = 2.3e-5;
            let q = 148_000.0;
            let d = diffusion_coeff_m2_s(d0, q, temp_c);
            let depth = case_depth_mm(1.0, 0.20, 0.50, d, time_hr);
            QuizProblem {
                topic: QuizTopic::DiffusionFick,
                title: "Fick's 2nd Law Carburizing Case Depth".to_string(),
                prompt: format!(
                    "An AISI 8620 steel gear (C₀ = 0.20 wt% C) is gas-carburized at T = {temp_c:.0} °C for t = {time_hr:.1} hours with surface carbon Cs = 1.00 wt% C.\nGiven D₀ = 2.3×10⁻⁵ m²/s, Q = 148 kJ/mol, R = 8.314 J/(mol·K), and erf(0.64) ≈ 0.635 (or compute exact erf⁻¹((1.0 - 0.5)/(1.0 - 0.2)) = erf⁻¹(0.625) ≈ 0.627), find the depth x (in mm) where carbon reaches 0.50 wt% C."
                ),
                unit: "mm".to_string(),
                expected_value: depth,
                tolerance_pct: 4.0,
                hints: [
                    "First compute diffusivity D = D₀ · exp(-Q / (R·T_K)), converting °C to Kelvin and Q to 148,000 J/mol.".to_string(),
                    format!("At {temp_c:.0} °C ({:.2} K), D = {d:.3e} m²/s. Set (Cs - Cx)/(Cs - C₀) = (1.0 - 0.5)/(1.0 - 0.2) = 0.625 = erf(x / 2√(Dt)).", temp_c + 273.15),
                    format!("With z ≈ 0.627 and t = {:.0} s, x = 2 · z · √(D·t) = {depth:.3} mm.", time_hr * 3600.0),
                ],
                worked_solution: format!(
                    "1. T = {temp_c:.0} + 273.15 = {:.2} K.\n\
                     2. D = 2.3e-5 × exp(-148000 / (8.31446 × {:.2})) = {d:.3e} m²/s.\n\
                     3. (Cs - Cx)/(Cs - C₀) = (1.00 - 0.50)/(1.00 - 0.20) = 0.625 = erf(z) → z ≈ 0.627.\n\
                     4. x = 2 × 0.627 × √({d:.3e} × {:.0}) m = {depth:.3} mm.",
                    temp_c + 273.15,
                    temp_c + 273.15,
                    time_hr * 3600.0
                ),
            }
        }
        QuizTopic::TttHardenability => {
            let nose_t = [0.9, 1.8, 4.5, 11.5][(next_seed(seed) % 4) as usize];
            let nose_temp = [550.0, 520.0, 480.0, 430.0][(next_seed(seed) % 4) as usize];
            let a1 = 727.0;
            let ccr = (a1 - nose_temp) / nose_t;
            QuizProblem {
                topic: QuizTopic::TttHardenability,
                title: "Critical Cooling Rate from Transformation Nose".to_string(),
                prompt: format!(
                    "A steel alloy has A₁ = {a1:.0} °C and a pearlite/bainite transformation nose located at T_nose = {nose_temp:.0} °C and t_nose = {nose_t:.1} seconds.\nEstimate the minimum Critical Cooling Rate (in °C/s) required to bypass the nose and achieve 100% martensite."
                ),
                unit: "°C/s".to_string(),
                expected_value: ccr,
                tolerance_pct: 3.0,
                hints: [
                    "Critical cooling rate is the linear slope from A₁ to the transformation nose: ΔT / Δt.".to_string(),
                    format!("CCR ≈ (A₁ - T_nose) / t_nose = ({a1:.0} - {nose_temp:.0}) / {nose_t:.1}."),
                    format!("CCR ≈ {ccr:.1} °C/s."),
                ],
                worked_solution: format!(
                    "1. To miss the transformation nose at ({nose_t:.1} s, {nose_temp:.0} °C), cooling from A₁ ({a1:.0} °C) must drop ΔT = {:.0} °C in ≤ {nose_t:.1} s.\n\
                     2. Critical Cooling Rate ≈ ({a1:.0} - {nose_temp:.0}) / {nose_t:.1} = {ccr:.2} °C/s.",
                    a1 - nose_temp
                ),
            }
        }
        QuizTopic::MechanicalDesign => {
            let sub = next_seed(seed) % 2;
            if sub == 0 {
                let astm_n = [5.0, 7.0, 9.0, 11.0][(next_seed(seed) % 4) as usize];
                let sigma0 = 70.0;
                let ky = 18.0;
                let d_um = astm_grain_diameter_um(astm_n);
                let sy = hall_petch_mpa(sigma0, ky, d_um);
                QuizProblem {
                    topic: QuizTopic::MechanicalDesign,
                    title: "Hall–Petch Strengthening from Grain Size".to_string(),
                    prompt: format!(
                        "A low-carbon steel has friction stress σ₀ = {sigma0:.0} MPa, locking parameter k_y = {ky:.0} MPa·√mm, and average grain diameter d = {d_um:.1} µm (ASTM n = {astm_n:.0}).\nCalculate the predicted yield strength σ_y in MPa."
                    ),
                    unit: "MPa".to_string(),
                    expected_value: sy,
                    tolerance_pct: 2.5,
                    hints: [
                        "Convert grain diameter d from µm to mm (1 mm = 1000 µm) so units match k_y (MPa·√mm).".to_string(),
                        format!("d = {:.5} mm. Apply σ_y = σ₀ + k_y / √d.", d_um / 1000.0),
                        format!("σ_y = {sigma0:.0} + {ky:.0} / √({:.5}) = {sy:.1} MPa.", d_um / 1000.0),
                    ],
                    worked_solution: format!(
                        "1. Convert d = {d_um:.1} µm = {:.5} mm.\n\
                         2. σ_y = σ₀ + k_y · d^(-1/2) = {sigma0:.0} + {ky:.0} / √({:.5}) = {sy:.1} MPa.",
                        d_um / 1000.0,
                        d_um / 1000.0
                    ),
                }
            } else {
                let c = (rand_range(seed, 0.22, 0.45) * 100.0).round() / 100.0;
                let mn = 1.20;
                let cr = 0.80;
                let mo = 0.20;
                let ni = 0.30;
                let ce = carbon_equivalent_iiw(c, mn, cr, mo, 0.0, ni, 0.0);
                QuizProblem {
                    topic: QuizTopic::MechanicalDesign,
                    title: "IIW Carbon Equivalent (Weldability)".to_string(),
                    prompt: format!(
                        "A structural alloy steel plate has composition (wt%): C = {c:.2}, Mn = {mn:.2}, Cr = {cr:.2}, Mo = {mo:.2}, Ni = {ni:.2} (V = 0, Cu = 0).\nCompute the IIW Carbon Equivalent CE(IIW)."
                    ),
                    unit: "wt% CE".to_string(),
                    expected_value: ce,
                    tolerance_pct: 2.0,
                    hints: [
                        "IIW formula: CE = C + Mn/6 + (Cr + Mo + V)/5 + (Ni + Cu)/15.".to_string(),
                        format!("Plug in: {c:.2} + {mn:.2}/6 + ({cr:.2}+{mo:.2})/5 + {ni:.2}/15."),
                        format!("CE = {ce:.3}."),
                    ],
                    worked_solution: format!(
                        "CE(IIW) = {c:.2} + {mn:.2}/6 + ({cr:.2} + {mo:.2})/5 + {ni:.2}/15\n\
                         = {c:.2} + {:.3} + {:.3} + {:.3} = {ce:.3}.",
                        mn / 6.0,
                        (cr + mo) / 5.0,
                        ni / 15.0
                    ),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_problems_for_all_topics() {
        let mut seed = 42u64;
        for t in QuizTopic::ALL {
            let p = generate_problem(t, &mut seed);
            assert!(p.expected_value.is_finite() && p.expected_value > 0.0);
            assert!(!p.worked_solution.is_empty());
        }
    }
}
