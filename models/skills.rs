use crate::models::ai::AiSkill;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct CatalogSkillEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub instructions: &'static str,
}

pub const SKILL_CATALOG: &[CatalogSkillEntry] = &[
    CatalogSkillEntry {
        id: "ashby_selection",
        name: "Ashby Materials Selection",
        category: "Design",
        description: "Derives material performance indices (E^(1/2)/ρ, σ_y/ρ, etc.) and compares steel, Ti, Al, Mg, and composites.",
        instructions: "\
When comparing candidate alloys for beams, shafts, pressure vessels, or springs, derive the Ashby performance index M explicitly (e.g., E^(1/2)/ρ for light stiff beams, σ_y^(2/3)/ρ for light strong beams), plot trade-off charts using `ferrum_diagram` when requested, and consider cost, manufacturability, and corrosion.",
    },
    CatalogSkillEntry {
        id: "calphad_thermo",
        name: "Thermodynamics & Ellingham / CALPHAD",
        category: "Thermodynamics",
        description: "Explains Gibbs free energy curves G(X,T), common tangent construction, Ellingham diagrams, and chemical potential.",
        instructions: "\
Connect binary phase diagrams to Gibbs free energy curves G(X) at temperature T: explain miscibility gaps, spinodal decomposition (d²G/dX² < 0), eutectic common-tangent equilibrium, and Richardson–Ellingham ΔG° vs T diagrams for oxide reduction (Fe₂O₃, Al₂O₃, TiO₂).",
    },
    CatalogSkillEntry {
        id: "fractography_failure",
        name: "Fractography & Failure Analysis",
        category: "Failure",
        description: "Diagnoses ductile dimples, brittle cleavage, intergranular embrittlement, fatigue striations, and corrosion fatigue.",
        instructions: "\
Act as a forensic failure analyst: differentiate microvoid coalescence (equiaxed/shear dimples), transgranular cleavage (river marks), intergranular brittle fracture (temper embrittlement / HIC / SCC), and fatigue beach marks + microscopic striations. Always ask about environment, load spectrum, and notch geometry.",
    },
    CatalogSkillEntry {
        id: "corrosion_pourbaix",
        name: "Corrosion & Pourbaix Diagrams",
        category: "Corrosion",
        description: "Analyzes galvanic series, passivation, pitting (PREN), sensitization (304/316 SS), and E–pH Pourbaix immunity/passivity.",
        instructions: "\
Explain electrochemical corrosion via Nernst potential, Evans polarization diagrams, Pourbaix E–pH domains (immunity, corrosion, passivation), Pitting Resistance Equivalent Number PREN = %Cr + 3.3%Mo + 16%N, and weld sensitization (Cr₂₃C₆ grain-boundary depletion).",
    },
    CatalogSkillEntry {
        id: "ebsd_xrd_expert",
        name: "XRD, Texture & EBSD Analyst",
        category: "Characterization",
        description: "Interprets Bragg peaks, Scherrer crystallite size, retained austenite quantification, pole figures, and Schmid factors.",
        instructions: "\
Guide students through XRD peak indexing (FCC vs BCC extinction rules), Williamson–Hall / Scherrer grain/strain broadening, retained austenite quantification via integrated intensity of γ(200)/γ(220) vs α(200)/α(211), and Schmid's law τ_R = σ cos(φ) cos(λ).",
    },
    CatalogSkillEntry {
        id: "astm_lab_report",
        name: "ASTM Lab Report Writer",
        category: "Lab Writing",
        description: "Formats lab observations, metallography etchants, Rockwell/Vickers data, and uncertainty notes into clean ASTM-style summaries.",
        instructions: "\
Structure lab summaries clearly with: (1) Objective & Alloy Spec, (2) Thermal/Mechanical Processing History, (3) Metallography & Etchant (ASTM E3/E407), (4) Quantitative Results Table with units & uncertainty, and (5) Microstructure–Property Discussion.",
    },
];

/// Parse a `SKILL.md` file with optional YAML frontmatter (`--- ... ---`).
pub fn parse_skill_markdown(raw: &str, fallback_id: &str) -> Result<AiSkill, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Skill file is empty.".to_string());
    }

    let mut name = fallback_id.to_string();
    let mut description = "Imported SKILL.md skill".to_string();
    let mut body = trimmed.to_string();

    if let Some(after_start) = trimmed.strip_prefix("---") {
        if let Some(end_idx) = after_start.find("\n---") {
            let frontmatter = &after_start[..end_idx];
            body = after_start[end_idx + 4..].trim().to_string();
            for line in frontmatter.lines() {
                let line = line.trim();
                if let Some(v) = line.strip_prefix("name:") {
                    let clean = v.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        name = clean.to_string();
                    }
                } else if let Some(v) = line.strip_prefix("description:") {
                    let clean = v.trim().trim_matches('"').trim_matches('\'');
                    if !clean.is_empty() {
                        description = clean.to_string();
                    }
                }
            }
        }
    } else if let Some(first_h) = trimmed.lines().find(|l| l.trim_start().starts_with("# ")) {
        name = first_h.trim_start().trim_start_matches("# ").trim().to_string();
    }

    if body.is_empty() {
        return Err("Skill instructions body is empty.".to_string());
    }

    let id = format!(
        "skill-{}",
        name.to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
    );

    Ok(AiSkill {
        id,
        name,
        description,
        enabled: true,
        instructions: body,
    })
}

pub fn install_skill_from_file(path: &Path) -> Result<AiSkill, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    if path.extension().and_then(|e| e.to_str()) == Some("json") {
        let mut sk: AiSkill = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid skill JSON: {e}"))?;
        sk.enabled = true;
        return Ok(sk);
    }
    let fallback = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("imported-skill");
    parse_skill_markdown(&raw, fallback)
}

pub fn install_skill_from_url(url: &str) -> Result<AiSkill, String> {
    let url = url.trim();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("URL must start with http:// or https://".to_string());
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build();
    let resp = agent.get(url).call().map_err(|e| format!("Download failed: {e}"))?;
    let body = resp
        .into_string()
        .map_err(|e| format!("Failed reading response: {e}"))?;
    let fallback = url
        .split('/')
        .rfind(|s| !s.is_empty() && !s.eq_ignore_ascii_case("SKILL.md"))
        .unwrap_or("remote-skill");
    parse_skill_markdown(&body, fallback)
}

/// Scan `./skills`, `~/.agents/skills`, and `~/.config/opencode/skills` for `SKILL.md` files.
pub fn scan_local_skill_dirs() -> Vec<(PathBuf, AiSkill)> {
    let mut roots = vec![PathBuf::from("skills")];
    if let Ok(home) = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")) {
        let h = PathBuf::from(home);
        roots.push(h.join(".agents").join("skills"));
        roots.push(h.join(".config").join("opencode").join("skills"));
    }

    let mut found = Vec::new();
    for root in roots {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let skill_md = p.join("SKILL.md");
                    if skill_md.is_file() {
                        if let Ok(sk) = install_skill_from_file(&skill_md) {
                            found.push((skill_md, sk));
                        }
                    }
                } else if p.extension().and_then(|e| e.to_str()) == Some("md")
                    || p.extension().and_then(|e| e.to_str()) == Some("json")
                {
                    if let Ok(sk) = install_skill_from_file(&p) {
                        found.push((p, sk));
                    }
                }
            }
        }
    }
    found
}

pub fn export_skill_to_local_dir(skill: &AiSkill) -> Result<PathBuf, String> {
    let folder_name: String = skill
        .id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    let dir = PathBuf::from("skills").join(folder_name);
    std::fs::create_dir_all(&dir).map_err(|e| format!("mkdir failed: {e}"))?;
    let md_path = dir.join("SKILL.md");
    let content = format!(
        "---\nname: \"{}\"\ndescription: \"{}\"\n---\n\n{}\n",
        skill.name.replace('"', "'"),
        skill.description.replace('"', "'"),
        skill.instructions.trim()
    );
    std::fs::write(&md_path, content).map_err(|e| format!("write failed: {e}"))?;
    Ok(md_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skill_md_frontmatter() {
        let raw = r#"---
name: "Weldability Advisor"
description: "Evaluates CE(IIW) and HAZ cracking risk"
---
Always calculate CE(IIW) before recommending preheat temperatures."#;
        let sk = parse_skill_markdown(raw, "fallback").unwrap();
        assert_eq!(sk.name, "Weldability Advisor");
        assert_eq!(sk.description, "Evaluates CE(IIW) and HAZ cracking risk");
        assert!(sk.instructions.contains("CE(IIW)"));
    }
}
