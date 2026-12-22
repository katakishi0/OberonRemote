//! Soft drifting radial glows behind the content.

use egui::{pos2, vec2, Color32, CornerRadius, Painter, Rect, Stroke, Ui};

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

fn orb(painter: &Painter, center: egui::Pos2, radius: f32, color: Color32, strength: f32) {
    for layer in (0..6).rev() {
        let scale = 1.0 - layer as f32 * 0.13;
        let alpha = strength * (0.025 + (1.0 - layer as f32 / 6.0) * 0.055);
        painter.circle_filled(center, radius * scale, Palette::with_alpha(color, alpha));
    }
    painter.circle_stroke(
        center,
        radius * 1.12,
        Stroke::new(1.0, Palette::with_alpha(color, 0.18 * strength)),
    );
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
    // Small luminous forms add depth without competing with text. Their
    // positions freeze when reduced motion is enabled above.
    let max = rect.width().max(rect.height());
    for (i, color) in [p.accent, p.glow_a, p.glow_b].into_iter().enumerate() {
        let phase = t * (0.12 + i as f64 * 0.035) + i as f64 * 2.1;
        let center = pos2(
            rect.left() + rect.width() * (0.18 + (phase.sin() as f32 * 0.5 + 0.5) * 0.64),
            rect.top() + rect.height() * (0.18 + (phase.cos() as f32 * 0.5 + 0.5) * 0.64),
        ) + vec2(0.0, (phase * 1.7).sin() as f32 * 8.0);
        orb(
            &painter,
            center,
            max * (0.012 + i as f32 * 0.002),
            color,
            strength,
        );
    }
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
