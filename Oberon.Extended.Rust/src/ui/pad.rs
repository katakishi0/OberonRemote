//! Realistic, procedurally drawn controllers (Xbox, DualSense, Switch Pro).
//!
//! Everything is vector art: body outline, sticks, d-pad, face buttons, bumpers,
//! triggers and centre buttons. Pressed inputs light up (glow + brighter fill)
//! and a rumble test shakes the whole body.

use egui::epaint::{Mesh, Shape, Vertex};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::f32::consts::TAU;

use super::anim;
use super::fonts;
use super::theme::Palette;
use super::widgets::{dashed_rect, PadVisual};
use crate::core::Family;

const SLOTS: usize = 15;
const A: usize = 0;
const B: usize = 1;
const X: usize = 2;
const Y: usize = 3;
const LB: usize = 4;
const RB: usize = 5;
const START: usize = 6;
const BACK: usize = 7;
const L3: usize = 8;
const R3: usize = 9;
const UP: usize = 10;
const DOWN: usize = 11;
const LEFT: usize = 12;
const RIGHT: usize = 13;
const GUIDE: usize = 14;

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    Palette::mix(a, b, t.clamp(0.0, 1.0))
}

fn alpha(c: Color32, a: f32) -> Color32 {
    Palette::with_alpha(c, a)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    Xbox,
    Dual,
    Switch,
}

fn layout_of(family: Family) -> Layout {
    match family {
        Family::PlayStation => Layout::Dual,
        Family::Nintendo => Layout::Switch,
        _ => Layout::Xbox,
    }
}

/// Sample a cubic Bézier into `out`.
fn cubic(out: &mut Vec<Pos2>, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2, n: usize) {
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        out.push(
            (p0.to_vec2() * u * u * u
                + p1.to_vec2() * 3.0 * u * u * t
                + p2.to_vec2() * 3.0 * u * t * t
                + p3.to_vec2() * t * t * t)
                .to_pos2(),
        );
    }
}

/// Unit-space outline of the classic Xbox-style body.
fn body_unit() -> Vec<Pos2> {
    let p = |x: f32, y: f32| pos2(x, y);
    let mut v = vec![p(0.20, 0.30), p(0.80, 0.30)];
    cubic(
        &mut v,
        p(0.80, 0.30),
        p(0.92, 0.29),
        p(0.99, 0.34),
        p(1.00, 0.48),
        10,
    );
    cubic(
        &mut v,
        p(1.00, 0.48),
        p(1.01, 0.70),
        p(0.94, 0.92),
        p(0.84, 0.97),
        12,
    );
    cubic(
        &mut v,
        p(0.84, 0.97),
        p(0.76, 1.01),
        p(0.68, 0.98),
        p(0.64, 0.88),
        8,
    );
    cubic(
        &mut v,
        p(0.64, 0.88),
        p(0.61, 0.81),
        p(0.58, 0.78),
        p(0.50, 0.78),
        6,
    );
    cubic(
        &mut v,
        p(0.50, 0.78),
        p(0.42, 0.78),
        p(0.39, 0.81),
        p(0.36, 0.88),
        6,
    );
    cubic(
        &mut v,
        p(0.36, 0.88),
        p(0.32, 0.98),
        p(0.24, 1.01),
        p(0.16, 0.97),
        8,
    );
    cubic(
        &mut v,
        p(0.16, 0.97),
        p(0.06, 0.92),
        p(-0.01, 0.70),
        p(0.00, 0.48),
        12,
    );
    cubic(
        &mut v,
        p(0.00, 0.48),
        p(0.01, 0.34),
        p(0.08, 0.29),
        p(0.20, 0.30),
        10,
    );
    v
}

/// Unit-space outline of the DualSense: wide shoulders, long grips, recessed centre.
fn body_unit_dual() -> Vec<Pos2> {
    let p = |x: f32, y: f32| pos2(x, y);
    let mut v = vec![p(0.5, 0.17)];
    cubic(
        &mut v,
        p(0.5, 0.17),
        p(0.66, 0.155),
        p(0.86, 0.17),
        p(0.975, 0.36),
        12,
    );
    cubic(
        &mut v,
        p(0.975, 0.36),
        p(0.995, 0.55),
        p(0.99, 0.78),
        p(0.93, 0.90),
        14,
    );
    cubic(
        &mut v,
        p(0.93, 0.90),
        p(0.90, 1.0),
        p(0.81, 1.0),
        p(0.765, 0.93),
        8,
    );
    cubic(
        &mut v,
        p(0.765, 0.93),
        p(0.735, 0.885),
        p(0.71, 0.845),
        p(0.65, 0.812),
        8,
    );
    cubic(
        &mut v,
        p(0.65, 0.812),
        p(0.60, 0.792),
        p(0.55, 0.788),
        p(0.5, 0.788),
        8,
    );
    cubic(
        &mut v,
        p(0.5, 0.788),
        p(0.45, 0.788),
        p(0.40, 0.792),
        p(0.35, 0.812),
        8,
    );
    cubic(
        &mut v,
        p(0.35, 0.812),
        p(0.29, 0.845),
        p(0.265, 0.885),
        p(0.235, 0.93),
        8,
    );
    cubic(
        &mut v,
        p(0.235, 0.93),
        p(0.19, 1.0),
        p(0.10, 1.0),
        p(0.07, 0.90),
        8,
    );
    cubic(
        &mut v,
        p(0.07, 0.90),
        p(0.01, 0.78),
        p(0.005, 0.55),
        p(0.025, 0.36),
        14,
    );
    cubic(
        &mut v,
        p(0.025, 0.36),
        p(0.14, 0.17),
        p(0.34, 0.155),
        p(0.5, 0.17),
        12,
    );
    v
}

/// Triangle fan from the centroid, shading from centre to edge.
fn fill_gradient(painter: &egui::Painter, pts: &[Pos2], centre: Color32, edge: Color32) {
    let c = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: c.to_pos2(),
        uv: egui::epaint::WHITE_UV,
        color: centre,
    });
    for p in pts {
        mesh.vertices.push(Vertex {
            pos: *p,
            uv: egui::epaint::WHITE_UV,
            color: edge,
        });
    }
    for i in 0..pts.len() {
        let a = i as u32 + 1;
        let b = (i + 1) as u32 % pts.len() as u32 + 1;
        mesh.indices.extend_from_slice(&[0, a, b]);
    }
    painter.add(Shape::mesh(mesh));
}

/// Vertical gradient fill for convex-ish polygons: top colour → bottom colour.
fn fill_vertical(painter: &egui::Painter, pts: &[Pos2], top: Color32, bottom: Color32) {
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let t_of = |y: f32| ((y - min_y) / (max_y - min_y).max(0.01)).clamp(0.0, 1.0);
    let c = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / pts.len() as f32;
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: c.to_pos2(),
        uv: egui::epaint::WHITE_UV,
        color: lerp_color(top, bottom, t_of(c.y)),
    });
    for p in pts {
        mesh.vertices.push(Vertex {
            pos: *p,
            uv: egui::epaint::WHITE_UV,
            color: lerp_color(top, bottom, t_of(p.y)),
        });
    }
    for i in 0..pts.len() {
        let a = i as u32 + 1;
        let b = (i + 1) as u32 % pts.len() as u32 + 1;
        mesh.indices.extend_from_slice(&[0, a, b]);
    }
    painter.add(Shape::mesh(mesh));
}

fn closed_line(painter: &egui::Painter, pts: &[Pos2], stroke: Stroke) {
    let mut v = pts.to_vec();
    v.push(pts[0]);
    painter.add(Shape::line(v, stroke));
}

struct Look {
    body_top: Color32,
    body_bottom: Color32,
    rim: Color32,
    plate: Color32,
    component: Color32,
    text_on_body: Color32,
}

fn look_of(p: &Palette, family: Family) -> Look {
    match family {
        Family::PlayStation => Look {
            body_top: if p.light {
                rgb(0xFA, 0xFA, 0xFC)
            } else {
                rgb(0xE7, 0xE8, 0xEC)
            },
            body_bottom: if p.light {
                rgb(0xC9, 0xCB, 0xD2)
            } else {
                rgb(0x8E, 0x92, 0x9C)
            },
            rim: rgb(0x1C, 0x1D, 0x21),
            plate: rgb(0x1E, 0x1F, 0x23),
            component: rgb(0x26, 0x27, 0x2C),
            text_on_body: rgb(0x4A, 0x4C, 0x55),
        },
        Family::Nintendo => Look {
            body_top: rgb(0x3A, 0x3C, 0x43),
            body_bottom: rgb(0x1E, 0x1F, 0x24),
            rim: rgb(0x0D, 0x0E, 0x10),
            plate: rgb(0x14, 0x15, 0x18),
            component: rgb(0x27, 0x28, 0x2E),
            text_on_body: rgb(0xC8, 0xCB, 0xD2),
        },
        _ => Look {
            body_top: if p.light {
                rgb(0x3E, 0x41, 0x46)
            } else {
                rgb(0x36, 0x39, 0x3E)
            },
            body_bottom: if p.light {
                rgb(0x22, 0x24, 0x27)
            } else {
                rgb(0x1C, 0x1D, 0x20)
            },
            rim: Color32::from_black_alpha(160),
            plate: rgb(0x17, 0x18, 0x1B),
            component: rgb(0x24, 0x26, 0x2A),
            text_on_body: rgb(0xD0, 0xD3, 0xD8),
        },
    }
}

/// Draws the controller. `rect` is the available box; the pad keeps its aspect ratio.
pub fn gamepad(painter: &egui::Painter, rect: Rect, pad: &PadVisual, p: &Palette, time: f64) {
    let layout = layout_of(pad.family);
    let s = rect.height().min(rect.width() / 1.55).max(10.0);
    let w = s * 1.55;
    // Rumble shake: decaying jitter while the test pulse is active.
    let shake = pad.shake.max(0.0);
    let jitter = if shake > 0.001 {
        vec2(
            crate::ui::anim::phase(time, 71.0, 0.0).sin(),
            crate::ui::anim::phase(time, 53.0, 1.3).cos(),
        ) * (s * 0.012 * shake)
    } else {
        Vec2::ZERO
    };
    let origin = rect.center() - vec2(w * 0.5, s * 0.47) + jitter;
    let at = |x: f32, y: f32| origin + vec2(w * x, s * y);
    let dual = layout == Layout::Dual;
    let unit = if dual { body_unit_dual() } else { body_unit() };
    let cy = if dual { 0.56 } else { 0.62 };
    let (base_scale, base_dy) = if dual { (0.95, 0.035) } else { (1.0, 0.0) };
    let pts = |scale: f32, dy: f32| -> Vec<Pos2> {
        unit.iter()
            .map(|q| {
                at(
                    0.5 + (q.x - 0.5) * scale * base_scale,
                    cy + (q.y - cy) * scale * base_scale + dy + base_dy,
                )
            })
            .collect()
    };

    if !pad.connected {
        let pts = pts(0.96, 0.0);
        let mut v = pts.clone();
        v.push(pts[0]);
        painter.add(Shape::closed_line(v, Stroke::new(1.3, alpha(p.text, 0.16))));
        painter.text(
            at(0.5, 0.6),
            Align2::CENTER_CENTER,
            "+",
            fonts::heading(s * 0.16),
            alpha(p.text, 0.25),
        );
        let _ = dashed_rect;
        return;
    }

    let look = look_of(p, pad.family);
    let glow = (pad.lt + pad.rt) * 0.5;
    // Soft halo under the pad.
    let halo_c = lerp_color(pad.family_color, p.accent, glow * 0.5);
    let halo = pts(1.10, 0.015);
    fill_gradient(
        painter,
        &halo,
        alpha(halo_c, 0.05 + 0.10 * glow),
        alpha(halo_c, 0.0),
    );

    // Back layer: triggers and bumpers peek above the body.
    let (lt_rect, rt_rect, lb_rect, rb_rect) = match layout {
        Layout::Xbox => (
            unit_r(at, 0.13, 0.14, 0.30, 0.28),
            unit_r(at, 0.70, 0.14, 0.87, 0.28),
            unit_r(at, 0.10, 0.235, 0.35, 0.33),
            unit_r(at, 0.65, 0.235, 0.90, 0.33),
        ),
        Layout::Switch => (
            unit_r(at, 0.12, 0.15, 0.30, 0.28),
            unit_r(at, 0.70, 0.15, 0.88, 0.28),
            unit_r(at, 0.10, 0.24, 0.36, 0.33),
            unit_r(at, 0.64, 0.24, 0.90, 0.33),
        ),
        Layout::Dual => (
            unit_r(at, 0.135, 0.165, 0.285, 0.225),
            unit_r(at, 0.715, 0.165, 0.865, 0.225),
            unit_r(at, 0.10, 0.225, 0.315, 0.285),
            unit_r(at, 0.685, 0.225, 0.90, 0.285),
        ),
    };
    trigger(painter, lt_rect, pad.lt, &look, p);
    trigger(painter, rt_rect, pad.rt, &look, p);
    bumper(painter, lb_rect, pad.buttons[LB], &look, p);
    bumper(painter, rb_rect, pad.buttons[RB], &look, p);

    // Body: shadow, vertical gradient, rim and top highlight.
    if dual {
        // Soft drop shadow under the two grips (a fan over the concave outline seams).
        for (cx, k) in [(0.24f32, 1.0f32), (0.76, 1.0)] {
            for layer in 0..3 {
                let t = layer as f32;
                painter.add(Shape::ellipse_filled(
                    at(cx, 0.86 + t * 0.012),
                    vec2(s * (0.21 + t * 0.03) * k, s * (0.11 + t * 0.02)),
                    Color32::from_black_alpha(34),
                ));
            }
        }
    } else {
        let shadow = pts(1.0, 0.05);
        fill_gradient(
            painter,
            &shadow,
            Color32::from_black_alpha(90),
            Color32::from_black_alpha(0),
        );
    }
    let body = pts(1.0, 0.0);
    let top = lerp_color(look.body_top, p.accent, 0.0);
    fill_vertical(painter, &body, top, look.body_bottom);
    closed_line(painter, &body, Stroke::new(1.2, alpha(look.rim, 0.9)));
    // Specular highlight along the top edge.
    let hi_start = 6;
    let hi_end = body.len().min(48);
    painter.add(Shape::line(
        body[hi_start..hi_end].to_vec(),
        Stroke::new(1.2, alpha(Color32::WHITE, 0.10)),
    ));
    // Family tint line for Switch (neon red/blue grips) and Xbox (soft green rim light).
    match pad.family {
        Family::Nintendo => {
            let left = unit_r(at, 0.005, 0.45, 0.06, 0.75);
            let right = unit_r(at, 0.94, 0.45, 0.995, 0.75);
            painter.rect_filled(
                left,
                CornerRadius::same((s * 0.05) as u8),
                alpha(rgb(0xE6, 0x00, 0x46), 0.75),
            );
            painter.rect_filled(
                right,
                CornerRadius::same((s * 0.05) as u8),
                alpha(rgb(0x00, 0xC3, 0xE3), 0.75),
            );
        }
        Family::Xbox => {
            closed_line(
                painter,
                &body,
                Stroke::new(1.0, alpha(pad.family_color, 0.18 + glow * 0.3)),
            );
        }
        _ => {}
    }

    // Face buttons + d-pad positions.
    let (dpad_c, face_c, stick_l, stick_r, stick_r_size) = match layout {
        Layout::Xbox => (
            at(0.255, 0.745),
            at(0.755, 0.73),
            at(0.265, 0.47),
            at(0.735, 0.47),
            0.085,
        ),
        Layout::Switch => (
            at(0.255, 0.75),
            at(0.755, 0.73),
            at(0.265, 0.47),
            at(0.735, 0.47),
            0.082,
        ),
        Layout::Dual => (
            at(0.27, 0.445),
            at(0.73, 0.455),
            at(0.278, 0.705),
            at(0.722, 0.705),
            0.066,
        ),
    };
    let stick_rr = s * stick_r_size;

    // Touchpad (DualSense) sits above the centre; draw it before the PS button.
    if layout == Layout::Dual {
        let tp = unit_r(at, 0.395, 0.235, 0.605, 0.40);
        let light = lerp_color(rgb(0x4D, 0x8B, 0xFF), pad.family_color, 0.4);
        let glow_t = 0.5 + 0.5 * anim::breathe(time, 2.4);
        painter.rect_filled(
            tp.expand(2.5),
            CornerRadius::same((s * 0.02) as u8),
            alpha(light, 0.06 + 0.10 * glow_t),
        );
        painter.rect_filled(
            tp,
            CornerRadius::same((s * 0.016) as u8),
            rgb(0x2A, 0x2B, 0x31),
        );
        painter.rect_stroke(
            tp,
            CornerRadius::same((s * 0.016) as u8),
            Stroke::new(1.0, alpha(Color32::WHITE, 0.10)),
            StrokeKind::Inside,
        );
        // Light bar: the touchpad edge glows (wraps the pad like on the real DualSense).
        painter.rect_stroke(
            tp.shrink(1.5),
            CornerRadius::same((s * 0.016) as u8),
            Stroke::new(1.5, alpha(light, 0.65 + 0.3 * glow_t)),
            StrokeKind::Inside,
        );
    }

    // Sticks.
    let (lx, ly) = (pad.lx.clamp(-1.0, 1.0), pad.ly.clamp(-1.0, 1.0));
    let (rx, ry) = (pad.rx.clamp(-1.0, 1.0), pad.ry.clamp(-1.0, 1.0));
    stick(
        painter,
        stick_l,
        stick_rr,
        lx,
        ly,
        pad.buttons[L3],
        &look,
        s,
    );
    stick(
        painter,
        stick_r,
        stick_rr,
        rx,
        ry,
        pad.buttons[R3],
        &look,
        s,
    );

    // D-pad.
    let dirs = [
        pad.buttons[UP],
        pad.buttons[DOWN],
        pad.buttons[LEFT],
        pad.buttons[RIGHT],
    ];
    if layout == Layout::Dual {
        dpad_buttons(painter, dpad_c, s * 0.103, dirs, &look, p, s);
    } else {
        dpad_dish(painter, dpad_c, s * 0.125, dirs, &look, p, s);
    }

    // Face buttons.
    let (fr, spread) = match layout {
        Layout::Dual => (s * 0.030, 1.9),
        _ => (s * 0.035, 2.1),
    };
    let (labels, colors): ([&str; 4], [Color32; 4]) = match pad.family {
        Family::PlayStation => (
            ["", "", "", ""],
            [
                rgb(0x8F, 0xA8, 0xFF),
                rgb(0xE5, 0x49, 0x5E),
                rgb(0xF2, 0x7F, 0xB4),
                rgb(0x2F, 0xD1, 0x9E),
            ],
        ),
        Family::Nintendo => (
            ["B", "A", "Y", "X"],
            [
                rgb(0xFF, 0xC9, 0x3C),
                rgb(0xE6, 0x00, 0x46),
                rgb(0x6F, 0xDB, 0x3A),
                rgb(0x1F, 0x8B, 0xF0),
            ],
        ),
        _ => (
            ["A", "B", "X", "Y"],
            [
                rgb(0x7F, 0xD0, 0x3E),
                rgb(0xE5, 0x48, 0x4D),
                rgb(0x3E, 0x9B, 0xF5),
                rgb(0xFF, 0xC1, 0x2E),
            ],
        ),
    };
    let positions = [
        (A, vec2(0.0, fr * spread)),
        (B, vec2(fr * spread, 0.0)),
        (X, vec2(-fr * spread, 0.0)),
        (Y, vec2(0.0, -fr * spread)),
    ];
    let glyphs = ["cross", "circle", "square", "triangle"];
    for (i, pos) in positions {
        let c = face_c + pos;
        let a = pad.buttons[i].clamp(0.0, 1.0);
        let col = colors[i];
        if a > 0.01 {
            painter.circle_filled(c, fr * (1.18 + a * 0.30), alpha(col, 0.30 * a));
        }
        // Button cap: dark with coloured glyph for Sony, coloured cap for others.
        let (cap, ink) = if pad.family == Family::PlayStation {
            (lerp_color(look.plate, rgb(0x3A, 0x3C, 0x42), a), col)
        } else {
            (
                lerp_color(lerp_color(look.plate, col, 0.80), Color32::WHITE, 0.18 * a),
                Color32::WHITE,
            )
        };
        painter.circle_filled(c + vec2(0.0, fr * 0.08), fr, Color32::from_black_alpha(70));
        painter.circle_filled(c, fr, cap);
        painter.circle_stroke(
            c,
            fr,
            Stroke::new(1.0, alpha(Color32::WHITE, 0.12 + 0.3 * a)),
        );
        if pad.family == Family::PlayStation {
            glyph(
                painter,
                glyphs[i],
                c,
                fr * 0.55,
                Stroke::new((fr * 0.18).max(1.2), alpha(ink, 0.85 + 0.15 * a)),
            );
        } else {
            painter.text(
                c,
                Align2::CENTER_CENTER,
                labels[i],
                fonts::semibold(fr * 1.05),
                alpha(ink, 0.9),
            );
        }
    }

    // Centre buttons.
    match layout {
        Layout::Dual => {
            let ps = at(0.5, 0.51);
            let a = pad.buttons[GUIDE];
            let pulse = if a > 0.01 {
                1.0 + 0.25 * anim::breathe(time, 0.5)
            } else {
                1.0
            };
            painter.circle_filled(
                ps,
                s * 0.022 * pulse,
                lerp_color(look.plate, pad.family_color, a),
            );
            painter.text(
                ps,
                Align2::CENTER_CENTER,
                "PS",
                fonts::semibold((s * 0.024).max(6.0)),
                look.text_on_body,
            );
            small_pill(
                painter,
                at(0.42, 0.50),
                s * 0.024,
                s * 0.010,
                pad.buttons[BACK],
                &look,
                "create",
            );
            small_pill(
                painter,
                at(0.58, 0.50),
                s * 0.024,
                s * 0.010,
                pad.buttons[START],
                &look,
                "options",
            );
            small_pill(
                painter,
                at(0.5, 0.585),
                s * 0.016,
                s * 0.007,
                0.0,
                &look,
                "mute",
            );
        }
        _ => {
            let view = at(0.455, 0.56);
            let menu = at(0.545, 0.56);
            let guide = at(0.5, 0.40);
            let a = pad.buttons[GUIDE];
            let pulse = if a > 0.01 {
                1.0 + 0.25 * anim::breathe(time, 0.5)
            } else {
                1.0
            };
            let guide_r = s * 0.045 * pulse;
            let logo = match pad.family {
                Family::Nintendo => rgb(0xE6, 0x00, 0x12),
                _ => rgb(0x10, 0x7C, 0x10),
            };
            if a > 0.01 {
                painter.circle_filled(guide, guide_r * 1.5, alpha(Color32::WHITE, 0.15 * a));
            }
            painter.circle_filled(
                guide,
                guide_r,
                lerp_color(Color32::from_gray(0xE9), Color32::WHITE, a),
            );
            painter.circle_stroke(
                guide,
                guide_r,
                Stroke::new(1.0, alpha(Color32::BLACK, 0.25)),
            );
            if pad.family == Family::Nintendo {
                // Home outline.
                let r = guide_r * 0.45;
                let home: Vec<Pos2> = [
                    (-0.5, 0.0),
                    (0.0, -0.45),
                    (0.5, 0.0),
                    (0.28, 0.0),
                    (0.28, 0.45),
                    (-0.28, 0.45),
                    (-0.28, 0.0),
                    (-0.5, 0.0),
                ]
                .iter()
                .map(|(x, y)| guide + vec2(x * r * 2.0, y * r * 2.0))
                .collect();
                painter.add(Shape::line(
                    home,
                    Stroke::new((s * 0.008).max(1.0), rgb(0x1A, 0x1A, 0x1A)),
                ));
            } else {
                // Xbox sphere mark: a green "X" on the white button.
                let r = guide_r * 0.58;
                let st = Stroke::new((s * 0.016).max(1.3), logo);
                for k in 0..2 {
                    let sgn = if k == 0 { 1.0 } else { -1.0 };
                    let a = guide + vec2(-r, -r * sgn * 0.95);
                    let c = guide + vec2(r, r * sgn * 0.95);
                    let m = guide + vec2(0.0, 0.12 * r * sgn);
                    let pts: Vec<Pos2> = (0..=10)
                        .map(|i| {
                            let t = i as f32 / 10.0;
                            let u = 1.0 - t;
                            (a.to_vec2() * u * u + m.to_vec2() * 2.0 * u * t + c.to_vec2() * t * t)
                                .to_pos2()
                        })
                        .collect();
                    painter.add(Shape::line(pts, st));
                }
            }
            let ink = lerp_color(look.plate, Color32::WHITE, 0.6);
            small_pill(
                painter,
                view,
                s * 0.022,
                s * 0.010,
                pad.buttons[BACK],
                &look,
                "view",
            );
            small_pill(
                painter,
                menu,
                s * 0.022,
                s * 0.010,
                pad.buttons[START],
                &look,
                "menu",
            );
            let _ = ink;
        }
    }
    if std::env::var_os("OBERON_GRID").is_some() {
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            painter.line_segment([at(t, 0.0), at(t, 1.2)], Stroke::new(0.7, Color32::RED));
            painter.line_segment([at(0.0, t), at(1.0, t)], Stroke::new(0.7, Color32::YELLOW));
            painter.text(
                at(t, 0.0),
                Align2::CENTER_TOP,
                format!("{t:.1}"),
                fonts::mono(11.0),
                Color32::WHITE,
            );
            painter.text(
                at(0.0, t),
                Align2::RIGHT_CENTER,
                format!("{t:.1}"),
                fonts::mono(11.0),
                Color32::WHITE,
            );
        }
    }
    let _ = SLOTS;
}

fn unit_r(at: impl Fn(f32, f32) -> Pos2, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(at(x0, y0), at(x1, y1))
}

fn trigger(painter: &egui::Painter, r: Rect, value: f32, look: &Look, p: &Palette) {
    let v = value.clamp(0.0, 1.0);
    painter.rect_filled(
        r,
        CornerRadius::same((r.height() * 0.4) as u8),
        lerp_color(look.plate, look.component, 0.3),
    );
    if v > 0.01 {
        let fill = Rect::from_min_max(pos2(r.left(), r.bottom() - r.height() * v), r.max);
        painter.rect_filled(
            fill,
            CornerRadius::same((r.height() * 0.35) as u8),
            alpha(p.accent, 0.35 + 0.4 * v),
        );
    }
    painter.rect_stroke(
        r,
        CornerRadius::same((r.height() * 0.4) as u8),
        Stroke::new(1.0, alpha(Color32::BLACK, 0.4)),
        StrokeKind::Inside,
    );
}

fn bumper(painter: &egui::Painter, r: Rect, value: f32, look: &Look, p: &Palette) {
    let v = value.clamp(0.0, 1.0);
    let base = lerp_color(look.component, p.accent, v * 0.55);
    painter.rect_filled(
        r.translate(vec2(0.0, -1.0)),
        CornerRadius::same((r.height() * 0.35) as u8),
        alpha(Color32::WHITE, 0.06),
    );
    painter.rect_filled(r, CornerRadius::same((r.height() * 0.35) as u8), base);
    if v > 0.01 {
        painter.rect_filled(
            r.expand(2.0),
            CornerRadius::same((r.height() * 0.45) as u8),
            p.accent_alpha(0.18 * v),
        );
    }
    painter.rect_stroke(
        r,
        CornerRadius::same((r.height() * 0.35) as u8),
        Stroke::new(1.0, alpha(Color32::BLACK, 0.45)),
        StrokeKind::Inside,
    );
}

fn stick(
    painter: &egui::Painter,
    c: Pos2,
    r: f32,
    x: f32,
    y: f32,
    pressed: f32,
    look: &Look,
    s: f32,
) {
    // Recess.
    painter.circle_filled(c, r * 1.18, Color32::from_black_alpha(70));
    painter.circle_filled(c, r * 1.12, alpha(Color32::BLACK, 0.35));
    painter.circle_stroke(c, r * 1.12, Stroke::new(1.0, alpha(Color32::WHITE, 0.06)));
    // Stick cap offset by input.
    let off = vec2(x, y) * r * 0.42;
    let k = c + off;
    painter.circle_filled(
        k + vec2(0.0, r * 0.12),
        r * 0.86,
        Color32::from_black_alpha(80),
    );
    let cap = lerp_color(look.component, Color32::from_white_alpha(30), 0.5);
    painter.circle_filled(k, r * 0.86, cap);
    // Grip ring.
    let n = 18;
    let grip: Vec<Pos2> = (0..=n)
        .map(|i| {
            k + vec2(
                (i as f32 / n as f32 * TAU).cos(),
                (i as f32 / n as f32 * TAU).sin(),
            ) * r
                * 0.74
        })
        .collect();
    painter.add(Shape::closed_line(
        grip,
        Stroke::new(1.0, alpha(Color32::WHITE, 0.07)),
    ));
    // Concave top.
    painter.circle_filled(k, r * 0.52, lerp_color(look.plate, Color32::WHITE, 0.05));
    painter.circle_stroke(k, r * 0.52, Stroke::new(1.0, alpha(Color32::WHITE, 0.08)));
    painter.circle_stroke(k, r * 0.86, Stroke::new(1.0, alpha(Color32::BLACK, 0.45)));
    // Rim highlight.
    let rim: Vec<Pos2> = (0..=10)
        .map(|i| {
            k + vec2(
                (std::f32::consts::PI + 0.2 + i as f32 / 10.0 * 2.4).cos(),
                (std::f32::consts::PI + 0.2 + i as f32 / 10.0 * 2.4).sin(),
            ) * r
                * 0.8
        })
        .collect();
    painter.add(Shape::line(
        rim,
        Stroke::new((s * 0.006).max(1.0), alpha(Color32::WHITE, 0.18)),
    ));
    if pressed > 0.5 {
        painter.circle_stroke(k, r * 0.95, Stroke::new(2.0, alpha(Color32::WHITE, 0.35)));
    }
}

fn dpad_dish(
    painter: &egui::Painter,
    c: Pos2,
    r: f32,
    dirs: [f32; 4],
    look: &Look,
    _p: &Palette,
    s: f32,
) {
    // Round dish.
    painter.circle_filled(c, r * 1.12, Color32::from_black_alpha(70));
    painter.circle_filled(c, r * 1.06, lerp_color(look.plate, look.component, 0.5));
    // Cross.
    let arm = r * 0.30;
    let len = r * 0.86;
    let pieces = [
        (vec2(0.0, -len * 0.5), vec2(arm * 2.2, len)),
        (vec2(0.0, len * 0.5), vec2(arm * 2.2, len)),
        (vec2(-len * 0.5, 0.0), vec2(len, arm * 2.2)),
        (vec2(len * 0.5, 0.0), vec2(len, arm * 2.2)),
    ];
    for (i, (off, size)) in pieces.iter().enumerate() {
        let rr = Rect::from_center_size(c + *off, *size);
        let a = dirs[i].clamp(0.0, 1.0);
        painter.rect_filled(
            rr,
            CornerRadius::same((arm * 0.6) as u8),
            lerp_color(look.component, Color32::from_gray(0xA8), 0.25 + 0.6 * a),
        );
        if a > 0.01 {
            painter.rect_filled(
                rr.expand(1.5 + a * 2.0),
                CornerRadius::same((arm * 0.8) as u8),
                alpha(Color32::WHITE, 0.10 * a),
            );
        }
    }
    painter.circle_filled(c, arm * 0.9, lerp_color(look.plate, Color32::WHITE, 0.08));
    painter.circle_stroke(
        c,
        r * 1.06,
        Stroke::new((s * 0.005).max(1.0), alpha(Color32::BLACK, 0.4)),
    );
}

fn dpad_buttons(
    painter: &egui::Painter,
    c: Pos2,
    r: f32,
    dirs: [f32; 4],
    look: &Look,
    _p: &Palette,
    s: f32,
) {
    let offsets = [
        vec2(0.0, -r * 1.02),
        vec2(0.0, r * 1.02),
        vec2(-r * 1.02, 0.0),
        vec2(r * 1.02, 0.0),
    ];
    let marks = [
        vec2(0.0, -1.0),
        vec2(0.0, 1.0),
        vec2(-1.0, 0.0),
        vec2(1.0, 0.0),
    ];
    for (i, off) in offsets.iter().enumerate() {
        let k = c + *off;
        let a = dirs[i].clamp(0.0, 1.0);
        painter.circle_filled(k, r * 0.5, Color32::from_black_alpha(50));
        let base = lerp_color(look.component, Color32::from_gray(0x6A), 0.35);
        painter.circle_filled(k, r * 0.46, lerp_color(base, Color32::WHITE, 0.25 * a));
        if a > 0.01 {
            painter.circle_filled(k, r * 0.60, alpha(Color32::WHITE, 0.14 * a));
        }
        // Tiny arrow mark.
        let m = marks[i];
        let tip = k + m * r * 0.20;
        let side = vec2(-m.y, m.x) * r * 0.13;
        let back = tip - m * r * 0.16;
        painter.add(Shape::convex_polygon(
            vec![tip, back + side, back - side],
            alpha(look.text_on_body, 0.55),
            Stroke::NONE,
        ));
        painter.circle_stroke(
            k,
            r * 0.46,
            Stroke::new((s * 0.004).max(1.0), alpha(Color32::BLACK, 0.35)),
        );
    }
}

fn small_pill(
    painter: &egui::Painter,
    c: Pos2,
    w: f32,
    h: f32,
    value: f32,
    look: &Look,
    kind: &str,
) {
    let a = value.clamp(0.0, 1.0);
    let r = Rect::from_center_size(c, vec2(w * 2.0, h * 2.0));
    painter.rect_filled(
        r,
        CornerRadius::same(h as u8),
        lerp_color(look.component, Color32::from_white_alpha(60), a),
    );
    let ink = alpha(look.text_on_body, 0.75);
    let st = Stroke::new((h * 0.35).max(0.8), ink);
    match kind {
        "view" | "create" => {
            painter.rect_stroke(
                Rect::from_center_size(c + vec2(-h * 0.55, 0.0), vec2(h * 0.9, h * 0.9)),
                CornerRadius::same(1),
                st,
                StrokeKind::Middle,
            );
            painter.rect_stroke(
                Rect::from_center_size(c + vec2(h * 0.55, 0.0), vec2(h * 0.9, h * 0.9)),
                CornerRadius::same(1),
                st,
                StrokeKind::Middle,
            );
        }
        "menu" | "options" => {
            for k in -1..=1 {
                painter.line_segment(
                    [
                        c + vec2(-h * 0.9, k as f32 * h * 0.6),
                        c + vec2(h * 0.9, k as f32 * h * 0.6),
                    ],
                    st,
                );
            }
        }
        _ => {
            painter.line_segment([c + vec2(-h * 0.6, 0.0), c + vec2(h * 0.6, 0.0)], st);
        }
    }
}

fn glyph(painter: &egui::Painter, kind: &str, c: Pos2, r: f32, st: Stroke) {
    match kind {
        "cross" => {
            painter.line_segment([c + vec2(-r, -r), c + vec2(r, r)], st);
            painter.line_segment([c + vec2(-r, r), c + vec2(r, -r)], st);
        }
        "circle" => {
            let pts: Vec<Pos2> = (0..=24)
                .map(|i| c + vec2((i as f32 / 24.0 * TAU).cos(), (i as f32 / 24.0 * TAU).sin()) * r)
                .collect();
            painter.add(Shape::line(pts, st));
        }
        "square" => {
            painter.rect_stroke(
                Rect::from_center_size(c, vec2(r * 1.7, r * 1.7)),
                CornerRadius::same(1),
                st,
                StrokeKind::Middle,
            );
        }
        _ => {
            let pts = vec![
                c + vec2(0.0, -r * 1.05),
                c + vec2(r * 1.0, r * 0.75),
                c + vec2(-r * 1.0, r * 0.75),
                c + vec2(0.0, -r * 1.05),
            ];
            painter.add(Shape::line(pts, st));
        }
    }
}
