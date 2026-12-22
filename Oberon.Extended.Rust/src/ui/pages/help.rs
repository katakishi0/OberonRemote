//! Help: connection guide and troubleshooting.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Sense, Stroke, Ui};

use crate::app::App;
use crate::ui::anim;
use crate::ui::fonts;
use crate::ui::header;
use crate::ui::icons::{draw as draw_icon, Icon};
use crate::ui::theme::Palette;
use crate::ui::widgets::card_show;

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let lang = app.settings.lang;
    let title = lang.pick("Ajuda", "Help").to_string();
    let subtitle = lang
        .pick(
            "Guia rápido para conectar o controle ao Xbox.",
            "Quick guide to connect your controller to the Xbox.",
        )
        .to_string();
    crate::ui::page_scroll(ui, |ui| {
        header(ui, app, "Guia", &title, &subtitle);
        let steps = [
            (Icon::Cpu, lang.pick("Abra o Oberon Extended no PC", "Open Oberon Extended on your PC"), lang.pick("O servidor inicia sozinho. Se o Windows perguntar, permita o acesso na rede privada.", "The server starts on its own. If Windows asks, allow access on the private network.")),
            (Icon::Gamepad, lang.pick("Conecte o controle", "Connect your controller"), lang.pick("Use USB ou Bluetooth. Xbox, PlayStation e Switch Pro são reconhecidos automaticamente.", "Use USB or Bluetooth. Xbox, PlayStation and Switch Pro pads are detected automatically.")),
            (Icon::Wifi, lang.pick("Abra o Oberon no Xbox", "Open Oberon on the Xbox"), lang.pick("No app Oberon do Xbox, escolha \"Add Remote\" e digite o endereço exibido na tela Início.", "In the Oberon app on Xbox, choose \"Add Remote\" and type the address shown on Home.")),
            (Icon::Check, lang.pick("Conecte e jogue", "Connect and play"), lang.pick("Toque no PC pareado. O indicador fica verde quando o Xbox está usando o controle.", "Tap the paired PC. The indicator turns green when the Xbox uses the controller.")),
        ];
        for (i, (icon, title, text)) in steps.iter().enumerate() {
            let width = ui.available_width();
            card_show(ui, &p, |ui| {
                ui.set_width((width - 40.0).max(40.0));
                let (rect, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
                let painter = ui.painter();
                let c = pos2(rect.left() + 26.0, rect.center().y);
                painter.circle_filled(c, 24.0, Palette::with_alpha(p.accent, 0.12));
                painter.circle_stroke(
                    c,
                    24.0,
                    Stroke::new(1.0, Palette::with_alpha(p.accent, 0.35)),
                );
                draw_icon(
                    painter,
                    Rect::from_center_size(c, vec2(22.0, 22.0)),
                    *icon,
                    p.accent,
                    1.7,
                );
                painter.text(
                    pos2(c.x + 44.0, c.y - 10.0),
                    Align2::LEFT_CENTER,
                    *title,
                    fonts::heading(17.0),
                    p.text,
                );
                painter.text(
                    pos2(c.x + 44.0, c.y + 11.0),
                    Align2::LEFT_CENTER,
                    *text,
                    fonts::medium(13.0),
                    p.dim,
                );
                painter.text(
                    Rect::from_min_max(rect.right_top() - vec2(60.0, -10.0), rect.right_bottom())
                        .right_center(),
                    Align2::RIGHT_CENTER,
                    format!("{:02}", i + 1),
                    fonts::display(26.0),
                    Palette::with_alpha(p.text, 0.08),
                );
            });
            ui.add_space(10.0);
        }
        ui.add_space(6.0);
        crate::ui::widgets::title(
            ui,
            &p,
            lang.pick("Solução de problemas", "Troubleshooting"),
            19.0,
        );
        ui.add_space(6.0);
        faq(app, ui, lang.pick("O Xbox não conecta", "The Xbox won't connect"), lang.pick("Confirme que os dois aparelhos estão na mesma rede Wi‑Fi ou no mesmo roteador. Veja o endereço na tela Início e digite-o exatamente, sem \"ws://\". Se o firewall perguntar, escolha \"Redes privadas\".", "Make sure both devices are on the same Wi-Fi network or router. Copy the address from Home exactly, without \"ws://\". If the firewall asks, choose \"Private networks\"."));
        faq(app, ui, lang.pick("Porta em uso", "Port already in use"), lang.pick("Feche o Oberon Extended original ou outro app que use a porta 26401, ou mude a porta em Configurações → Servidor.", "Close the original Oberon Extended or any app using port 26401, or change the port in Settings → Server."));
        faq(app, ui, lang.pick("Controle Xbox não detectado", "Xbox controller not detected"), lang.pick("Abra Experimental e mude o driver para \"Preferir XInput\". Alguns controles de outras marcas só são detectados pelo XInput.", "Open Experimental and switch the driver to \"Prefer XInput\". Some third-party controllers are only detected through XInput."));
        faq(app, ui, lang.pick("Bateria desconhecida", "Unknown battery"), lang.pick("Alguns controles não informam a bateria. \"Desconhecida\" não significa bateria vazia.", "Some controllers don't report battery level. \"Unknown\" does not mean empty."));
        faq(app, ui, lang.pick("Como usar o teclado", "Using the keyboard"), lang.pick("Em Experimental, ative o controle virtual e pressione F8 para armar. Pressione F8 de novo para desarmar antes de digitar.", "In Experimental, enable the virtual pad and press F8 to arm it. Press F8 again to disarm before typing."));
    });
}

fn faq(app: &App, ui: &mut Ui, question: &str, answer: &str) {
    let p: Palette = app.palette;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 0.0), Sense::hover());
    let _ = rect;
    egui::CollapsingHeader::new(
        egui::RichText::new(question)
            .font(fonts::semibold(14.5))
            .color(p.text),
    )
    .id_salt(question)
    .show(ui, |ui| {
        ui.label(
            egui::RichText::new(answer)
                .font(fonts::medium(13.0))
                .color(p.dim),
        );
    });
    let _ = (
        CornerRadius::same(10),
        anim::ease_out_cubic(1.0),
        Color32::WHITE,
    );
}
