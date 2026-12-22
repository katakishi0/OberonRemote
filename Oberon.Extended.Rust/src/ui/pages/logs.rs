//! Logs page: newest first, level colours, fade-in for fresh lines.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Ui,
};

use crate::app::{App, Modal};
use crate::core::LogLevel;
use crate::ui::fonts;
use crate::ui::header;
use crate::ui::icons::Icon;
use crate::ui::theme::Palette;
use crate::ui::widgets::{button_sized, ButtonKind};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let (version, lines) = app.rt.logs.snapshot();
    if app.log_cache.as_ref().map(|(v, _)| *v) != Some(version) {
        app.log_cache = Some((version, lines));
    }
    let lines = app
        .log_cache
        .as_ref()
        .map(|(_, l)| l.clone())
        .unwrap_or_default();
    let time = app.time;
    let title = lang.pick("Registro", "Logs").to_string();
    let subtitle = lang
        .pick(
            "Eventos do servidor, controles e rede.",
            "Server, controller and network events.",
        )
        .to_string();
    crate::ui::page_scroll(ui, |ui| {
        header(ui, app, "Diagnóstico", &title, &subtitle);
        ui.horizontal(|ui| {
            let count = format!("{} {}", lines.len(), lang.pick("linhas", "lines"));
            crate::ui::muted(ui, &p, count);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button_sized(
                    ui,
                    &p,
                    lang.pick("Limpar", "Clear"),
                    Some(Icon::Trash),
                    ButtonKind::Secondary,
                    None,
                    !lines.is_empty(),
                )
                .clicked()
                {
                    app.open_modal(Modal::ClearLogs);
                }
            });
        });
        ui.add_space(10.0);
        let width = ui.available_width();
        if lines.is_empty() {
            crate::ui::widgets::card_show(ui, &p, |ui| {
                ui.set_width((width - 40.0).max(40.0));
                crate::ui::muted(ui, &p, lang.pick("Nenhum evento ainda.", "No events yet."));
            });
            return;
        }
        let row_h = 34.0;
        let (rect, _) = ui.allocate_exact_size(
            vec2(width, row_h * lines.len() as f32 + 24.0),
            Sense::hover(),
        );
        let painter = ui.painter();
        let sh = egui::epaint::Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: if p.light {
                Color32::from_black_alpha(12)
            } else {
                Color32::from_black_alpha(50)
            },
        };
        painter.add(sh.as_shape(rect, CornerRadius::same(crate::ui::theme::RADIUS)));
        painter.rect_filled(
            rect,
            CornerRadius::same(crate::ui::theme::RADIUS),
            Palette::with_alpha(
                p.card,
                if p.light {
                    224.0 / 255.0
                } else {
                    238.0 / 255.0
                },
            ),
        );
        painter.rect_stroke(
            rect,
            CornerRadius::same(crate::ui::theme::RADIUS),
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );
        for (i, line) in lines.iter().enumerate() {
            let y = rect.top() + 12.0 + row_h * i as f32;
            let age = line.at.elapsed().as_secs_f64();
            let alpha = ((age / 0.4) as f32).clamp(0.15, 1.0);
            let (color, tag) = match line.level {
                LogLevel::Info => (p.dim, "INFO"),
                LogLevel::Ok => (p.ok, " OK "),
                LogLevel::Warn => (p.warn, "WARN"),
                LogLevel::Error => (p.danger, "ERR "),
            };
            if i % 2 == 1 {
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(rect.left() + 8.0, y),
                        vec2(rect.width() - 16.0, row_h),
                    ),
                    CornerRadius::same(6),
                    Palette::with_alpha(p.text, 0.02),
                );
            }
            let t = line.at.elapsed().as_secs();
            let stamp = format!("{:>4}s", t);
            painter.text(
                pos2(rect.left() + 18.0, y + row_h * 0.5),
                Align2::LEFT_CENTER,
                stamp,
                fonts::mono(11.5),
                Palette::with_alpha(p.faint, alpha),
            );
            let tag_rect = Rect::from_min_size(pos2(rect.left() + 70.0, y + 7.0), vec2(42.0, 20.0));
            painter.rect_filled(
                tag_rect,
                CornerRadius::same(6),
                Palette::with_alpha(color, 0.12 * alpha),
            );
            painter.text(
                tag_rect.center(),
                Align2::CENTER_CENTER,
                tag,
                fonts::semibold(10.5),
                Palette::with_alpha(color, alpha),
            );
            painter.text(
                pos2(rect.left() + 124.0, y + row_h * 0.5),
                Align2::LEFT_CENTER,
                &line.text,
                fonts::mono(12.0),
                Palette::with_alpha(p.text, alpha),
            );
        }
        let _ = time;
    });
}
