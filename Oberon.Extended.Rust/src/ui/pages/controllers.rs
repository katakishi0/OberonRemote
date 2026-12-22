//! Controllers page: live gamepad previews with buttons, sticks and triggers.

use egui::{
    pos2, vec2, Align, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Ui,
};

use crate::app::{family_color, family_name, App};
use crate::ui::fonts;
use crate::ui::header;
use crate::ui::icons::Icon;
use crate::ui::theme::Palette;
use crate::ui::widgets::{button_sized, gamepad, segmented, trigger_bar, ButtonKind};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let pads = app.pads.read().clone();
    let status = app.rt.status.read().clone();
    let title = lang.pick("Controles", "Controllers").to_string();
    let subtitle = lang
        .pick(
            "O que você vê aqui é exatamente o que a Xbox recebe.",
            "What you see here is exactly what the Xbox receives.",
        )
        .to_string();
    let backend = if let Some(err) = &status.gilrs_error {
        format!("gilrs: {err}")
    } else {
        format!("Captura: gilrs · XInput: {}", status.xinput_driver)
    };
    let virtual_armed = status.virtual_armed;
    let mut test: Option<usize> = None;
    let mut goto_experimental = false;
    let time = app.time;
    crate::ui::page_scroll(ui, |ui| {
        header(ui, app, "Oberon Extended", &title, &subtitle);
        ui.horizontal(|ui| {
            crate::ui::muted(ui, &p, backend);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let labels: Vec<&str> = crate::core::TestPattern::ALL
                    .iter()
                    .map(|t| t.label(lang))
                    .collect();
                let mut sel = crate::core::TestPattern::ALL
                    .iter()
                    .position(|t| *t == app.rumble_pattern)
                    .unwrap_or(0);
                if segmented(
                    ui,
                    &p,
                    ui.scope_id().with("rumble-pattern"),
                    &mut sel,
                    &labels,
                    220.0,
                ) {
                    app.rumble_pattern = crate::core::TestPattern::ALL[sel];
                }
            });
        });
        ui.add_space(12.0);
        let gap = 14.0;
        let cols = if ui.available_width() > 900.0 { 2 } else { 1 };
        let cell = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        for row in 0..(4 / cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for col in 0..cols {
                    let slot = row * cols + col;
                    ui.allocate_ui_with_layout(
                        vec2(cell, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(cell);
                            ui.set_max_width(cell);
                            if card(app, ui, slot, &pads[slot], time, &mut test) {
                                goto_experimental = true;
                            }
                        },
                    );
                }
            });
            ui.add_space(gap);
        }
        if virtual_armed {
            crate::ui::muted(
                ui,
                &p,
                lang.pick(
                    "O teclado virtual ocupa um slot livre enquanto estiver armado (F8).",
                    "The virtual keyboard occupies a free slot while armed (F8).",
                ),
            );
        }
    });
    if let Some(slot) = test {
        app.test_rumble(slot);
    }
    if goto_experimental {
        app.set_page(crate::app::Page::Experimental);
    }
}

fn card(
    app: &App,
    ui: &mut Ui,
    slot: usize,
    view: &crate::core::PadView,
    time: f64,
    test: &mut Option<usize>,
) -> bool {
    let p = app.palette;
    let lang = app.settings.lang;
    let width = ui.available_width();
    let height = 470.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter().clone();
    let sh = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: if p.light {
            Color32::from_black_alpha(14)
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
    let fam_color = family_color(view.family, &p);
    let border_color = if view.connected {
        Palette::mix(p.border, fam_color, 0.45)
    } else {
        p.border
    };
    painter.rect_stroke(
        rect,
        CornerRadius::same(crate::ui::theme::RADIUS),
        Stroke::new(1.0, border_color),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(20.0);
    // Slot badge
    let badge = Rect::from_min_size(inner.left_top(), vec2(34.0, 34.0));
    painter.rect_filled(
        badge,
        CornerRadius::same(10),
        if view.connected {
            Palette::with_alpha(fam_color, 0.16)
        } else {
            p.card_alt
        },
    );
    painter.rect_stroke(
        badge,
        CornerRadius::same(10),
        Stroke::new(
            1.0,
            Palette::with_alpha(fam_color, if view.connected { 0.5 } else { 0.0 }),
        ),
        StrokeKind::Inside,
    );
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        format!("{}", slot + 1),
        fonts::mono_bold(15.0),
        if view.connected { fam_color } else { p.faint },
    );
    let name = if view.connected {
        view.name.as_str()
    } else {
        lang.pick("Aguardando controle", "Waiting for controller")
    };
    painter.text(
        pos2(inner.left() + 46.0, inner.top() + 10.0),
        Align2::LEFT_CENTER,
        name,
        fonts::heading(16.0),
        if view.connected { p.text } else { p.faint },
    );
    let sub = if view.connected {
        format!(
            "{} · {} · {}",
            family_name(view.family),
            view.power,
            view.source.label()
        )
    } else {
        lang.pick(
            "Conecte um controle por USB ou Bluetooth",
            "Connect a controller via USB or Bluetooth",
        )
        .to_string()
    };
    painter.text(
        pos2(inner.left() + 46.0, inner.top() + 28.0),
        Align2::LEFT_CENTER,
        sub,
        fonts::medium(11.5),
        p.dim,
    );
    let visual = app.pad_visual(slot, view.family, view.rumble);
    let pad_rect = Rect::from_min_max(
        pos2(inner.left(), inner.top() + 50.0),
        pos2(inner.right(), inner.top() + 290.0),
    );
    gamepad(&painter.clone(), pad_rect, &visual, &p, time);
    // Readouts
    let read_y = inner.top() + 306.0;
    let col = inner.width() / 4.0;
    let (lx, ly) = view.input.left_stick();
    let (rx, ry) = view.input.right_stick();
    let values = [(lx, ly), (rx, ry)];
    for (i, (x, y)) in values.iter().enumerate() {
        let cx = inner.left() + col * (i as f32 + 0.5);
        let label = if i == 0 { "L" } else { "R" };
        painter.text(
            pos2(cx, read_y),
            Align2::CENTER_CENTER,
            label,
            fonts::semibold(10.5),
            p.faint,
        );
        painter.text(
            pos2(cx, read_y + 18.0),
            Align2::CENTER_CENTER,
            format!("{x:+.2} {y:+.2}"),
            fonts::mono(12.5),
            if view.connected { p.text } else { p.faint },
        );
    }
    for (i, (value, label)) in [(visual.lt, "LT"), (visual.rt, "RT")].iter().enumerate() {
        let cx = inner.left() + col * (i as f32 + 2.5);
        let bar = Rect::from_min_size(pos2(cx - 46.0, read_y + 18.0), vec2(92.0, 8.0));
        painter.text(
            pos2(cx, read_y - 2.0),
            Align2::CENTER_CENTER,
            format!("{label} {:.0}%", value * 100.0),
            fonts::semibold(10.5),
            p.faint,
        );
        trigger_bar(
            &painter,
            bar.translate(vec2(0.0, 8.0)),
            *value,
            "",
            &p,
            false,
        );
    }
    // Rumble button (bottom-right)
    let btn = Rect::from_min_size(
        pos2(inner.right() - 150.0, inner.bottom() - 34.0),
        vec2(150.0, 34.0),
    );
    let clicked = false;
    let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(btn));
    let label = lang.pick("Testar vibração", "Test rumble");
    if button_sized(
        &mut sub,
        &p,
        label,
        Some(Icon::Zap),
        ButtonKind::Secondary,
        Some(150.0),
        view.connected,
    )
    .clicked()
    {
        *test = Some(slot);
    }
    // Game rumble meters (left / right motors) requested by the Xbox.
    let meter = Rect::from_min_size(pos2(inner.left(), inner.bottom() - 70.0), vec2(230.0, 38.0));
    painter.text(
        meter.left_top() + vec2(0.0, 1.0),
        Align2::LEFT_CENTER,
        lang.pick("Vibração do jogo", "Game rumble"),
        fonts::semibold(10.0),
        p.faint,
    );
    for (i, v) in view.rumble.iter().enumerate() {
        let y = meter.top() + 23.0;
        let x = meter.left() + i as f32 * 118.0;
        painter.text(
            pos2(x, y),
            Align2::LEFT_CENTER,
            if i == 0 { "L" } else { "R" },
            fonts::mono(10.0),
            p.faint,
        );
        let track = Rect::from_min_size(pos2(x + 14.0, y - 3.0), vec2(74.0, 6.0));
        painter.rect_filled(track, CornerRadius::same(3), p.card_alt);
        let k = (*v as f32 / 255.0).clamp(0.0, 1.0);
        if k > 0.01 {
            painter.rect_filled(
                Rect::from_min_size(track.min, vec2(track.width() * k, track.height())),
                CornerRadius::same(3),
                p.accent,
            );
        }
        painter.text(
            pos2(track.right() + 6.0, y),
            Align2::LEFT_CENTER,
            format!("{:.0}%", k * 100.0),
            fonts::mono(10.0),
            if k > 0.01 { p.dim } else { p.faint },
        );
    }
    let hint = if !view.connected {
        lang.pick(
            "Conecte o controle para testar",
            "Connect a controller to test",
        )
    } else if !app.settings.vibration {
        lang.pick(
            "Vibração desligada nos jogos (Configurações)",
            "In-game rumble off (Settings)",
        )
    } else {
        lang.pick(
            "Funciona mesmo com a Xbox desconectada",
            "Works even without the Xbox",
        )
    };
    painter.text(
        pos2(inner.left(), inner.bottom() - 12.0),
        Align2::LEFT_CENTER,
        hint,
        fonts::medium(11.5),
        p.faint,
    );
    clicked
}
