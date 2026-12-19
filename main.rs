mod app;
mod models;
mod ui;

use app::FerrumLabApp;
use std::sync::Arc;

/// FerrumLab logo: amber rounded square with a dark "F", drawn in code
/// (no image file needed). Used as the window / taskbar icon.
fn make_icon() -> egui::IconData {
    const N: usize = 128;
    const SS: usize = 3; // 3x3 supersampling for smooth edges
    let (bg, fg) = ([245.0_f32, 158.0, 11.0], [17.0_f32, 24.0, 39.0]);

    // returns (inside_badge, inside_F) for a point in 0..1 space
    let sample = |x: f32, y: f32| -> (bool, bool) {
        // rounded square, corner radius 0.22
        let (cx, cy, r) = (0.5_f32, 0.5_f32, 0.22_f32);
        let half = 0.5 - r;
        let dx = ((x - cx).abs() - half).max(0.0);
        let dy = ((y - cy).abs() - half).max(0.0);
        let in_badge = dx * dx + dy * dy <= r * r;
        let rect = |x0: f32, x1: f32, y0: f32, y1: f32| x >= x0 && x <= x1 && y >= y0 && y <= y1;
        let in_f = rect(0.30, 0.43, 0.20, 0.80)      // stem
            || rect(0.30, 0.72, 0.20, 0.33)          // top arm
            || rect(0.30, 0.62, 0.46, 0.58);         // middle arm
        (in_badge, in_f)
    };

    let mut rgba = vec![0u8; N * N * 4];
    for py in 0..N {
        for px in 0..N {
            let (mut a, mut f) = (0.0_f32, 0.0_f32);
            for sy in 0..SS {
                for sx in 0..SS {
                    let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / N as f32;
                    let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / N as f32;
                    let (b, g) = sample(x, y);
                    if b {
                        a += 1.0;
                        if g {
                            f += 1.0;
                        }
                    }
                }
            }
            let total = (SS * SS) as f32;
            let alpha = a / total;
            let fmix = if a > 0.0 { f / a } else { 0.0 };
            let i = (py * N + px) * 4;
            for c in 0..3 {
                rgba[i + c] = (bg[c] * (1.0 - fmix) + fg[c] * fmix) as u8;
            }
            rgba[i + 3] = (alpha * 255.0) as u8;
        }
    }
    egui::IconData { rgba, width: N as u32, height: N as u32 }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 820.0])
            .with_min_inner_size([960.0, 640.0])
            .with_title("FerrumLab — Metallurgical & Materials Engineering Studio")
            .with_icon(Arc::new(make_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "FerrumLab",
        options,
        Box::new(|cc| Ok(Box::new(FerrumLabApp::new(cc)))),
    )
}
