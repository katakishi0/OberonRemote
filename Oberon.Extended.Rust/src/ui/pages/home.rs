//! Home dashboard: server control, Xbox address, activity and quick steps.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Ui,
};

use crate::app::{family_name, App, Page};
use crate::core::net;
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;
use crate::ui::widgets::{self, button_sized, copy_field, gamepad, ButtonKind};
use crate::ui::{header, page_scroll};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let title = app.t("Início", "Home").to_string();
    let subtitle = app
        .t(
            "Seu PC envia os comandos do controle para o app Oberon no Xbox.",
            "Your PC sends the controller to the Oberon app on Xbox.",
        )
        .to_string();
    page_scroll(ui, |ui| {
        header(ui, app, "Oberon Extended", &title, &subtitle);
        hero(app, ui);
        ui.add_space(16.0);
        let mut open = false;
        let cols = 4;
        let gap = 12.0;
        let cell = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for slot in 0..4 {
                ui.allocate_ui_with_layout(vec2(cell, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(cell);
                    ui.set_max_width(cell);
                    open |= mini_pad_card(app, ui, slot);
                });
            }
        });
        if open {
            app.set_page(Page::Controllers);
        }
        ui.add_space(16.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let total = ui.available_width();
            let left_w = total * 0.62 - 7.0;
            ui.allocate_ui_with_layout(vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left_w);
                quick_steps(app, ui);
                ui.add_space(14.0);
                if app.settings.show_logs_home {
                    log_preview(app, ui);
                }
            });
            let right_w = total - left_w - 14.0;
            ui.allocate_ui_with_layout(vec2(right_w, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(right_w);
                activity(app, ui);
            });
        });
        let _ = p;
    });
}

fn hero(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let running = app.is_running();
    let lang = app.settings.lang;
    let width = ui.available_width();
    widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        let ip = primary_display_ip(app);
        let value = if app.settings.port == crate::core::protocol::DEFAULT_PORT {
            ip
        } else {
            format!("{ip}:{}", app.settings.port)
        };
        ui.horizontal_top(|ui| {
            let left_w = ui.available_width() * 0.39;
            ui.allocate_ui_with_layout(
                vec2(left_w, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(left_w);
                    widgets::kicker(ui, &p, lang.pick("Conexão", "Connection"));
                    let title = if running {
                        lang.pick("Pronto para conectar", "Ready to connect")
                    } else {
                        lang.pick("Ative para começar", "Turn on to get started")
                    };
                    ui.label(
                        egui::RichText::new(title)
                            .font(fonts::heading(23.0))
                            .color(p.text),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new(if running {
                            lang.pick(
                                "No Xbox, abra o Oberon Remote Input e use o endereço ao lado.",
                                "On Xbox, open Oberon Remote Input and use the address beside this message.",
                            )
                        } else {
                            lang.pick(
                                "Ative a conexão para aceitar o Xbox.",
                                "Turn on the connection to accept your Xbox.",
                            )
                        })
                        .font(fonts::medium(13.0))
                        .color(p.dim),
                    );
                    if !running {
                        ui.add_space(12.0);
                        if button_sized(
                            ui,
                            &p,
                            lang.pick("Ativar conexão", "Turn on connection"),
                            Some(Icon::Power),
                            ButtonKind::Primary,
                            Some(190.0),
                            true,
                        )
                        .clicked()
                        {
                            app.start_server();
                        }
                    }
                },
            );
            ui.add_space(18.0);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(lang.pick(
                            "Endereço para digitar no Xbox",
                            "Address to enter on Xbox",
                        ))
                        .font(fonts::semibold(13.0))
                        .color(p.dim),
                    );
                    ui.add_space(7.0);
                    let copied = app
                        .copied
                        .as_ref()
                        .is_some_and(|(v, at)| *v == value && app.time - at < 2.0);
                    if copy_field(ui, &p, &value, copied) {
                        ui.ctx().copy_text(value.clone());
                        app.copied = Some((value.clone(), app.time));
                        let msg = app.t("Endereço copiado", "Address copied").to_string();
                        app.toast(crate::app::ToastKind::Info, msg, value.clone());
                    }
                    ui.add_space(5.0);
                    ui.label(
                        egui::RichText::new(lang.pick(
                            "Clique no endereço para copiar.",
                            "Click the address to copy it.",
                        ))
                        .font(fonts::medium(11.5))
                        .color(p.faint),
                    );
                },
            );
        });

        if let Some(err) = app.server_error.clone() {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                draw_icon(
                    ui.painter(),
                    Rect::from_center_size(
                        ui.cursor().left_center() + vec2(8.0, 0.0),
                        vec2(14.0, 14.0),
                    ),
                    Icon::Warning,
                    p.danger,
                    1.6,
                );
                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new(err)
                        .font(fonts::medium(12.5))
                        .color(p.danger),
                );
            });
        }

        ui.add_space(10.0);
        egui::CollapsingHeader::new(lang.pick("Avançado", "Advanced"))
            .id_salt("home-advanced")
            .default_open(
                app.preview
                    .as_ref()
                    .is_some_and(|preview| preview.home_advanced),
            )
            .show(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.pick("Estado do servidor", "Server status"))
                            .font(fonts::medium(12.5))
                            .color(p.dim),
                    );
                    ui.label(
                        egui::RichText::new(if running {
                            lang.pick("Ativo", "Running")
                        } else {
                            lang.pick("Parado", "Stopped")
                        })
                        .font(fonts::semibold(12.5))
                        .color(if running { p.ok } else { p.faint }),
                    );
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.pick("Porta", "Port"))
                            .font(fonts::medium(12.5))
                            .color(p.faint),
                    );
                    let mut port = app.settings.port as i32;
                    let resp = ui.add(
                        egui::DragValue::new(&mut port)
                            .range(1..=65535)
                            .speed(1)
                            .custom_formatter(|n, _| format!("{}", n as u16)),
                    );
                    if resp.changed() {
                        app.settings.port = port as u16;
                        app.mark_dirty();
                        if app.is_running() {
                            app.stop_server();
                            app.start_server();
                        }
                    }
                    ui.add_space(12.0);
                    bind_ip_picker(app, ui);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button_sized(
                        ui,
                        &p,
                        if running {
                            lang.pick("Parar servidor", "Stop server")
                        } else {
                            lang.pick("Iniciar servidor", "Start server")
                        },
                        Some(Icon::Power),
                        if running {
                            ButtonKind::Danger
                        } else {
                            ButtonKind::Primary
                        },
                        Some(184.0),
                        true,
                    )
                    .clicked()
                    {
                        if running {
                            app.stop_server();
                        } else {
                            app.start_server();
                        }
                    }
                    let paused = app.rt.server.paused();
                    if button_sized(
                        ui,
                        &p,
                        if paused {
                            lang.pick("Retomar", "Resume")
                        } else {
                            lang.pick("Pausar", "Pause")
                        },
                        Some(if paused { Icon::Play } else { Icon::Pause }),
                        ButtonKind::Secondary,
                        Some(110.0),
                        running,
                    )
                    .clicked()
                    {
                        app.rt.server.set_paused(!paused);
                    }
                });
            });
    });
}

pub fn primary_display_ip(app: &App) -> String {
    if let Some(ip) = app
        .preview
        .as_ref()
        .and_then(|preview| preview.address_override)
    {
        return ip.to_string();
    }
    let bind = app.settings.bind_ip.trim();
    if !bind.is_empty() && bind != "0.0.0.0" {
        return bind.to_string();
    }
    if let Some(ip) = app.local_ips.first() {
        ip.to_string()
    } else {
        net::primary_ipv4().to_string()
    }
}

pub fn bind_ip_picker(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let current = app.settings.bind_ip.clone();
    let label = if current == "0.0.0.0" {
        lang.pick("Todas as redes", "All networks").to_string()
    } else {
        current.clone()
    };
    let id = ui.scope_id().with("bind-ip");
    let (rect, resp) = ui.allocate_exact_size(vec2(190.0, 30.0), Sense::click());
    let hover = ui
        .ctx()
        .animate_bool_with_time(id.with("h"), resp.hovered(), 0.15);
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(9),
        Palette::mix(p.card_alt, p.elevated, hover),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );
    painter.text(
        pos2(rect.left() + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{}: {label}", lang.pick("Escutar em", "Listen on")),
        fonts::medium(12.5),
        p.dim,
    );
    draw_icon(
        painter,
        Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(12.0, 12.0)),
        Icon::ChevronDown,
        p.faint,
        1.5,
    );
    let response = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut choices: Vec<String> = vec!["0.0.0.0".into()];
    choices.extend(app.local_ips.iter().map(|ip| ip.to_string()));
    choices.push("127.0.0.1".into());
    let mut selected = None;
    egui::Popup::menu(&response).width(190.0).show(|ui| {
        for choice in choices {
            let text = if choice == "0.0.0.0" {
                lang.pick("0.0.0.0 · Todas", "0.0.0.0 · All").to_string()
            } else {
                choice.clone()
            };
            if ui
                .selectable_label(
                    choice == current,
                    egui::RichText::new(text).font(fonts::mono(12.5)),
                )
                .clicked()
            {
                selected = Some(choice.clone());
                ui.close();
            }
        }
    });
    if let Some(choice) = selected {
        app.settings.bind_ip = choice;
        app.mark_dirty();
        if app.is_running() {
            app.stop_server();
            app.start_server();
        }
    }
}

fn quick_steps(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let running = app.is_running();
    let pads = app.pads.read().iter().filter(|p| p.connected).count();
    let clients = app.rt.server.clients.lock().len();
    widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        ui.horizontal(|ui| {
            widgets::kicker(ui, &p, lang.pick("Comece aqui", "Get started"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button_sized(
                    ui,
                    &p,
                    lang.pick("Guia completo", "Full guide"),
                    None,
                    ButtonKind::Ghost,
                    None,
                    true,
                )
                .clicked()
                {
                    app.set_page(Page::Help);
                }
            });
        });
        widgets::title(
            ui,
            &p,
            lang.pick("Três passos para jogar", "Three steps to play"),
            20.0,
        );
        ui.add_space(8.0);
        let steps = [
            (
                running,
                lang.pick("Endereço do PC", "PC address"),
                lang.pick(
                    "Use o endereço acima no app Oberon Remote Input do Xbox.",
                    "Enter the address above in Oberon Remote Input on Xbox.",
                ),
            ),
            (
                pads > 0,
                lang.pick("Controle conectado", "Controller connected"),
                lang.pick(
                    "Conecte o controle por USB ou Bluetooth.",
                    "Connect your controller via USB or Bluetooth.",
                ),
            ),
            (
                clients > 0,
                lang.pick("Xbox conectado", "Xbox connected"),
                lang.pick(
                    "Abra o Oberon no Xbox, digite o endereço e conecte.",
                    "Open Oberon on your Xbox, type the address and connect.",
                ),
            ),
        ];
        for (i, (done, label, text)) in steps.iter().enumerate() {
            step_row(app, ui, i, *done, label, text);
        }
    });
}

fn step_row(app: &App, ui: &mut Ui, index: usize, done: bool, label: &str, text: &str) {
    let p = app.palette;
    let id = ui.scope_id().with(("step", index));
    let t = ui.ctx().animate_bool_with_time(id, done, 0.35);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
    let painter = ui.painter();
    let circle = pos2(rect.left() + 16.0, rect.center().y);
    painter.circle_filled(circle, 14.0, Palette::mix(p.card_alt, p.accent, t * 0.9));
    painter.circle_stroke(
        circle,
        14.0,
        Stroke::new(1.5, Palette::mix(p.border_strong, p.accent, t)),
    );
    if t > 0.5 {
        draw_icon(
            painter,
            Rect::from_center_size(circle, vec2(13.0, 13.0)),
            Icon::Check,
            if p.light { Color32::WHITE } else { p.bg },
            2.2,
        );
    } else {
        painter.text(
            circle,
            Align2::CENTER_CENTER,
            format!("{}", index + 1),
            fonts::semibold(13.0),
            p.dim,
        );
    }
    painter.text(
        pos2(rect.left() + 42.0, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        label,
        fonts::semibold(14.0),
        p.text,
    );
    painter.text(
        pos2(rect.left() + 42.0, rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        text,
        fonts::medium(12.5),
        p.faint,
    );
    painter.text(
        pos2(rect.right(), rect.center().y),
        Align2::RIGHT_CENTER,
        if done { app.t("pronto", "ready") } else { "" },
        fonts::semibold(11.5),
        p.ok,
    );
}

fn activity(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let connected = !app.rt.server.clients.lock().is_empty();
    let addr = app
        .rt
        .server
        .clients
        .lock()
        .first()
        .map(|c| c.addr.clone())
        .unwrap_or_default();
    let since = app
        .connected_since
        .map(|t| t.elapsed().as_secs())
        .unwrap_or(0);
    let rps = app.rate.rps;
    let total = app.rate.display_total as u64;
    let history = app.rate.history.clone();
    let time = app.time;
    let accent = p.accent;
    let text = p.text;
    let dim = p.dim;
    let faint = p.faint;
    let card_fill = Palette::with_alpha(p.card, p.surface_alpha);
    let border = p.border;
    let ok = p.ok;
    let shadow = if p.light {
        Color32::from_black_alpha(14)
    } else {
        Color32::from_black_alpha(50)
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 0.0), Sense::hover());
    let _ = rect;
    // Pre-allocate the card rect by drawing with a painter.
    let h = 388.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let painter = ui.painter();
    let sh = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: shadow,
    };
    painter.add(sh.as_shape(rect, CornerRadius::same(crate::ui::theme::RADIUS)));
    painter.rect_filled(
        rect,
        CornerRadius::same(crate::ui::theme::RADIUS),
        card_fill,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(crate::ui::theme::RADIUS),
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(20.0);
    painter.text(
        inner.left_top() + vec2(0.0, 7.0),
        Align2::LEFT_CENTER,
        lang.pick("LINK DO XBOX", "XBOX LINK"),
        fonts::semibold(11.0),
        accent,
    );
    // Rings
    let center = pos2(inner.center().x, inner.top() + 118.0);
    if connected {
        for k in 0..3 {
            let phase = ((time * 0.55 + k as f64 / 3.0) % 1.0) as f32;
            let r = 30.0 + phase * 62.0;
            let a = (1.0 - phase).powf(1.6) * 0.5;
            painter.circle_stroke(center, r, Stroke::new(2.0, Palette::with_alpha(accent, a)));
        }
    }
    painter.circle_filled(
        center,
        40.0,
        Palette::mix(card_fill, accent, if connected { 0.22 } else { 0.04 }),
    );
    painter.circle_stroke(
        center,
        40.0,
        Stroke::new(
            1.5,
            Palette::with_alpha(accent, if connected { 0.8 } else { 0.2 }),
        ),
    );
    draw_icon(
        painter,
        Rect::from_center_size(center, vec2(30.0, 30.0)),
        Icon::Gamepad,
        if connected { accent } else { faint },
        1.8,
    );
    let title = if connected {
        lang.pick("Xbox conectado", "Xbox connected")
    } else {
        lang.pick("Aguardando conexão", "Waiting for connection")
    };
    painter.text(
        pos2(inner.center().x, center.y + 66.0),
        Align2::CENTER_CENTER,
        title,
        fonts::heading(17.0),
        text,
    );
    let sub = if connected {
        format!("{addr} · {since}s")
    } else {
        lang.pick("Abra o Oberon no Xbox", "Open Oberon on your Xbox")
            .to_string()
    };
    painter.text(
        pos2(inner.center().x, center.y + 88.0),
        Align2::CENTER_CENTER,
        sub,
        fonts::mono(12.0),
        dim,
    );
    // Stats row
    let stats_y = center.y + 124.0;
    let col_w = inner.width() / 3.0;
    for (i, (value, label)) in [
        (format!("{rps:.0}"), lang.pick("pedidos/s", "requests/s")),
        (format!("{total}"), lang.pick("pacotes", "packets")),
        (
            app.rt.server.responses().to_string(),
            lang.pick("respostas", "replies"),
        ),
    ]
    .iter()
    .enumerate()
    {
        let cx = inner.left() + col_w * (i as f32 + 0.5);
        painter.text(
            pos2(cx, stats_y),
            Align2::CENTER_CENTER,
            value,
            fonts::mono_bold(18.0),
            text,
        );
        painter.text(
            pos2(cx, stats_y + 20.0),
            Align2::CENTER_CENTER,
            *label,
            fonts::medium(11.5),
            faint,
        );
    }
    let spark = Rect::from_min_max(
        pos2(inner.left(), stats_y + 54.0),
        pos2(inner.right(), inner.bottom() - 6.0),
    );
    painter.text(
        spark.left_top() - vec2(0.0, 14.0),
        Align2::LEFT_CENTER,
        lang.pick("ATIVIDADE", "ACTIVITY"),
        fonts::semibold(10.5),
        faint,
    );
    super::sparkline(
        painter,
        spark,
        &history,
        250.0_f32.max(history.iter().cloned().fold(0.0, f32::max) * 1.15),
        if connected {
            accent
        } else {
            Palette::with_alpha(accent, 0.35)
        },
    );
    let _ = ok;
}

fn log_preview(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let width = ui.available_width();
    let (_, lines) = app.rt.logs.snapshot();
    widgets::card_show(ui, &p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        ui.horizontal(|ui| {
            widgets::kicker(ui, &p, app.t("Registro", "Log"));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button_sized(
                    ui,
                    &p,
                    app.t("Ver tudo", "See all"),
                    None,
                    ButtonKind::Ghost,
                    None,
                    true,
                )
                .clicked()
                {
                    app.set_page(Page::Logs);
                }
            });
        });
        for line in lines.iter().take(6) {
            let color = match line.level {
                crate::core::LogLevel::Info => p.dim,
                crate::core::LogLevel::Ok => p.ok,
                crate::core::LogLevel::Warn => p.warn,
                crate::core::LogLevel::Error => p.danger,
            };
            let ago = line.at.elapsed().as_secs();
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(
                    egui::RichText::new(format!("{ago:>3}s"))
                        .font(fonts::mono(11.0))
                        .color(p.faint),
                ));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&line.text)
                            .font(fonts::mono(12.0))
                            .color(color),
                    )
                    .truncate(),
                );
            });
        }
        ui.add_space(4.0);
    });
}

pub fn mini_pad_card(app: &App, ui: &mut Ui, slot: usize) -> bool {
    let p = app.palette;
    let views = app.pads.read().clone();
    let view = &views[slot];
    let lang = app.settings.lang;
    let visual = app.pad_visual(slot, view.family, view.rumble);
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 178.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let id = resp.id;
    let hover = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.18);
    let painter = ui.painter();
    let lift = -2.0 * hover;
    let rect = rect.translate(vec2(0.0, lift));
    let fill = Palette::mix(
        Palette::with_alpha(p.card, p.surface_alpha),
        Palette::with_alpha(p.elevated, (p.surface_alpha + 0.05).min(0.80)),
        hover,
    );
    let sh = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 24,
        spread: 0,
        color: if p.light {
            Color32::from_black_alpha(12)
        } else {
            Color32::from_black_alpha(40 + (hover * 20.0) as u8)
        },
    };
    painter.add(sh.as_shape(rect, CornerRadius::same(16)));
    painter.rect_filled(rect, CornerRadius::same(16), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(16),
        Stroke::new(1.0, Palette::mix(p.border, p.accent, hover * 0.5)),
        StrokeKind::Inside,
    );
    painter.text(
        rect.left_top() + vec2(16.0, 18.0),
        Align2::LEFT_CENTER,
        format!("SLOT {}", slot + 1),
        fonts::semibold(10.5),
        p.faint,
    );
    let name = if view.connected {
        view.name.clone()
    } else {
        lang.pick("Livre", "Empty").to_string()
    };
    painter.text(
        rect.left_top() + vec2(16.0, 38.0),
        Align2::LEFT_CENTER,
        truncate(&name, 22),
        fonts::semibold(13.5),
        if view.connected { p.text } else { p.faint },
    );
    if view.connected {
        painter.text(
            rect.left_top() + vec2(16.0, 55.0),
            Align2::LEFT_CENTER,
            format!("{} · {}", family_name(view.family), view.power),
            fonts::medium(11.0),
            p.dim,
        );
    }
    let pad_rect = Rect::from_min_max(
        pos2(rect.left() + 10.0, rect.top() + 66.0),
        pos2(rect.right() - 10.0, rect.bottom() - 8.0),
    );
    gamepad(painter, pad_rect, &visual, &p, app.time);
    resp.clicked()
}

pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut s: String = text.chars().take(max.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}
