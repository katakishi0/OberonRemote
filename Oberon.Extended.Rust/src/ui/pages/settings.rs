//! Settings: appearance, controller tuning, rapid-fire, network and dashboard.

use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Ui,
};

use crate::app::{App, Modal};
use crate::core::settings::{BackgroundStyle, Lang, ThemeId};
use crate::ui::fonts;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::{palette, Palette, ACCENTS};
use crate::ui::widgets::{
    button_sized, segmented, setting_row, slider, toggle, ButtonKind, SliderSpec,
};
use crate::ui::{header, page_scroll};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let title = lang.pick("Configurações", "Settings").to_string();
    let subtitle = lang
        .pick(
            "Personalize aparência e controles.",
            "Customize appearance and controller behavior.",
        )
        .to_string();
    page_scroll(ui, |ui| {
        header(ui, app, "Preferências", &title, &subtitle);
        appearance(app, ui);
        ui.add_space(14.0);
        background_customization(app, ui);
        ui.add_space(14.0);
        visual_customization(app, ui);
        ui.add_space(14.0);
        controller(app, ui);
        ui.add_space(14.0);
        turbo(app, ui);
        ui.add_space(14.0);
        update_preferences(app, ui);
        ui.add_space(14.0);
        window_behavior(app, ui);
        ui.add_space(14.0);
        dashboard(app, ui);
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            if button_sized(
                ui,
                &p,
                lang.pick("Restaurar configurações padrão", "Restore default settings"),
                Some(Icon::Refresh),
                ButtonKind::Danger,
                None,
                true,
            )
            .clicked()
            {
                app.open_modal(Modal::RestoreDefaults);
            }
        });
    });
}

pub fn show_network(app: &mut App, ui: &mut Ui) {
    let lang = app.settings.lang;
    let title = lang.pick("Rede", "Network").to_string();
    let subtitle = lang
        .pick(
            "Configure como o Xbox encontra o servidor e quando ele inicia.",
            "Configure how the Xbox reaches the server and when it starts.",
        )
        .to_string();
    page_scroll(ui, |ui| {
        header(ui, app, "Conexão", &title, &subtitle);
        ui.add_space(10.0);
        network(app, ui);
    });
}

fn section_card<R>(
    p: &Palette,
    ui: &mut Ui,
    kicker: &str,
    title: &str,
    text: &str,
    add: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    let mut result = None;
    crate::ui::widgets::card_show(ui, p, |ui| {
        ui.set_width((width - 40.0).max(40.0));
        crate::ui::widgets::kicker(ui, p, kicker);
        crate::ui::widgets::title(ui, p, title, 19.0);
        if !text.is_empty() {
            ui.label(
                egui::RichText::new(text)
                    .font(fonts::medium(12.5))
                    .color(p.dim),
            );
        }
        ui.add_space(10.0);
        result = Some(add(ui));
    });
    result.expect("section content")
}

fn appearance(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let time = app.time;
    let mut new_theme = None;
    let mut new_accent: Option<Option<[u8; 3]>> = None;
    let mut lang_choice = if app.settings.lang == Lang::Pt { 0 } else { 1 };
    let mut reduce = app.settings.reduce_motion;
    let current_theme = app.settings.theme;
    let current_accent = app.settings.accent;
    let kicker = lang.pick("Aparência", "Appearance");
    let title = lang.pick("Tema e cores", "Theme & colors");
    let text = lang.pick(
        "Escolha uma paleta e uma cor de destaque.",
        "Pick a palette and an accent color.",
    );
    section_card(&p, ui, kicker, title, text, |ui| {
        let gap = 10.0;
        let cols = 5;
        let cell = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for theme in ThemeId::ALL {
                let id = ui.scope_id().with(("theme", theme as usize));
                let (rect, resp) = ui.allocate_exact_size(vec2(cell, 92.0), Sense::click());
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let selected = theme == current_theme;
                let hover = ui
                    .ctx()
                    .animate_bool_with_time(id.with("h"), resp.hovered(), 0.15);
                let sel = ui
                    .ctx()
                    .animate_bool_with_time(id.with("s"), selected, 0.25);
                let preview = palette(theme, None);
                let painter = ui.painter();
                let r = rect.shrink(2.0 + (1.0 - sel) * 1.0);
                painter.rect_filled(r, CornerRadius::same(14), preview.bg);
                painter.rect_stroke(
                    r,
                    CornerRadius::same(14),
                    Stroke::new(
                        1.0 + sel * 1.5,
                        Palette::mix(p.border_strong, p.accent, sel),
                    ),
                    StrokeKind::Inside,
                );
                let inner = r.shrink(10.0);
                let card_rect = Rect::from_min_size(
                    inner.left_top() + vec2(0.0, 6.0),
                    vec2(inner.width() * 0.62, 12.0),
                );
                painter.rect_filled(card_rect, CornerRadius::same(4), preview.card);
                painter.rect_filled(
                    Rect::from_min_size(
                        card_rect.left_bottom() + vec2(0.0, 6.0),
                        vec2(inner.width() * 0.4, 8.0),
                    ),
                    CornerRadius::same(3),
                    preview.card_alt,
                );
                let dot = pos2(r.right() - 20.0, r.top() + 20.0);
                if sel > 0.01 {
                    painter.circle_filled(
                        dot,
                        9.0 + sel * 2.0,
                        Palette::with_alpha(preview.accent, 0.25 * sel),
                    );
                }
                painter.circle_filled(dot, 7.0, preview.accent);
                let (name_pt, name_en) = theme.name();
                painter.text(
                    pos2(inner.left(), r.bottom() - 18.0),
                    Align2::LEFT_CENTER,
                    lang.pick(name_pt, name_en),
                    fonts::semibold(12.0),
                    preview.text,
                );
                if hover > 0.01 {
                    painter.rect_stroke(
                        r,
                        CornerRadius::same(14),
                        Stroke::new(1.0, Palette::with_alpha(p.accent, 0.3 * hover)),
                        StrokeKind::Inside,
                    );
                }
                if resp.clicked() {
                    new_theme = Some(theme);
                }
            }
        });
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(lang.pick("Cor de destaque", "Accent color"))
                    .font(fonts::semibold(13.5))
                    .color(p.text),
            );
            ui.add_space(8.0);
            for (i, (name_pt, name_en, rgb)) in ACCENTS.iter().enumerate() {
                let id = ui.scope_id().with(("accent", i));
                let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
                let resp = resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(lang.pick(name_pt, name_en));
                let color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let selected =
                    current_accent == Some(*rgb) || (current_accent.is_none() && p.accent == color);
                let sel = ui
                    .ctx()
                    .animate_bool_with_time(id.with("s"), selected, 0.25);
                let hover = ui
                    .ctx()
                    .animate_bool_with_time(id.with("h"), resp.hovered(), 0.12);
                let c = rect.center();
                let painter = ui.painter();
                if sel > 0.01 {
                    painter.circle_stroke(c, 15.0, Stroke::new(2.0, color));
                }
                painter.circle_filled(c, 10.0 + hover * 1.5 - sel * 2.0, color);
                if selected {
                    draw_icon(
                        painter,
                        Rect::from_center_size(c, vec2(10.0, 10.0)),
                        Icon::Check,
                        Color32::BLACK,
                        2.0,
                    );
                }
                if resp.clicked() {
                    new_accent = Some(Some(*rgb));
                }
            }
            let id = ui.scope_id().with("accent-auto");
            let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::click());
            let resp = resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(lang.pick("Padrão do tema", "Theme default"));
            let c = rect.center();
            let selected = current_accent.is_none();
            let sel = ui.ctx().animate_bool_with_time(id, selected, 0.25);
            ui.painter().circle_stroke(
                c,
                15.0 - (1.0 - sel) * 2.0,
                Stroke::new(1.5, if selected { p.accent } else { p.faint }),
            );
            draw_icon(
                ui.painter(),
                Rect::from_center_size(c, vec2(13.0, 13.0)),
                Icon::Refresh,
                if selected { p.accent } else { p.faint },
                1.5,
            );
            if resp.clicked() {
                new_accent = Some(None);
            }
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(lang.pick("Idioma", "Language"))
                    .font(fonts::semibold(13.5))
                    .color(p.text),
            );
            ui.add_space(8.0);
            let before = lang_choice;
            segmented(
                ui,
                &p,
                ui.scope_id().with("lang"),
                &mut lang_choice,
                &["Português", "English"],
                200.0,
            );
            if lang_choice != before {
                app.set_lang(if lang_choice == 0 { Lang::Pt } else { Lang::En });
            }
        });
        ui.add_space(6.0);
        if toggle(ui, &p, ui.scope_id().with("reduce-motion"), &mut reduce).changed() {
            app.settings.reduce_motion = reduce;
            app.mark_dirty();
        }
        ui.label(
            egui::RichText::new(lang.pick(
                "  Reduzir movimento (fundo estático, transições instantâneas)",
                "  Reduce motion (static background, instant transitions)",
            ))
            .font(fonts::medium(13.0))
            .color(p.dim),
        );
        let _ = time;
    });
    if let Some(theme) = new_theme {
        if theme != app.settings.theme {
            app.settings.theme = theme;
            app.settings.accent = None;
            app.mark_dirty();
        }
    }
    if let Some(accent) = new_accent {
        app.settings.accent = accent;
        app.mark_dirty();
    }
}

fn visual_customization(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut cards = app.settings.card_transparency;
    let mut toasts = app.settings.toast_transparency;
    let kicker = lang.pick("Personalização visual", "Visual customization");
    let title = lang.pick("Transparência", "Transparency");
    let text = lang.pick(
        "Ajuste quanto do fundo aparece através dos cartões e notificações.",
        "Choose how much of the background shows through cards and notifications.",
    );
    section_card(&p, ui, kicker, title, text, |ui| {
        slider(
            ui,
            &p,
            ui.scope_id().with("card-transparency"),
            SliderSpec {
                label: lang.pick("Transparência dos cartões", "Card transparency"),
                help: Some(lang.pick(
                    "Controla a transparência dos painéis, cartões e áreas de registro. Maior valor deixa mais fundo visível.",
                    "Controls panels, cards and log surfaces. Higher values reveal more of the background.",
                )),
                value: &mut cards,
                range: 0.20..=0.70,
                format: Box::new(|v| format!("{:.0}%", v * 100.0)),
            },
        );
        slider(
            ui,
            &p,
            ui.scope_id().with("toast-transparency"),
            SliderSpec {
                label: lang.pick("Transparência das notificações", "Notification transparency"),
                help: Some(lang.pick(
                    "Controla o fundo de avisos como ‘Servidor iniciado’. O texto permanece nítido.",
                    "Controls notification backgrounds such as ‘Server started’. Text stays crisp.",
                )),
                value: &mut toasts,
                range: 0.20..=0.70,
                format: Box::new(|v| format!("{:.0}%", v * 100.0)),
            },
        );
        ui.add_space(8.0);
        let preview_alpha = (1.0 - toasts).clamp(0.30, 0.80);
        egui::Frame::new()
            .fill(Palette::with_alpha(p.elevated, preview_alpha))
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("●").color(p.ok));
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(lang.pick("Servidor iniciado", "Server started"))
                                .font(fonts::semibold(13.0))
                                .color(p.text),
                        );
                        ui.label(
                            egui::RichText::new(
                                lang.pick("Prévia da notificação", "Notification preview"),
                            )
                            .font(fonts::medium(11.5))
                            .color(p.dim),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.0}%", toasts * 100.0))
                                .font(fonts::semibold(11.0))
                                .color(p.accent),
                        );
                    });
                });
            });
    });
    if (cards - app.settings.card_transparency).abs() > f32::EPSILON
        || (toasts - app.settings.toast_transparency).abs() > f32::EPSILON
    {
        app.settings.card_transparency = cards.clamp(0.20, 0.70);
        app.settings.toast_transparency = toasts.clamp(0.20, 0.70);
        app.mark_dirty();
    }
}

fn controller(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut s = app.settings.clone();
    let kicker = lang.pick("Controle", "Controller");
    let title = lang.pick("Ajustes do analógico", "Stick tuning");
    let text = lang.pick(
        "Zona morta, sensibilidade e inversão dos analógicos.",
        "Deadzone, sensitivity and stick inversion.",
    );
    section_card(&p, ui, kicker, title, text, |ui| {
        let mut deadzone = s.deadzone;
        slider(
            ui,
            &p,
            ui.scope_id().with("deadzone"),
            SliderSpec {
                label: lang.pick("Zona morta", "Deadzone"),
                help: Some(lang.pick(
                    "Ignora movimentos pequenos do analógico para evitar que o controle se mova sozinho. Um valor menor responde mais rápido; um valor maior reduz desvios indesejados.",
                    "Ignores small stick movements to prevent drift. Lower values respond sooner; higher values reduce unintended movement.",
                )),
                value: &mut deadzone,
                range: 0.0..=0.35,
                format: Box::new(|v| format!("{:.0}%", v * 100.0)),
            },
        );
        s.deadzone = deadzone;
        let mut sens = s.sensitivity;
        slider(
            ui,
            &p,
            ui.scope_id().with("sens"),
            SliderSpec {
                label: lang.pick("Sensibilidade", "Sensitivity"),
                help: Some(lang.pick(
                    "Ajusta o quanto o analógico se move no jogo para cada movimento físico. Valores maiores aumentam a resposta; menores a suavizam.",
                    "Adjusts how much the in-game stick moves for a physical movement. Higher values increase response; lower values make it gentler.",
                )),
                value: &mut sens,
                range: 0.5..=1.5,
                format: Box::new(|v| format!("{:.2}x", v)),
            },
        );
        s.sensitivity = sens;
        ui.add_space(6.0);
        let rows = [
            (
                lang.pick("Trocar A e B", "Swap A and B"),
                lang.pick("Para layouts Nintendo", "For Nintendo layouts"),
                s.swap_ab,
            ),
            (
                lang.pick("Trocar X e Y", "Swap X and Y"),
                lang.pick("Para layouts Nintendo", "For Nintendo layouts"),
                s.swap_xy,
            ),
            (
                lang.pick("Inverter Y do analógico esquerdo", "Invert left stick Y"),
                lang.pick(
                    "Inverte a direção vertical do analógico esquerdo",
                    "Reverses the left stick's vertical direction",
                ),
                s.invert_left_y,
            ),
            (
                lang.pick("Inverter Y do analógico direito", "Invert right stick Y"),
                lang.pick(
                    "Inverte a direção vertical do analógico direito",
                    "Reverses the right stick's vertical direction",
                ),
                s.invert_right_y,
            ),
            (
                lang.pick("Vibração", "Vibration"),
                lang.pick(
                    "Repasse a vibração enviada pelo Xbox para o controle",
                    "Forward vibration sent by the Xbox to the controller",
                ),
                s.vibration,
            ),
        ];
        for (i, (label, desc, value)) in rows.iter().enumerate() {
            let mut v = *value;
            setting_row(ui, &p, label, desc, |ui| {
                toggle(ui, &p, ui.scope_id().with(("ctl", i)), &mut v)
            });
            match i {
                0 => s.swap_ab = v,
                1 => s.swap_xy = v,
                2 => s.invert_left_y = v,
                3 => s.invert_right_y = v,
                _ => s.vibration = v,
            }
        }
        if cfg!(windows) {
            let mut background_xinput = s.background_xinput;
            setting_row(
                ui,
                &p,
                lang.pick(
                    "Continuar captura em segundo plano",
                    "Keep capture active in the background",
                ),
                lang.pick(
                    "Mantém a leitura do controle ativa quando a janela perde o foco ou é minimizada.",
                    "Keeps controller polling active when the window loses focus or is minimized.",
                ),
                |ui| {
                    toggle(
                        ui,
                        &p,
                        ui.scope_id().with("background-xinput"),
                        &mut background_xinput,
                    )
                },
            );
            s.background_xinput = background_xinput;
        }
        let mut hz = match s.poll_hz {
            60 => 0,
            250 => 2,
            _ => 1,
        };
        let before = hz;
        setting_row(
            ui,
            &p,
            lang.pick("Taxa de captura", "Poll rate"),
            lang.pick(
                "Quantas vezes por segundo o controle é lido",
                "How many times per second the pad is read",
            ),
            |ui| {
                segmented(
                    ui,
                    &p,
                    ui.scope_id().with("hz"),
                    &mut hz,
                    &["60 Hz", "120 Hz", "250 Hz"],
                    230.0,
                );
            },
        );
        if hz != before {
            s.poll_hz = [60, 120, 250][hz];
        }
    });
    if s != app.settings {
        app.settings = s;
        app.mark_dirty();
    }
}

fn turbo(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut s = app.settings.clone();
    let kicker = lang.pick("Acessibilidade", "Accessibility");
    let title = lang.pick("Disparo rápido (turbo)", "Rapid fire (turbo)");
    let text = lang.pick(
        "Solta e pressiona o botão automaticamente. Desligado por padrão.",
        "Releases and presses the button automatically. Off by default.",
    );
    section_card(&p, ui, kicker, title, text, |ui| {
        for (i, (label, value)) in [
            (lang.pick("Turbo no botão A", "Turbo on A"), s.turbo_a),
            (lang.pick("Turbo no botão B", "Turbo on B"), s.turbo_b),
        ]
        .iter()
        .enumerate()
        {
            let mut v = *value;
            setting_row(ui, &p, label, "", |ui| {
                toggle(ui, &p, ui.scope_id().with(("turbo", i)), &mut v)
            });
            if i == 0 {
                s.turbo_a = v;
            } else {
                s.turbo_b = v;
            }
        }
        let mut hz = s.turbo_hz as f32;
        slider(
            ui,
            &p,
            ui.scope_id().with("turbo-hz"),
            SliderSpec {
                label: lang.pick("Velocidade", "Rate"),
                help: Some(lang.pick(
                    "Define quantos ciclos de pressionar e soltar o turbo executa por segundo.",
                    "Sets how many press-and-release turbo cycles run per second.",
                )),
                value: &mut hz,
                range: 2.0..=15.0,
                format: Box::new(|v| format!("{v:.0} Hz")),
            },
        );
        s.turbo_hz = hz.round() as u32;
    });
    if s != app.settings {
        app.settings = s;
        app.mark_dirty();
    }
}

fn network(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut autostart = app.settings.autostart_server;
    let mut port = app.settings.port as i32;
    let mut changed_port = None;
    let kicker = lang.pick("Rede", "Network");
    let title = lang.pick("Servidor", "Server");
    let text = lang.pick(
        "Porta, interface de escuta e inicialização.",
        "Port, listening interface and start-up.",
    );
    section_card(&p, ui, kicker, title, text, |ui| {
        setting_row(
            ui,
            &p,
            lang.pick("Estado do servidor", "Server status"),
            lang.pick(
                "O servidor continua ativo enquanto esta janela estiver minimizada.",
                "The server remains active while this window is minimized.",
            ),
            |ui| {
                let running = app.is_running();
                ui.label(
                    egui::RichText::new(if running {
                        lang.pick("Ativo", "Running")
                    } else {
                        lang.pick("Parado", "Stopped")
                    })
                    .font(fonts::semibold(12.5))
                    .color(if running { p.ok } else { p.faint }),
                );
            },
        );
        setting_row(
            ui,
            &p,
            lang.pick("Porta", "Port"),
            lang.pick(
                "Porta TCP usada pelo Xbox. Padrão: 26401; alterar reinicia o servidor ativo.",
                "TCP port used by the Xbox. Default: 26401; changing it restarts the active server.",
            ),
            |ui| {
            let resp = ui.add(
                egui::DragValue::new(&mut port)
                    .range(1..=65535)
                    .speed(1)
                    .custom_formatter(|n, _| format!("{}", n as u16)),
            );
            if resp.changed() {
                changed_port = Some(port as u16);
            }
        },
        );
        setting_row(
            ui,
            &p,
            lang.pick("Escutar em", "Listen on"),
            lang.pick(
                "Use uma interface da rede local",
                "Use a local network interface",
            ),
            |ui| {
                super::home::bind_ip_picker(app, ui);
            },
        );
        setting_row(
            ui,
            &p,
            lang.pick("Iniciar servidor ao abrir", "Start server on launch"),
            "",
            |ui| toggle(ui, &p, ui.scope_id().with("autostart"), &mut autostart),
        );
    });
    if autostart != app.settings.autostart_server {
        app.settings.autostart_server = autostart;
        app.mark_dirty();
    }
    if let Some(port) = changed_port {
        if port != app.settings.port {
            app.settings.port = port;
            app.mark_dirty();
            if app.is_running() {
                app.stop_server();
                app.start_server();
            }
        }
    }
}

fn update_preferences(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut auto_update = app.settings.auto_update;
    let mut apply_recommended = false;
    section_card(
        &p,
        ui,
        lang.pick("Para começar", "Getting started"),
        lang.pick("Configurações recomendadas", "Recommended settings"),
        lang.pick(
            "Um perfil equilibrado para a maioria: servidor na rede local, captura suave e atualizações verificadas.",
            "A balanced profile for most people: local-network server, responsive capture and verified updates.",
        ),
        |ui| {
            setting_row(
                ui,
                &p,
                lang.pick("Atualizar automaticamente", "Update automatically"),
                lang.pick(
                    "Verifica releases estáveis, baixa o pacote portátil compatível e valida o SHA-256 antes de instalar. Desative para impedir atualizações automáticas.",
                    "Checks stable releases, downloads the matching portable package and validates SHA-256 before installing. Turn off to prevent automatic updates.",
                ),
                |ui| toggle(ui, &p, ui.scope_id().with("auto-update"), &mut auto_update),
            );
            ui.add_space(8.0);
            if button_sized(
                ui,
                &p,
                lang.pick("Aplicar perfil recomendado", "Apply recommended profile"),
                Some(Icon::Check),
                ButtonKind::Secondary,
                None,
                true,
            )
            .clicked()
            {
                apply_recommended = true;
            }
        },
    );
    if auto_update != app.settings.auto_update {
        app.settings.auto_update = auto_update;
        app.mark_dirty();
        if auto_update {
            app.check_updates_auto();
        } else if app.auto_update_in_flight {
            app.auto_update_cancelled = true;
        }
    }
    if apply_recommended {
        let previous_port = app.settings.port;
        let running = app.is_running();
        app.settings.apply_recommended();
        app.mark_dirty();
        if running && previous_port != app.settings.port {
            app.stop_server();
            app.start_server();
        }
        app.toast(
            crate::app::ToastKind::Success,
            lang.pick("Perfil aplicado", "Profile applied"),
            lang.pick(
                "Aparência e acessibilidade foram preservadas.",
                "Appearance and accessibility settings were preserved.",
            ),
        );
    }
}

fn dashboard(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut logs = app.settings.show_logs_home;
    let kicker = lang.pick("Painel", "Dashboard");
    let title = lang.pick("Itens exibidos", "Visible items");
    section_card(&p, ui, kicker, title, "", |ui| {
        setting_row(
            ui,
            &p,
            lang.pick("Mostrar registro no Início", "Show log on Home"),
            "",
            |ui| toggle(ui, &p, ui.scope_id().with("logs-home"), &mut logs),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if button_sized(
                ui,
                &p,
                lang.pick("Abrir pasta de configurações", "Open settings folder"),
                Some(Icon::External),
                ButtonKind::Ghost,
                None,
                true,
            )
            .clicked()
            {
                let path = crate::core::settings::Settings::dir();
                let _ = std::fs::create_dir_all(&path);
                let _ = open_path(&path);
            }
        });
    });
    if logs != app.settings.show_logs_home {
        app.settings.show_logs_home = logs;
        app.mark_dirty();
    }
    let _ = Layout::left_to_right(egui::Align::Center);
}

pub fn open_path(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map(|_| ())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map(|_| ())
    }
}

fn background_customization(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let time = app.time;
    let reduce_motion = app.settings.reduce_motion;
    let mut animations = app.settings.animations;
    let mut selected = app.settings.background_style;
    section_card(
        &p,
        ui,
        lang.pick("Personalização visual", "Visual customization"),
        lang.pick("Fundo animado", "Animated background"),
        lang.pick(
            "Escolha um estilo. O XMB lembra as ondas do menu do PS3; Estático desliga o movimento decorativo.",
            "Choose a style. XMB recalls the PS3 menu waves; Static turns decorative motion off.",
        ),
        |ui| {
            setting_row(
                ui,
                &p,
                lang.pick("Animações de fundo", "Background animations"),
                lang.pick(
                    "Desative para pausar o movimento decorativo. Reduzir movimento também mantém o fundo parado.",
                    "Turn off to pause decorative motion. Reduce motion also keeps the background still.",
                ),
                |ui| {
                    toggle(
                        ui,
                        &p,
                        ui.scope_id().with("background-animations"),
                        &mut animations,
                    )
                },
            );
            ui.add_space(8.0);
            let (name_pt, name_en) = selected.name();
            egui::ComboBox::from_id_salt("background-style")
                .selected_text(lang.pick(name_pt, name_en))
                .width(260.0)
                .show_ui(ui, |ui| {
                    for style in BackgroundStyle::ALL {
                        let (pt, en) = style.name();
                        ui.selectable_value(&mut selected, style, lang.pick(pt, en));
                    }
                });
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(lang.pick("Prévia", "Preview"))
                    .font(fonts::medium(11.5))
                    .color(p.faint),
            );
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 112.0), Sense::hover());
            crate::ui::background::paint_preview(
                ui.painter(),
                rect,
                &p,
                time,
                reduce_motion || !animations,
                selected,
            );
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(12),
                Stroke::new(1.0, p.border),
                StrokeKind::Inside,
            );
        },
    );
    if selected != app.settings.background_style {
        app.settings.background_style = selected;
        app.mark_dirty();
    }
    if animations != app.settings.animations {
        app.settings.animations = animations;
        app.mark_dirty();
    }
}

fn window_behavior(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let mut minimize = app.settings.minimize_on_close;
    section_card(
        &p,
        ui,
        lang.pick("Janela", "Window"),
        lang.pick("Ao fechar", "On close"),
        lang.pick(
            "Escolha se o botão de fechar encerra o app ou apenas o minimiza.",
            "Choose whether the close button exits the app or only minimizes it.",
        ),
        |ui| {
            setting_row(
                ui,
                &p,
                lang.pick("Minimizar em vez de fechar", "Minimize instead of closing"),
                lang.pick(
                    "Mantém o app e o servidor ativos em segundo plano. Desative para sair completamente.",
                    "Keeps the app and server running in the background. Turn off to exit completely.",
                ),
                |ui| toggle(ui, &p, ui.scope_id().with("minimize-on-close"), &mut minimize),
            );
        },
    );
    if minimize != app.settings.minimize_on_close {
        app.settings.minimize_on_close = minimize;
        app.mark_dirty();
    }
}
