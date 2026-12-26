//! Custom widget kit: cards, animated toggles, segmented controls, sliders,
//! chips, buttons, keycaps, sticks and a stylised gamepad preview.
#![allow(dead_code)]

use egui::epaint::Shadow;
use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use super::anim;
use super::fonts;
use super::icons::{draw as draw_icon, Icon};
use super::theme::{Palette, RADIUS};

pub fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        // Configurable translucent tint; true backdrop blur is not available here.
        .fill(Palette::with_alpha(p.card, p.surface_alpha))
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(egui::Margin::same(20))
        .shadow(Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: if p.light {
                Color32::from_black_alpha(14)
            } else {
                Color32::from_black_alpha(50)
            },
        })
}

pub fn card_show<R>(
    ui: &mut Ui,
    p: &Palette,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let w = (ui.available_width() - 40.0).max(40.0);
    card(p).show(ui, |ui| {
        ui.set_width(w);
        ui.set_max_width(w);
        add(ui)
    })
}

pub fn kicker(ui: &mut Ui, p: &Palette, text: &str) {
    let font = fonts::semibold(11.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_uppercase(), font, p.accent);
    let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x + 4.0, 14.0), Sense::hover());
    ui.painter().galley(
        rect.left_center() - vec2(0.0, galley.size().y * 0.5),
        galley,
        p.accent,
    );
}

pub fn title(ui: &mut Ui, p: &Palette, text: &str, size: f32) {
    ui.label(
        egui::RichText::new(text)
            .font(fonts::heading(size))
            .color(p.text),
    );
}

pub fn dim_label(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.label(
        egui::RichText::new(text)
            .font(fonts::medium(13.5))
            .color(p.dim),
    )
}

pub fn tiny_label(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    ui.label(
        egui::RichText::new(text)
            .font(fonts::medium(12.0))
            .color(p.faint),
    )
}

/// Compact, keyboard-focusable information control for settings hints.
pub fn info_button(ui: &mut Ui, p: &Palette, tooltip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::Help);
    if response.has_focus() && !response.hovered() {
        response.show_tooltip_text(tooltip);
    }
    paint_info_control(ui, p, rect, &response, tooltip);
    response
}

fn paint_info_control(ui: &Ui, p: &Palette, rect: Rect, response: &Response, text: &str) {
    let color = if response.hovered() || response.has_focus() || response.clicked() {
        p.accent
    } else {
        p.faint
    };
    ui.painter()
        .circle_stroke(rect.center(), 7.5, Stroke::new(1.2, color));
    ui.painter().text(
        rect.center() + vec2(0.0, -0.2),
        Align2::CENTER_CENTER,
        "i",
        fonts::semibold(10.0),
        color,
    );

    let ctx = ui.ctx();
    let active_key = Id::NULL.with("active-info-popover");
    let popup_rect_key = response.id.with("popup-rect");
    if response.clicked() {
        ctx.data_mut(|data| {
            let active = data.get_temp::<Id>(active_key);
            if active == Some(response.id) {
                data.remove::<Id>(active_key);
            } else {
                data.insert_temp(active_key, response.id);
            }
        });
    }

    let active = ctx.data(|data| data.get_temp::<Id>(active_key));
    if active != Some(response.id) {
        return;
    }
    let previous_popup_rect = ctx.data(|data| data.get_temp::<Rect>(popup_rect_key));
    let dismiss = ctx.input(|input| {
        input.key_pressed(egui::Key::Escape)
            || input.pointer.button_pressed(egui::PointerButton::Primary)
                && input.pointer.interact_pos().is_some_and(|pos| {
                    !rect.contains(pos)
                        && !previous_popup_rect.is_some_and(|popup| popup.contains(pos))
                })
    });
    if dismiss {
        ctx.data_mut(|data| data.remove::<Id>(active_key));
        return;
    }

    let pos = rect.right_top() + vec2(4.0, 2.0);
    let area = egui::Area::new(response.id.with("info-popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            ui.set_max_width(260.0);
            egui::Frame::new()
                .fill(p.elevated)
                .stroke(Stroke::new(1.0, p.border_strong))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(text)
                            .font(fonts::medium(12.5))
                            .color(p.text),
                    );
                });
        });
    ctx.data_mut(|data| data.insert_temp(popup_rect_key, area.response.rect));
}

fn ring(painter: &egui::Painter, center: egui::Pos2, r: f32, color: Color32, width: f32) {
    painter.circle_stroke(center, r, Stroke::new(width, color));
}

/// Animated iOS-style toggle.
pub fn toggle(ui: &mut Ui, p: &Palette, id: Id, on: &mut bool) -> Response {
    let size = vec2(46.0, 26.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(id.with("toggle"), *on, 0.22);
    let press =
        ui.ctx()
            .animate_bool_with_time(id.with("press"), resp.is_pointer_button_down_on(), 0.08);
    let painter = ui.painter();
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), resp.hovered(), 0.15);
    let track = Palette::mix(p.card_alt, p.accent, t);
    let track = if t < 0.01 {
        Palette::mix(p.card_alt, p.elevated, hover)
    } else {
        track
    };
    let glow = p.accent_alpha(0.28 * t);
    painter.rect_filled(rect.expand(3.0), CornerRadius::same(16), glow);
    painter.rect_filled(rect, CornerRadius::same(13), track);
    painter.rect_stroke(
        rect,
        CornerRadius::same(13),
        Stroke::new(1.0, Palette::mix(p.border, p.accent, t)),
        StrokeKind::Inside,
    );
    let knob_x = egui::lerp((rect.left() + 14.0)..=(rect.right() - 14.0), t);
    let knob_r = 9.5 - press * 0.8;
    painter.circle_filled(
        pos2(knob_x, rect.center().y) + vec2(0.0, 1.0),
        knob_r + 0.5,
        Color32::from_black_alpha(60),
    );
    painter.circle_filled(
        pos2(knob_x, rect.center().y),
        knob_r,
        if t > 0.5 { Color32::WHITE } else { p.dim },
    );
    if resp.has_focus() {
        ring(painter, rect.center(), rect.height() * 0.75, p.accent, 1.5);
    }
    resp
}

/// Returns true when the selection changed.
pub fn segmented(
    ui: &mut Ui,
    p: &Palette,
    id: Id,
    current: &mut usize,
    labels: &[&str],
    width: f32,
) -> bool {
    let height = 34.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), p.card_alt);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let seg_w = rect.width() / labels.len() as f32;
    let hovered_index = resp
        .hover_pos()
        .map(|pos| (((pos.x - rect.left()) / seg_w).floor() as usize).min(labels.len() - 1));
    let mut changed = false;
    if resp.clicked() {
        if let Some(index) = hovered_index {
            if index != *current {
                *current = index;
                changed = true;
            }
        }
    }
    let t = ui
        .ctx()
        .animate_value_with_time(id.with("seg"), *current as f32, 0.28);
    let indicator = Rect::from_min_size(
        pos2(rect.left() + t * seg_w + 3.0, rect.top() + 3.0),
        vec2(seg_w - 6.0, rect.height() - 6.0),
    );
    painter.rect_filled(
        indicator,
        CornerRadius::same(8),
        Palette::mix(p.elevated, p.accent, 0.22),
    );
    painter.rect_stroke(
        indicator,
        CornerRadius::same(8),
        Stroke::new(1.0, p.accent_alpha(0.6)),
        StrokeKind::Inside,
    );
    for (i, label) in labels.iter().enumerate() {
        let center = pos2(rect.left() + seg_w * (i as f32 + 0.5), rect.center().y);
        let selected = (t - i as f32).abs() < 0.5;
        let color = if selected {
            p.text
        } else if Some(i) == hovered_index {
            p.dim
        } else {
            p.faint
        };
        painter.text(
            center,
            Align2::CENTER_CENTER,
            *label,
            fonts::semibold(13.0),
            color,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    changed
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Success,
}

/// Rounded button with hover lift and press scale.
pub fn button(
    ui: &mut Ui,
    p: &Palette,
    text: &str,
    icon: Option<Icon>,
    kind: ButtonKind,
) -> Response {
    button_sized(ui, p, text, icon, kind, None, false)
}

pub fn button_sized(
    ui: &mut Ui,
    p: &Palette,
    text: &str,
    icon: Option<Icon>,
    kind: ButtonKind,
    width: Option<f32>,
    enabled: bool,
) -> Response {
    let font = fonts::semibold(14.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, p.text);
    let icon_w = if icon.is_some() { 20.0 } else { 0.0 };
    let w = width.unwrap_or(galley.size().x + icon_w + 34.0);
    let size = vec2(w, 38.0);
    let (rect, mut resp) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let id = resp.id;
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), enabled && resp.hovered(), 0.14);
    let press =
        ui.ctx()
            .animate_bool_with_time(id.with("press"), resp.is_pointer_button_down_on(), 0.07);
    let scale = 1.0 - press * 0.025;
    let rect = Rect::from_center_size(rect.center(), rect.size() * scale);
    let painter = ui.painter();
    let (fill, border, fg) = match kind {
        ButtonKind::Primary => (
            Palette::mix(p.accent, Color32::WHITE, hover * 0.12),
            p.accent,
            if p.light { Color32::WHITE } else { p.bg },
        ),
        ButtonKind::Secondary => (
            Palette::mix(p.card_alt, p.elevated, hover),
            p.border_strong,
            p.text,
        ),
        ButtonKind::Ghost => (
            Palette::with_alpha(p.text, 0.05 + hover * 0.05),
            Palette::with_alpha(p.text, hover * 0.12),
            p.dim,
        ),
        ButtonKind::Danger => (
            Palette::mix(p.card_alt, p.danger, 0.15 + hover * 0.2),
            Palette::mix(p.border, p.danger, 0.7),
            p.danger,
        ),
        ButtonKind::Success => (
            Palette::mix(p.card_alt, p.ok, 0.15 + hover * 0.2),
            Palette::mix(p.border, p.ok, 0.7),
            p.ok,
        ),
    };
    let (fill, fg) = if enabled {
        (fill, fg)
    } else {
        (Palette::with_alpha(p.text, 0.04), p.faint)
    };
    if kind == ButtonKind::Primary && enabled {
        painter.rect_filled(
            rect.translate(vec2(0.0, 4.0)),
            CornerRadius::same(11),
            p.accent_alpha(0.18 + hover * 0.12),
        );
    }
    painter.rect_filled(rect, CornerRadius::same(11), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let content_w = galley.size().x + icon_w;
    let mut x = rect.center().x - content_w * 0.5;
    if let Some(icon) = icon {
        let ir = Rect::from_center_size(pos2(x + 7.0, rect.center().y), vec2(14.0, 14.0));
        draw_icon(painter, ir, icon, fg, 1.6);
        x += icon_w;
    }
    painter.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        fonts::semibold(14.0),
        fg,
    );
    resp
}

/// Square icon-only button.
pub fn icon_button(ui: &mut Ui, p: &Palette, icon: Icon, tooltip: &str) -> Response {
    let size = vec2(36.0, 36.0);
    let (rect, mut resp) = ui.allocate_exact_size(size, Sense::click());
    resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let id = resp.id;
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("hover"), resp.hovered(), 0.14);
    let press =
        ui.ctx()
            .animate_bool_with_time(id.with("press"), resp.is_pointer_button_down_on(), 0.07);
    let painter = ui.painter();
    let rect = rect.shrink(press * 1.0);
    painter.rect_filled(
        rect,
        CornerRadius::same(10),
        Palette::with_alpha(p.text, 0.04 + hover * 0.07),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0, Palette::with_alpha(p.text, 0.06 + hover * 0.1)),
        StrokeKind::Inside,
    );
    draw_icon(
        painter,
        Rect::from_center_size(rect.center(), vec2(17.0, 17.0)),
        icon,
        Palette::mix(p.dim, p.text, hover),
        1.6,
    );
    if !tooltip.is_empty() {
        resp.clone().on_hover_text(tooltip);
    }
    resp
}

/// Status chip with breathing dot.
pub fn chip(
    ui: &mut Ui,
    p: &Palette,
    color: Color32,
    text: &str,
    time: f64,
    breathing: bool,
) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), fonts::semibold(12.0), p.text);
    let w = galley.size().x + 30.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(13),
        Palette::with_alpha(color, if p.light { 0.14 } else { 0.12 }),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(13),
        Stroke::new(1.0, Palette::with_alpha(color, 0.35)),
        StrokeKind::Inside,
    );
    let center = pos2(rect.left() + 14.0, rect.center().y);
    if breathing {
        let b = anim::breathe(time, 2.2);
        painter.circle_filled(
            center,
            3.5 + b * 5.0,
            Palette::with_alpha(color, 0.35 * (1.0 - b) + 0.05),
        );
    }
    painter.circle_filled(center, 3.5, color);
    painter.galley(
        pos2(center.x + 9.0, rect.center().y - galley.size().y * 0.5),
        galley,
        p.text,
    );
    resp
}

pub struct SliderSpec<'a> {
    pub label: &'a str,
    pub help: Option<&'a str>,
    pub value: &'a mut f32,
    pub range: std::ops::RangeInclusive<f32>,
    pub format: Box<dyn Fn(f32) -> String + 'a>,
}

/// Custom slider: label + animated value on top, thick track with accent fill below.
pub fn slider(ui: &mut Ui, p: &Palette, id: Id, spec: SliderSpec<'_>) -> Response {
    let SliderSpec {
        label,
        help,
        value,
        range,
        format,
    } = spec;
    let width = ui.available_width().clamp(140.0, 420.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 46.0), Sense::click_and_drag());
    let mut resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some(help) = help {
        resp = resp.on_hover_text(help);
    }
    let (min, max) = (*range.start(), *range.end());
    if resp.is_pointer_button_down_on() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - rect.left() - 10.0) / (rect.width() - 20.0)).clamp(0.0, 1.0);
            let v = min + (max - min) * t;
            if (v - *value).abs() > f32::EPSILON {
                *value = v;
                resp.mark_changed();
            }
        }
    }
    if resp.has_focus() {
        let step = (max - min) / 20.0;
        if ui.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp)) {
            *value = (*value + step).min(max);
            resp.mark_changed();
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown))
        {
            *value = (*value - step).max(min);
            resp.mark_changed();
        }
    }
    let target_t = ((*value - min) / (max - min)).clamp(0.0, 1.0);
    let t = ui
        .ctx()
        .animate_value_with_time(id.with("slider"), target_t, 0.08);
    let hover =
        ui.ctx()
            .animate_bool_with_time(id.with("hover"), resp.hovered() || resp.dragged(), 0.15);
    let painter = ui.painter();
    let label_rect = Rect::from_min_size(rect.left_top(), vec2(rect.width() * 0.6, 20.0));
    painter.text(
        label_rect.left_center(),
        Align2::LEFT_CENTER,
        label,
        fonts::medium(13.0),
        p.dim,
    );
    if let Some(help) = help {
        let label_width = painter
            .layout_no_wrap(label.to_owned(), fonts::medium(13.0), p.dim)
            .size()
            .x;
        let center = pos2(
            (label_rect.left() + label_width + 12.0).min(label_rect.right() - 8.0),
            label_rect.center().y,
        );
        let help_rect = Rect::from_center_size(center, vec2(18.0, 18.0));
        let help_resp = ui.interact(help_rect, id.with("help-button"), Sense::click());
        paint_info_control(ui, p, help_rect, &help_resp, help);
    }
    painter.text(
        Rect::from_min_size(
            pos2(rect.left() + rect.width() * 0.6, rect.top()),
            vec2(rect.width() * 0.4, 20.0),
        )
        .right_center(),
        Align2::RIGHT_CENTER,
        format(*value),
        fonts::semibold(13.0),
        p.text,
    );
    let track = Rect::from_min_size(
        pos2(rect.left() + 10.0, rect.top() + 32.0),
        vec2(rect.width() - 20.0, 6.0),
    );
    painter.rect_filled(track, CornerRadius::same(3), p.card_alt);
    painter.rect_stroke(
        track,
        CornerRadius::same(3),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let fill_w = track.width() * t;
    if fill_w > 1.0 {
        let fill = Rect::from_min_size(track.min, vec2(fill_w, track.height()));
        painter.rect_filled(fill, CornerRadius::same(3), p.accent);
    }
    let knob_x = track.left() + fill_w;
    let knob_r = 8.0 + hover * 2.0;
    painter.circle_filled(
        pos2(knob_x, track.center().y) + vec2(0.0, 2.0),
        knob_r,
        Color32::from_black_alpha(70),
    );
    painter.circle_filled(pos2(knob_x, track.center().y), knob_r, Color32::WHITE);
    painter.circle_filled(pos2(knob_x, track.center().y), knob_r - 3.5, p.accent);
    resp
}

pub fn keycap(ui: &mut Ui, p: &Palette, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), fonts::mono(12.0), p.text);
    let w = (galley.size().x + 18.0).max(30.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect.translate(vec2(0.0, 2.0)),
        CornerRadius::same(7),
        p.border,
    );
    painter.rect_filled(rect, CornerRadius::same(7), p.elevated);
    painter.rect_stroke(
        rect,
        CornerRadius::same(7),
        Stroke::new(1.0, p.border_strong),
        StrokeKind::Inside,
    );
    painter.galley(rect.center() - galley.size() * 0.5, galley, p.text);
    resp
}

/// Analog stick: outer ring, crosshair, deadzone ring and a knob at (x, y) in -1..1.
pub fn stick(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    x: f32,
    y: f32,
    p: &Palette,
    pressed: bool,
    glow: f32,
) {
    painter.circle_filled(center, radius, Palette::with_alpha(p.text, 0.04));
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.5, Palette::with_alpha(p.text, 0.18)),
    );
    painter.circle_stroke(
        center,
        radius * 0.12,
        Stroke::new(1.0, Palette::with_alpha(p.text, 0.12)),
    );
    painter.line_segment(
        [
            center - vec2(radius * 0.5, 0.0),
            center + vec2(radius * 0.5, 0.0),
        ],
        Stroke::new(1.0, Palette::with_alpha(p.text, 0.06)),
    );
    painter.line_segment(
        [
            center - vec2(0.0, radius * 0.5),
            center + vec2(0.0, radius * 0.5),
        ],
        Stroke::new(1.0, Palette::with_alpha(p.text, 0.06)),
    );
    let knob = center + vec2(x * radius * 0.62, y * radius * 0.62);
    let mag = (x * x + y * y).sqrt().min(1.0);
    if glow > 0.01 {
        painter.circle_filled(
            knob,
            radius * 0.5 * (1.0 + glow * 0.25),
            p.accent_alpha(0.25 * glow),
        );
    }
    painter.circle_filled(
        knob + vec2(0.0, 2.0),
        radius * 0.36,
        Color32::from_black_alpha(80),
    );
    painter.circle_filled(
        knob,
        radius * 0.36,
        Palette::mix(p.elevated, p.accent, mag * 0.7),
    );
    painter.circle_stroke(
        knob,
        radius * 0.36,
        Stroke::new(1.5, if pressed { p.accent } else { p.border_strong }),
    );
    if pressed {
        painter.circle_stroke(center, radius + 3.0, Stroke::new(2.0, p.accent));
    }
}

pub fn trigger_bar(
    painter: &egui::Painter,
    rect: Rect,
    value: f32,
    label: &str,
    p: &Palette,
    vertical: bool,
) {
    let value = value.clamp(0.0, 1.0);
    painter.rect_filled(
        rect,
        CornerRadius::same(5),
        Palette::with_alpha(p.text, 0.05),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(1.0, Palette::with_alpha(p.text, 0.12)),
        StrokeKind::Inside,
    );
    if value > 0.005 {
        let fill = if vertical {
            Rect::from_min_max(
                pos2(rect.left(), rect.bottom() - rect.height() * value),
                rect.max,
            )
        } else {
            Rect::from_min_max(
                rect.min,
                pos2(rect.left() + rect.width() * value, rect.bottom()),
            )
        };
        painter.rect_filled(
            fill.shrink(2.0),
            CornerRadius::same(4),
            Palette::mix(p.accent, Color32::WHITE, value * 0.25),
        );
    }
    painter.text(
        pos2(rect.center().x, rect.top() - 10.0),
        Align2::CENTER_CENTER,
        label,
        fonts::semibold(10.5),
        p.faint,
    );
}

pub struct PadVisual {
    pub connected: bool,
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
    pub lt: f32,
    pub rt: f32,
    /// [A, B, X, Y, LB, RB, Start, Back, L3, R3, Up, Down, Left, Right, Guide]
    pub buttons: [f32; 15],
    pub family_color: Color32,
    pub family: crate::core::Family,
    /// 0..1 rumble test pulse (shakes the body).
    pub shake: f32,
}

/// Realistic controller drawn procedurally (Xbox, DualSense, Switch Pro).
pub fn gamepad(painter: &egui::Painter, rect: Rect, pad: &PadVisual, p: &Palette, time: f64) {
    super::pad::gamepad(painter, rect, pad, p, time);
}

fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub fn dashed_rect(painter: &egui::Painter, rect: Rect, radius: f32, color: Color32, width: f32) {
    let stroke = Stroke::new(width, color);
    let mut path = Vec::new();
    let corners = [
        (
            pos2(rect.right() - radius, rect.top() + radius),
            -std::f32::consts::FRAC_PI_2,
        ),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (
            pos2(rect.left() + radius, rect.bottom() - radius),
            std::f32::consts::FRAC_PI_2,
        ),
        (
            pos2(rect.left() + radius, rect.top() + radius),
            std::f32::consts::PI,
        ),
    ];
    let lines = [
        (
            pos2(rect.left() + radius, rect.top()),
            pos2(rect.right() - radius, rect.top()),
        ),
        (
            pos2(rect.right(), rect.top() + radius),
            pos2(rect.right(), rect.bottom() - radius),
        ),
        (
            pos2(rect.right() - radius, rect.bottom()),
            pos2(rect.left() + radius, rect.bottom()),
        ),
        (
            pos2(rect.left(), rect.bottom() - radius),
            pos2(rect.left(), rect.top() + radius),
        ),
    ];
    for (i, (center, start)) in corners.iter().enumerate() {
        for k in 0..6 {
            let a0 = start + std::f32::consts::FRAC_PI_2 * (k as f32 / 6.0);
            let a1 = start + std::f32::consts::FRAC_PI_2 * ((k as f32 + 0.6) / 6.0);
            let p0 = *center + vec2(a0.cos() * radius, a0.sin() * radius);
            let p1 = *center + vec2(a1.cos() * radius, a1.sin() * radius);
            path.push(egui::Shape::line_segment([p0, p1], stroke));
        }
        let (l0, l1) = lines[i];
        let n = ((l0 - l1).length() / 9.0).max(1.0) as i32;
        for k in 0..n {
            let t0 = k as f32 / n as f32;
            let t1 = (k as f32 + 0.55) / n as f32;
            path.push(egui::Shape::line_segment(
                [l0.lerp(l1, t0), l0.lerp(l1, t1)],
                stroke,
            ));
        }
    }
    painter.extend(path);
}

/// Row that shows a monospace value with a copy button. Returns true when copied.
pub fn copy_field(ui: &mut Ui, p: &Palette, value: &str, copied: bool) -> bool {
    let height = 46.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let btn = Rect::from_min_size(
        pos2(rect.right() - 112.0, rect.top() + 5.0),
        vec2(104.0, height - 10.0),
    );
    let field = Rect::from_min_max(rect.min, pos2(btn.left() - 8.0, rect.bottom()));
    let painter = ui.painter();
    painter.rect_filled(field, CornerRadius::same(12), p.card_alt);
    painter.rect_stroke(
        field,
        CornerRadius::same(12),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    let text = value;
    let color = p.text;
    painter.text(
        pos2(field.left() + 16.0, field.center().y),
        Align2::LEFT_CENTER,
        text,
        fonts::mono(17.0),
        color,
    );
    let mut sub = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(btn)
            .layout(Layout::left_to_right(Align::Center)),
    );
    if copied {
        button_sized(
            &mut sub,
            p,
            "Copiado",
            Some(Icon::Check),
            ButtonKind::Success,
            Some(104.0),
            true,
        )
        .clicked()
    } else {
        button_sized(
            &mut sub,
            p,
            "Copiar",
            Some(Icon::Copy),
            ButtonKind::Secondary,
            Some(104.0),
            true,
        )
        .clicked()
    }
}

/// Section heading with kicker + title + subtitle.
pub fn section(ui: &mut Ui, p: &Palette, kicker_text: &str, title_text: &str, subtitle: &str) {
    ui.add_space(4.0);
    kicker(ui, p, kicker_text);
    title(ui, p, title_text, 21.0);
    if !subtitle.is_empty() {
        ui.label(
            egui::RichText::new(subtitle)
                .font(fonts::medium(13.5))
                .color(p.dim),
        );
    }
    ui.add_space(6.0);
}

/// Labelled row with description on the left and a control on the right.
pub fn setting_row<R>(
    ui: &mut Ui,
    p: &Palette,
    label: &str,
    description: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    let (outer, _) = ui.allocate_exact_size(vec2(width, 0.0), Sense::hover());
    let _ = outer;
    let mut result = None;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .font(fonts::semibold(14.5))
                        .color(p.text),
                );
                if !description.is_empty() {
                    info_button(ui, p, description);
                }
            });
            if !description.is_empty() {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(description)
                            .font(fonts::medium(12.5))
                            .color(p.faint),
                    )
                    .wrap(),
                );
            }
            ui.add_space(6.0);
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            result = Some(add(ui));
        });
    });
    ui.add_space(2.0);
    result.expect("setting row content")
}

pub fn spacer(ui: &mut Ui, h: f32) {
    ui.add_space(h);
}

pub fn gap(ui: &mut Ui, w: f32) {
    ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
}
