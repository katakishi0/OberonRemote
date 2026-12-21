//! Experimental: opt-in virtual keyboard/mouse pad, key bindings and XInput backend.

use egui::{pos2, vec2, Align, Align2, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Ui};

use crate::app::{App, ToastKind};
use crate::core::virtual_pad::{is_assignable, key_name, vk_from_key_name, ACTIONS, VK_F8};
use crate::core::XboxMode;
use crate::ui::anim;
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;
use crate::ui::widgets::{button_sized, keycap, segmented, toggle, ButtonKind};
use crate::ui::{header, page_scroll};

pub fn show(app: &mut App, ui: &mut Ui) {
    #[allow(unused_variables)]
    let p = app.palette;
    let lang = app.settings.lang;
    let title = lang.pick("Experimental", "Experimental").to_string();
    let subtitle = lang
        .pick(
            "Recursos opcionais que alteram como o app funciona.",
            "Optional features that change how the app behaves.",
        )
        .to_string();
    capture_binding(app, ui);
    page_scroll(ui, |ui| {
        header(ui, app, "Recursos avançados", &title, &subtitle);
        banner(app, ui);
        ui.add_space(14.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let total = ui.available_width();
            let left = total * 0.42 - 7.0;
            ui.allocate_ui_with_layout(vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left);
                ui.set_max_width(left);
                virtual_card(app, ui);
                ui.add_space(14.0);
                backend_card(app, ui);
            });
            let right = total - left - 14.0;
            ui.allocate_ui_with_layout(vec2(right, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(right);
                ui.set_max_width(right);
                keys_card(app, ui);
            });
        });
    });
}

fn banner(app: &App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 64.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(14),
        Palette::with_alpha(p.warn, 0.09),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, Palette::with_alpha(p.warn, 0.35)),
        StrokeKind::Inside,
    );
    painter.circle_filled(
        pos2(rect.left() + 30.0, rect.center().y),
        15.0,
        Palette::with_alpha(p.warn, 0.16),
    );
    draw_icon(
        painter,
        Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(15.0, 15.0)),
        Icon::Warning,
        p.warn,
        1.7,
    );
    painter.text(
        pos2(rect.left() + 56.0, rect.center().y - 10.0),
        Align2::LEFT_CENTER,
        lang.pick("Use com cuidado", "Use with care"),
        fonts::semibold(14.0),
        p.warn,
    );
    painter.text(pos2(rect.left() + 56.0, rect.center().y + 10.0), Align2::LEFT_CENTER, lang.pick("O teclado virtual envia teclas do PC para a Xbox enquanto armado. Desligue antes de digitar.", "The virtual pad sends PC keys to the Xbox while armed. Turn it off before typing."), fonts::medium(12.5), p.dim);
}

fn virtual_card(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let status = app.rt.status.read().clone();
    let width = ui.available_width();
    let armed = status.virtual_armed;
    let time = app.time;
    let mut dirty = false;
    let mut enabled = app.settings.virtual_enabled;
    let mut mouse = app.settings.mouse_aim;
    let windows = cfg!(windows);
    crate::ui::widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        crate::ui::widgets::kicker(ui, &p, lang.pick("Experimental", "Experimental"));
        crate::ui::widgets::title(
            ui,
            &p,
            lang.pick("Teclado e mouse virtuais", "Virtual keyboard & mouse"),
            19.0,
        );
        ui.label(
            egui::RichText::new(lang.pick(
                "Um controle extra gerado pelo teclado do PC, sem drivers.",
                "An extra controller generated from the PC keyboard, no drivers.",
            ))
            .font(fonts::medium(12.5))
            .color(p.dim),
        );
        ui.add_space(12.0);
        if toggle(ui, &p, ui.scope_id().with("virtual-toggle"), &mut enabled).changed() {
            dirty = true;
        }
        ui.add(
            egui::Label::new(
                egui::RichText::new(lang.pick("  Ativar controle virtual", "  Enable virtual pad"))
                    .font(fonts::semibold(14.0))
                    .color(p.text),
            )
            .sense(Sense::click()),
        );
        if !windows {
            crate::ui::muted(
                ui,
                &p,
                lang.pick(
                    "Disponível apenas no Windows; você ainda pode editar as teclas.",
                    "Windows only; you can still edit the keys.",
                ),
            );
        }
        ui.add_space(12.0);
        // Arm status panel
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
        let painter = ui.painter();
        let color = if armed {
            p.ok
        } else if enabled {
            p.warn
        } else {
            p.faint
        };
        painter.rect_filled(
            rect,
            CornerRadius::same(14),
            Palette::with_alpha(color, 0.08),
        );
        painter.rect_stroke(
            rect,
            CornerRadius::same(14),
            Stroke::new(1.0, Palette::with_alpha(color, 0.3)),
            StrokeKind::Inside,
        );
        if armed {
            let b = anim::breathe(time, 1.6);
            painter.circle_filled(
                pos2(rect.left() + 26.0, rect.center().y),
                6.0 + b * 9.0,
                Palette::with_alpha(color, 0.25 * (1.0 - b)),
            );
        }
        painter.circle_filled(pos2(rect.left() + 26.0, rect.center().y), 6.0, color);
        let label = if armed {
            lang.pick(
                "Armado — teclado controlando a Xbox",
                "Armed — keyboard controls the Xbox",
            )
        } else if enabled {
            lang.pick("Desarmado — pronto para armar", "Disarmed — ready to arm")
        } else {
            lang.pick("Desativado", "Disabled")
        };
        painter.text(
            pos2(rect.left() + 44.0, rect.center().y - 10.0),
            Align2::LEFT_CENTER,
            label,
            fonts::semibold(13.5),
            if armed || enabled { p.text } else { p.faint },
        );
        painter.text(
            pos2(rect.left() + 44.0, rect.center().y + 10.0),
            Align2::LEFT_CENTER,
            lang.pick("Pressione F8 para armar/desarmar", "Press F8 to arm/disarm"),
            fonts::medium(12.0),
            p.dim,
        );
        let key_rect =
            Rect::from_center_size(pos2(rect.right() - 34.0, rect.center().y), vec2(46.0, 34.0));
        let glow = if armed {
            0.5 + anim::breathe(time, 1.2) * 0.5
        } else {
            0.0
        };
        if glow > 0.0 {
            painter.rect_filled(
                key_rect.expand(5.0 + glow * 3.0),
                CornerRadius::same(10),
                Palette::with_alpha(p.accent, 0.15 * glow),
            );
        }
        painter.rect_filled(
            key_rect.translate(vec2(0.0, 3.0)),
            CornerRadius::same(8),
            p.border,
        );
        painter.rect_filled(
            key_rect,
            CornerRadius::same(8),
            Palette::mix(p.elevated, p.accent, glow * 0.35),
        );
        painter.rect_stroke(
            key_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, Palette::mix(p.border_strong, p.accent, glow)),
            StrokeKind::Inside,
        );
        painter.text(
            key_rect.center(),
            Align2::CENTER_CENTER,
            "F8",
            fonts::mono_bold(14.0),
            if armed { p.accent } else { p.text },
        );
        ui.add_space(8.0);
        if toggle(ui, &p, ui.scope_id().with("mouse-toggle"), &mut mouse).changed() {
            dirty = true;
        }
        ui.label(
            egui::RichText::new(lang.pick(
                "  Analógico direito pelo mouse (mira)",
                "  Right stick from mouse (aim)",
            ))
            .font(fonts::semibold(13.5))
            .color(p.text),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if button_sized(
                ui,
                &p,
                lang.pick("Desarmar agora", "Disarm now"),
                None,
                ButtonKind::Secondary,
                None,
                armed,
            )
            .clicked()
            {
                app.settings.virtual_enabled = false;
                app.rt
                    .virtual_enabled
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let msg = app
                    .t("Controle virtual desativado", "Virtual pad disabled")
                    .to_string();
                app.toast(ToastKind::Warn, msg, "");
                app.mark_dirty();
            }
        });
    });
    if dirty {
        app.settings.virtual_enabled = enabled;
        app.settings.mouse_aim = mouse;
        app.mark_dirty();
    }
}

fn backend_card(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let status = app.rt.status.read().clone();
    let mut mode = match app.settings.xbox_mode {
        XboxMode::Auto => 0,
        XboxMode::PreferXInput => 1,
        XboxMode::SdlOnly => 2,
    };
    let before = mode;
    let windows = cfg!(windows);
    crate::ui::widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        crate::ui::widgets::kicker(ui, &p, lang.pick("Entrada", "Input"));
        crate::ui::widgets::title(
            ui,
            &p,
            lang.pick("Driver do controle Xbox", "Xbox controller driver"),
            19.0,
        );
        ui.label(
            egui::RichText::new(lang.pick(
                "Alguns controles Xbox funcionam melhor pelo XInput nativo.",
                "Some Xbox controllers work better through native XInput.",
            ))
            .font(fonts::medium(12.5))
            .color(p.dim),
        );
        ui.add_space(12.0);
        let labels = [
            lang.pick("Automático", "Auto"),
            lang.pick("Preferir XInput", "Prefer XInput"),
            lang.pick("Somente gilrs", "gilrs only"),
        ];
        segmented(
            ui,
            &p,
            ui.scope_id().with("xbox-mode"),
            &mut mode,
            &labels,
            ui.available_width().min(360.0),
        );
        ui.add_space(10.0);
        let detected: Vec<String> = status
            .xinput_available
            .iter()
            .enumerate()
            .filter(|(_, v)| **v)
            .map(|(i, _)| (i + 1).to_string())
            .collect();
        let diag = format!(
            "{}\nXInput: {} · {}",
            if status.running {
                "Captura ativa"
            } else {
                "Captura parada"
            },
            if windows {
                status.xinput_driver.clone()
            } else {
                "indisponível".to_string()
            },
            if detected.is_empty() {
                lang.pick("nenhum controle XInput", "no XInput pad")
                    .to_string()
            } else {
                detected.join(", ")
            },
        );
        ui.add(egui::Label::new(
            egui::RichText::new(diag)
                .font(fonts::mono(11.5))
                .color(p.faint),
        ));
        if let Some(err) = &status.gilrs_error {
            ui.add(egui::Label::new(
                egui::RichText::new(err)
                    .font(fonts::mono(11.5))
                    .color(p.warn),
            ));
        }
    });
    if mode != before {
        app.settings.xbox_mode = match mode {
            1 => XboxMode::PreferXInput,
            2 => XboxMode::SdlOnly,
            _ => XboxMode::Auto,
        };
        app.mark_dirty();
    }
}

fn capture_binding(app: &mut App, ui: &mut Ui) {
    let Some(action) = app.rebinding else { return };
    let pressed = ui.ctx().input(|i| {
        i.events.iter().find_map(|e| match e {
            egui::Event::Key {
                key, pressed: true, ..
            } => Some(*key),
            _ => None,
        })
    });
    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        app.rebinding = None;
        return;
    }
    if let Some(key) = pressed {
        if let Some(vk) = vk_from_key_name(key.name()) {
            if is_assignable(vk) {
                app.settings.keymap.set(action, vk);
                app.mark_dirty();
                app.rebinding = None;
            } else {
                let msg = app
                    .t(
                        "Tecla reservada (F8, Windows ou Alt)",
                        "Reserved key (F8, Windows or Alt)",
                    )
                    .to_string();
                app.toast(ToastKind::Warn, msg, key_name(vk));
            }
        }
    }
}

fn keys_card(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let time = app.time;
    let rebinding = app.rebinding;
    let keymap = app.settings.keymap.clone();
    let mut new_binding: Option<&'static str> = None;
    let mut reset = false;
    crate::ui::widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                crate::ui::widgets::kicker(ui, &p, lang.pick("Mapeamento", "Mapping"));
                crate::ui::widgets::title(
                    ui,
                    &p,
                    lang.pick("Teclas do controle virtual", "Virtual pad keys"),
                    19.0,
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button_sized(
                    ui,
                    &p,
                    lang.pick("Restaurar", "Reset"),
                    Some(Icon::Refresh),
                    ButtonKind::Secondary,
                    None,
                    true,
                )
                .clicked()
                {
                    reset = true;
                }
            });
        });
        ui.label(
            egui::RichText::new(lang.pick(
                "Clique numa tecla e pressione a nova. Esc cancela.",
                "Click a key and press the new one. Esc cancels.",
            ))
            .font(fonts::medium(12.5))
            .color(p.dim),
        );
        ui.add_space(8.0);
        let cols = 2;
        let gap = 6.0;
        let rows = ACTIONS.len().div_ceil(cols);
        let cell_w = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        for r in 0..rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for c in 0..cols {
                    let index = r * cols + c;
                    let Some(action) = ACTIONS.get(index) else {
                        continue;
                    };
                    let listening = rebinding == Some(action.id);
                    let label = lang.pick(action.pt, action.en);
                    let id = ui.scope_id().with(("bind-row", action.id));
                    let (rect, resp) = ui.allocate_exact_size(vec2(cell_w, 38.0), Sense::click());
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let hover = ui
                        .ctx()
                        .animate_bool_with_time(id.with("h"), resp.hovered(), 0.12);
                    let pulse = if listening {
                        0.5 + anim::breathe(time, 1.0) * 0.5
                    } else {
                        0.0
                    };
                    let painter = ui.painter();
                    let fill = if listening {
                        Palette::with_alpha(p.accent, 0.08 + pulse * 0.08)
                    } else {
                        Palette::mix(p.card_alt, p.elevated, hover)
                    };
                    painter.rect_filled(rect, CornerRadius::same(10), fill);
                    painter.rect_stroke(
                        rect,
                        CornerRadius::same(10),
                        Stroke::new(
                            1.0,
                            if listening {
                                Palette::with_alpha(p.accent, 0.3 + pulse * 0.5)
                            } else {
                                p.border
                            },
                        ),
                        StrokeKind::Inside,
                    );
                    let text = if listening {
                        lang.pick("Pressione uma tecla…", "Press a key…")
                    } else {
                        label
                    };
                    painter.text(
                        pos2(rect.left() + 12.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        text,
                        fonts::medium(13.0),
                        if listening { p.accent } else { p.dim },
                    );
                    let vk = keymap.get(action.id);
                    let cap = Rect::from_min_size(
                        pos2(rect.right() - 92.0, rect.center().y - 12.0),
                        vec2(80.0, 24.0),
                    );
                    let mut sub = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(cap)
                            .layout(Layout::right_to_left(Align::Center)),
                    );
                    keycap(&mut sub, &p, &key_name(vk));
                    if resp.clicked() {
                        new_binding = Some(action.id);
                    }
                }
            });
        }
    });
    if let Some(id) = new_binding {
        app.rebinding = Some(id);
    }
    if reset {
        app.settings.keymap = crate::core::settings::KeyMap::default();
        app.mark_dirty();
        let msg = app
            .t("Mapeamento restaurado", "Key mapping restored")
            .to_string();
        app.toast(ToastKind::Info, msg, "");
    }
    let _ = VK_F8;
}
