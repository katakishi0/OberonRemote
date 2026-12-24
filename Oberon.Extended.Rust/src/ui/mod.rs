//! User interface: theme, widgets and pages.

pub mod anim;
pub mod background;
pub mod command_palette;
pub mod fonts;
pub mod icons;
pub mod modal;
pub mod nav;
pub mod pad;
pub mod pages;
pub mod theme;
pub mod toasts;
pub mod widgets;

use egui::Ui;

use crate::app::App;
use theme::Palette;

/// Standard page scaffold: scrollable content with generous padding.
pub fn page_scroll<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
        .show(ui, |ui| {
            ui.add_space(26.0);
            let content_w = (ui.available_width() - 58.0).clamp(240.0, 1080.0);
            let r = ui
                .horizontal(|ui| {
                    ui.add_space(32.0);
                    ui.vertical(|ui| {
                        ui.set_width(content_w);
                        ui.set_max_width(content_w);
                        add(ui)
                    })
                    .inner
                })
                .inner;
            ui.add_space(30.0);
            r
        })
        .inner
}

/// Page header: kicker + display title on the left, status chips on the right.
pub fn header(ui: &mut Ui, app: &mut App, kicker: &str, title: &str, subtitle: &str) {
    let p = app.palette;
    let width = ui.available_width();
    ui.allocate_ui(egui::vec2(width, 62.0), |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                widgets::kicker(ui, &p, kicker);
                ui.add(egui::Label::new(
                    egui::RichText::new(title)
                        .font(fonts::display(30.0))
                        .color(p.text),
                ));
                if !subtitle.is_empty() {
                    ui.label(
                        egui::RichText::new(subtitle)
                            .font(fonts::medium(13.5))
                            .color(p.dim),
                    );
                }
            });
            if app.page != crate::app::Page::Home {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_chips(app, ui);
                });
            }
        });
    });
    ui.add_space(14.0);
}

pub fn status_chips(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let time = app.time;
    let lang = app.settings.lang;
    let status = app.rt.status.read();
    let virtual_armed = status.virtual_armed;
    let running = app.is_running();
    let clients = app.rt.server.clients.lock().len();
    let pads = app.pads.read().iter().filter(|p| p.connected).count();
    drop(status);
    ui.horizontal(|ui| {
        if running {
            widgets::chip(
                ui,
                &p,
                p.ok,
                lang.pick("Servidor ativo", "Server on"),
                time,
                true,
            );
        } else {
            widgets::chip(
                ui,
                &p,
                p.faint,
                lang.pick("Servidor parado", "Server off"),
                time,
                false,
            );
        }
        let (color, label) = if clients > 0 {
            (
                p.accent,
                if lang == crate::core::settings::Lang::Pt {
                    "Xbox conectado".to_string()
                } else {
                    "Xbox connected".to_string()
                },
            )
        } else {
            (
                p.faint,
                if lang == crate::core::settings::Lang::Pt {
                    "Sem Xbox".to_string()
                } else {
                    "No Xbox".to_string()
                },
            )
        };
        widgets::chip(ui, &p, color, &label, time, clients > 0);
        let ctrl = format!(
            "{} {}",
            pads,
            if lang == crate::core::settings::Lang::Pt {
                "controles"
            } else {
                "pads"
            }
        );
        widgets::chip(
            ui,
            &p,
            if pads > 0 { p.ok } else { p.faint },
            &ctrl,
            time,
            false,
        );
        if virtual_armed {
            widgets::chip(ui, &p, p.warn, "F8", time, true);
        }
    });
}

pub fn muted(ui: &mut Ui, p: &Palette, text: impl Into<String>) -> egui::Response {
    ui.add(egui::Label::new(
        egui::RichText::new(text.into())
            .font(fonts::medium(12.5))
            .color(p.faint),
    ))
}
