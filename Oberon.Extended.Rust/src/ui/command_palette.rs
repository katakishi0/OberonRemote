//! Searchable keyboard command palette for navigation and common server actions.

use egui::{vec2, Align2, Color32, CornerRadius, Id, Order, Sense, Stroke};

use crate::app::{App, Page, ToastKind};
use crate::ui::{anim, fonts, pages::home, theme::Palette};

#[derive(Clone, Copy)]
enum Action {
    Page(Page),
    ToggleServer,
    CopyAddress,
}

struct Command {
    title: String,
    detail: String,
    keywords: &'static str,
    action: Action,
}

fn matches_search(title: &str, detail: &str, keywords: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || title.to_lowercase().contains(&query)
        || detail.to_lowercase().contains(&query)
        || keywords.contains(&query)
}

fn move_selection(current: usize, count: usize, up: bool) -> usize {
    if count == 0 {
        return 0;
    }
    if up {
        if current == 0 || current >= count {
            count - 1
        } else {
            current - 1
        }
    } else {
        (current + 1) % count
    }
}

fn commands(app: &App) -> Vec<Command> {
    let lang = app.settings.lang;
    let mut all: Vec<_> = Page::ALL
        .into_iter()
        .map(|page| Command {
            title: page.label(lang).to_string(),
            detail: lang.pick("Abrir página", "Open page").to_string(),
            keywords: match page {
                Page::Home => "home inicio dashboard",
                Page::Network => "network rede servidor porta wifi",
                Page::Controllers => "controllers controles gamepad joystick",
                Page::Experimental => "experimental keyboard mouse virtual",
                Page::Settings => "settings configuracoes preferences",
                Page::Logs => "logs registro diagnostics",
                Page::Help => "help ajuda guide",
                Page::About => "about sobre version credits",
            },
            action: Action::Page(page),
        })
        .collect();
    all.push(Command {
        title: lang
            .pick(
                if app.is_running() {
                    "Parar servidor"
                } else {
                    "Iniciar servidor"
                },
                if app.is_running() {
                    "Stop server"
                } else {
                    "Start server"
                },
            )
            .to_string(),
        detail: lang
            .pick("Controle do servidor local", "Local server control")
            .to_string(),
        keywords: "server servidor start iniciar stop parar",
        action: Action::ToggleServer,
    });
    all.push(Command {
        title: lang
            .pick("Copiar endereço de conexão", "Copy connection address")
            .to_string(),
        detail: lang
            .pick(
                "Copiar IP e porta para a área de transferência",
                "Copy IP and port to clipboard",
            )
            .to_string(),
        keywords: "copy copiar clipboard endereco address websocket ws xbox",
        action: Action::CopyAddress,
    });
    all
}

fn close(app: &mut App, ctx: &egui::Context) {
    app.command_palette_open = false;
    let search_id = Id::unique("oberon-command-palette-search");
    let restore = app.command_focus_restore.take();
    ctx.memory_mut(|memory| {
        memory.surrender_focus(search_id);
        if let Some(id) = restore {
            memory.request_focus(id);
        }
    });
}

fn execute(app: &mut App, ctx: &egui::Context, action: Action) {
    match action {
        Action::Page(page) => app.set_page(page),
        Action::ToggleServer if app.is_running() => app.stop_server(),
        Action::ToggleServer => app.start_server(),
        Action::CopyAddress => {
            let address = format!(
                "ws://{}:{}",
                home::primary_display_ip(app),
                app.settings.port
            );
            ctx.copy_text(address.clone());
            app.copied = Some((address, app.time));
            let title = app.t("Endereço copiado", "Address copied").to_string();
            app.toast(ToastKind::Success, title, "");
        }
    }
    close(app, ctx);
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.command_palette_open || app.modal.is_some() {
        return;
    }

    let p = app.palette;
    let lang = app.settings.lang;
    let progress = if app.settings.reduce_motion {
        1.0
    } else {
        anim::ease_out_cubic(((app.time - app.command_palette_at) as f32 / 0.18).clamp(0.0, 1.0))
    };
    let search_id = Id::unique("oberon-command-palette-search");
    let available = commands(app)
        .into_iter()
        .filter(|command| {
            matches_search(
                &command.title,
                &command.detail,
                command.keywords,
                &app.command_query,
            )
        })
        .collect::<Vec<_>>();
    app.command_selected = app.command_selected.min(available.len().saturating_sub(1));

    let (toggle, escape, up, down, enter) = ctx.input(|input| {
        (
            input.key_pressed(egui::Key::K) && input.modifiers.command,
            input.key_pressed(egui::Key::Escape),
            input.key_pressed(egui::Key::ArrowUp),
            input.key_pressed(egui::Key::ArrowDown),
            input.key_pressed(egui::Key::Enter),
        )
    });
    if toggle || escape {
        close(app, ctx);
        return;
    }
    if !available.is_empty() && (up || down) {
        app.command_selected = move_selection(app.command_selected, available.len(), up);
    }
    let keyboard_action = enter
        .then(|| {
            available
                .get(app.command_selected)
                .map(|command| command.action)
        })
        .flatten();
    if let Some(action) = keyboard_action {
        execute(app, ctx, action);
        return;
    }

    egui::Area::new(Id::unique("oberon-command-palette-backdrop"))
        .order(Order::Foreground)
        .fixed_pos(ctx.content_rect().min)
        .interactable(false)
        .show(ctx, |ui| {
            let screen = ctx.content_rect();
            ui.set_min_size(screen.size());
            ui.painter().rect_filled(
                screen,
                CornerRadius::ZERO,
                Color32::from_black_alpha(((if p.light { 92.0 } else { 150.0 }) * progress) as u8),
            );
        });

    let mut clicked_action = None;
    egui::Area::new(Id::unique("oberon-command-palette-panel"))
        .order(Order::Foreground)
        .anchor(
            Align2::CENTER_CENTER,
            vec2(0.0, -70.0 + (1.0 - progress) * 10.0),
        )
        .show(ctx, |ui| {
            ui.set_opacity(progress);
            egui::Frame::new()
                .fill(p.card)
                .stroke(Stroke::new(1.0, p.border_strong))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(egui::Margin::same(16))
                .show(ui, |ui| {
                    ui.set_min_width(520.0);
                    ui.set_max_width(520.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("⌕").size(23.0).color(p.accent));
                        let response =
                            ui.add(
                                egui::TextEdit::singleline(&mut app.command_query)
                                    .id(search_id)
                                    .hint_text(lang.pick(
                                        "Buscar páginas e ações…",
                                        "Search pages and actions…",
                                    ))
                                    .font(fonts::medium(16.0))
                                    .desired_width(f32::INFINITY),
                            );
                        if !response.has_focus() {
                            response.request_focus();
                        }
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(4.0);
                    if available.is_empty() {
                        ui.add_space(12.0);
                        ui.label(
                            egui::RichText::new(
                                lang.pick("Nenhum comando encontrado", "No matching commands"),
                            )
                            .color(p.dim),
                        );
                        ui.add_space(12.0);
                    } else {
                        for (index, command) in available.iter().enumerate() {
                            let selected = index == app.command_selected;
                            let (rect, response) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 46.0),
                                Sense::click(),
                            );
                            if response.hovered() {
                                app.command_selected = index;
                            }
                            let row_fill = if selected {
                                Palette::with_alpha(p.accent, if p.light { 0.13 } else { 0.18 })
                            } else {
                                Color32::TRANSPARENT
                            };
                            ui.painter()
                                .rect_filled(rect, CornerRadius::same(10), row_fill);
                            ui.painter().text(
                                rect.left_top() + vec2(12.0, 11.0),
                                egui::Align2::LEFT_TOP,
                                &command.title,
                                fonts::semibold(13.5),
                                if selected { p.accent } else { p.text },
                            );
                            ui.painter().text(
                                rect.left_bottom() + vec2(12.0, -8.0),
                                egui::Align2::LEFT_BOTTOM,
                                &command.detail,
                                fonts::medium(11.5),
                                p.dim,
                            );
                            if response.clicked() {
                                clicked_action = Some(command.action);
                            }
                        }
                    }
                    ui.add_space(7.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("↑ ↓").color(p.accent));
                        ui.label(
                            egui::RichText::new(lang.pick("navegar", "navigate")).color(p.faint),
                        );
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("↵").color(p.accent));
                        ui.label(egui::RichText::new(lang.pick("executar", "run")).color(p.faint));
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("Esc").color(p.accent));
                        ui.label(egui::RichText::new(lang.pick("fechar", "close")).color(p.faint));
                    });
                });
        });
    if let Some(action) = clicked_action {
        execute(app, ctx, action);
    }
}

#[cfg(test)]
mod tests {
    use super::{matches_search, move_selection};

    #[test]
    fn search_is_case_insensitive_and_includes_keywords() {
        assert!(matches_search(
            "Settings",
            "Open page",
            "settings configuracoes preferences",
            "  CONFIGURACOES  "
        ));
        assert!(matches_search("Help", "Open page", "guide ajuda", "ajuda"));
        assert!(matches_search(
            "Copy address",
            "Clipboard",
            "websocket xbox",
            "clip"
        ));
    }

    #[test]
    fn search_accepts_empty_query_and_reports_no_match() {
        assert!(matches_search("Home", "Open page", "inicio", "  "));
        assert!(!matches_search(
            "Home",
            "Open page",
            "inicio",
            "rumble-pattern"
        ));
    }

    #[test]
    fn selection_wraps_and_handles_empty_results() {
        assert_eq!(move_selection(0, 3, true), 2);
        assert_eq!(move_selection(2, 3, false), 0);
        assert_eq!(move_selection(1, 3, true), 0);
        assert_eq!(move_selection(0, 0, false), 0);
    }
}
