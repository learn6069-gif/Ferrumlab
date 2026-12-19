use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TreatmentProcess {
    Annealing,
    Normalizing,
    QuenchAndTemper,
    Austempering,
    Carburizing,
    SolutionAndAging,
    StressRelief,
}

impl TreatmentProcess {
    pub const ALL: [TreatmentProcess; 7] = [
        TreatmentProcess::Annealing,
        TreatmentProcess::Normalizing,
        TreatmentProcess::QuenchAndTemper,
        TreatmentProcess::Austempering,
        TreatmentProcess::Carburizing,
        TreatmentProcess::SolutionAndAging,
        TreatmentProcess::StressRelief,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            TreatmentProcess::Annealing => "Full Annealing",
            TreatmentProcess::Normalizing => "Normalizing",
            TreatmentProcess::QuenchAndTemper => "Quench & Temper (Q&T)",
            TreatmentProcess::Austempering => "Austempering",
            TreatmentProcess::Carburizing => "Carburizing + Quench",
            TreatmentProcess::SolutionAndAging => "Solutionize + Age (Precipitation)",
            TreatmentProcess::StressRelief => "Stress Relief",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchStatus {
    Planned,
    InFurnace,
    Quenched,
    Tempering,
    Completed,
}

impl BatchStatus {
    pub const ALL: [BatchStatus; 5] = [
        BatchStatus::Planned,
        BatchStatus::InFurnace,
        BatchStatus::Quenched,
        BatchStatus::Tempering,
        BatchStatus::Completed,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            BatchStatus::Planned => "Planned",
            BatchStatus::InFurnace => "In Furnace / Soaking",
            BatchStatus::Quenched => "Quenched",
            BatchStatus::Tempering => "Tempering / Aging",
            BatchStatus::Completed => "Completed & Tested",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalStage {
    pub name: String,
    pub target_temp_c: f64,
    pub ramp_rate_c_min: f64,
    pub hold_minutes: f64,
    pub medium_or_atmosphere: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatTreatmentBatch {
    pub id: String,
    pub sample_code: String,
    pub alloy_grade: String,
    pub process: TreatmentProcess,
    pub status: BatchStatus,
    pub section_thickness_mm: f64,
    pub stages: Vec<ThermalStage>,
    pub target_hardness_hrc: f64,
    pub measured_hardness_hrc: Option<f64>,
    pub etchant: String,
    pub expected_microstructure: String,
    pub lab_notes: String,
    pub created_at: DateTime<Utc>,
    /// Active timer state (not strictly persisted if running, elapsed_seconds tracks progress)
    pub active_stage_idx: usize,
    pub stage_elapsed_sec: f64,
    pub timer_running: bool,
}

impl HeatTreatmentBatch {
    pub fn total_duration_minutes(&self) -> f64 {
        let mut t = 0.0;
        let mut cur_temp = 25.0;
        for s in &self.stages {
            let ramp_time = ((s.target_temp_c - cur_temp).abs() / s.ramp_rate_c_min.max(0.5)).max(0.0);
            t += ramp_time + s.hold_minutes;
            cur_temp = s.target_temp_c;
        }
        t
    }

    pub fn max_temp_c(&self) -> f64 {
        self.stages
            .iter()
            .map(|s| s.target_temp_c)
            .fold(25.0_f64, f64::max)
    }

    /// Generate [time_min, temp_c] profile points for plotting
    pub fn profile_points(&self) -> Vec<[f64; 2]> {
        let mut pts = vec![[0.0, 25.0]];
        let mut t = 0.0;
        let mut cur_temp = 25.0;
        for s in &self.stages {
            let ramp_time = ((s.target_temp_c - cur_temp).abs() / s.ramp_rate_c_min.max(0.5)).max(0.1);
            t += ramp_time;
            pts.push([t, s.target_temp_c]);
            if s.hold_minutes > 0.0 {
                t += s.hold_minutes;
                pts.push([t, s.target_temp_c]);
            }
            cur_temp = s.target_temp_c;
        }
        pts
    }
}

pub fn default_batches() -> Vec<HeatTreatmentBatch> {
    let now = Utc::now();
    vec![
        HeatTreatmentBatch {
            id: "HT-1045-01".to_string(),
            sample_code: "S-1045-QT".to_string(),
            alloy_grade: "AISI 1045 (0.45% C Steel)".to_string(),
            process: TreatmentProcess::QuenchAndTemper,
            status: BatchStatus::InFurnace,
            section_thickness_mm: 20.0,
            stages: vec![
                ThermalStage {
                    name: "Preheat".to_string(),
                    target_temp_c: 550.0,
                    ramp_rate_c_min: 10.0,
                    hold_minutes: 20.0,
                    medium_or_atmosphere: "Air / Anti-scale foil".to_string(),
                },
                ThermalStage {
                    name: "Austenitize".to_string(),
                    target_temp_c: 845.0,
                    ramp_rate_c_min: 12.0,
                    hold_minutes: 35.0,
                    medium_or_atmosphere: "Neutral atmosphere".to_string(),
                },
                ThermalStage {
                    name: "Oil Quench".to_string(),
                    target_temp_c: 50.0,
                    ramp_rate_c_min: 900.0,
                    hold_minutes: 5.0,
                    medium_or_atmosphere: "Agitated Quench Oil (60 °C)".to_string(),
                },
                ThermalStage {
                    name: "Temper".to_string(),
                    target_temp_c: 420.0,
                    ramp_rate_c_min: 10.0,
                    hold_minutes: 60.0,
                    medium_or_atmosphere: "Air cool after temper".to_string(),
                },
            ],
            target_hardness_hrc: 44.0,
            measured_hardness_hrc: Some(43.5),
            etchant: "2% Nital (10 s)".to_string(),
            expected_microstructure: "Tempered Martensite (lath martensite + fine ε/Fe₃C carbides)".to_string(),
            lab_notes: "20 mm bar stock. Check Rockwell C across core vs rim to evaluate hardenability.".to_string(),
            created_at: now,
            active_stage_idx: 1,
            stage_elapsed_sec: 480.0,
            timer_running: false,
        },
        HeatTreatmentBatch {
            id: "HT-6061-02".to_string(),
            sample_code: "AL-6061-T6".to_string(),
            alloy_grade: "AA 6061 (Al-1.0Mg-0.6Si)".to_string(),
            process: TreatmentProcess::SolutionAndAging,
            status: BatchStatus::Planned,
            section_thickness_mm: 12.0,
            stages: vec![
                ThermalStage {
                    name: "Solutionize".to_string(),
                    target_temp_c: 530.0,
                    ramp_rate_c_min: 15.0,
                    hold_minutes: 45.0,
                    medium_or_atmosphere: "Air Muffle Furnace".to_string(),
                },
                ThermalStage {
                    name: "Cold Water Quench".to_string(),
                    target_temp_c: 25.0,
                    ramp_rate_c_min: 1200.0,
                    hold_minutes: 2.0,
                    medium_or_atmosphere: "Room Temp Water (< 3 s transfer)".to_string(),
                },
                ThermalStage {
                    name: "Artificial Aging (T6)".to_string(),
                    target_temp_c: 175.0,
                    ramp_rate_c_min: 8.0,
                    hold_minutes: 480.0,
                    medium_or_atmosphere: "Convection Oven".to_string(),
                },
            ],
            target_hardness_hrc: 15.0,
            measured_hardness_hrc: None,
            etchant: "Keller's Reagent (HF-HCl-HNO₃)".to_string(),
            expected_microstructure: "Supersaturated α-Al + coherent β'' (Mg₂Si) GP-zone precipitates".to_string(),
            lab_notes: "Perform Vickers microhardness (HV) every 60 min during aging to plot age-hardening peak curve.".to_string(),
            created_at: now,
            active_stage_idx: 0,
            stage_elapsed_sec: 0.0,
            timer_running: false,
        },
        HeatTreatmentBatch {
            id: "HT-8620-03".to_string(),
            sample_code: "GEAR-8620-CARB".to_string(),
            alloy_grade: "AISI 8620 (0.20% C Case Steel)".to_string(),
            process: TreatmentProcess::Carburizing,
            status: BatchStatus::Completed,
            section_thickness_mm: 25.0,
            stages: vec![
                ThermalStage {
                    name: "Pack/Gas Carburize".to_string(),
                    target_temp_c: 925.0,
                    ramp_rate_c_min: 12.0,
                    hold_minutes: 240.0,
                    medium_or_atmosphere: "0.95% C-potential Endothermic Gas".to_string(),
                },
                ThermalStage {
                    name: "Cool to Hardening Temp".to_string(),
                    target_temp_c: 830.0,
                    ramp_rate_c_min: 5.0,
                    hold_minutes: 20.0,
                    medium_or_atmosphere: "0.80% C-potential".to_string(),
                },
                ThermalStage {
                    name: "Oil Quench".to_string(),
                    target_temp_c: 60.0,
                    ramp_rate_c_min: 700.0,
                    hold_minutes: 5.0,
                    medium_or_atmosphere: "Warm Oil".to_string(),
                },
                ThermalStage {
                    name: "Low-Temp Stress Temper".to_string(),
                    target_temp_c: 180.0,
                    ramp_rate_c_min: 8.0,
                    hold_minutes: 90.0,
                    medium_or_atmosphere: "Air".to_string(),
                },
            ],
            target_hardness_hrc: 61.0,
            measured_hardness_hrc: Some(60.8),
            etchant: "2% Nital".to_string(),
            expected_microstructure: "High-C Tempered Martensite case (~0.9 mm) over tough Low-C Martensite/Bainite core".to_string(),
            lab_notes: "Effective case depth at 550 HV = 0.88 mm. Minimal retained austenite (<10%).".to_string(),
            created_at: now,
            active_stage_idx: 3,
            stage_elapsed_sec: 5400.0,
            timer_running: false,
        },
    ]
}
