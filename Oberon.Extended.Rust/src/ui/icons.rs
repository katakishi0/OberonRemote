//! Minimal line icons drawn with the egui painter (no font/emoji dependency).
#![allow(dead_code)]

use egui::{pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Home,
    Gamepad,
    Keyboard,
    Sliders,
    Terminal,
    Help,
    Info,
    Power,
    Copy,
    Check,
    Close,
    Refresh,
    External,
    Pause,
    Play,
    Trash,
    Battery,
    Wifi,
    Usb,
    Mouse,
    Zap,
    Warning,
    ChevronDown,
    Link,
    Cpu,
    Globe,
}

fn pt(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.left() + r.width() * x, r.top() + r.height() * y)
}

fn poly(painter: &Painter, r: Rect, points: &[(f32, f32)], stroke: Stroke) {
    let pts: Vec<Pos2> = points.iter().map(|&(x, y)| pt(r, x, y)).collect();
    painter.add(Shape::line(pts, stroke));
}

fn arc(
    painter: &Painter,
    r: Rect,
    cx: f32,
    cy: f32,
    radius: f32,
    start: f32,
    end: f32,
    stroke: Stroke,
) {
    let center = pt(r, cx, cy);
    let rad = r.width() * radius;
    let segments = 28;
    let pts: Vec<Pos2> = (0..=segments)
        .map(|i| {
            let a = start + (end - start) * i as f32 / segments as f32;
            pos2(center.x + a.cos() * rad, center.y + a.sin() * rad)
        })
        .collect();
    painter.add(Shape::line(pts, stroke));
}

fn rr(painter: &Painter, r: Rect, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32, stroke: Stroke) {
    let rect = Rect::from_min_max(pt(r, x0, y0), pt(r, x1, y1));
    let rad = (r.width() * radius)
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(rad.round() as u8),
        stroke,
        egui::StrokeKind::Middle,
    );
}

fn fill_rr(
    painter: &Painter,
    r: Rect,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    radius: f32,
    color: Color32,
) {
    let rect = Rect::from_min_max(pt(r, x0, y0), pt(r, x1, y1));
    let rad = (r.width() * radius)
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5);
    painter.rect_filled(rect, egui::CornerRadius::same(rad.round() as u8), color);
}

pub fn draw(painter: &Painter, r: Rect, icon: Icon, color: Color32, width: f32) {
    let s = Stroke::new(width, color);
    match icon {
        Icon::Home => {
            poly(painter, r, &[(0.12, 0.5), (0.5, 0.16), (0.88, 0.5)], s);
            poly(
                painter,
                r,
                &[(0.22, 0.44), (0.22, 0.86), (0.78, 0.86), (0.78, 0.44)],
                s,
            );
            poly(
                painter,
                r,
                &[(0.44, 0.86), (0.44, 0.62), (0.56, 0.62), (0.56, 0.86)],
                s,
            );
        }
        Icon::Gamepad => {
            rr(painter, r, 0.08, 0.32, 0.92, 0.78, 0.25, s);
            poly(painter, r, &[(0.27, 0.46), (0.27, 0.62)], s);
            poly(painter, r, &[(0.19, 0.54), (0.35, 0.54)], s);
            let c = pt(r, 0.7, 0.5);
            painter.circle_filled(c, r.width() * 0.045, color);
            painter.circle_filled(pt(r, 0.78, 0.59), r.width() * 0.045, color);
        }
        Icon::Keyboard => {
            rr(painter, r, 0.08, 0.28, 0.92, 0.72, 0.12, s);
            for i in 0..4 {
                let x = 0.2 + i as f32 * 0.2;
                painter.circle_filled(pt(r, x, 0.42), r.width() * 0.025, color);
                if i < 3 {
                    painter.circle_filled(pt(r, x + 0.1, 0.58), r.width() * 0.025, color);
                }
            }
        }
        Icon::Sliders => {
            for (y, x) in [(0.3, 0.66), (0.5, 0.36), (0.7, 0.58)] {
                poly(painter, r, &[(0.12, y), (0.88, y)], s);
                painter.circle_filled(pt(r, x, y), r.width() * 0.08, color);
            }
        }
        Icon::Terminal => {
            rr(painter, r, 0.08, 0.18, 0.92, 0.82, 0.12, s);
            poly(painter, r, &[(0.26, 0.4), (0.38, 0.5), (0.26, 0.6)], s);
            poly(painter, r, &[(0.46, 0.62), (0.64, 0.62)], s);
        }
        Icon::Help => {
            arc(painter, r, 0.5, 0.5, 0.4, 0.0, std::f32::consts::TAU, s);
            arc(painter, r, 0.5, 0.4, 0.14, 3.6, 1.2, s);
            poly(painter, r, &[(0.5, 0.54), (0.5, 0.6)], s);
            painter.circle_filled(pt(r, 0.5, 0.72), width * 0.8, color);
        }
        Icon::Info => {
            arc(painter, r, 0.5, 0.5, 0.4, 0.0, std::f32::consts::TAU, s);
            poly(painter, r, &[(0.5, 0.46), (0.5, 0.68)], s);
            painter.circle_filled(pt(r, 0.5, 0.33), width * 0.8, color);
        }
        Icon::Power => {
            let a = -1.2;
            arc(painter, r, 0.5, 0.55, 0.36, a, std::f32::consts::TAU - a, s);
            poly(painter, r, &[(0.5, 0.12), (0.5, 0.5)], s);
        }
        Icon::Copy => {
            rr(painter, r, 0.16, 0.16, 0.62, 0.62, 0.1, s);
            poly(painter, r, &[(0.84, 0.4), (0.84, 0.84), (0.4, 0.84)], s);
        }
        Icon::Check => poly(painter, r, &[(0.18, 0.52), (0.42, 0.76), (0.84, 0.26)], s),
        Icon::Close => {
            poly(painter, r, &[(0.24, 0.24), (0.76, 0.76)], s);
            poly(painter, r, &[(0.76, 0.24), (0.24, 0.76)], s);
        }
        Icon::Refresh => {
            arc(painter, r, 0.5, 0.5, 0.34, -0.4, 4.6, s);
            poly(painter, r, &[(0.78, 0.14), (0.86, 0.36), (0.62, 0.38)], s);
        }
        Icon::External => {
            poly(painter, r, &[(0.5, 0.18), (0.82, 0.18), (0.82, 0.5)], s);
            poly(painter, r, &[(0.82, 0.18), (0.46, 0.54)], s);
            poly(
                painter,
                r,
                &[
                    (0.66, 0.58),
                    (0.66, 0.84),
                    (0.16, 0.84),
                    (0.16, 0.34),
                    (0.44, 0.34),
                ],
                s,
            );
        }
        Icon::Pause => {
            fill_rr(painter, r, 0.28, 0.2, 0.42, 0.8, 0.05, color);
            fill_rr(painter, r, 0.58, 0.2, 0.72, 0.8, 0.05, color);
        }
        Icon::Play => {
            let pts = [pt(r, 0.3, 0.16), pt(r, 0.84, 0.5), pt(r, 0.3, 0.84)];
            painter.add(Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
        }
        Icon::Trash => {
            poly(painter, r, &[(0.16, 0.26), (0.84, 0.26)], s);
            poly(
                painter,
                r,
                &[(0.38, 0.26), (0.4, 0.16), (0.6, 0.16), (0.62, 0.26)],
                s,
            );
            poly(
                painter,
                r,
                &[(0.24, 0.26), (0.3, 0.86), (0.7, 0.86), (0.76, 0.26)],
                s,
            );
            poly(painter, r, &[(0.44, 0.4), (0.45, 0.72)], s);
            poly(painter, r, &[(0.56, 0.4), (0.55, 0.72)], s);
        }
        Icon::Battery => {
            rr(painter, r, 0.12, 0.32, 0.78, 0.68, 0.08, s);
            fill_rr(painter, r, 0.8, 0.42, 0.9, 0.58, 0.04, color);
            fill_rr(painter, r, 0.18, 0.38, 0.6, 0.62, 0.05, color);
        }
        Icon::Wifi => {
            arc(painter, r, 0.5, 0.8, 0.46, -2.35, -0.79, s);
            arc(painter, r, 0.5, 0.8, 0.3, -2.3, -0.84, s);
            painter.circle_filled(pt(r, 0.5, 0.74), width * 0.9, color);
        }
        Icon::Usb => {
            poly(painter, r, &[(0.5, 0.14), (0.5, 0.86)], s);
            let pts = [pt(r, 0.5, 0.14), pt(r, 0.42, 0.24), pt(r, 0.58, 0.24)];
            painter.add(Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
            poly(painter, r, &[(0.5, 0.5), (0.3, 0.38), (0.3, 0.3)], s);
            poly(painter, r, &[(0.5, 0.6), (0.7, 0.5), (0.7, 0.42)], s);
            painter.circle_filled(pt(r, 0.3, 0.26), width * 0.9, color);
            fill_rr(painter, r, 0.4, 0.84, 0.6, 0.92, 0.04, color);
            poly(painter, r, &[(0.64, 0.46), (0.7, 0.42), (0.76, 0.46)], s);
        }
        Icon::Mouse => {
            let rect = Rect::from_min_max(pt(r, 0.3, 0.14), pt(r, 0.7, 0.86));
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same((r.width() * 0.2) as u8),
                s,
                egui::StrokeKind::Middle,
            );
            poly(painter, r, &[(0.5, 0.2), (0.5, 0.4)], s);
        }
        Icon::Zap => {
            let pts = [
                pt(r, 0.56, 0.1),
                pt(r, 0.24, 0.56),
                pt(r, 0.48, 0.56),
                pt(r, 0.42, 0.9),
                pt(r, 0.76, 0.42),
                pt(r, 0.52, 0.42),
            ];
            painter.add(Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
        }
        Icon::Warning => {
            poly(
                painter,
                r,
                &[(0.5, 0.14), (0.9, 0.84), (0.1, 0.84), (0.5, 0.14)],
                s,
            );
            poly(painter, r, &[(0.5, 0.42), (0.5, 0.62)], s);
            painter.circle_filled(pt(r, 0.5, 0.72), width * 0.8, color);
        }
        Icon::ChevronDown => poly(painter, r, &[(0.26, 0.4), (0.5, 0.62), (0.74, 0.4)], s),
        Icon::Link => {
            arc(painter, r, 0.36, 0.36, 0.2, 2.0, 5.6, s);
            arc(
                painter,
                r,
                0.64,
                0.64,
                0.2,
                2.0 + std::f32::consts::PI,
                5.6 + std::f32::consts::PI,
                s,
            );
            poly(painter, r, &[(0.42, 0.58), (0.58, 0.42)], s);
        }
        Icon::Cpu => {
            rr(painter, r, 0.24, 0.24, 0.76, 0.76, 0.08, s);
            fill_rr(painter, r, 0.42, 0.42, 0.58, 0.58, 0.03, color);
            for i in 0..3 {
                let v = 0.34 + i as f32 * 0.16;
                poly(painter, r, &[(v, 0.14), (v, 0.24)], s);
                poly(painter, r, &[(v, 0.76), (v, 0.86)], s);
                poly(painter, r, &[(0.14, v), (0.24, v)], s);
                poly(painter, r, &[(0.76, v), (0.86, v)], s);
            }
        }
        Icon::Globe => {
            arc(painter, r, 0.5, 0.5, 0.38, 0.0, std::f32::consts::TAU, s);
            let rect = Rect::from_center_size(
                pt(r, 0.5, 0.5),
                Vec2::new(r.width() * 0.34, r.height() * 0.76),
            );
            painter.add(egui::epaint::Shape::ellipse_stroke(
                rect.center(),
                rect.size() * 0.5,
                s,
            ));
            poly(painter, r, &[(0.12, 0.5), (0.88, 0.5)], s);
        }
    }
}
