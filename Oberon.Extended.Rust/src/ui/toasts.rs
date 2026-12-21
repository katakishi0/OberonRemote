//! Slide-in toast notifications, top-right, with progress bar and hover pause.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Order, Rect, Sense, Stroke, StrokeKind};

use crate::app::{App, ToastKind};
use crate::ui::anim;
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;

const LIFE: f64 = 4.6;
const ENTER: f32 = 0.45;
const EXIT: f32 = 0.28;

pub struct Toast {
    pub kind: ToastKind,
    pub title: String,
    pub body: String,
    pub born: f64,
    pub hover_until: f64,
}

impl Toast {
    pub fn new(kind: ToastKind, title: String, body: String, now: f64) -> Self {
        Self {
            kind,
            title,
            body,
            born: now,
            hover_until: now + LIFE,
        }
    }

    pub fn age(&self, now: f64) -> f64 {
        now - self.born
    }

    pub fn tick(list: &mut Vec<Toast>, now: f64) {
        list.retain(|t| now < t.hover_until + EXIT as f64);
    }
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if app.toasts.is_empty() {
        return;
    }
    let p = app.palette;
    let now = app.time;
    let mut dismiss = None;
    let mut hovers = Vec::new();
    let area = egui::Area::new(Id::unique("toasts"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_TOP, vec2(-20.0, 18.0));
    area.show(ctx, |ui| {
        ui.set_width(340.0);
        ui.spacing_mut().item_spacing.y = 10.0;
        for (i, toast) in app.toasts.iter().enumerate().rev() {
            let age = toast.age(now);
            let (rect, response) = ui.allocate_exact_size(vec2(340.0, 66.0), Sense::click());
            if response.hovered() {
                hovers.push(i);
            }
            if response.clicked() {
                dismiss = Some(i);
                continue;
            }
            let enter = anim::ease_out_back((age as f32 / ENTER).clamp(0.0, 1.0));
            let exit_t = ((now - toast.hover_until) as f32 / EXIT).clamp(0.0, 1.0);
            let exit = anim::ease_in_out_cubic(exit_t);
            let slide = (1.0 - enter) * 60.0 + exit * 80.0;
            let alpha = (age as f32 / 0.18).clamp(0.0, 1.0) * (1.0 - exit);
            let rect = rect.translate(vec2(slide, 0.0));
            let painter = ui.painter();
            let shadow = egui::epaint::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_black_alpha((60.0 * alpha) as u8),
            };
            painter.add(shadow.as_shape(rect, CornerRadius::same(14)));
            let fill = if p.light {
                Color32::from_rgba_unmultiplied(255, 255, 255, (250.0 * alpha) as u8)
            } else {
                Color32::from_rgba_unmultiplied(
                    p.elevated.r(),
                    p.elevated.g(),
                    p.elevated.b(),
                    (245.0 * alpha) as u8,
                )
            };
            painter.rect_filled(rect, CornerRadius::same(14), fill);
            painter.rect_stroke(
                rect,
                CornerRadius::same(14),
                Stroke::new(1.0, p.border.gamma_multiply(alpha)),
                StrokeKind::Inside,
            );
            let accent: Color32 = toast.kind.into();
            let bar =
                Rect::from_min_size(rect.min, vec2(4.0, rect.height())).shrink2(vec2(0.0, 0.0));
            painter.rect_filled(
                Rect::from_min_max(
                    bar.min + vec2(1.0, 10.0),
                    pos2(bar.right(), bar.bottom() - 10.0),
                ),
                CornerRadius::same(2),
                Palette::with_alpha(accent, alpha),
            );
            let icon_center = pos2(rect.left() + 32.0, rect.top() + 28.0);
            painter.circle_filled(icon_center, 13.0, Palette::with_alpha(accent, 0.18 * alpha));
            let icon = match toast.kind {
                ToastKind::Success => Icon::Check,
                ToastKind::Info => Icon::Info,
                ToastKind::Warn => Icon::Warning,
                ToastKind::Error => Icon::Close,
            };
            draw_icon(
                painter,
                Rect::from_center_size(icon_center, vec2(13.0, 13.0)),
                icon,
                Palette::with_alpha(accent, alpha),
                1.8,
            );
            let text_alpha = alpha;
            painter.text(
                pos2(rect.left() + 54.0, rect.top() + 22.0),
                Align2::LEFT_CENTER,
                &toast.title,
                fonts::semibold(14.0),
                Palette::with_alpha(p.text, text_alpha),
            );
            if !toast.body.is_empty() {
                let body = truncate(&toast.body, 46);
                painter.text(
                    pos2(rect.left() + 54.0, rect.top() + 42.0),
                    Align2::LEFT_CENTER,
                    body,
                    fonts::medium(12.5),
                    Palette::with_alpha(p.dim, text_alpha),
                );
            }
            let remaining = ((toast.hover_until - now).max(0.0) / LIFE) as f32;
            let track = Rect::from_min_size(
                pos2(rect.left() + 14.0, rect.bottom() - 5.0),
                vec2(rect.width() - 28.0, 2.0),
            );
            painter.rect_filled(
                track,
                CornerRadius::same(1),
                Palette::with_alpha(p.text, 0.06 * alpha),
            );
            painter.rect_filled(
                Rect::from_min_size(track.min, vec2(track.width() * remaining, 2.0)),
                CornerRadius::same(1),
                Palette::with_alpha(accent, 0.8 * alpha),
            );
        }
    });
    for i in hovers {
        app.toasts[i].hover_until = now + LIFE;
    }
    if let Some(i) = dismiss {
        app.toasts.remove(i);
    }
}

fn truncate(text: &str, max: usize) -> String {
    let clean = text.replace('\n', " ");
    if clean.chars().count() <= max {
        clean
    } else {
        let mut s: String = clean.chars().take(max).collect();
        s.push('…');
        s
    }
}
