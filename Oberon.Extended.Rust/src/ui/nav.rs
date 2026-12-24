//! Left navigation rail with a spring-animated selection pill.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{start_page_index, App, Page};
use crate::ui::anim;
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;

const WIDTH: f32 = 232.0;
const ITEM_H: f32 = 42.0;
const GAP: f32 = 4.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let width = WIDTH;
    let height = ui.max_rect().height();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter().clone();
    let side_fill = if p.light {
        Color32::from_rgba_unmultiplied(255, 255, 255, 170)
    } else {
        Color32::from_rgba_unmultiplied(p.surface.r(), p.surface.g(), p.surface.b(), 170)
    };
    painter.rect_filled(rect, CornerRadius::ZERO, side_fill);
    painter.line_segment(
        [
            pos2(rect.right(), rect.top()),
            pos2(rect.right(), rect.bottom()),
        ],
        Stroke::new(1.0, p.border),
    );

    let pad = 16.0;
    let compact = height < 580.0;
    let very_compact = height < 460.0;
    let brand_height = if compact { 36.0 } else { 44.0 };
    let brand_top = if compact { 10.0 } else { 20.0 };
    // Brand
    let brand = Rect::from_min_size(
        pos2(rect.left() + pad, rect.top() + brand_top),
        vec2(width - pad * 2.0, brand_height),
    );
    if let Some(logo) = app.logo.as_ref() {
        let logo_size = if compact { 32.0 } else { 40.0 };
        let lr = Rect::from_center_size(
            pos2(brand.left() + 20.0, brand.center().y),
            vec2(logo_size, logo_size),
        );
        painter.image(
            logo.id(),
            lr,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let glow = if app.is_running() {
            0.35 + 0.25 * anim::breathe(app.time, 3.0)
        } else {
            0.0
        };
        if glow > 0.0 {
            painter.circle_stroke(lr.center(), 24.0, Stroke::new(1.5, p.accent_alpha(glow)));
            painter.circle_stroke(
                lr.center(),
                27.0 + anim::breathe(app.time, 3.0) * 3.0,
                Stroke::new(1.0, p.accent_alpha(glow * 0.5)),
            );
        }
    }
    painter.text(
        pos2(brand.left() + 52.0, brand.center().y - 8.0),
        Align2::LEFT_CENTER,
        "Oberon",
        fonts::display(20.0),
        p.text,
    );
    painter.text(
        pos2(brand.left() + 52.0, brand.center().y + 11.0),
        Align2::LEFT_CENTER,
        "Extended · Rust",
        fonts::semibold(11.5),
        p.accent,
    );

    let item_h = if very_compact {
        27.0
    } else if compact {
        34.0
    } else {
        ITEM_H
    };
    let item_gap = if very_compact {
        1.0
    } else if compact {
        2.0
    } else {
        GAP
    };
    let items_top = brand.bottom() + if compact { 10.0 } else { 26.0 };
    let page_count = Page::ALL.len() as f32;
    let list_height = item_h * page_count + item_gap * (page_count - 1.0);
    let list_rect = Rect::from_min_size(
        pos2(rect.left() + pad * 0.75, items_top),
        vec2(width - pad * 1.5, list_height),
    );
    let _ = ui.interact(list_rect, ui.scope_id().with("nav-list"), Sense::hover());

    // Spring indicator
    let index = start_page_index(app.page);
    let target = items_top + index * (item_h + item_gap);
    if !app.nav_initialized {
        app.nav_initialized = true;
        app.nav_spring.value = target;
        app.nav_spring.velocity = 0.0;
    }
    if app.settings.reduce_motion {
        app.nav_spring.value = target;
        app.nav_spring.velocity = 0.0;
    } else {
        app.nav_spring.step(target, app.dt, 520.0, 36.0);
    }
    let pill = Rect::from_min_size(
        pos2(list_rect.left(), app.nav_spring.value),
        vec2(list_rect.width(), item_h),
    );
    painter.rect_filled(
        pill,
        CornerRadius::same(12),
        if p.light {
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 28)
        } else {
            p.accent_alpha(0.12)
        },
    );
    painter.rect_stroke(
        pill,
        CornerRadius::same(12),
        Stroke::new(1.0, p.accent_alpha(0.25)),
        StrokeKind::Inside,
    );
    let bar = Rect::from_min_size(
        pos2(
            pill.left() + 1.0,
            pill.top() + if compact { 7.0 } else { 10.0 },
        ),
        vec2(3.0, item_h - if compact { 14.0 } else { 20.0 }),
    );
    painter.rect_filled(bar, CornerRadius::same(2), p.accent);

    let lang = app.settings.lang;
    let mut clicked = None;
    for (i, page) in Page::ALL.iter().enumerate() {
        let item_rect = Rect::from_min_size(
            pos2(list_rect.left(), items_top + i as f32 * (item_h + item_gap)),
            vec2(list_rect.width(), item_h),
        );
        let response = ui.interact(
            item_rect,
            ui.scope_id().with(("nav-item", i)),
            Sense::click(),
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let selected = *page == app.page;
        let hover = if app.settings.reduce_motion {
            if response.hovered() && !selected {
                1.0
            } else {
                0.0
            }
        } else {
            ui.ctx().animate_bool_with_time(
                ui.scope_id().with(("nav-hover", i)),
                response.hovered() && !selected,
                0.15,
            )
        };
        if hover > 0.001 {
            painter.rect_filled(
                item_rect,
                CornerRadius::same(12),
                p.hover_tint().gamma_multiply(hover),
            );
        }
        let color = if selected {
            p.accent
        } else {
            Palette::mix(p.dim, p.text, hover)
        };
        let icon_rect = Rect::from_center_size(
            pos2(item_rect.left() + 22.0, item_rect.center().y),
            vec2(17.0, 17.0),
        );
        draw_icon(&painter, icon_rect, page.icon(), color, 1.6);
        painter.text(
            pos2(item_rect.left() + 40.0, item_rect.center().y),
            Align2::LEFT_CENTER,
            page.label(lang),
            if selected {
                fonts::semibold(14.5)
            } else {
                fonts::medium(14.5)
            },
            color,
        );
        if response.clicked() {
            clicked = Some(*page);
        }
    }
    if let Some(page) = clicked {
        app.set_page(page);
    }

    if app.page != Page::Home {
        // Bottom server card
        let card = Rect::from_min_size(
            pos2(rect.left() + pad * 0.75, rect.bottom() - 154.0),
            vec2(list_rect.width(), 92.0),
        );
        let running = app.is_running();
        painter.rect_filled(
            card,
            CornerRadius::same(14),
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
            card,
            CornerRadius::same(14),
            Stroke::new(1.0, p.border),
            StrokeKind::Inside,
        );
        let dot = pos2(card.left() + 18.0, card.top() + 22.0);
        let color = if running { p.ok } else { p.faint };
        if running {
            let b = anim::breathe(app.time, 2.2);
            painter.circle_filled(
                dot,
                4.0 + b * 5.0,
                Palette::with_alpha(color, 0.3 * (1.0 - b)),
            );
        }
        painter.circle_filled(dot, 4.0, color);
        painter.text(
            pos2(dot.x + 12.0, dot.y),
            Align2::LEFT_CENTER,
            app.t("Servidor", "Server"),
            fonts::semibold(13.5),
            p.text,
        );
        let status = if running {
            format!("{} · {}", app.t("ativo", "running"), app.settings.port)
        } else {
            app.t("parado", "stopped").to_string()
        };
        painter.text(
            pos2(card.left() + 18.0, card.top() + 48.0),
            Align2::LEFT_CENTER,
            status,
            fonts::mono(12.0),
            p.dim,
        );
        let uptime = app.uptime().map(|d| {
            format!(
                "{:02}:{:02}:{:02}",
                d.as_secs() / 3600,
                d.as_secs() / 60 % 60,
                d.as_secs() % 60
            )
        });
        if let Some(u) = uptime {
            painter.text(
                pos2(card.left() + 18.0, card.top() + 70.0),
                Align2::LEFT_CENTER,
                format!("uptime {u}"),
                fonts::mono(11.0),
                p.faint,
            );
        }
        let btn =
            Rect::from_center_size(pos2(card.right() - 26.0, card.center().y), vec2(34.0, 34.0));
        let response = ui.interact(btn, ui.scope_id().with("nav-power"), Sense::click());
        let hover = ui.ctx().animate_bool_with_time(
            ui.scope_id().with("nav-power-h"),
            response.hovered(),
            0.15,
        );
        let fill = if running {
            Palette::mix(p.card_alt, p.danger, 0.12 + hover * 0.15)
        } else {
            Palette::mix(p.card_alt, p.accent, 0.12 + hover * 0.15)
        };
        painter.rect_filled(btn, CornerRadius::same(10), fill);
        draw_icon(
            &painter,
            Rect::from_center_size(btn.center(), vec2(16.0, 16.0)),
            Icon::Power,
            if running { p.danger } else { p.accent },
            1.8,
        );
        if response.clicked() {
            if running {
                app.stop_server();
            } else {
                app.start_server();
            }
        }
        response.on_hover_text(if running {
            app.t("Parar servidor", "Stop server")
        } else {
            app.t("Iniciar servidor", "Start server")
        });
    }

    // Language switch at the very bottom
    let lang_rect = Rect::from_min_size(
        pos2(rect.left() + pad * 0.75, rect.bottom() - 20.0 - 18.0),
        vec2(list_rect.width(), 0.0),
    );
    let _ = lang_rect;
    let bottom_y = rect.bottom() - 34.0;
    let options = ["PT", "EN"];
    let seg = Rect::from_min_size(
        pos2(rect.left() + pad * 0.75, bottom_y - 16.0),
        vec2(96.0, 30.0),
    );
    let mut current = if app.settings.lang == crate::core::settings::Lang::Pt {
        0
    } else {
        1
    };
    let before = current;
    let mut sub = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(seg)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    super::widgets::segmented(
        &mut sub,
        &p,
        ui.scope_id().with("lang-seg"),
        &mut current,
        &options,
        seg.width(),
    );
    if current != before {
        app.set_lang(if current == 0 {
            crate::core::settings::Lang::Pt
        } else {
            crate::core::settings::Lang::En
        });
    }
    painter.text(
        pos2(seg.right() + 12.0, seg.center().y),
        Align2::LEFT_CENTER,
        format!("v{}", crate::core::update::VERSION),
        fonts::mono(11.0),
        p.faint,
    );
}
