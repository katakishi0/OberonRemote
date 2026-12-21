//! About: version, update check and credits.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, Ui};

use crate::app::App;
use crate::core::update::{PROJECT_URL, RELEASES_URL, VERSION};
use crate::ui::fonts;
use crate::ui::header;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::widgets::{button_sized, ButtonKind};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let title = lang.pick("Sobre", "About").to_string();
    let subtitle = String::new();
    let checking = app.update_rx.is_some();
    let update = app.update.clone();
    let mut check = false;
    let mut open: Option<String> = None;
    crate::ui::page_scroll(ui, |ui| {
        header(ui, app, "Informações", &title, &subtitle);
        let width = ui.available_width();
        crate::ui::widgets::card_show(ui, &p, |ui| {
            ui.set_width((width - 40.0).max(40.0));
            ui.horizontal(|ui| {
                if let Some(logo) = app.logo.as_ref() {
                    let (rect, _) = ui.allocate_exact_size(vec2(96.0, 96.0), Sense::hover());
                    ui.painter().image(
                        logo.id(),
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                ui.vertical(|ui| {
                    ui.add_space(14.0);
                    ui.add(egui::Label::new(
                        egui::RichText::new("Oberon Remote Extended")
                            .font(fonts::display(28.0))
                            .color(p.text),
                    ));
                    ui.add(egui::Label::new(
                        egui::RichText::new(format!("Edição Rust · v{VERSION}"))
                            .font(fonts::mono(13.0))
                            .color(p.accent),
                    ));
                    ui.add(egui::Label::new(
                        egui::RichText::new(lang.pick(
                            "Use seu controle favorito na Xbox através do PC.",
                            "Use your favorite controller on Xbox through your PC.",
                        ))
                        .font(fonts::medium(13.5))
                        .color(p.dim),
                    ));
                });
            });
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                if button_sized(
                    ui,
                    &p,
                    lang.pick("Verificar atualizações", "Check for updates"),
                    Some(Icon::Refresh),
                    ButtonKind::Primary,
                    None,
                    !checking,
                )
                .clicked()
                {
                    check = true;
                }
                if button_sized(
                    ui,
                    &p,
                    "GitHub",
                    Some(Icon::External),
                    ButtonKind::Secondary,
                    None,
                    true,
                )
                .clicked()
                {
                    open = Some(PROJECT_URL.to_string());
                }
                if button_sized(
                    ui,
                    &p,
                    lang.pick("Versões", "Releases"),
                    Some(Icon::External),
                    ButtonKind::Ghost,
                    None,
                    true,
                )
                .clicked()
                {
                    open = Some(RELEASES_URL.to_string());
                }
            });
            ui.add_space(8.0);
            if checking {
                let t = app.time as f32;
                let rect = Rect::from_center_size(
                    ui.cursor().left_center() + vec2(10.0, 0.0),
                    vec2(16.0, 16.0),
                );
                let start = t * 6.0;
                let painter = ui.painter();
                let pts: Vec<_> = (0..=24)
                    .map(|i| {
                        let a = start + i as f32 / 24.0 * std::f32::consts::PI * 1.5;
                        rect.center() + vec2(a.cos() * 7.0, a.sin() * 7.0)
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, Stroke::new(2.0, p.accent)));
                ui.add_space(18.0);
                ui.label(
                    egui::RichText::new(lang.pick("  Verificando…", "  Checking…"))
                        .font(fonts::medium(13.0))
                        .color(p.dim),
                );
            } else if let Some(result) = update {
                let (text, url) = match result {
                    Ok(r) => (
                        if lang == crate::core::settings::Lang::Pt {
                            r.status_pt
                        } else {
                            r.status_en
                        },
                        r.url,
                    ),
                    Err(()) => (
                        lang.pick("Falha ao verificar.", "Check failed.")
                            .to_string(),
                        None,
                    ),
                };
                ui.horizontal(|ui| {
                    let rect = Rect::from_center_size(
                        ui.cursor().left_center() + vec2(8.0, 0.0),
                        vec2(14.0, 14.0),
                    );
                    draw_icon(ui.painter(), rect, Icon::Info, p.accent, 1.6);
                    ui.add_space(20.0);
                    ui.label(
                        egui::RichText::new(text)
                            .font(fonts::medium(13.0))
                            .color(p.dim),
                    );
                    if let Some(url) = url {
                        if ui
                            .link(
                                egui::RichText::new(lang.pick("Abrir", "Open"))
                                    .font(fonts::semibold(13.0))
                                    .color(p.accent),
                            )
                            .clicked()
                        {
                            open = Some(url);
                        }
                    }
                });
            }
        });
        ui.add_space(14.0);
        let width = ui.available_width();
        crate::ui::widgets::card_show(ui, &p, |ui| {
            ui.set_width((width - 40.0).max(40.0));
            crate::ui::widgets::kicker(
                ui,
                &p,
                lang.pick("Créditos e licença", "Credits & license"),
            );
            let credits = lang.pick(
                "Projeto original: SamsidParty (Oberon Remote Input) e contribuidores, incluindo SamarthMP.\nManutenção do Extended: katakishi0.\nEdição Rust: egui/eframe, gilrs, tungstenite. Fontes: Inter, Space Grotesk e JetBrains Mono (SIL OFL).",
                "Original project: SamsidParty (Oberon Remote Input) and contributors, including SamarthMP.\nExtended maintenance: katakishi0.\nRust edition: egui/eframe, gilrs, tungstenite. Fonts: Inter, Space Grotesk and JetBrains Mono (SIL OFL).",
            );
            ui.add(egui::Label::new(
                egui::RichText::new(credits)
                    .font(fonts::medium(13.0))
                    .color(p.dim),
            ));
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(lang.pick("A licença original do Oberon (LICENSE) continua em vigor, incluindo a restrição de distribuição pela Microsoft Store.", "The original Oberon license (LICENSE) remains in effect, including the Microsoft Store distribution restriction.")).font(fonts::medium(12.5)).color(p.faint)));
        });
        let _ = (CornerRadius::same(10), Align2::LEFT_CENTER);
    });
    if check {
        app.check_updates();
    }
    if let Some(url) = open {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
}
