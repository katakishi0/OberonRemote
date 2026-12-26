//! Persisted user preferences (`%APPDATA%\OberonExtendedRust\settings.json` on Windows).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::protocol::{InputOptions, DEFAULT_PORT};
use super::virtual_pad::ACTIONS;
use super::XboxMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Pt,
    En,
}

impl Lang {
    pub fn pick(self, pt: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::Pt => pt,
            Lang::En => en,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeId {
    #[default]
    XboxGreen,
    Midnight,
    Obsidian,
    Ember,
    Frost,
}

impl ThemeId {
    pub const ALL: [ThemeId; 5] = [
        ThemeId::XboxGreen,
        ThemeId::Midnight,
        ThemeId::Obsidian,
        ThemeId::Ember,
        ThemeId::Frost,
    ];

    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            ThemeId::XboxGreen => ("Xbox Verde", "Xbox Green"),
            ThemeId::Midnight => ("Meia-noite", "Midnight"),
            ThemeId::Obsidian => ("Obsidiana", "Obsidian"),
            ThemeId::Ember => ("Brasa", "Ember"),
            ThemeId::Frost => ("Gelo", "Frost"),
        }
    }

    pub fn parse(name: &str) -> Option<ThemeId> {
        Some(match name.to_ascii_lowercase().as_str() {
            "xbox" | "xboxgreen" | "green" | "verde" => ThemeId::XboxGreen,
            "midnight" | "meia-noite" | "meianoite" => ThemeId::Midnight,
            "obsidian" | "obsidiana" => ThemeId::Obsidian,
            "ember" | "brasa" => ThemeId::Ember,
            "frost" | "gelo" => ThemeId::Frost,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BackgroundStyle {
    /// Existing ambient glows and orbs; kept as the upgrade default.
    #[default]
    Ambient,
    /// Flowing ribbons inspired by the PlayStation 3 XMB background.
    Xmb,
    Orbit,
    Particles,
    Static,
}

impl BackgroundStyle {
    pub const ALL: [BackgroundStyle; 5] = [
        BackgroundStyle::Ambient,
        BackgroundStyle::Xmb,
        BackgroundStyle::Orbit,
        BackgroundStyle::Particles,
        BackgroundStyle::Static,
    ];

    pub fn name(self) -> (&'static str, &'static str) {
        match self {
            BackgroundStyle::Ambient => ("Brilho ambiente", "Ambient glow"),
            BackgroundStyle::Xmb => ("Ondas XMB", "XMB waves"),
            BackgroundStyle::Orbit => ("Órbitas", "Orbit"),
            BackgroundStyle::Particles => ("Partículas", "Particles"),
            BackgroundStyle::Static => ("Estático", "Static"),
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value.to_ascii_lowercase().as_str() {
            "ambient" | "glow" | "ambiente" => BackgroundStyle::Ambient,
            "xmb" => BackgroundStyle::Xmb,
            "orbit" | "orbita" | "órbita" => BackgroundStyle::Orbit,
            "particles" | "particulas" | "partículas" => BackgroundStyle::Particles,
            "static" | "off" | "estatico" | "estático" => BackgroundStyle::Static,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyMap {
    keys: BTreeMap<String, u16>,
}

impl Default for KeyMap {
    fn default() -> Self {
        Self {
            keys: ACTIONS
                .iter()
                .map(|a| (a.id.to_string(), a.default))
                .collect(),
        }
    }
}

impl KeyMap {
    pub fn get(&self, id: &str) -> u16 {
        self.keys.get(id).copied().unwrap_or(0)
    }

    pub fn set(&mut self, id: &str, vk: u16) {
        self.keys.insert(id.to_string(), vk);
    }

    /// Fills missing entries so settings from older versions keep working.
    fn complete(&mut self) {
        for a in ACTIONS {
            self.keys.entry(a.id.to_string()).or_insert(a.default);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub theme: ThemeId,
    /// `None` = theme default accent.
    pub accent: Option<[u8; 3]>,
    pub bind_ip: String,
    pub port: u16,
    pub autostart_server: bool,
    pub poll_hz: u32,
    pub deadzone: f32,
    pub sensitivity: f32,
    pub swap_ab: bool,
    pub swap_xy: bool,
    pub invert_left_y: bool,
    pub invert_right_y: bool,
    pub vibration: bool,
    pub turbo_a: bool,
    pub turbo_b: bool,
    pub turbo_hz: u32,
    pub virtual_enabled: bool,
    pub mouse_aim: bool,
    pub xbox_mode: XboxMode,
    pub background_xinput: bool,
    pub keymap: KeyMap,
    pub animations: bool,
    pub background_style: BackgroundStyle,
    pub show_logs_home: bool,
    pub reduce_motion: bool,
    pub minimize_on_close: bool,
    pub auto_update: bool,
    /// 0.20–0.70; higher values let more of the animated backdrop show through.
    pub card_transparency: f32,
    /// 0.20–0.70; independent opacity control for toast notifications.
    pub toast_transparency: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            lang: Lang::default(),
            theme: ThemeId::default(),
            accent: None,
            bind_ip: "0.0.0.0".into(),
            port: DEFAULT_PORT,
            autostart_server: true,
            poll_hz: 120,
            deadzone: 0.10,
            sensitivity: 1.0,
            swap_ab: false,
            swap_xy: false,
            invert_left_y: false,
            invert_right_y: false,
            vibration: true,
            turbo_a: false,
            turbo_b: false,
            turbo_hz: 8,
            virtual_enabled: false,
            mouse_aim: false,
            xbox_mode: XboxMode::Auto,
            background_xinput: true,
            keymap: KeyMap::default(),
            animations: true,
            background_style: BackgroundStyle::default(),
            show_logs_home: true,
            reduce_motion: false,
            minimize_on_close: false,
            auto_update: true,
            card_transparency: 0.45,
            toast_transparency: 0.55,
        }
    }
}

impl Settings {
    /// Applies conservative operational defaults without changing language,
    /// appearance, animation, or accessibility preferences.
    pub fn apply_recommended(&mut self) {
        self.bind_ip = "0.0.0.0".into();
        self.port = DEFAULT_PORT;
        self.autostart_server = true;
        self.poll_hz = 120;
        self.deadzone = 0.10;
        self.sensitivity = 1.0;
        self.swap_ab = false;
        self.swap_xy = false;
        self.invert_left_y = false;
        self.invert_right_y = false;
        self.vibration = true;
        self.turbo_a = false;
        self.turbo_b = false;
        self.turbo_hz = 8;
        self.virtual_enabled = false;
        self.mouse_aim = false;
        self.xbox_mode = XboxMode::Auto;
        self.background_xinput = true;
        self.auto_update = true;
    }

    pub fn input_options(&self) -> InputOptions {
        InputOptions {
            poll_hz: self.poll_hz,
            deadzone: self.deadzone,
            swap_ab: self.swap_ab,
            swap_xy: self.swap_xy,
            invert_left_y: self.invert_left_y,
            invert_right_y: self.invert_right_y,
            vibration: self.vibration,
            turbo_a: self.turbo_a,
            turbo_b: self.turbo_b,
            turbo_hz: self.turbo_hz,
            sensitivity: self.sensitivity,
        }
    }

    pub fn dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("OberonExtendedRust")
    }

    pub fn path() -> PathBuf {
        Self::dir().join("settings.json")
    }

    pub fn load() -> Self {
        match std::fs::read_to_string(Self::path()) {
            Ok(text) => match serde_json::from_str::<Settings>(&text) {
                Ok(mut s) => {
                    s.keymap.complete();
                    s.port = s.port.clamp(1, 65535);
                    s.poll_hz = if matches!(s.poll_hz, 60 | 120 | 250) {
                        s.poll_hz
                    } else {
                        120
                    };
                    s.deadzone = s.deadzone.clamp(0.0, 0.35);
                    s.sensitivity = s.sensitivity.clamp(0.5, 1.5);
                    s.turbo_hz = s.turbo_hz.clamp(2, 15);
                    s.card_transparency = s.card_transparency.clamp(0.20, 0.70);
                    s.toast_transparency = s.toast_transparency.clamp(0.20, 0.70);
                    s
                }
                Err(e) => {
                    eprintln!("settings.json inválido ({e}); usando padrões.");
                    Settings::default()
                }
            },
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self) {
        let dir = Self::dir();
        let _ = std::fs::create_dir_all(&dir);
        let path = Self::path();
        let tmp = path.with_extension("json.tmp");
        if let Ok(text) = serde_json::to_string_pretty(self) {
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(tmp, path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_defaults() {
        let s = Settings {
            deadzone: 0.2,
            ..Default::default()
        };
        let text = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(s, back);
        assert_eq!(back.keymap.get("move_up"), b'W' as u16);
        assert_eq!(back.keymap.get("a"), b'J' as u16);
        assert_eq!(back.keymap.get("lt"), 1);
        let partial: Settings = serde_json::from_str(r#"{"deadzone":0.3}"#).unwrap();
        assert_eq!(partial.deadzone, 0.3);
        assert_eq!(partial.port, DEFAULT_PORT);
        assert!(partial.background_xinput);
        assert_eq!(partial.card_transparency, 0.45);
        assert_eq!(partial.toast_transparency, 0.55);
        assert_eq!(partial.background_style, BackgroundStyle::Ambient);
        assert!(!partial.minimize_on_close);
        assert!(partial.auto_update);
        let disabled: Settings = serde_json::from_str(r#"{"background_xinput":false}"#).unwrap();
        assert!(!disabled.background_xinput);
    }

    #[test]
    fn transparency_preferences_roundtrip() {
        let s = Settings {
            card_transparency: 0.60,
            toast_transparency: 0.35,
            ..Default::default()
        };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s, back);
        assert_eq!(back.card_transparency, 0.60);
        assert_eq!(back.toast_transparency, 0.35);
    }

    #[test]
    fn background_and_close_preferences_roundtrip() {
        let s = Settings {
            background_style: BackgroundStyle::Xmb,
            minimize_on_close: true,
            ..Default::default()
        };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(s, back);
        assert_eq!(BackgroundStyle::parse("XMB"), Some(BackgroundStyle::Xmb));
        assert_eq!(BackgroundStyle::parse("off"), Some(BackgroundStyle::Static));
    }

    #[test]
    fn recommended_profile_preserves_appearance_and_accessibility() {
        let mut settings = Settings {
            lang: Lang::En,
            theme: ThemeId::Frost,
            accent: Some([20, 30, 40]),
            background_style: BackgroundStyle::Xmb,
            animations: false,
            reduce_motion: true,
            minimize_on_close: true,
            port: 39000,
            turbo_a: true,
            auto_update: false,
            ..Default::default()
        };
        settings.apply_recommended();
        assert_eq!(settings.port, DEFAULT_PORT);
        assert!(settings.autostart_server);
        assert_eq!(settings.poll_hz, 120);
        assert!(!settings.turbo_a);
        assert!(settings.auto_update);
        assert_eq!(settings.lang, Lang::En);
        assert_eq!(settings.theme, ThemeId::Frost);
        assert_eq!(settings.accent, Some([20, 30, 40]));
        assert_eq!(settings.background_style, BackgroundStyle::Xmb);
        assert!(!settings.animations);
        assert!(settings.reduce_motion);
        assert!(settings.minimize_on_close);
    }
}
