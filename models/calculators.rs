use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TensilePreset {
    Aisi1018Annealed,
    Aisi4140Qt,
    Aa6061T6,
    Ti6Al4V,
    GrayCastIron,
}

impl TensilePreset {
    pub const ALL: [TensilePreset; 5] = [
        TensilePreset::Aisi1018Annealed,
        TensilePreset::Aisi4140Qt,
        TensilePreset::Aa6061T6,
        TensilePreset::Ti6Al4V,
        TensilePreset::GrayCastIron,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            TensilePreset::Aisi1018Annealed => "AISI 1018 Steel (Annealed)",
            TensilePreset::Aisi4140Qt => "AISI 4140 Steel (Q&T 425°C)",
            TensilePreset::Aa6061T6 => "AA 6061-T6 Aluminum",
            TensilePreset::Ti6Al4V => "Ti-6Al-4V (Annealed)",
            TensilePreset::GrayCastIron => "ASTM Class 30 Gray Cast Iron",
        }
    }

    pub fn sample_points(&self) -> Vec<[f64; 2]> {
        match self {
            TensilePreset::Aisi1018Annealed => vec![
                [0.0, 0.0],
                [0.0010, 205.0],
                [0.0015, 305.0],
                [0.0020, 320.0],
                [0.0050, 315.0],
                [0.0150, 345.0],
                [0.0400, 395.0],
                [0.0800, 430.0],
                [0.1400, 450.0],
                [0.1800, 442.0],
                [0.2400, 395.0],
                [0.2800, 340.0],
            ],
            TensilePreset::Aisi4140Qt => vec![
                [0.0, 0.0],
                [0.0020, 415.0],
                [0.0040, 830.0],
                [0.0065, 1010.0],
                [0.0120, 1090.0],
                [0.0300, 1145.0],
                [0.0600, 1165.0],
                [0.0900, 1130.0],
                [0.1250, 1010.0],
                [0.1450, 890.0],
            ],
            TensilePreset::Aa6061T6 => vec![
                [0.0, 0.0],
                [0.0020, 138.0],
                [0.0038, 260.0],
                [0.0058, 276.0],
                [0.0150, 290.0],
                [0.0450, 305.0],
                [0.0800, 310.0],
                [0.1100, 302.0],
                [0.1350, 275.0],
            ],
            TensilePreset::Ti6Al4V => vec![
                [0.0, 0.0],
                [0.0040, 455.0],
                [0.0075, 845.0],
                [0.0100, 890.0],
                [0.0250, 935.0],
                [0.0550, 965.0],
                [0.0850, 955.0],
                [0.1150, 905.0],
                [0.1350, 835.0],
            ],
            TensilePreset::GrayCastIron => vec![
                [0.0, 0.0],
                [0.0005, 55.0],
                [0.0012, 118.0],
                [0.0022, 175.0],
                [0.0035, 210.0],
                [0.0045, 222.0],
            ],
        }
    }
}

#[derive(Debug, Clone)]
pub struct TensileMetrics {
    pub eng_curve: Vec<[f64; 2]>,
    pub true_curve: Vec<[f64; 2]>,
    pub offset_line: Vec<[f64; 2]>,
    pub youngs_modulus_gpa: f64,
    pub yield_strength_mpa: f64,
    pub uts_mpa: f64,
    pub uts_strain: f64,
    pub fracture_elongation_pct: f64,
    pub resilience_mj_m3: f64,
    pub toughness_mj_m3: f64,
    pub hollomon_k_mpa: f64,
    pub hollomon_n: f64,
}

pub fn parse_strain_stress_csv(raw: &str) -> Vec<[f64; 2]> {
    let mut pts = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed
            .split(|c: char| c == ',' || c == ';' || c == '\t' || c == ' ')
            .filter(|s| !s.is_empty())
            .collect();
        if parts.len() >= 2 {
            if let (Ok(e), Ok(s)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                if e.is_finite() && s.is_finite() && e >= 0.0 {
                    pts.push([e, s]);
                }
            }
        }
    }
    pts.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap_or(std::cmp::Ordering::Equal));
    pts
}

pub fn analyze_tensile(points: &[[f64; 2]]) -> Option<TensileMetrics> {
    if points.len() < 3 {
        return None;
    }

    // Estimate Young's modulus from initial linear region (first positive point(s))
    let mut slopes = Vec::new();
    for p in points.iter().skip(1).take(3) {
        if p[0] > 1e-6 && p[1] > 0.0 {
            slopes.push(p[1] / p[0]);
        }
    }
    let e_mpa = if slopes.is_empty() {
        200_000.0
    } else {
        // Use steepest initial slope among first 2 intervals as elastic modulus estimate
        slopes
            .into_iter()
            .take(2)
            .fold(0.0_f64, f64::max)
            .max(1000.0)
    };

    // UTS
    let (uts_idx, uts_pt) = points
        .iter()
        .enumerate()
        .max_by(|a, b| a.1[1].partial_cmp(&b.1[1]).unwrap_or(std::cmp::Ordering::Equal))?;
    let uts_mpa = uts_pt[1];
    let uts_strain = uts_pt[0];

    // 0.2% offset yield strength: find intersection of sigma_offset = E * (eps - 0.002) with curve
    let mut yield_mpa = uts_mpa;
    for w in points.windows(2) {
        let (e0, s0) = (w[0][0], w[0][1]);
        let (e1, s1) = (w[1][0], w[1][1]);
        let off0 = e_mpa * (e0 - 0.002);
        let off1 = e_mpa * (e1 - 0.002);
        if off0 <= s0 && off1 >= s1 {
            let denom = (off1 - off0) - (s1 - s0);
            let t = if denom.abs() > 1e-9 {
                ((s0 - off0) / denom).clamp(0.0, 1.0)
            } else {
                0.5
            };
            yield_mpa = s0 + t * (s1 - s0);
            break;
        }
    }

    let max_offset_strain = (yield_mpa / e_mpa + 0.002) * 1.15;
    let offset_line = vec![[0.002, 0.0], [max_offset_strain, e_mpa * (max_offset_strain - 0.002)]];

    // True stress-strain up to UTS (uniform deformation)
    let mut true_curve = Vec::new();
    for p in points.iter().take(uts_idx + 1) {
        let e_eng = p[0];
        let s_eng = p[1];
        let e_true = (1.0 + e_eng).ln();
        let s_true = s_eng * (1.0 + e_eng);
        true_curve.push([e_true, s_true]);
    }

    // Hollomon fit: ln(sigma_T) = ln(K) + n * ln(eps_T) in plastic region up to UTS
    let plastic_true: Vec<[f64; 2]> = true_curve
        .iter()
        .copied()
        .filter(|p| p[0] > 0.004 && p[1] > yield_mpa * 0.9)
        .collect();
    let (hollomon_k_mpa, hollomon_n) = if plastic_true.len() >= 2 {
        let n_pts = plastic_true.len() as f64;
        let sum_x: f64 = plastic_true.iter().map(|p| p[0].ln()).sum();
        let sum_y: f64 = plastic_true.iter().map(|p| p[1].ln()).sum();
        let sum_xx: f64 = plastic_true.iter().map(|p| p[0].ln().powi(2)).sum();
        let sum_xy: f64 = plastic_true.iter().map(|p| p[0].ln() * p[1].ln()).sum();
        let denom = n_pts * sum_xx - sum_x * sum_x;
        if denom.abs() > 1e-9 {
            let n_exp = ((n_pts * sum_xy - sum_x * sum_y) / denom).clamp(0.01, 0.8);
            let k_val = ((sum_y - n_exp * sum_x) / n_pts).exp();
            (k_val, n_exp)
        } else {
            (uts_mpa * 1.2, 0.15)
        }
    } else {
        (uts_mpa * 1.1, 0.10)
    };

    // Toughness (MJ/m3 = MPa * strain)
    let mut toughness = 0.0;
    for w in points.windows(2) {
        let de = (w[1][0] - w[0][0]).max(0.0);
        toughness += 0.5 * (w[0][1] + w[1][1]) * de;
    }

    let resilience = (yield_mpa * yield_mpa) / (2.0 * e_mpa);
    let fracture_elongation_pct = points.last().map(|p| p[0] * 100.0).unwrap_or(0.0);

    Some(TensileMetrics {
        eng_curve: points.to_vec(),
        true_curve,
        offset_line,
        youngs_modulus_gpa: e_mpa / 1000.0,
        yield_strength_mpa: yield_mpa,
        uts_mpa,
        uts_strain,
        fracture_elongation_pct,
        resilience_mj_m3: resilience,
        toughness_mj_m3: toughness,
        hollomon_k_mpa,
        hollomon_n,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrystalStructure {
    Fcc,
    Bcc,
    Hcp,
    DiamondCubic,
}

impl CrystalStructure {
    pub const ALL: [CrystalStructure; 4] = [
        CrystalStructure::Fcc,
        CrystalStructure::Bcc,
        CrystalStructure::Hcp,
        CrystalStructure::DiamondCubic,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            CrystalStructure::Fcc => "FCC (Face-Centered Cubic)",
            CrystalStructure::Bcc => "BCC (Body-Centered Cubic)",
            CrystalStructure::Hcp => "HCP (Hexagonal Close-Packed)",
            CrystalStructure::DiamondCubic => "Diamond Cubic (DC)",
        }
    }

    pub fn apf(&self) -> f64 {
        match self {
            CrystalStructure::Fcc | CrystalStructure::Hcp => 0.7405,
            CrystalStructure::Bcc => 0.6802,
            CrystalStructure::DiamondCubic => 0.3401,
        }
    }

    pub fn coordination_number(&self) -> u8 {
        match self {
            CrystalStructure::Fcc | CrystalStructure::Hcp => 12,
            CrystalStructure::Bcc => 8,
            CrystalStructure::DiamondCubic => 4,
        }
    }

    pub fn atoms_per_cell(&self) -> f64 {
        match self {
            CrystalStructure::Fcc => 4.0,
            CrystalStructure::Bcc => 2.0,
            CrystalStructure::Hcp => 6.0,
            CrystalStructure::DiamondCubic => 8.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrdSource {
    CuKAlpha,
    MoKAlpha,
    CoKAlpha,
}

impl XrdSource {
    pub const ALL: [XrdSource; 3] = [XrdSource::CuKAlpha, XrdSource::MoKAlpha, XrdSource::CoKAlpha];

    pub fn label(&self) -> &'static str {
        match self {
            XrdSource::CuKAlpha => "Cu Kα (λ = 0.15406 nm)",
            XrdSource::MoKAlpha => "Mo Kα (λ = 0.07107 nm)",
            XrdSource::CoKAlpha => "Co Kα (λ = 0.17890 nm)",
        }
    }

    pub fn wavelength_nm(&self) -> f64 {
        match self {
            XrdSource::CuKAlpha => 0.15406,
            XrdSource::MoKAlpha => 0.07107,
            XrdSource::CoKAlpha => 0.17890,
        }
    }
}

#[derive(Debug, Clone)]
pub struct XrdPeak {
    pub hkl: String,
    pub d_nm: f64,
    pub two_theta_deg: f64,
}

pub fn compute_theoretical_density_g_cm3(
    structure: CrystalStructure,
    a_nm: f64,
    c_over_a: f64,
    atomic_weight_g_mol: f64,
) -> f64 {
    let n = structure.atoms_per_cell();
    let a_cm = a_nm * 1e-7;
    let vol_cm3 = match structure {
        CrystalStructure::Hcp => {
            let c_cm = a_cm * c_over_a;
            (3.0 * 3.0_f64.sqrt() / 2.0) * a_cm * a_cm * c_cm
        }
        _ => a_cm.powi(3),
    };
    let n_a = 6.02214076e23;
    (n * atomic_weight_g_mol) / (vol_cm3 * n_a)
}

pub fn compute_xrd_peaks(
    structure: CrystalStructure,
    a_nm: f64,
    c_over_a: f64,
    lambda_nm: f64,
) -> Vec<XrdPeak> {
    let mut peaks = Vec::new();
    match structure {
        CrystalStructure::Fcc | CrystalStructure::Bcc | CrystalStructure::DiamondCubic => {
            let candidates = [
                (1, 1, 0),
                (1, 1, 1),
                (2, 0, 0),
                (2, 1, 1),
                (2, 2, 0),
                (3, 1, 0),
                (3, 1, 1),
                (2, 2, 2),
                (4, 0, 0),
                (3, 3, 1),
                (4, 2, 0),
            ];
            for (h, k, l) in candidates {
                let allowed = match structure {
                    CrystalStructure::Fcc => {
                        let all_even = h % 2 == 0 && k % 2 == 0 && l % 2 == 0;
                        let all_odd = h % 2 == 1 && k % 2 == 1 && l % 2 == 1;
                        all_even || all_odd
                    }
                    CrystalStructure::Bcc => (h + k + l) % 2 == 0,
                    CrystalStructure::DiamondCubic => {
                        let all_odd = h % 2 == 1 && k % 2 == 1 && l % 2 == 1;
                        let all_even_4 = h % 2 == 0
                            && k % 2 == 0
                            && l % 2 == 0
                            && (h + k + l) % 4 == 0;
                        all_odd || all_even_4
                    }
                    CrystalStructure::Hcp => true,
                };
                if !allowed {
                    continue;
                }
                let denom = ((h * h + k * k + l * l) as f64).sqrt();
                let d_nm = a_nm / denom;
                let sin_t = lambda_nm / (2.0 * d_nm);
                if sin_t > 0.0 && sin_t < 0.999 {
                    let two_theta = 2.0 * sin_t.asin().to_degrees();
                    peaks.push(XrdPeak {
                        hkl: format!("({h}{k}{l})"),
                        d_nm,
                        two_theta_deg: two_theta,
                    });
                }
            }
        }
        CrystalStructure::Hcp => {
            let c_nm = a_nm * c_over_a;
            let hkl_list = [
                (1, 0, 0),
                (0, 0, 2),
                (1, 0, 1),
                (1, 0, 2),
                (1, 1, 0),
                (1, 0, 3),
                (1, 1, 2),
                (2, 0, 1),
            ];
            for (h, k, l) in hkl_list {
                let inv_d2 = (4.0 / 3.0) * ((h * h + h * k + k * k) as f64) / (a_nm * a_nm)
                    + ((l * l) as f64) / (c_nm * c_nm);
                let d_nm = 1.0 / inv_d2.sqrt();
                let sin_t = lambda_nm / (2.0 * d_nm);
                if sin_t > 0.0 && sin_t < 0.999 {
                    let two_theta = 2.0 * sin_t.asin().to_degrees();
                    peaks.push(XrdPeak {
                        hkl: format!("({h}{k}{l})"),
                        d_nm,
                        two_theta_deg: two_theta,
                    });
                }
            }
        }
    }
    peaks.sort_by(|a, b| {
        a.two_theta_deg
            .partial_cmp(&b.two_theta_deg)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    peaks
}

/// High-accuracy Abramowitz & Stegun erf(x) approximation (max error < 1.5e-7)
pub fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t
        + 0.254829592)
        * t;
    let y = 1.0 - poly * (-x * x).exp();
    sign * y
}

/// Inverse erf via Newton-Raphson for carburizing case depth calculation
pub fn inv_erf(y: f64) -> f64 {
    let y = y.clamp(-0.999999, 0.999999);
    let mut x = y * 0.9;
    let two_over_sqrt_pi = 2.0 / std::f64::consts::PI.sqrt();
    for _ in 0..25 {
        let err = erf_approx(x) - y;
        let deriv = two_over_sqrt_pi * (-x * x).exp();
        if deriv.abs() < 1e-12 {
            break;
        }
        x -= err / deriv;
    }
    x
}

pub fn diffusion_coeff_m2_s(d0_m2_s: f64, q_j_mol: f64, temp_c: f64) -> f64 {
    let r = 8.3144626;
    let t_k = (temp_c + 273.15).max(1.0);
    d0_m2_s * (-q_j_mol / (r * t_k)).exp()
}

pub fn carburizing_profile(
    c_surface: f64,
    c_base: f64,
    d_m2_s: f64,
    time_hours: f64,
    max_depth_mm: f64,
) -> Vec<[f64; 2]> {
    let t_sec = (time_hours * 3600.0).max(1.0);
    let denom = 2.0 * (d_m2_s * t_sec).sqrt();
    let mut pts = Vec::new();
    for i in 0..=80 {
        let x_mm = (i as f64) * (max_depth_mm / 80.0);
        let x_m = x_mm * 1e-3;
        let z = x_m / denom.max(1e-12);
        let c = c_surface - (c_surface - c_base) * erf_approx(z);
        pts.push([x_mm, c]);
    }
    pts
}

pub fn case_depth_mm(c_surface: f64, c_base: f64, c_target: f64, d_m2_s: f64, time_hours: f64) -> f64 {
    if (c_surface - c_base).abs() < 1e-9 {
        return 0.0;
    }
    let ratio = ((c_surface - c_target) / (c_surface - c_base)).clamp(0.001, 0.999);
    let z = inv_erf(ratio);
    let t_sec = (time_hours * 3600.0).max(1.0);
    let x_m = 2.0 * z * (d_m2_s * t_sec).sqrt();
    x_m * 1000.0
}

pub fn carbon_equivalent_iiw(c: f64, mn: f64, cr: f64, mo: f64, v: f64, ni: f64, cu: f64) -> f64 {
    c + mn / 6.0 + (cr + mo + v) / 5.0 + (ni + cu) / 15.0
}

pub fn hollomon_jaffe_parameter(temp_c: f64, time_hours: f64, c_const: f64) -> f64 {
    let t_k = (temp_c + 273.15).max(1.0);
    t_k * (c_const + time_hours.max(0.01).log10())
}

pub fn hall_petch_mpa(sigma0_mpa: f64, ky_mpa_sqrt_mm: f64, grain_diam_um: f64) -> f64 {
    let d_mm = (grain_diam_um * 1e-3).max(1e-6);
    sigma0_mpa + ky_mpa_sqrt_mm / d_mm.sqrt()
}

pub fn astm_grain_diameter_um(astm_n: f64) -> f64 {
    // N_A (grains/mm^2 at 1x) = 2^(n-1) * (100/25.4)^2 = 2^(n-1) * 15.500031
    let grains_per_mm2 = 2.0_f64.powf(astm_n - 1.0) * 15.500031;
    let avg_area_mm2 = 1.0 / grains_per_mm2.max(1e-9);
    avg_area_mm2.sqrt() * 1000.0
}

/// Approximate Steel Hardness conversion (ASTM E140 approximate fit for steels 20-65 HRC)
pub fn hrc_to_hv_hb_uts(hrc: f64) -> (f64, f64, f64) {
    let c = hrc.clamp(20.0, 68.0);
    let hv = 113.0 + 4.35 * c + 0.088 * c * c;
    let hb = (hv * 0.95).min(680.0);
    let uts_mpa = 3.45 * hb;
    (hv, hb, uts_mpa)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tensile_metrics_reasonable_for_1018() {
        let pts = TensilePreset::Aisi1018Annealed.sample_points();
        let m = analyze_tensile(&pts).unwrap();
        assert!(m.youngs_modulus_gpa > 150.0 && m.youngs_modulus_gpa < 240.0);
        assert!(m.uts_mpa > 440.0 && m.uts_mpa < 460.0);
        assert!(m.yield_strength_mpa > 280.0 && m.yield_strength_mpa < 340.0);
    }

    #[test]
    fn erf_known_values() {
        assert!((erf_approx(0.0) - 0.0).abs() < 1e-6);
        assert!((erf_approx(1.0) - 0.84270079).abs() < 1e-5);
        let z = inv_erf(0.5);
        assert!((erf_approx(z) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn xrd_fcc_peaks_exist() {
        let peaks = compute_xrd_peaks(CrystalStructure::Fcc, 0.3615, 1.633, 0.15406);
        assert!(!peaks.is_empty());
        assert_eq!(peaks[0].hkl, "(111)");
    }
}
