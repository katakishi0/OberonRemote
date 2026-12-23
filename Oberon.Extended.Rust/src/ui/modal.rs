//! Confirm modal with dimming overlay and spring-scale entrance.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Id, Order, Rect, Sense, Stroke, StrokeKind};

use crate::app::{App, Modal};
use crate::ui::anim;
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;
use crate::ui::widgets::{button, ButtonKind};

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(modal) = app.modal.as_ref() else {
        return;
    };
    let p = app.palette;
    let lang = app.settings.lang;
    let (title, text, confirm_label, danger) = match modal {
        Modal::RestoreDefaults => (
            lang.pick("Restaurar padrões?", "Restore defaults?"),
            lang.pick("Todas as preferências salvas, temas, teclas e configurações de rede voltam ao padrão. Esta ação não pode ser desfeita.", "All saved preferences, themes, keys and network settings return to default. This cannot be undone."),
            lang.pick("Restaurar", "Restore"),
            true,
        ),
        Modal::ClearLogs => (
            lang.pick("Limpar registro?", "Clear logs?"),
            lang.pick("Todas as linhas de registro serão apagadas.", "All log lines will be erased."),
            lang.pick("Limpar", "Clear"),
            true,
        ),
        Modal::Cancel => return,
    };
    let t = if app.settings.reduce_motion {
        1.0
    } else {
        ((app.time - app.modal_at) as f32 / 0.25).clamp(0.0, 1.0)
    };

    egui::Area::new(Id::unique("modal-overlay"))
        .order(Order::Foreground)
        .fixed_pos(egui::Pos2::ZERO)
        .interactable(true)
        .show(ctx, |ui| {
            let screen = ctx.content_rect();
            ui.set_min_size(screen.size());
            let (rect, response) = ui.allocate_exact_size(screen.size(), Sense::click());
            let alpha = anim::ease_out_cubic(t) * 0.6;
            ui.painter().rect_filled(
                rect,
                CornerRadius::ZERO,
                Color32::from_black_alpha((alpha * 255.0) as u8),
            );
            if response.clicked() {
                app.modal = None;
            }
            let size = vec2(420.0, 0.0);
            let card_rect = Rect::from_center_size(rect.center(), vec2(size.x, 210.0));
            let scale = 0.92 + anim::ease_out_back(t) * 0.08;
            let card_rect = Rect::from_center_size(card_rect.center(), card_rect.size() * scale);
            let shadow = egui::epaint::Shadow {
                offset: [0, 18],
                blur: 50,
                spread: 0,
                color: Color32::from_black_alpha((140.0 * t) as u8),
            };
            ui.painter()
                .add(shadow.as_shape(card_rect, CornerRadius::same(18)));
            ui.painter()
                .rect_filled(card_rect, CornerRadius::same(18), p.card);
            ui.painter().rect_stroke(
                card_rect,
                CornerRadius::same(18),
                Stroke::new(1.0, p.border_strong),
                StrokeKind::Inside,
            );
            let inner = card_rect.shrink(24.0);
            let painter = ui.painter();
            let accent = if danger { p.danger } else { p.accent };
            painter.circle_filled(
                pos2(inner.left() + 18.0, inner.top() + 18.0),
                18.0,
                Palette::with_alpha(accent, 0.15),
            );
            draw_icon(
                painter,
                Rect::from_center_size(
                    pos2(inner.left() + 18.0, inner.top() + 18.0),
                    vec2(17.0, 17.0),
                ),
                Icon::Warning,
                accent,
                1.8,
            );
            painter.text(
                pos2(inner.left() + 46.0, inner.top() + 18.0),
                Align2::LEFT_CENTER,
                title,
                fonts::heading(19.0),
                p.text,
            );
            let text_rect = Rect::from_min_max(
                pos2(inner.left(), inner.top() + 50.0),
                pos2(inner.right(), inner.bottom() - 56.0),
            );
            painter.text(
                text_rect.left_top(),
                Align2::LEFT_TOP,
                text,
                fonts::medium(13.5),
                p.dim,
            );
            let buttons_y = inner.bottom() - 19.0;
            let confirm = Rect::from_min_size(
                pos2(inner.right() - 140.0, buttons_y - 19.0),
                vec2(140.0, 38.0),
            );
            let cancel = Rect::from_min_size(
                pos2(confirm.left() - 118.0, buttons_y - 19.0),
                vec2(108.0, 38.0),
            );
            let mut confirm_ui = ui.new_child(egui::UiBuilder::new().max_rect(confirm));
            let confirmed = button(
                &mut confirm_ui,
                &p,
                confirm_label,
                None,
                if danger {
                    ButtonKind::Danger
                } else {
                    ButtonKind::Primary
                },
            )
            .clicked();
            let mut cancel_ui = ui.new_child(egui::UiBuilder::new().max_rect(cancel));
            let cancelled = button(
                &mut cancel_ui,
                &p,
                lang.pick("Cancelar", "Cancel"),
                None,
                ButtonKind::Secondary,
            )
            .clicked();
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) || cancelled {
                app.modal = None;
                return;
            }
            if confirmed {
                match app.modal.take() {
                    Some(Modal::RestoreDefaults) => {
                        let lang = app.settings.lang;
                        app.settings = crate::core::settings::Settings {
                            lang,
                            ..Default::default()
                        };
                        app.mark_dirty();
                        let msg = app
                            .t("Preferências restauradas.", "Preferences restored.")
                            .to_string();
                        app.toast(crate::app::ToastKind::Info, msg, "");
                        if !app.is_running() {
                            app.start_server();
                        }
                    }
                    Some(Modal::ClearLogs) => {
                        app.rt.logs.clear();
                    }
                    _ => {}
                }
            }
        });
}
