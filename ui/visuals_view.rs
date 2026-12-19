use crate::models::calculators::CrystalStructure;
use crate::ui::theme::{
    card_frame, metric_badge, section_heading, AMBER_FURNACE, CORAL_ALERT, CYAN_ACCENT, EMERALD_OK,
    VIOLET_PHASE,
};
use egui::{pos2, vec2, Color32, Pos2, Rect, RichText, Sense, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualSubTab {
    Microstructure2D,
    CrystalLattice3D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicroTreatment {
    FurnaceAnnealed,
    AirNormalized,
    AustemperedBainite,
    OilWaterQuenched,
    TemperedMartensite,
    Spheroidized,
}

impl MicroTreatment {
    pub const ALL: [MicroTreatment; 6] = [
        MicroTreatment::FurnaceAnnealed,
        MicroTreatment::AirNormalized,
        MicroTreatment::AustemperedBainite,
        MicroTreatment::OilWaterQuenched,
        MicroTreatment::TemperedMartensite,
        MicroTreatment::Spheroidized,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            MicroTreatment::FurnaceAnnealed => "Furnace Annealed (Coarse Pearlite / Ferrite)",
            MicroTreatment::AirNormalized => "Air Normalized (Fine Pearlite)",
            MicroTreatment::AustemperedBainite => "Austempered (Acicular Bainite)",
            MicroTreatment::OilWaterQuenched => "Quenched (Martensite + Retained γ)",
            MicroTreatment::TemperedMartensite => "Quench & Tempered (Tempered Martensite)",
            MicroTreatment::Spheroidized => "Spheroidize Annealed (Globular Fe₃C)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtchantMode {
    Nital2Pct,
    Picral4Pct,
}

impl EtchantMode {
    pub fn label(&self) -> &'static str {
        match self {
            EtchantMode::Nital2Pct => "2% Nital (Highlights Grain Boundaries & Ferrite)",
            EtchantMode::Picral4Pct => "4% Picral (Highlights Carbide Lamellae)",
        }
    }
}

pub struct VisualsState {
    pub sub_tab: VisualSubTab,
    // 2D Microstructure
    pub carbon_wt_pct: f64,
    pub treatment: MicroTreatment,
    pub etchant: EtchantMode,
    pub magnification_x: f32,
    // 3D Crystal
    pub crystal: CrystalStructure,
    pub yaw: f32,
    pub pitch: f32,
    pub auto_rotate: bool,
    pub show_interstitials: bool,
    pub show_slip_plane: bool,
}

impl Default for VisualsState {
    fn default() -> Self {
        Self {
            sub_tab: VisualSubTab::Microstructure2D,
            carbon_wt_pct: 0.45,
            treatment: MicroTreatment::FurnaceAnnealed,
            etchant: EtchantMode::Nital2Pct,
            magnification_x: 500.0,
            crystal: CrystalStructure::Fcc,
            yaw: 0.55,
            pitch: 0.35,
            auto_rotate: false,
            show_interstitials: true,
            show_slip_plane: true,
        }
    }
}

pub enum VisualsAction {
    None,
    SendToAi(String),
    SyncFromPhaseTab,
}

pub fn show_visuals_view(ui: &mut Ui, state: &mut VisualsState) -> VisualsAction {
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut state.sub_tab,
            VisualSubTab::Microstructure2D,
            "2D Optical Microstructure Simulator",
        );
        ui.selectable_value(
            &mut state.sub_tab,
            VisualSubTab::CrystalLattice3D,
            "3D Crystal Lattice & Slip Planes",
        );
    });
    ui.add_space(4.0);

    match state.sub_tab {
        VisualSubTab::Microstructure2D => show_microstructure_2d(ui, state),
        VisualSubTab::CrystalLattice3D => show_crystal_3d(ui, state),
    }
}

fn hash2d(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut n = (ix.wrapping_mul(374761393))
        .wrapping_add(iy.wrapping_mul(668265263))
        .wrapping_add(seed as i32 * 1442695041);
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    ((n ^ (n >> 16)) as u32) as f32 / (u32::MAX as f32)
}

fn show_microstructure_2d(ui: &mut Ui, state: &mut VisualsState) -> VisualsAction {
    let mut action = VisualsAction::None;

    let pearlite_frac = if state.carbon_wt_pct <= 0.022 {
        0.0
    } else if state.carbon_wt_pct < 0.76 {
        ((state.carbon_wt_pct - 0.022) / (0.76 - 0.022)).clamp(0.0, 1.0)
    } else {
        ((6.67 - state.carbon_wt_pct) / (6.67 - 0.76)).clamp(0.0, 1.0)
    };
    let pro_frac = 1.0 - pearlite_frac;

    ui.columns(2, |cols| {
        let left_ui = &mut cols[0];
        card_frame(left_ui).show(left_ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Virtual Optical Metallograph");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{:.0}× Magnification", state.magnification_x))
                            .small()
                            .color(AMBER_FURNACE),
                    );
                });
            });

            let size = ui.available_width().min(480.0).max(300.0);
            let (rect, _resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
            let painter = ui.painter_at(rect);

            // Circular optical microscope eyepiece mask or framed micrograph
            let bg = match state.etchant {
                EtchantMode::Nital2Pct => Color32::from_rgb(225, 228, 232),
                EtchantMode::Picral4Pct => Color32::from_rgb(218, 214, 202),
            };
            painter.rect_filled(rect, 8.0, bg);

            // Generate deterministic grain seeds in a 5x5 grid
            let cols_n = 5i32;
            let rows_n = 5i32;
            let cell_w = rect.width() / cols_n as f32;
            let cell_h = rect.height() / rows_n as f32;
            let mut centers = Vec::new();
            for gy in 0..rows_n {
                for gx in 0..cols_n {
                    let jx = 0.2 + 0.6 * hash2d(gx, gy, 11);
                    let jy = 0.2 + 0.6 * hash2d(gx, gy, 29);
                    let p = pos2(
                        rect.left() + (gx as f32 + jx) * cell_w,
                        rect.top() + (gy as f32 + jy) * cell_h,
                    );
                    let rnd = hash2d(gx, gy, 73);
                    let angle = hash2d(gx, gy, 97) * std::f32::consts::PI;
                    centers.push((p, rnd, angle, gx, gy));
                }
            }

            let scale_factor = (state.magnification_x / 500.0).clamp(0.4, 2.2);

            // Draw grain fills & microconstituents
            match state.treatment {
                MicroTreatment::FurnaceAnnealed | MicroTreatment::AirNormalized => {
                    let lamella_spacing = if state.treatment == MicroTreatment::FurnaceAnnealed {
                        (8.0 * scale_factor).max(4.5)
                    } else {
                        (4.2 * scale_factor).max(2.5)
                    };

                    for &(center, rnd, angle, gx, gy) in &centers {
                        let is_pearlite = rnd < pearlite_frac as f32;
                        let radius = cell_w * 0.68;
                        // Clip local colony polygon approximations as overlapping Voronoi-ish discs/hexagons
                        let mut poly = Vec::new();
                        for k in 0..8 {
                            let a = (k as f32) * std::f32::consts::TAU / 8.0 + rnd * 0.4;
                            let r_mod = radius * (0.85 + 0.2 * hash2d(gx * 8 + k, gy, 5));
                            poly.push(pos2(center.x + r_mod * a.cos(), center.y + r_mod * a.sin()));
                        }
                        if is_pearlite {
                            let colony_tint = if state.etchant == EtchantMode::Picral4Pct {
                                Color32::from_rgb(168, 162, 150)
                            } else {
                                Color32::from_rgb(185, 190, 198)
                            };
                            painter.add(egui::Shape::convex_polygon(
                                poly,
                                colony_tint,
                                Stroke::NONE,
                            ));

                            // Draw alternating Fe3C lamellae inside colony radius
                            let dir = vec2(angle.cos(), angle.sin());
                            let perp = vec2(-dir.y, dir.x);
                            let n_lines = (radius / lamella_spacing) as i32;
                            for i in -n_lines..=n_lines {
                                let offset = perp * (i as f32 * lamella_spacing);
                                let half_len = (radius * radius - (i as f32 * lamella_spacing).powi(2))
                                    .max(0.0)
                                    .sqrt()
                                    * 0.86;
                                if half_len > 3.0 {
                                    painter.line_segment(
                                        [center + offset - dir * half_len, center + offset + dir * half_len],
                                        Stroke::new(
                                            if state.treatment == MicroTreatment::FurnaceAnnealed {
                                                1.8
                                            } else {
                                                1.2
                                            },
                                            Color32::from_rgb(42, 46, 54),
                                        ),
                                    );
                                }
                            }
                        } else {
                            // Proeutectoid ferrite (light) or proeutectoid Fe3C (bright white)
                            let fill = if state.carbon_wt_pct > 0.76 {
                                Color32::from_rgb(245, 245, 248)
                            } else {
                                Color32::from_rgb(232, 236, 240)
                            };
                            painter.add(egui::Shape::convex_polygon(
                                poly,
                                fill,
                                Stroke::NONE,
                            ));
                        }
                    }

                    // Grain boundaries (or thick bright Fe3C grain boundary network for hypereutectoid)
                    let gb_stroke = if state.carbon_wt_pct > 0.76 {
                        Stroke::new(2.8, Color32::from_rgb(248, 250, 252))
                    } else if state.etchant == EtchantMode::Nital2Pct {
                        Stroke::new(1.5, Color32::from_rgb(45, 52, 64))
                    } else {
                        Stroke::new(0.8, Color32::from_rgb(100, 100, 100))
                    };
                    draw_voronoi_boundaries(&painter, rect, &centers, gb_stroke);
                }
                MicroTreatment::OilWaterQuenched => {
                    // Dark/gray lath or plate martensite needles + white retained austenite islands
                    painter.rect_filled(rect, 8.0, Color32::from_rgb(196, 200, 206));
                    draw_voronoi_boundaries(
                        &painter,
                        rect,
                        &centers,
                        Stroke::new(1.2, Color32::from_rgb(75, 80, 90)),
                    );

                    // Martensite needles inside prior austenite grains
                    let n_needles = (220.0 / scale_factor.sqrt()) as i32;
                    for i in 0..n_needles {
                        let px = rect.left() + hash2d(i, 3, 101) * rect.width();
                        let py = rect.top() + hash2d(i, 7, 211) * rect.height();
                        // Pick ~60° martensite habit variants
                        let variant = (i % 3) as f32 * 1.047 + 0.25;
                        let len = (14.0 + 18.0 * hash2d(i, 9, 307)) * scale_factor.sqrt();
                        let dv = vec2(variant.cos(), variant.sin()) * (len * 0.5);
                        let col = if i % 4 == 0 {
                            Color32::from_rgb(55, 60, 72)
                        } else if i % 4 == 1 {
                            Color32::from_rgb(95, 102, 114)
                        } else {
                            Color32::from_rgb(130, 136, 148)
                        };
                        painter.line_segment(
                            [pos2(px, py) - dv, pos2(px, py) + dv],
                            Stroke::new(1.7, col),
                        );
                    }
                    // High-carbon retained austenite bright pockets
                    if state.carbon_wt_pct > 0.65 {
                        for i in 0..25 {
                            let px = rect.left() + hash2d(i, 19, 401) * rect.width();
                            let py = rect.top() + hash2d(i, 23, 503) * rect.height();
                            painter.circle_filled(
                                pos2(px, py),
                                4.5,
                                Color32::from_rgb(244, 246, 250),
                            );
                        }
                    }
                }
                MicroTreatment::TemperedMartensite => {
                    painter.rect_filled(rect, 8.0, Color32::from_rgb(172, 176, 182));
                    draw_voronoi_boundaries(
                        &painter,
                        rect,
                        &centers,
                        Stroke::new(1.2, Color32::from_rgb(70, 74, 84)),
                    );
                    for i in 0..260 {
                        let px = rect.left() + hash2d(i, 5, 613) * rect.width();
                        let py = rect.top() + hash2d(i, 11, 709) * rect.height();
                        let a = (i % 4) as f32 * 0.785;
                        let dv = vec2(a.cos(), a.sin()) * 7.0;
                        painter.line_segment(
                            [pos2(px, py) - dv, pos2(px, py) + dv],
                            Stroke::new(1.3, Color32::from_rgb(105, 110, 120)),
                        );
                        // Fine precipitated Fe3C carbides
                        painter.circle_filled(
                            pos2(px + 2.0, py - 1.5),
                            1.2,
                            Color32::from_rgb(38, 40, 48),
                        );
                    }
                }
                MicroTreatment::AustemperedBainite => {
                    painter.rect_filled(rect, 8.0, Color32::from_rgb(206, 210, 216));
                    draw_voronoi_boundaries(
                        &painter,
                        rect,
                        &centers,
                        Stroke::new(1.2, Color32::from_rgb(68, 72, 82)),
                    );
                    // Feathery bainite sheaves radiating from grain boundaries
                    for &(center, _, angle, _, _) in &centers {
                        for k in 0..10 {
                            let a = angle + (k as f32 - 4.5) * 0.14;
                            let dir = vec2(a.cos(), a.sin());
                            let len = 34.0 * scale_factor.sqrt();
                            painter.line_segment(
                                [center - dir * (len * 0.4), center + dir * len],
                                Stroke::new(1.6, Color32::from_rgb(60, 66, 78)),
                            );
                        }
                    }
                }
                MicroTreatment::Spheroidized => {
                    painter.rect_filled(rect, 8.0, Color32::from_rgb(232, 235, 240));
                    draw_voronoi_boundaries(
                        &painter,
                        rect,
                        &centers,
                        Stroke::new(1.1, Color32::from_rgb(90, 96, 108)),
                    );
                    let count = (60.0 + state.carbon_wt_pct as f32 * 220.0) as i32;
                    for i in 0..count {
                        let px = rect.left() + hash2d(i, 13, 811) * rect.width();
                        let py = rect.top() + hash2d(i, 17, 907) * rect.height();
                        let r = (1.6 + 1.8 * hash2d(i, 29, 991)) * scale_factor.sqrt();
                        painter.circle_filled(
                            pos2(px, py),
                            r,
                            Color32::from_rgb(48, 52, 60),
                        );
                        painter.circle_stroke(
                            pos2(px, py),
                            r,
                            Stroke::new(0.6, Color32::from_rgb(25, 28, 34)),
                        );
                    }
                }
            }

            // Optical Scale Bar overlay
            let bar_rect = Rect::from_min_size(
                pos2(rect.right() - 125.0, rect.bottom() - 34.0),
                vec2(115.0, 24.0),
            );
            painter.rect_filled(bar_rect, 4.0, Color32::from_rgba_unmultiplied(15, 20, 28, 210));
            let um_label = format!("{:.0} µm", 25000.0 / state.magnification_x);
            painter.line_segment(
                [
                    pos2(bar_rect.left() + 10.0, bar_rect.bottom() - 7.0),
                    pos2(bar_rect.right() - 10.0, bar_rect.bottom() - 7.0),
                ],
                Stroke::new(2.5, Color32::WHITE),
            );
            painter.text(
                pos2(bar_rect.center().x, bar_rect.top() + 8.0),
                egui::Align2::CENTER_CENTER,
                um_label,
                egui::FontId::proportional(11.0),
                Color32::WHITE,
            );
        });

        let ctrl_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(ctrl_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Microstructure Controls");
                ui.add(
                    egui::Slider::new(&mut state.carbon_wt_pct, 0.02..=1.50)
                        .text("Carbon Content (wt% C)")
                        .step_by(0.01),
                );
                ui.add(
                    egui::Slider::new(&mut state.magnification_x, 100.0..=1000.0)
                        .text("Optical Magnification (×)"),
                );
                ui.add_space(4.0);
                ui.label(RichText::new("Thermal History / Heat Treatment:").strong());
                for t in MicroTreatment::ALL {
                    ui.radio_value(&mut state.treatment, t, t.label());
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Etchant:").strong());
                ui.radio_value(&mut state.etchant, EtchantMode::Nital2Pct, EtchantMode::Nital2Pct.label());
                ui.radio_value(&mut state.etchant, EtchantMode::Picral4Pct, EtchantMode::Picral4Pct.label());

                ui.add_space(6.0);
                if ui.button("Sync Carbon wt% from Phase Diagram Tab").clicked() {
                    action = VisualsAction::SyncFromPhaseTab;
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Microstructure & Etch Interpretation");
                match state.treatment {
                    MicroTreatment::FurnaceAnnealed | MicroTreatment::AirNormalized => {
                        let pro_name = if state.carbon_wt_pct < 0.76 {
                            "Proeutectoid α-Ferrite (Bright White Grains)"
                        } else {
                            "Proeutectoid Cementite Network (Bright Grain Boundaries)"
                        };
                        ui.horizontal_wrapped(|ui| {
                            metric_badge(ui, "Pearlite Colonies", &format!("{:.1}%", pearlite_frac * 100.0), AMBER_FURNACE);
                            ui.add_space(12.0);
                            metric_badge(ui, "Proeutectoid Phase", &format!("{:.1}%", pro_frac * 100.0), CYAN_ACCENT);
                        });
                        ui.label(format!("Microconstituents: {pro_name} + Alternating α/Fe₃C Pearlite lamellae."));
                        ui.label(
                            RichText::new(
                                "Normalizing (air cool) produces finer interlamellar spacing than furnace annealing, yielding higher strength and toughness.",
                            )
                            .weak(),
                        );
                    }
                    MicroTreatment::OilWaterQuenched => {
                        ui.label("Acicular / Lath Martensite (BCT supersaturated carbon) + Retained Austenite islands.");
                        ui.label(
                            RichText::new(
                                "Low-C (<0.6% C) forms parallel lath packets; high-C (>0.8% C) forms lenticular plates with more retained austenite.",
                            )
                            .weak(),
                        );
                    }
                    MicroTreatment::TemperedMartensite => {
                        ui.label("Fine dispersion of Fe₃C carbides in a recovered BCC ferrite lath matrix — optimal strength-toughness balance.");
                    }
                    MicroTreatment::AustemperedBainite => {
                        ui.label("Sheaves of fine ferrite needles with interlath/intralath carbides formed isothermally between Bs and Ms.");
                    }
                    MicroTreatment::Spheroidized => {
                        ui.label("Globular Fe₃C particles in continuous soft α-ferrite matrix — lowest hardness, ideal for cold heading & machining high-C steels.");
                    }
                }

                ui.add_space(6.0);
                if ui.button("Ask AI to Explain This Micrograph").clicked() {
                    action = VisualsAction::SendToAi(format!(
                        "Explain the optical micrograph for {:.2} wt% C steel with treatment '{}', etched in {} at {:.0}x magnification. Compare its hardness, toughness, and carbide morphology.",
                        state.carbon_wt_pct,
                        state.treatment.label(),
                        state.etchant.label(),
                        state.magnification_x
                    ));
                }
            });
        });
    });

    action
}

fn draw_voronoi_boundaries(
    painter: &egui::Painter,
    rect: Rect,
    centers: &[(Pos2, f32, f32, i32, i32)],
    stroke: Stroke,
) {
    for i in 0..centers.len() {
        for j in (i + 1)..centers.len() {
            let p1 = centers[i].0;
            let p2 = centers[j].0;
            let d = p1.distance(p2);
            if d < rect.width() * 0.28 && d > 1.0 {
                let mid = pos2(0.5 * (p1.x + p2.x), 0.5 * (p1.y + p2.y));
                let dir = (p2 - p1) / d;
                let perp = vec2(-dir.y, dir.x) * (d * 0.34);
                painter.line_segment([mid - perp, mid + perp], stroke);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Atom3D {
    pos: [f32; 3],
    radius: f32,
    color: Color32,
    _kind: &'static str,
}

fn rotate_pt(p: [f32; 3], yaw: f32, pitch: f32) -> [f32; 3] {
    // Rotate around Y (yaw)
    let cy = yaw.cos();
    let sy = yaw.sin();
    let x1 = p[0] * cy + p[2] * sy;
    let z1 = -p[0] * sy + p[2] * cy;
    let y1 = p[1];
    // Rotate around X (pitch)
    let cp = pitch.cos();
    let sp = pitch.sin();
    let y2 = y1 * cp - z1 * sp;
    let z2 = y1 * sp + z1 * cp;
    [x1, y2, z2]
}

fn project_pt(p: [f32; 3], center: Pos2, scale: f32) -> (Pos2, f32) {
    let cam_dist = 4.2;
    let z_depth = (cam_dist - p[2]).max(0.8);
    let persp = cam_dist / z_depth;
    let sx = center.x + p[0] * scale * persp;
    let sy = center.y - p[1] * scale * persp;
    (pos2(sx, sy), persp)
}

fn show_crystal_3d(ui: &mut Ui, state: &mut VisualsState) -> VisualsAction {
    let mut action = VisualsAction::None;

    if state.auto_rotate {
        state.yaw += 0.015;
        ui.ctx().request_repaint();
    }

    ui.columns(2, |cols| {
        let left_ui = &mut cols[0];
        card_frame(left_ui).show(left_ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, &format!("Interactive 3D Unit Cell — {}", state.crystal.name()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Drag mouse to rotate 3D lattice").small().weak());
                });
            });

            let size = ui.available_width().min(480.0).max(300.0);
            let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::drag());
            if resp.dragged() {
                let delta = resp.drag_delta();
                state.yaw += delta.x * 0.012;
                state.pitch = (state.pitch + delta.y * 0.012).clamp(-1.45, 1.45);
            }

            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 8.0, Color32::from_rgb(12, 16, 24));
            let center = rect.center();
            let scale = size * 0.25;

            // Build unit cell wireframe edges + atoms centered around (0,0,0) in [-0.5, 0.5]
            let mut edges: Vec<([f32; 3], [f32; 3])> = Vec::new();
            let mut atoms: Vec<Atom3D> = Vec::new();

            if state.crystal == CrystalStructure::Hcp {
                let r_hex = 0.65;
                let h_half = 0.55;
                let mut top_ring = Vec::new();
                let mut bot_ring = Vec::new();
                for k in 0..6 {
                    let a = k as f32 * std::f32::consts::TAU / 6.0;
                    let tp = [r_hex * a.cos(), h_half, r_hex * a.sin()];
                    let bp = [r_hex * a.cos(), -h_half, r_hex * a.sin()];
                    top_ring.push(tp);
                    bot_ring.push(bp);
                    atoms.push(Atom3D { pos: tp, radius: 14.0, color: CYAN_ACCENT, _kind: "Host" });
                    atoms.push(Atom3D { pos: bp, radius: 14.0, color: CYAN_ACCENT, _kind: "Host" });
                }
                for k in 0..6 {
                    let nxt = (k + 1) % 6;
                    edges.push((top_ring[k], top_ring[nxt]));
                    edges.push((bot_ring[k], bot_ring[nxt]));
                    edges.push((top_ring[k], bot_ring[k]));
                }
                // Basal face centers
                atoms.push(Atom3D { pos: [0.0, h_half, 0.0], radius: 14.0, color: CYAN_ACCENT, _kind: "Host" });
                atoms.push(Atom3D { pos: [0.0, -h_half, 0.0], radius: 14.0, color: CYAN_ACCENT, _kind: "Host" });
                // 3 mid-plane B-layer atoms
                for k in 0..3 {
                    let a = (k as f32 * std::f32::consts::TAU / 3.0) + std::f32::consts::PI / 6.0;
                    let r_mid = r_hex * 0.577;
                    atoms.push(Atom3D {
                        pos: [r_mid * a.cos(), 0.0, r_mid * a.sin()],
                        radius: 14.0,
                        color: EMERALD_OK,
                        _kind: "B-Layer",
                    });
                }

                if state.show_slip_plane {
                    // Basal plane (0001) highlight
                    let proj_hex: Vec<Pos2> = bot_ring
                        .iter()
                        .map(|&p| project_pt(rotate_pt(p, state.yaw, state.pitch), center, scale).0)
                        .collect();
                    painter.add(egui::Shape::convex_polygon(
                        proj_hex,
                        Color32::from_rgba_unmultiplied(245, 158, 11, 55),
                        Stroke::new(2.0, AMBER_FURNACE),
                    ));
                }
            } else {
                // Cubic unit cell corners
                let c = [-0.5f32, 0.5];
                for &x in &c {
                    for &y in &c {
                        for &z in &c {
                            atoms.push(Atom3D {
                                pos: [x, y, z],
                                radius: 14.5,
                                color: CYAN_ACCENT,
                                _kind: "Corner",
                            });
                        }
                    }
                }
                // 12 Cube edges
                for &a in &c {
                    for &b in &c {
                        edges.push(([-0.5, a, b], [0.5, a, b]));
                        edges.push(([a, -0.5, b], [a, 0.5, b]));
                        edges.push(([a, b, -0.5], [a, b, 0.5]));
                    }
                }

                match state.crystal {
                    CrystalStructure::Fcc => {
                        for p in [
                            [0.0, 0.0, 0.5],
                            [0.0, 0.0, -0.5],
                            [0.0, 0.5, 0.0],
                            [0.0, -0.5, 0.0],
                            [0.5, 0.0, 0.0],
                            [-0.5, 0.0, 0.0],
                        ] {
                            atoms.push(Atom3D {
                                pos: p,
                                radius: 14.5,
                                color: EMERALD_OK,
                                _kind: "Face-Center",
                            });
                        }
                        if state.show_interstitials {
                            // Octahedral sites in FCC: center (0,0,0) + edge centers
                            atoms.push(Atom3D {
                                pos: [0.0, 0.0, 0.0],
                                radius: 7.5,
                                color: AMBER_FURNACE,
                                _kind: "Octahedral",
                            });
                            for p in [
                                [0.5, 0.5, 0.0],
                                [-0.5, 0.5, 0.0],
                                [0.5, -0.5, 0.0],
                                [0.0, 0.5, 0.5],
                            ] {
                                atoms.push(Atom3D {
                                    pos: p,
                                    radius: 6.5,
                                    color: AMBER_FURNACE,
                                    _kind: "Octahedral",
                                });
                            }
                            // Tetrahedral site at (1/4, 1/4, 1/4)
                            atoms.push(Atom3D {
                                pos: [0.25, 0.25, 0.25],
                                radius: 5.5,
                                color: VIOLET_PHASE,
                                _kind: "Tetrahedral",
                            });
                        }
                        if state.show_slip_plane {
                            // (111) close-packed plane triangle
                            let tri = [[0.5, -0.5, -0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, 0.5]];
                            let proj_tri: Vec<Pos2> = tri
                                .iter()
                                .map(|&p| project_pt(rotate_pt(p, state.yaw, state.pitch), center, scale).0)
                                .collect();
                            painter.add(egui::Shape::convex_polygon(
                                proj_tri,
                                Color32::from_rgba_unmultiplied(245, 158, 11, 60),
                                Stroke::new(2.0, AMBER_FURNACE),
                            ));
                        }
                    }
                    CrystalStructure::Bcc => {
                        atoms.push(Atom3D {
                            pos: [0.0, 0.0, 0.0],
                            radius: 15.5,
                            color: EMERALD_OK,
                            _kind: "Body-Center",
                        });
                        if state.show_interstitials {
                            // BCC octahedral site on face center & tetrahedral on (0.5, 0.25, 0)
                            atoms.push(Atom3D {
                                pos: [0.0, 0.5, 0.0],
                                radius: 6.5,
                                color: AMBER_FURNACE,
                                _kind: "Octahedral",
                            });
                            atoms.push(Atom3D {
                                pos: [0.5, 0.25, 0.0],
                                radius: 5.5,
                                color: VIOLET_PHASE,
                                _kind: "Tetrahedral",
                            });
                        }
                        if state.show_slip_plane {
                            // (110) slip plane rectangle
                            let quad = [
                                [0.5, -0.5, -0.5],
                                [0.5, -0.5, 0.5],
                                [-0.5, 0.5, 0.5],
                                [-0.5, 0.5, -0.5],
                            ];
                            let proj_q: Vec<Pos2> = quad
                                .iter()
                                .map(|&p| project_pt(rotate_pt(p, state.yaw, state.pitch), center, scale).0)
                                .collect();
                            painter.add(egui::Shape::convex_polygon(
                                proj_q,
                                Color32::from_rgba_unmultiplied(245, 158, 11, 55),
                                Stroke::new(2.0, AMBER_FURNACE),
                            ));
                        }
                    }
                    CrystalStructure::DiamondCubic => {
                        for p in [
                            [0.0, 0.0, 0.5],
                            [0.0, 0.0, -0.5],
                            [0.0, 0.5, 0.0],
                            [0.0, -0.5, 0.0],
                            [0.5, 0.0, 0.0],
                            [-0.5, 0.0, 0.0],
                        ] {
                            atoms.push(Atom3D {
                                pos: p,
                                radius: 12.5,
                                color: CYAN_ACCENT,
                                _kind: "Face-Center",
                            });
                        }
                        for p in [
                            [-0.25, -0.25, -0.25],
                            [0.25, 0.25, -0.25],
                            [0.25, -0.25, 0.25],
                            [-0.25, 0.25, 0.25],
                        ] {
                            atoms.push(Atom3D {
                                pos: p,
                                radius: 12.5,
                                color: CORAL_ALERT,
                                _kind: "Tetra-Basis",
                            });
                        }
                    }
                    CrystalStructure::Hcp => {}
                }
            }

            // Draw wireframe edges
            for (p0, p1) in edges {
                let r0 = rotate_pt(p0, state.yaw, state.pitch);
                let r1 = rotate_pt(p1, state.yaw, state.pitch);
                let (s0, _) = project_pt(r0, center, scale);
                let (s1, _) = project_pt(r1, center, scale);
                painter.line_segment(
                    [s0, s1],
                    Stroke::new(1.3, Color32::from_rgb(90, 110, 138)),
                );
            }

            // Depth-sort atoms back-to-front
            let mut rotated_atoms: Vec<(f32, Pos2, f32, Atom3D)> = atoms
                .into_iter()
                .map(|a| {
                    let rp = rotate_pt(a.pos, state.yaw, state.pitch);
                    let (sp, persp) = project_pt(rp, center, scale);
                    (rp[2], sp, persp, a)
                })
                .collect();
            rotated_atoms.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

            for (_z, sp, persp, a) in rotated_atoms {
                let r = a.radius * persp;
                painter.circle_filled(sp, r, a.color);
                painter.circle_filled(
                    sp - vec2(r * 0.28, r * 0.28),
                    r * 0.32,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 110),
                );
                painter.circle_stroke(sp, r, Stroke::new(1.0, Color32::from_rgb(15, 23, 42)));
            }

            // Legend inside 3D viewport
            painter.text(
                pos2(rect.left() + 10.0, rect.bottom() - 14.0),
                egui::Align2::LEFT_CENTER,
                "Cyan/Green: Lattice Atoms  |  Amber: Octahedral / Slip Plane  |  Violet: Tetrahedral",
                egui::FontId::proportional(11.0),
                Color32::from_rgb(190, 205, 225),
            );
        });

        let right_ui = &mut cols[1];
        egui::ScrollArea::vertical().show(right_ui, |ui| {
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Lattice & Display Controls");
                ui.horizontal_wrapped(|ui| {
                    for c in CrystalStructure::ALL {
                        ui.selectable_value(&mut state.crystal, c, c.name());
                    }
                });
                ui.add_space(4.0);
                ui.checkbox(&mut state.show_slip_plane, "Highlight Primary Slip Plane");
                ui.checkbox(&mut state.show_interstitials, "Show Interstitial Sites (Octahedral / Tetrahedral)");
                ui.checkbox(&mut state.auto_rotate, "Auto-Rotate Unit Cell");
                if ui.button("Reset Camera Angle").clicked() {
                    state.yaw = 0.55;
                    state.pitch = 0.35;
                }
            });

            ui.add_space(6.0);
            card_frame(ui).show(ui, |ui| {
                section_heading(ui, "Crystallographic & Slip Mechanics");
                ui.horizontal_wrapped(|ui| {
                    metric_badge(ui, "Atoms / Cell", &format!("{:.0}", state.crystal.atoms_per_cell()), CYAN_ACCENT);
                    ui.add_space(12.0);
                    metric_badge(ui, "Coord. #", &format!("{}", state.crystal.coordination_number()), AMBER_FURNACE);
                    ui.add_space(12.0);
                    metric_badge(ui, "APF", &format!("{:.1}%", state.crystal.apf() * 100.0), EMERALD_OK);
                });

                ui.add_space(6.0);
                let details = match state.crystal {
                    CrystalStructure::Fcc => "\
• Slip System: {111} <110> (4 close-packed planes × 3 directions = 12 systems) — highly ductile (Cu, Al, Ni, γ-Fe).\n\
• Interstitials: Large octahedral hole at (1/2, 1/2, 1/2) (r_oct ≈ 0.414 R) explains why γ-FCC austenite dissolves up to 2.14 wt% Carbon!",
                    CrystalStructure::Bcc => "\
• Slip System: {110}, {112}, {123} <111> (non-close-packed planes → thermally activated cross-slip; causes BCC ductile-to-brittle transition at low T!).\n\
• Interstitials: Distorted octahedral site on faces/edges (r_oct ≈ 0.155 R) is smaller than tetrahedral (0.291 R), limiting C solubility in α-Fe to 0.022 wt%.",
                    CrystalStructure::Hcp => "\
• Slip System: (0001) <11-20> basal plane (only 3 primary slip systems at room T → limited cold formability in Mg, Zn, Ti without twinning or elevated T).",
                    CrystalStructure::DiamondCubic => "\
• Covalent directional sp³ tetrahedral bonding (Si, Ge, C-diamond) → high Peierls-Nabarro barrier, brittle at room temperature, open APF = 34%.",
                };
                ui.label(details);

                ui.add_space(6.0);
                if ui.button("Ask AI About This Crystal & Slip System").clicked() {
                    action = VisualsAction::SendToAi(format!(
                        "Explain the crystal geometry, octahedral vs tetrahedral interstitial sites, and slip behavior of {} (APF = {:.1}%, CN = {}).",
                        state.crystal.name(),
                        state.crystal.apf() * 100.0,
                        state.crystal.coordination_number()
                    ));
                }
            });
        });
    });

    action
}
