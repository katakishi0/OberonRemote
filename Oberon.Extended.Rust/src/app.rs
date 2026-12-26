//! Application state, per-frame logic, server control, toasts and preview mode.

use std::collections::VecDeque;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use egui::{Color32, TextureHandle};
use parking_lot::RwLock;

use crate::core::input;
use crate::core::protocol::DEFAULT_PORT;
use crate::core::server::{self, Server, ServerState};
use crate::core::settings::{Lang, Settings, ThemeId};
use crate::core::update::UpdateResult;
use crate::core::{net, Event, Family, PadView, Runtime};
use crate::ui::anim::{self, Spring};
use crate::ui::icons::Icon;
use crate::ui::theme::{palette, Palette};
use crate::ui::{self, toasts::Toast, widgets::PadVisual};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Home,
    Network,
    Controllers,
    Experimental,
    Settings,
    Logs,
    Help,
    About,
}

impl Page {
    pub const ALL: [Page; 8] = [
        Page::Home,
        Page::Network,
        Page::Controllers,
        Page::Experimental,
        Page::Settings,
        Page::Logs,
        Page::Help,
        Page::About,
    ];

    pub fn label(self, lang: Lang) -> &'static str {
        match self {
            Page::Home => lang.pick("Início", "Home"),
            Page::Network => lang.pick("Rede", "Network"),
            Page::Controllers => lang.pick("Controles", "Controllers"),
            Page::Experimental => lang.pick("Experimental", "Experimental"),
            Page::Settings => lang.pick("Configurações", "Settings"),
            Page::Logs => lang.pick("Registro", "Logs"),
            Page::Help => lang.pick("Ajuda", "Help"),
            Page::About => lang.pick("Sobre", "About"),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Page::Home => Icon::Home,
            Page::Network => Icon::Wifi,
            Page::Controllers => Icon::Gamepad,
            Page::Experimental => Icon::Keyboard,
            Page::Settings => Icon::Sliders,
            Page::Logs => Icon::Terminal,
            Page::Help => Icon::Help,
            Page::About => Icon::Info,
        }
    }

    pub fn parse(name: &str) -> Option<Page> {
        Some(match name.to_ascii_lowercase().as_str() {
            "home" | "inicio" | "início" => Page::Home,
            "network" | "rede" => Page::Network,
            "controllers" | "controles" => Page::Controllers,
            "experimental" => Page::Experimental,
            "settings" | "configuracoes" | "configurações" => Page::Settings,
            "logs" | "registro" => Page::Logs,
            "help" | "ajuda" => Page::Help,
            "about" | "sobre" => Page::About,
            _ => return None,
        })
    }
}

pub enum Modal {
    RestoreDefaults,
    ClearLogs,
    #[allow(dead_code)]
    Cancel,
}

pub struct PadSmooth {
    pub sticks: [[f32; 4]; 4],
    pub triggers: [[f32; 2]; 4],
    pub buttons: [[f32; 15]; 4],
    pub connected: [f32; 4],
    pub guide_flash: [f64; 4],
}

impl Default for PadSmooth {
    fn default() -> Self {
        Self {
            sticks: [[0.0; 4]; 4],
            triggers: [[0.0; 2]; 4],
            buttons: [[0.0; 15]; 4],
            connected: [0.0; 4],
            guide_flash: [-10.0; 4],
        }
    }
}

pub struct RateMeter {
    pub last_total: u64,
    pub last_at: f64,
    pub rps: f32,
    pub history: VecDeque<f32>,
    pub display_total: f32,
}

impl RateMeter {
    fn new() -> Self {
        Self {
            last_total: 0,
            last_at: 0.0,
            rps: 0.0,
            history: VecDeque::from(vec![0.0; 48]),
            display_total: 0.0,
        }
    }
}

pub struct Preview {
    pub path: PathBuf,
    pub delay: f64,
    pub requested: bool,
    pub saved: Option<Arc<Mutex<bool>>>,
    /// Optional settings used instead of the user's file (CI screenshots).
    pub settings_override: Option<Settings>,
    /// Open the command palette in a deterministic UI preview.
    pub command_palette: bool,
    /// Open the Home advanced disclosure in a deterministic UI preview.
    pub home_advanced: bool,
    /// Optional illustrative LAN address; never used outside preview mode.
    pub address_override: Option<Ipv4Addr>,
}

pub struct App {
    pub rt: Arc<Runtime>,
    pub settings: Settings,
    pub palette: Palette,
    pub theme_key: (ThemeId, Option<[u8; 3]>),
    pub logo: Option<TextureHandle>,
    pub server: Option<Server>,
    pub server_error: Option<String>,
    pub started_once: bool,
    pub page: Page,
    pub prev_page: Option<(Page, f64)>,
    pub nav_spring: Spring,
    pub nav_initialized: bool,
    pub toasts: Vec<Toast>,
    pub modal: Option<Modal>,
    pub modal_at: f64,
    pub rebinding: Option<&'static str>,
    pub update_rx: Option<std::sync::mpsc::Receiver<UpdateResult>>,
    pub update: Option<Result<UpdateResult, ()>>,
    pub auto_update_in_flight: bool,
    pub auto_update_cancelled: bool,
    pub update_restart_requested: bool,
    pub copied: Option<(String, f64)>,
    pub smooth: PadSmooth,
    pub rate: RateMeter,
    pub pads: Arc<RwLock<[PadView; 4]>>,
    pub dt: f32,
    pub time: f64,
    pub dirty_at: Option<f64>,
    pub log_cache: Option<(u64, Vec<crate::core::LogLine>)>,
    pub local_ips: Vec<Ipv4Addr>,
    pub ips_at: f64,
    pub preview: Option<Preview>,
    pub uptime_start: Option<Instant>,
    pub connected_since: Option<Instant>,
    /// Demo/preview mode: never persist settings.
    pub demo: bool,
    /// (start time, duration) of each slot's last rumble test, for the shake animation.
    pub rumble_test_at: [Option<(f64, f32)>; 4],
    /// Selected test pattern on the Controllers page.
    pub rumble_pattern: crate::core::TestPattern,
    pub command_palette_open: bool,
    pub command_palette_at: f64,
    pub command_query: String,
    pub command_selected: usize,
    pub(crate) command_focus_restore: Option<egui::Id>,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        demo: bool,
        preview: Option<Preview>,
        start_page: Page,
    ) -> Self {
        let settings = preview
            .as_ref()
            .and_then(|p| p.settings_override.clone())
            .unwrap_or_else(Settings::load);
        let rt = Runtime::new(demo);
        rt.background_xinput
            .store(settings.background_xinput, Ordering::Relaxed);
        crate::ui::fonts::install(&cc.egui_ctx);
        let theme_key = (settings.theme, settings.accent);
        let mut palette = palette(settings.theme, settings.accent);
        palette.surface_alpha = 1.0 - settings.card_transparency;
        let logo = load_icon_texture(&cc.egui_ctx, palette.accent);
        input::spawn(rt.clone());
        let command_palette_open = preview.as_ref().is_some_and(|p| p.command_palette);
        let preview_ip = preview.as_ref().and_then(|p| p.address_override);
        let local_ips = preview_ip
            .map(|ip| vec![ip])
            .unwrap_or_else(net::local_ipv4_addresses);
        let app = Self {
            rt,
            palette,
            theme_key,
            logo,
            settings,
            server: None,
            server_error: None,
            started_once: false,
            page: start_page,
            prev_page: None,
            nav_spring: Spring::new(start_page_index(start_page)),
            nav_initialized: false,
            toasts: Vec::new(),
            modal: None,
            modal_at: 0.0,
            rebinding: None,
            update_rx: None,
            update: None,
            auto_update_in_flight: false,
            auto_update_cancelled: false,
            update_restart_requested: false,
            copied: None,
            smooth: PadSmooth::default(),
            rate: RateMeter::new(),
            pads: Arc::new(RwLock::new(Default::default())),
            dt: 0.016,
            time: 0.0,
            dirty_at: None,
            log_cache: None,
            local_ips,
            ips_at: 0.0,
            preview,
            uptime_start: None,
            connected_since: None,
            demo,
            rumble_test_at: [None; 4],
            rumble_pattern: crate::core::TestPattern::default(),
            command_palette_open,
            command_palette_at: 0.0,
            command_query: String::new(),
            command_selected: 0,
            command_focus_restore: None,
        };
        app.rt.logs.push(
            crate::core::LogLevel::Info,
            format!(
                "Oberon Remote Extended (Rust) v{}",
                crate::core::update::VERSION
            ),
        );
        app.rt.logs.push(
            crate::core::LogLevel::Info,
            format!(
                "Computador: {} · {}",
                net::machine_name(),
                std::env::consts::OS
            ),
        );
        app
    }

    pub fn t(&self, pt: &'static str, en: &'static str) -> &'static str {
        self.settings.lang.pick(pt, en)
    }

    pub fn toast(&mut self, kind: ToastKind, title: impl Into<String>, body: impl Into<String>) {
        self.toasts
            .push(Toast::new(kind, title.into(), body.into(), self.time));
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn open_modal(&mut self, modal: Modal) {
        self.modal = Some(modal);
        self.modal_at = self.time;
    }

    pub fn mark_dirty(&mut self) {
        self.dirty_at = Some(self.time);
    }

    pub fn set_page(&mut self, page: Page) {
        if page == self.page {
            return;
        }
        self.prev_page = Some((self.page, self.time));
        self.page = page;
    }

    pub fn set_lang(&mut self, lang: Lang) {
        if self.settings.lang != lang {
            self.settings.lang = lang;
            self.mark_dirty();
        }
    }

    pub fn refresh_palette(&mut self, ctx: &egui::Context) {
        let key = (self.settings.theme, self.settings.accent);
        if key != self.theme_key {
            self.theme_key = key;
            self.palette = palette(key.0, key.1);
            self.logo = load_icon_texture(ctx, self.palette.accent);
        }
        self.palette.surface_alpha = 1.0 - self.settings.card_transparency.clamp(0.20, 0.70);
        ui::theme::apply_style(ctx, &self.palette);
    }

    pub fn is_running(&self) -> bool {
        self.server.is_some()
    }

    pub fn start_server(&mut self) {
        if self.server.is_some() {
            return;
        }
        let bind: Ipv4Addr = match self.settings.bind_ip.trim().parse() {
            Ok(ip) => ip,
            Err(_) => Ipv4Addr::UNSPECIFIED,
        };
        if !server::is_local_bind_address(bind) {
            let msg = format!("O endereço {bind} não pertence a este computador.");
            self.rt.logs.push(crate::core::LogLevel::Error, msg.clone());
            self.server_error = Some(msg);
            return;
        }
        match Server::start(
            self.rt.server.clone(),
            self.rt.bus.clone(),
            self.rt.log(),
            bind,
            self.settings.port,
        ) {
            Ok(server) => {
                self.server = Some(server);
                self.server_error = None;
                self.uptime_start = Some(Instant::now());
                let title = self.t("Servidor iniciado", "Server started").to_string();
                // The full endpoint remains visible and copyable on Home; the
                // toast reports status without repeating a noisy ws:// address.
                self.toast(ToastKind::Success, title, "");
            }
            Err(e) => {
                let hint = match e.kind() {
                    std::io::ErrorKind::AddrInUse => {
                        " (porta em uso — o app original pode estar aberto)"
                    }
                    std::io::ErrorKind::PermissionDenied => {
                        " (permissão negada — permita na rede privada do firewall)"
                    }
                    _ => "",
                };
                let msg = format!("Não foi possível iniciar o servidor: {e}{hint}");
                self.rt.logs.push(crate::core::LogLevel::Error, msg.clone());
                self.server_error = Some(msg.clone());
                let title = self.t("Falha ao iniciar", "Failed to start").to_string();
                self.toast(ToastKind::Error, title, msg);
            }
        }
    }

    pub fn stop_server(&mut self) {
        if let Some(mut server) = self.server.take() {
            server.stop();
        }
        self.connected_since = None;
        self.uptime_start = None;
        let title = self.t("Servidor parado", "Server stopped").to_string();
        self.toast(ToastKind::Info, title, "");
    }

    fn pump_events(&mut self) {
        for event in self.rt.bus.drain() {
            match event {
                Event::ClientConnected { addr } => {
                    self.connected_since = Some(Instant::now());
                    let title = self.t("Xbox conectado", "Xbox connected").to_string();
                    self.toast(ToastKind::Success, title, addr);
                }
                Event::ClientDisconnected { addr } => {
                    self.connected_since = None;
                    let title = self.t("Xbox desconectado", "Xbox disconnected").to_string();
                    self.toast(ToastKind::Warn, title, addr);
                }
                Event::ControllerConnected { name, .. } => {
                    let title = self
                        .t("Controle conectado", "Controller connected")
                        .to_string();
                    self.toast(ToastKind::Info, title, name);
                }
                Event::ControllerDisconnected { name, .. } => {
                    let title = self
                        .t("Controle desconectado", "Controller disconnected")
                        .to_string();
                    self.toast(ToastKind::Warn, title, name);
                }
                Event::InputError { message } => {
                    self.toast(
                        ToastKind::Error,
                        self.t("Erro de entrada", "Input error"),
                        message,
                    );
                }
            }
        }
    }

    fn sync_runtime(&mut self) {
        *self.rt.options.write() = self.settings.input_options();
        self.rt
            .virtual_enabled
            .store(self.settings.virtual_enabled, Ordering::Relaxed);
        self.rt
            .mouse_aim
            .store(self.settings.mouse_aim, Ordering::Relaxed);
        self.rt
            .background_xinput
            .store(self.settings.background_xinput, Ordering::Relaxed);
        self.rt.xbox_mode.store(
            match self.settings.xbox_mode {
                crate::core::XboxMode::Auto => 0,
                crate::core::XboxMode::PreferXInput => 1,
                crate::core::XboxMode::SdlOnly => 2,
            },
            Ordering::Relaxed,
        );
        let mut keymap = self.rt.keymap.write();
        if *keymap != self.settings.keymap {
            *keymap = self.settings.keymap.clone();
        }
    }

    fn update_visuals(&mut self, dt: f32) {
        let views = self.rt.pads.read().clone();
        *self.pads.write() = views.clone();
        let rate = 22.0;
        for (i, view) in views.iter().enumerate() {
            let target = if view.connected { 1.0 } else { 0.0 };
            self.smooth.connected[i] = anim::approach(self.smooth.connected[i], target, dt, 8.0);
            let (lx, ly) = view.input.left_stick();
            let (rx, ry) = view.input.right_stick();
            let s = &mut self.smooth.sticks[i];
            s[0] = anim::approach(s[0], lx, dt, rate);
            s[1] = anim::approach(s[1], ly, dt, rate);
            s[2] = anim::approach(s[2], rx, dt, rate);
            s[3] = anim::approach(s[3], ry, dt, rate);
            let t = &mut self.smooth.triggers[i];
            t[0] = anim::approach(t[0], view.input.lt as f32 / 32767.0, dt, rate);
            t[1] = anim::approach(t[1], view.input.rt as f32 / 32767.0, dt, rate);
            let map = [0u32, 1, 2, 3, 9, 10, 6, 4, 7, 8, 11, 12, 13, 14, 5];
            for (j, bit) in map.iter().enumerate() {
                let target = if view.input.pressed(*bit) { 1.0 } else { 0.0 };
                self.smooth.buttons[i][j] =
                    anim::approach(self.smooth.buttons[i][j], target, dt, 30.0);
            }
            if self.smooth.buttons[i][14] > 0.5 && self.time - self.smooth.guide_flash[i] > 0.6 {
                self.smooth.guide_flash[i] = self.time;
            }
        }
        // request rate meter
        let total = self.rt.server.requests();
        if self.time - self.rate.last_at >= 0.25 {
            let delta = total.saturating_sub(self.rate.last_total) as f32;
            let rps = delta / (self.time - self.rate.last_at).max(0.01) as f32;
            self.rate.rps = anim::approach(self.rate.rps, rps, dt, 10.0);
            self.rate.history.push_back(rps);
            while self.rate.history.len() > 48 {
                self.rate.history.pop_front();
            }
            self.rate.last_total = total;
            self.rate.last_at = self.time;
        }
        self.rate.display_total = anim::approach(self.rate.display_total, total as f32, dt, 6.0);
        if (self.rate.display_total - total as f32).abs() < 0.5 {
            self.rate.display_total = total as f32;
        }
    }

    pub fn pad_visual(&self, slot: usize, family: Family, rumble: [u8; 2]) -> PadVisual {
        let game = rumble.iter().copied().max().unwrap_or(0) as f32 / 255.0;
        let sm = &self.smooth;
        PadVisual {
            connected: sm.connected[slot] > 0.02,
            lx: sm.sticks[slot][0],
            ly: sm.sticks[slot][1],
            rx: sm.sticks[slot][2],
            ry: sm.sticks[slot][3],
            lt: sm.triggers[slot][0],
            rt: sm.triggers[slot][1],
            buttons: sm.buttons[slot],
            family_color: family_color(family, &self.palette),
            family,
            shake: self.rumble_pulse(slot).max(game * 0.45),
        }
    }

    /// Shake amount (0..1) while a rumble test is playing on this slot.
    pub fn rumble_pulse(&self, slot: usize) -> f32 {
        match self.rumble_test_at[slot.min(3)] {
            Some((at, duration)) => {
                let t = (self.time - at) as f32 / duration.max(0.1);
                if t < 1.0 {
                    (1.0 - t).max(0.0)
                } else {
                    0.0
                }
            }
            None => 0.0,
        }
    }

    /// Starts a rumble test on `slot` (pads on gilrs and XInput alike).
    pub fn test_rumble(&mut self, slot: usize) -> bool {
        let connected = self.pads.read().get(slot).is_some_and(|v| v.connected);
        if !connected {
            let title = self
                .t("Nenhum controle no slot", "No controller in slot")
                .to_string();
            let body = format!(
                "{} {}",
                slot + 1,
                self.t(
                    "conecte um controle primeiro.",
                    "connect a controller first."
                )
            );
            self.toast(ToastKind::Warn, title, body);
            return false;
        }
        let pattern = self.rumble_pattern;
        self.rumble_test_at[slot.min(3)] = Some((self.time, pattern.duration().as_secs_f32()));
        self.rt.test_rumble(slot, pattern);
        let title = self.t("Teste de vibração", "Rumble test").to_string();
        let body = format!(
            "{} {} · {}",
            self.t("Slot", "Slot"),
            slot + 1,
            pattern.label(self.settings.lang)
        );
        self.toast(ToastKind::Info, title, body);
        true
    }

    pub fn uptime(&self) -> Option<std::time::Duration> {
        self.uptime_start.map(|t| t.elapsed())
    }

    pub fn check_updates(&mut self) {
        if self.update_rx.is_none() {
            self.update_rx = Some(crate::core::update::check_async(
                self.settings.lang == Lang::Pt,
                false,
            ));
        }
    }

    pub fn check_updates_auto(&mut self) {
        if self.update_rx.is_none() && self.settings.auto_update && !self.demo {
            self.auto_update_in_flight = true;
            self.auto_update_cancelled = false;
            self.update_rx = Some(crate::core::update::check_async(
                self.settings.lang == Lang::Pt,
                true,
            ));
        }
    }

    fn handle_preview(&mut self, ctx: &egui::Context) {
        let Some(preview) = self.preview.as_mut() else {
            return;
        };
        if preview.saved.as_ref().is_some_and(|s| *s.lock().unwrap()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !preview.requested && self.time >= preview.delay {
            preview.requested = true;
            let path = preview.path.clone();
            let done = Arc::new(Mutex::new(false));
            let done_cb = done.clone();
            let ctx_cb = ctx.clone();
            eprintln!("[preview] capturando frame em {path:?}");
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |img| {
                    let color = image::RgbaImage::from_raw(
                        img.width() as u32,
                        img.height() as u32,
                        img.as_raw().to_vec(),
                    )
                    .unwrap();
                    match color.save(&path) {
                        Ok(()) => eprintln!(
                            "[preview] salvo {path:?} ({}x{})",
                            img.width(),
                            img.height()
                        ),
                        Err(e) => eprintln!("[preview] erro ao salvar: {e}"),
                    }
                    *done_cb.lock().unwrap() = true;
                    ctx_cb.request_repaint();
                }),
            ));
            preview.saved = Some(done);
        }
        ctx.request_repaint();
    }

    fn frame_ui(&mut self, ui: &mut egui::Ui) {
        let p = self.palette;
        ui::background::paint(
            ui,
            &p,
            self.time,
            self.settings.reduce_motion || !self.settings.animations,
            self.settings.theme == ThemeId::XboxGreen,
            self.settings.background_style,
        );
        let width = ui.available_width();
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ui.max_rect()));
        child.set_width(width);
        let mut full = ui.allocate_ui_with_layout(
            ui.available_size(),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                ui::nav::show(self, ui);
                ui.allocate_ui_with_layout(
                    ui.available_size(),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        self.page_area(ui);
                    },
                );
            },
        );
        let _ = &mut full;
    }

    fn page_area(&mut self, ui: &mut egui::Ui) {
        let t = (self.time - self.prev_page.map_or(0.0, |(_, at)| at)) as f32;
        let duration = if self.settings.reduce_motion {
            0.0
        } else {
            0.32
        };
        let progress = if duration == 0.0 {
            1.0
        } else {
            (t / duration).clamp(0.0, 1.0)
        };
        let entrance = anim::ease_out_cubic(progress);
        let offset = egui::vec2(
            (1.0 - anim::ease_out_expo(progress)) * 16.0,
            (1.0 - entrance) * 5.0,
        );
        // Paint the leaving page faded below the entering one.
        if let Some((prev, at)) = self.prev_page {
            if self.time - at < duration as f64 {
                let fade = 1.0 - anim::ease_out_cubic((self.time - at) as f32 / duration.max(0.01));
                let rect = ui.max_rect();
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).invisible());
                child.disable();
                child.set_opacity(fade * 0.6);
                ui::pages::show(self, &mut child, prev);
                ui.painter().rect_filled(rect, 0, Color32::TRANSPARENT);
            } else {
                self.prev_page = None;
            }
        }
        let rect = ui.max_rect().translate(offset);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        child.set_opacity(entrance);
        ui::pages::show(self, &mut child, self.page);
    }
}

pub fn start_page_index(page: Page) -> f32 {
    Page::ALL.iter().position(|p| *p == page).unwrap_or(0) as f32
}

pub fn family_color(family: Family, p: &Palette) -> Color32 {
    match family {
        Family::Xbox => Color32::from_rgb(0x5B, 0xC9, 0x4A),
        Family::PlayStation => Color32::from_rgb(0x3D, 0x8B, 0xF7),
        Family::Nintendo => Color32::from_rgb(0xE6, 0x00, 0x12),
        Family::Virtual => Color32::from_rgb(0xF5, 0xA5, 0x24),
        Family::Other => Color32::from_rgb(0x2E, 0xCF, 0xC0),
        Family::Unknown => p.faint,
    }
}

pub fn family_name(family: Family) -> &'static str {
    match family {
        Family::Xbox => "Xbox",
        Family::PlayStation => "PlayStation",
        Family::Nintendo => "Nintendo",
        Family::Virtual => "Teclado",
        Family::Other => "Genérico",
        Family::Unknown => "",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Info,
    Warn,
    Error,
}

impl From<ToastKind> for Color32 {
    fn from(kind: ToastKind) -> Self {
        match kind {
            ToastKind::Success => Color32::from_rgb(0x3D, 0xDC, 0x84),
            ToastKind::Info => Color32::from_rgb(0x4D, 0x8D, 0xFF),
            ToastKind::Warn => Color32::from_rgb(0xFF, 0xB0, 0x20),
            ToastKind::Error => Color32::from_rgb(0xFF, 0x5A, 0x5F),
        }
    }
}

fn load_icon_texture(ctx: &egui::Context, accent: Color32) -> Option<TextureHandle> {
    let bytes = include_bytes!("../assets/icon.png");
    let mut img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .to_rgba8();
    // The vertical spine stays white. Only the green strokes that form the E
    // follow the selected theme; the separate dot and wordmark are untouched.
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let [r, g, b, _] = pixel.0;
        let in_e_stroke = (((48..78).contains(&y) || (178..208).contains(&y))
            && (74..205).contains(&x))
            || ((114..142).contains(&y) && (74..181).contains(&x));
        if in_e_stroke && g > 100 && g as u16 > r as u16 * 11 / 10 && g as u16 > b as u16 * 9 / 10 {
            let lift = 0.72 + (g as f32 / 255.0) * 0.28;
            pixel.0[0] = (accent.r() as f32 * lift).min(255.0) as u8;
            pixel.0[1] = (accent.g() as f32 * lift).min(255.0) as u8;
            pixel.0[2] = (accent.b() as f32 * lift).min(255.0) as u8;
        }
    }
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    );
    Some(ctx.load_texture("logo", color, egui::TextureOptions::LINEAR))
}

pub fn window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .to_rgba8();
    Some(egui::IconData {
        rgba: img.as_raw().clone(),
        width: img.width(),
        height: img.height(),
    })
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.demo
            && !self.update_restart_requested
            && self.settings.minimize_on_close
            && ctx.input(|i| i.viewport().close_requested())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        let now = ctx.input(|i| i.time);
        let dt = if self.time == 0.0 {
            0.016
        } else {
            ((now - self.time) as f32).clamp(0.001, 0.1)
        };
        self.dt = dt;
        self.time = now;

        self.pump_events();
        self.sync_runtime();
        if !self.started_once {
            self.started_once = true;
            if self.settings.autostart_server {
                self.start_server();
            }
            if self.settings.auto_update && !self.demo {
                self.check_updates_auto();
            }
        }
        if self.time - self.ips_at > 5.0 {
            self.ips_at = self.time;
            self.local_ips = net::local_ipv4_addresses();
        }
        self.update_visuals(dt);
        Toast::tick(&mut self.toasts, self.time);
        if let Some((_, at)) = self.copied {
            if self.time - at > 2.0 {
                self.copied = None;
            }
        }
        if let Some(rx) = self.update_rx.as_ref() {
            match rx.try_recv() {
                Ok(result) => {
                    let mut result = result;
                    if let Some(staged) = result.staged_executable.take() {
                        if self.settings.auto_update && !self.auto_update_cancelled && !self.demo {
                            match crate::core::update::launch_staged_update(&staged) {
                                Ok(()) => {
                                    self.update_restart_requested = true;
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                                Err(error) => {
                                    let _ = std::fs::remove_file(staged);
                                    result.status_pt = format!("Pacote verificado, mas não foi possível reiniciar: {error}");
                                    result.status_en = format!("Package verified, but restart could not be started: {error}");
                                }
                            }
                        } else {
                            let _ = std::fs::remove_file(staged);
                            result.status_pt =
                                "Atualização cancelada porque a opção foi desativada.".into();
                            result.status_en =
                                "Update canceled because the option was turned off.".into();
                        }
                    }
                    let pt = self.settings.lang == Lang::Pt;
                    let text = if pt {
                        result.status_pt.clone()
                    } else {
                        result.status_en.clone()
                    };
                    self.rt
                        .logs
                        .push(crate::core::LogLevel::Info, format!("Atualizações: {text}"));
                    let retry_auto = self.auto_update_in_flight
                        && self.auto_update_cancelled
                        && self.settings.auto_update
                        && !self.demo;
                    self.auto_update_in_flight = false;
                    self.auto_update_cancelled = false;
                    self.update = Some(Ok(result));
                    self.update_rx = None;
                    if retry_auto {
                        self.check_updates_auto();
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.update_rx = None;
                    self.auto_update_in_flight = false;
                    self.auto_update_cancelled = false;
                    self.update = Some(Err(()));
                }
                Err(_) => {}
            }
        }
        if let Some(at) = self.dirty_at {
            if self.time - at > 0.5 {
                if !self.demo {
                    self.settings.save();
                }
                self.dirty_at = None;
            }
        }
        self.handle_preview(ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.refresh_palette(&ctx);
        self.handle_shortcuts(&ctx);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.palette.bg)
                    .inner_margin(egui::Margin::ZERO),
            )
            .show(ui, |ui| {
                self.frame_ui(ui);
            });
        ui::toasts::show(self, &ctx);
        ui::modal::show(self, &ctx);
        ui::command_palette::show(self, &ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.palette.bg.to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.demo {
            self.settings.save();
        }
        self.rt.shutdown.store(true, Ordering::Relaxed);
        if let Some(mut s) = self.server.take() {
            s.stop();
        }
        // Give the input worker a moment to release the pads.
        std::thread::sleep(std::time::Duration::from_millis(120));
    }
}

impl App {
    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let rebinding = self.rebinding.is_some();
        let focused = ctx.memory(|m| m.focused());
        let open_palette = ctx.input(|i| i.key_pressed(egui::Key::K) && i.modifiers.command);
        if open_palette && !rebinding && self.modal.is_none() && !ctx.egui_wants_keyboard_input() {
            self.command_focus_restore = focused;
            self.command_palette_open = true;
            self.command_palette_at = self.time;
            self.command_query.clear();
            self.command_selected = 0;
        }
        if self.command_palette_open || self.modal.is_some() {
            return;
        }
        if focused.is_some() && !rebinding {
            return;
        }
        if rebinding {
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Num1) && i.modifiers.command {
                self.set_page(Page::Home);
            }
            if i.key_pressed(egui::Key::Num2) && i.modifiers.command {
                self.set_page(Page::Controllers);
            }
        });
    }
}

pub const _PORT: u16 = DEFAULT_PORT;
pub const _UNUSED_SERVERSTATE: fn() -> Arc<ServerState> = ServerState::new;
