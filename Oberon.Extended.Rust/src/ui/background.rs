//! Lightweight selectable animated backgrounds.

use egui::{pos2, vec2, Color32, CornerRadius, Painter, Rect, Shape, Stroke, Ui};

use super::anim;
use super::theme::Palette;
use crate::core::settings::BackgroundStyle;

fn blob(painter: &Painter, center: egui::Pos2, radius: f32, color: Color32, strength: f32) {
    if strength <= 0.001 {
        return;
    }
    const RINGS: usize = 26;
    for i in 0..RINGS {
        let t = i as f32 / RINGS as f32;
        let r = radius * (1.0 - t * 0.92);
        let a = (1.0 - t).powf(2.2) * strength * 0.09;
        painter.circle_filled(
            center,
            r,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (a * 255.0) as u8),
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

pub fn paint(
    ui: &Ui,
    p: &Palette,
    time: f64,
    reduce_motion: bool,
    emphasize_green: bool,
    style: BackgroundStyle,
) {
    paint_rect(
        &ui.painter().clone(),
        ui.max_rect(),
        p,
        time,
        reduce_motion,
        emphasize_green,
        style,
    );
}

/// Paints the same background renderer into a clipped Settings preview.
pub fn paint_preview(
    painter: &Painter,
    rect: Rect,
    p: &Palette,
    time: f64,
    reduce_motion: bool,
    style: BackgroundStyle,
) {
    let clipped = painter.with_clip_rect(rect);
    paint_rect(&clipped, rect, p, time, reduce_motion, false, style);
}

fn paint_rect(
    painter: &Painter,
    rect: Rect,
    p: &Palette,
    time: f64,
    reduce_motion: bool,
    emphasize_green: bool,
    style: BackgroundStyle,
) {
    painter.rect_filled(rect, CornerRadius::ZERO, p.bg);
    let t = if reduce_motion { 0.0 } else { time };
    let speed = if emphasize_green { 1.3 } else { 1.0 };
    let strength = if p.light { 0.55 } else { 1.0 };

    match style {
        BackgroundStyle::Ambient => ambient(painter, rect, p, t, strength, speed),
        BackgroundStyle::Xmb => xmb(painter, rect, p, t, speed),
        BackgroundStyle::Orbit => orbit(painter, rect, p, t, speed),
        BackgroundStyle::Particles => particles(painter, rect, p, t, speed),
        BackgroundStyle::Static => {}
    }

    if !p.light && style != BackgroundStyle::Static {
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

fn ambient(painter: &Painter, rect: Rect, p: &Palette, t: f64, strength: f32, speed: f32) {
    let travel = speed;
    let a_x = anim::phase(t, 0.05 * travel as f64, 0.0).sin();
    let a_y = anim::phase(t, 0.07 * travel as f64, 0.0).cos();
    let a = pos2(
        rect.left() + rect.width() * (0.78 + a_x * 0.06),
        rect.top() + rect.height() * (0.12 + a_y * 0.05),
    );
    blob(
        painter,
        a,
        rect.width().max(rect.height()) * 0.55,
        p.glow_b,
        strength,
    );
    let b_x = anim::phase(t, 0.04 * travel as f64, 2.0).sin();
    let b_y = anim::phase(t, 0.06 * travel as f64, 0.0).cos();
    let b = pos2(
        rect.left() + rect.width() * (0.35 + b_x * 0.08),
        rect.top() + rect.height() * (0.95 + b_y * 0.04),
    );
    blob(
        painter,
        b,
        rect.width().max(rect.height()) * 0.5,
        p.glow_a,
        strength * 0.8,
    );
    let max = rect.width().max(rect.height());
    for (i, color) in [p.accent, p.glow_a, p.glow_b].into_iter().enumerate() {
        let rate = (0.12 + i as f64 * 0.035) * speed as f64;
        let offset = i as f64 * 2.1;
        let phase = anim::phase(t, rate, offset);
        let bob_phase = anim::phase(t, rate * 1.7, offset * 1.7);
        let center = pos2(
            rect.left() + rect.width() * (0.18 + (phase.sin() * 0.5 + 0.5) * 0.64),
            rect.top() + rect.height() * (0.18 + (phase.cos() * 0.5 + 0.5) * 0.64),
        ) + vec2(0.0, bob_phase.sin() * 8.0);
        orb(
            painter,
            center,
            max * (0.012 + i as f32 * 0.002),
            color,
            strength,
        );
    }
}

/// Flowing layered ribbons echo the blue wave field of the PS3 XMB.
fn xmb(painter: &Painter, rect: Rect, p: &Palette, t: f64, speed: f32) {
    let colors = if p.light {
        [
            Color32::from_rgb(20, 74, 134),
            Color32::from_rgb(30, 111, 174),
            Color32::from_rgb(57, 143, 194),
        ]
    } else {
        [
            Color32::from_rgb(28, 91, 160),
            Color32::from_rgb(54, 146, 203),
            Color32::from_rgb(127, 199, 231),
        ]
    };
    let height = rect.height().max(1.0);
    for band in 0..7 {
        let phase = anim::phase(t, 0.14 * speed as f64, band as f64 * 0.42) as f64;
        let center_y = 0.30 + band as f32 * 0.075;
        let mut points = Vec::with_capacity(81);
        for step in 0..=80 {
            let u = step as f32 / 80.0;
            let wave = (u as f64 * std::f64::consts::TAU + phase).sin() as f32 * 0.13
                + (u as f64 * std::f64::consts::TAU * 2.0 - phase * 0.55).sin() as f32 * 0.035;
            let x = rect.left() + rect.width() * u;
            let y = rect.top() + height * (center_y + wave);
            points.push(pos2(x, y));
        }
        let color = colors[band % colors.len()];
        let alpha = (0.28 + (band % 3) as f32 * 0.045) * if p.light { 0.82 } else { 1.0 };
        painter.add(Shape::line(
            points.clone(),
            Stroke::new(
                9.0 + (band % 2) as f32 * 3.0,
                Palette::with_alpha(color, alpha * 0.10),
            ),
        ));
        painter.add(Shape::line(
            points,
            Stroke::new(
                2.3 + (band % 2) as f32 * 1.4,
                Palette::with_alpha(color, alpha),
            ),
        ));
    }
    let glow = pos2(
        rect.left() + rect.width() * 0.74,
        rect.top() + height * (0.40 + anim::phase(t, 0.10 * speed as f64, 0.0).sin() * 0.05),
    );
    painter.circle_filled(glow, height * 0.34, Palette::with_alpha(colors[1], 0.035));
}

fn orbit(painter: &Painter, rect: Rect, p: &Palette, t: f64, speed: f32) {
    let center = pos2(
        rect.left() + rect.width() * 0.72,
        rect.top() + rect.height() * 0.48,
    );
    let rings = [
        (rect.width() * 0.20, rect.height() * 0.16),
        (rect.width() * 0.31, rect.height() * 0.27),
        (rect.width() * 0.43, rect.height() * 0.38),
    ];
    for (i, (rx, ry)) in rings.into_iter().enumerate() {
        let mut points = Vec::with_capacity(73);
        for step in 0..=72 {
            let angle = step as f32 / 72.0 * std::f32::consts::TAU;
            points.push(pos2(
                center.x + angle.cos() * rx,
                center.y + angle.sin() * ry,
            ));
        }
        let color = if i == 1 { p.accent } else { p.glow_a };
        painter.add(Shape::line(
            points,
            Stroke::new(
                1.2,
                Palette::with_alpha(color, if p.light { 0.18 } else { 0.22 }),
            ),
        ));
        let angle = anim::phase(t, (0.22 + i as f64 * 0.08) * speed as f64, i as f64 * 1.9);
        let planet = pos2(center.x + angle.cos() * rx, center.y + angle.sin() * ry);
        painter.circle_filled(planet, 4.0 + i as f32, Palette::with_alpha(color, 0.82));
        painter.circle_filled(
            planet,
            10.0 + i as f32 * 2.0,
            Palette::with_alpha(color, 0.12),
        );
    }
}

fn particles(painter: &Painter, rect: Rect, p: &Palette, t: f64, speed: f32) {
    let colors = [p.accent, p.glow_a, p.glow_b];
    for i in 0..34 {
        let seed = i as f32;
        let phase = anim::phase(
            t,
            (0.13 + (i % 5) as f64 * 0.025) * speed as f64,
            seed as f64 * 1.73,
        );
        let base_x = (seed * 0.618_034).fract();
        let base_y = (seed * 0.381_966 + 0.17).fract();
        let x = rect.left() + rect.width() * (base_x + phase.sin() * 0.025).rem_euclid(1.0);
        let y = rect.top() + rect.height() * (base_y + phase.cos() * 0.035).rem_euclid(1.0);
        let radius = 1.5 + (i % 4) as f32 * 0.8;
        let alpha = 0.15 + (phase.sin() * 0.5 + 0.5) * 0.24;
        let color = colors[i % colors.len()];
        painter.circle_filled(pos2(x, y), radius, Palette::with_alpha(color, alpha));
        if i % 7 == 0 {
            painter.circle_stroke(
                pos2(x, y),
                radius + 4.0,
                Stroke::new(0.8, Palette::with_alpha(color, alpha * 0.45)),
            );
        }
    }
}
