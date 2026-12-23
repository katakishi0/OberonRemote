//! Palettes, accent presets and the global egui style.
#![allow(dead_code)]

use egui::{Color32, CornerRadius, Stroke, Visuals};

use crate::core::settings::ThemeId;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub card: Color32,
    pub card_alt: Color32,
    pub elevated: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub glow_a: Color32,
    pub glow_b: Color32,
    pub danger: Color32,
    pub warn: Color32,
    pub ok: Color32,
    pub shadow: Color32,
    pub light: bool,
    /// Alpha used by glass-like card surfaces (separate from text and controls).
    pub surface_alpha: f32,
}

pub const ACCENTS: &[(&str, &str, [u8; 3])] = &[
    ("Xbox Verde", "Xbox Green", [0x7B, 0xE0, 0x4A]),
    ("Menta", "Mint", [0x2E, 0xE6, 0xA6]),
    ("Ciano", "Cyan", [0x33, 0xCC, 0xFF]),
    ("Azul", "Blue", [0x4D, 0x8D, 0xFF]),
    ("Violeta", "Violet", [0xA7, 0x8B, 0xFA]),
    ("Magenta", "Magenta", [0xF4, 0x72, 0xB6]),
    ("Laranja", "Orange", [0xFF, 0x9F, 0x1C]),
    ("Vermelho", "Red", [0xFF, 0x4D, 0x5E]),
];

const fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

pub fn palette(theme: ThemeId, accent: Option<[u8; 3]>) -> Palette {
    let (mut p, default_accent) = match theme {
        ThemeId::XboxGreen => (
            Palette {
                bg: rgb(0x0A_100D),
                surface: rgb(0x0E_1612),
                card: rgb(0x13_1C17),
                card_alt: rgb(0x18_241D),
                elevated: rgb(0x1D_2B23),
                border: rgb(0x22_3329),
                border_strong: rgb(0x31_4E3D),
                text: rgb(0xEC_F5EE),
                dim: rgb(0x9E_B5A5),
                faint: rgb(0x61_7A6B),
                accent: rgb(0x7B_E04A),
                glow_a: rgb(0x2F_8A52),
                glow_b: rgb(0x8F_E23C),
                danger: rgb(0xFF_5A5F),
                warn: rgb(0xFF_B020),
                ok: rgb(0x3D_DC84),
                shadow: Color32::from_black_alpha(90),
                light: false,
                surface_alpha: 0.55,
            },
            rgb(0x7B_E04A),
        ),
        ThemeId::Midnight => (
            Palette {
                bg: rgb(0x07_0B14),
                surface: rgb(0x0B_1120),
                card: rgb(0x10_1A2E),
                card_alt: rgb(0x14_213A),
                elevated: rgb(0x18_2846),
                border: rgb(0x1D_2C48),
                border_strong: rgb(0x2C_4170),
                text: rgb(0xE7_EEFB),
                dim: rgb(0x93_A4C4),
                faint: rgb(0x5A_6A8A),
                accent: rgb(0x4D_8DFF),
                glow_a: rgb(0x2F_5BFF),
                glow_b: rgb(0x8B_5CF6),
                danger: rgb(0xFF_5A6A),
                warn: rgb(0xFF_B020),
                ok: rgb(0x34_D399),
                shadow: Color32::from_black_alpha(110),
                light: false,
                surface_alpha: 0.55,
            },
            rgb(0x4D_8DFF),
        ),
        ThemeId::Obsidian => (
            Palette {
                bg: rgb(0x0B_0B0D),
                surface: rgb(0x10_1013),
                card: rgb(0x16_161A),
                card_alt: rgb(0x1C_1C21),
                elevated: rgb(0x23_232A),
                border: rgb(0x26_262D),
                border_strong: rgb(0x3A_3A44),
                text: rgb(0xF1_F1F4),
                dim: rgb(0xA1_A1AC),
                faint: rgb(0x66_666F),
                accent: rgb(0xA7_8BFA),
                glow_a: rgb(0x6D_28D9),
                glow_b: rgb(0xEC_4899),
                danger: rgb(0xFF_5A6A),
                warn: rgb(0xFF_B020),
                ok: rgb(0x34_D399),
                shadow: Color32::from_black_alpha(120),
                light: false,
                surface_alpha: 0.55,
            },
            rgb(0xA7_8BFA),
        ),
        ThemeId::Ember => (
            Palette {
                bg: rgb(0x11_0A08),
                surface: rgb(0x17_0D0A),
                card: rgb(0x1E_1210),
                card_alt: rgb(0x26_1715),
                elevated: rgb(0x2E_1C18),
                border: rgb(0x36_221F),
                border_strong: rgb(0x55_342D),
                text: rgb(0xFB_EDE8),
                dim: rgb(0xC9_A69C),
                faint: rgb(0x86_635A),
                accent: rgb(0xFF_8A3D),
                glow_a: rgb(0xE5_4318),
                glow_b: rgb(0xFF_C53D),
                danger: rgb(0xFF_4D5E),
                warn: rgb(0xFF_D25C),
                ok: rgb(0x4A_DE97),
                shadow: Color32::from_black_alpha(110),
                light: false,
                surface_alpha: 0.55,
            },
            rgb(0xFF_8A3D),
        ),
        ThemeId::Frost => (
            Palette {
                bg: rgb(0xEC_F0F5),
                surface: rgb(0xF5_F7FA),
                card: rgb(0xFF_FFFF),
                card_alt: rgb(0xF1_F4F8),
                elevated: rgb(0xFF_FFFF),
                border: rgb(0xDE_E4EB),
                border_strong: rgb(0xC5_CFDB),
                text: rgb(0x10_1418),
                dim: rgb(0x4E_5866),
                faint: rgb(0x8A_95A3),
                accent: rgb(0x10_7C10),
                glow_a: rgb(0x8F_D97A),
                glow_b: rgb(0x9F_D4FF),
                danger: rgb(0xD9_2D2D),
                warn: rgb(0xC2_7D00),
                ok: rgb(0x0F_9D58),
                shadow: Color32::from_black_alpha(26),
                light: true,
                surface_alpha: 0.55,
            },
            rgb(0x10_7C10),
        ),
    };
    if let Some(a) = accent {
        let accent = Color32::from_rgb(a[0], a[1], a[2]);
        p.accent = accent;
        p.glow_b = accent;
    } else if default_accent != p.accent {
        p.accent = default_accent;
    }
    p
}

impl Palette {
    /// Alpha-modulated accent (for glows).
    pub fn accent_alpha(&self, a: f32) -> Color32 {
        let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
        Color32::from_rgba_unmultiplied(self.accent.r(), self.accent.g(), self.accent.b(), a)
    }
    pub fn text_alpha(&self, a: f32) -> Color32 {
        let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
        Color32::from_rgba_unmultiplied(self.text.r(), self.text.g(), self.text.b(), a)
    }
    /// Hover tint on top of cards.
    pub fn hover_tint(&self) -> Color32 {
        if self.light {
            Color32::from_black_alpha(8)
        } else {
            Color32::from_white_alpha(10)
        }
    }
    pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
        Color32::from_rgba_unmultiplied(
            f(a.r(), b.r()),
            f(a.g(), b.g()),
            f(a.b(), b.b()),
            f(a.a(), b.a()),
        )
    }
    pub fn with_alpha(c: Color32, a: f32) -> Color32 {
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a.clamp(0.0, 1.0) * 255.0) as u8)
    }
}

pub const RADIUS: u8 = 18;
pub const RADIUS_SM: u8 = 12;

pub fn apply_style(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    let mut visuals = if p.light {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.card;
    visuals.extreme_bg_color = p.bg;
    visuals.faint_bg_color = p.card_alt;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(RADIUS);
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 40,
        spread: 0,
        color: Color32::from_black_alpha(if p.light { 40 } else { 120 }),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.selection.bg_fill = p.accent_alpha(0.35);
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    visuals.hyperlink_color = p.accent;
    visuals.widgets.noninteractive.bg_fill = p.card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.bg_fill = p.card_alt;
    visuals.widgets.inactive.weak_bg_fill = p.card_alt;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(RADIUS_SM);
    visuals.widgets.hovered.bg_fill = p.elevated;
    visuals.widgets.hovered.weak_bg_fill = p.elevated;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(RADIUS_SM);
    visuals.widgets.active.bg_fill = Palette::mix(p.elevated, p.accent, 0.25);
    visuals.widgets.active.weak_bg_fill = Palette::mix(p.elevated, p.accent, 0.25);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(RADIUS_SM);
    visuals.widgets.open.bg_fill = p.elevated;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    visuals.slider_trailing_fill = true;
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size = egui::vec2(40.0, 32.0);
    style.spacing.slider_width = 220.0;
    style.animation_time = 0.22;
    ctx.set_global_style(style);
}
