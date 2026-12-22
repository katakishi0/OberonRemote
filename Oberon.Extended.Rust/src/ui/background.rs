//! Soft drifting radial glows behind the content.

use egui::{pos2, Color32, CornerRadius, Painter, Rect, Ui};

use super::theme::Palette;

fn blob(painter: &Painter, center: egui::Pos2, radius: f32, color: Color32, strength: f32) {
    if strength <= 0.001 {
        return;
    }
    const RINGS: usize = 26;
    for i in 0..RINGS {
        let t = i as f32 / RINGS as f32;
        let r = radius * (1.0 - t * 0.92);
        let a = (1.0 - t).powf(2.2) * strength * 0.09;
        let ring = color.gamma_multiply(1.0);
        painter.circle_filled(
            center,
            r,
            Color32::from_rgba_unmultiplied(ring.r(), ring.g(), ring.b(), (a * 255.0) as u8),
        );
    }
}

pub fn paint(ui: &Ui, p: &Palette, time: f64, reduce_motion: bool, emphasize_green: bool) {
    let rect = ui.max_rect();
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::ZERO, p.bg);
    let t = if reduce_motion { 0.0 } else { time };
    let intensity = if emphasize_green { 1.5 } else { 1.0 };
    let travel = if emphasize_green { 1.35 } else { 1.0 };
    let strength = (if p.light { 0.55 } else { 1.0 }) * intensity;
    let a = pos2(
        rect.left() + rect.width() * (0.78 + (t * 0.05).sin() as f32 * 0.06 * travel),
        rect.top() + rect.height() * (0.12 + (t * 0.07).cos() as f32 * 0.05 * travel),
    );
    blob(
        &painter,
        a,
        rect.width().max(rect.height()) * 0.55,
        p.glow_b,
        strength,
    );
    let b = pos2(
        rect.left() + rect.width() * (0.35 + (t * 0.04 + 2.0).sin() as f32 * 0.08 * travel),
        rect.top() + rect.height() * (0.95 + (t * 0.06).cos() as f32 * 0.04 * travel),
    );
    blob(
        &painter,
        b,
        rect.width().max(rect.height()) * 0.5,
        p.glow_a,
        strength * 0.8,
    );
    // Subtle vignette on the edges for depth.
    if !p.light {
        let edge = Color32::from_black_alpha(40);
        painter.rect_filled(
            Rect::from_min_max(rect.min, pos2(rect.left() + 2.0, rect.bottom())),
            0,
            edge,
        );
        painter.rect_filled(
            Rect::from_min_max(pos2(rect.right() - 2.0, rect.top()), rect.max),
            0,
            edge,
        );
    }
}
