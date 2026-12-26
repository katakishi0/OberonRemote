// Oberon Remote Extended - Rust edition.
// Send the PC game controller to the "Oberon Remote Input" app on Xbox.
#![allow(clippy::too_many_arguments)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use oberon_extended::{app, core};

use std::net::Ipv4Addr;
use std::path::PathBuf;

use app::{App, Page, Preview};
use core::settings::{BackgroundStyle, Lang, Settings, ThemeId};

const HELP: &str = "\
Oberon Remote Extended (Rust edition)

Usage: Oberon.Extended [options]  (binary: oberon-extended)

Options:
  -h, --help              Show this help
  -V, --version           Show version
      --demo              Demo mode: simulated controllers, settings are not saved
      --page <name>       Start on a page (home, network, controllers, experimental, settings, logs, help, about)
      --lang <pt|en>      Override interface language
      --theme <id>        Override theme (xbox, midnight, obsidian, ember, frost)
      --background-style <id>  Preview background: ambient, xmb, orbit, particles, static
      --preview <png>     Render the window offscreen, save a PNG and exit (implies --demo)
      --preview-palette   Open the command palette in the generated preview
      --preview-home-advanced  Open Home's Advanced section in the generated preview
      --preview-ip <IPv4>  Illustrative address for the generated preview only
      --delay <seconds>   Wait before capturing the preview (default 1.6)
      --size <WxH>        Initial window size (default 1280x820)
";

struct Args {
    demo: bool,
    page: Page,
    preview: Option<(PathBuf, f64)>,
    size: [f32; 2],
    lang: Option<Lang>,
    theme: Option<String>,
    background_style: Option<String>,
    preview_ip: Option<Ipv4Addr>,
    preview_palette: bool,
    preview_home_advanced: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        demo: false,
        page: Page::Home,
        preview: None,
        size: [1280.0, 820.0],
        lang: None,
        theme: None,
        background_style: None,
        preview_ip: None,
        preview_palette: false,
        preview_home_advanced: false,
    };
    let mut preview_path: Option<PathBuf> = None;
    let mut delay = 1.6f64;
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{arg} requires a value"));
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("Oberon Remote Extended {}", core::update::VERSION);
                std::process::exit(0);
            }
            "--demo" => args.demo = true,
            "--page" => {
                let name = value()?;
                args.page = Page::parse(&name).ok_or_else(|| format!("unknown page: {name}"))?;
            }
            "--lang" => {
                args.lang = Some(match value()?.as_str() {
                    "pt" | "pt-BR" | "pt_br" => Lang::Pt,
                    "en" => Lang::En,
                    v => return Err(format!("unknown language: {v}")),
                });
            }
            "--theme" => args.theme = Some(value()?),
            "--background-style" => {
                let name = value()?;
                if BackgroundStyle::parse(&name).is_none() {
                    return Err(format!("unknown background style: {name}"));
                }
                args.background_style = Some(name);
            }
            "--preview-ip" => {
                let address = value()?;
                args.preview_ip = Some(
                    address
                        .parse()
                        .map_err(|_| format!("bad preview IP: {address}"))?,
                );
            }
            "--delay" => {
                let v = value()?;
                delay = v.parse().map_err(|_| format!("bad delay: {v}"))?;
            }
            "--size" => {
                let v = value()?;
                let (w, h) = v.split_once('x').ok_or("size must be WxH")?;
                let parse = |t: &str| {
                    t.trim()
                        .parse::<f32>()
                        .map_err(|_| format!("bad size: {v}"))
                };
                args.size = [parse(w)?, parse(h)?];
            }
            "--preview" => preview_path = Some(PathBuf::from(value()?)),
            "--preview-palette" => args.preview_palette = true,
            "--preview-home-advanced" => args.preview_home_advanced = true,
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    args.preview = preview_path.map(|path| (path, delay));
    Ok(args)
}

fn main() -> eframe::Result<()> {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}\n\n{HELP}");
            std::process::exit(2);
        }
    };
    let demo = args.demo || args.preview.is_some();
    let preview = args
        .preview
        .map(|(path, delay)| Preview {
            path,
            delay,
            requested: false,
            saved: None,
            settings_override: None,
            command_palette: args.preview_palette,
            home_advanced: args.preview_home_advanced,
            address_override: args.preview_ip,
        })
        .map(|mut p| {
            let mut s = Settings::load();
            if let Some(lang) = args.lang {
                s.lang = lang;
            }
            if let Some(theme) = args.theme.as_deref().and_then(ThemeId::parse) {
                s.theme = theme;
            }
            if let Some(style) = args
                .background_style
                .as_deref()
                .and_then(BackgroundStyle::parse)
            {
                s.background_style = style;
            }
            p.settings_override = Some(s);
            p
        });

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Oberon Remote Extended")
        .with_app_id("oberon-extended")
        .with_inner_size(args.size)
        .with_min_inner_size([1040.0, 540.0]);
    if let Some(icon) = app::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };
    let page = args.page;
    eframe::run_native(
        "Oberon Remote Extended",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, demo, preview, page)))),
    )
}
