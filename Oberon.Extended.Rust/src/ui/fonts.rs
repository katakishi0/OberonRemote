//! Embedded fonts: Space Grotesk (display), Inter (text), JetBrains Mono (addresses/logs).

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId};

pub const DISPLAY: &str = "display";
pub const HEADING: &str = "heading";
pub const SEMIBOLD: &str = "semibold";
pub const MEDIUM: &str = "medium";
pub const MONO: &str = "mono";
pub const MONO_BOLD: &str = "mono-bold";

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        DISPLAY,
        include_bytes!("../../assets/fonts/SpaceGrotesk-Bold.ttf"),
    );
    add(
        HEADING,
        include_bytes!("../../assets/fonts/SpaceGrotesk-Medium.ttf"),
    );
    add(
        SEMIBOLD,
        include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    );
    add(
        MEDIUM,
        include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    );
    add(
        MONO,
        include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf"),
    );
    add(
        MONO_BOLD,
        include_bytes!("../../assets/fonts/JetBrainsMono-Medium.ttf"),
    );

    // Proportional text uses Inter Medium; the default emoji/icon fonts stay as fallback.
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, MEDIUM.to_owned());
    let monospace = fonts.families.entry(FontFamily::Monospace).or_default();
    monospace.insert(0, MONO.to_owned());

    for (family, fonts_list) in [
        (SEMIBOLD, vec![SEMIBOLD, MEDIUM]),
        (MEDIUM, vec![MEDIUM]),
        (DISPLAY, vec![DISPLAY, SEMIBOLD]),
        (HEADING, vec![HEADING, SEMIBOLD]),
        (MONO, vec![MONO]),
        (MONO_BOLD, vec![MONO_BOLD, MONO]),
    ] {
        fonts.families.insert(
            FontFamily::Name(family.into()),
            fonts_list.into_iter().map(str::to_owned).collect(),
        );
    }
    ctx.set_fonts(fonts);

    use egui::{FontFamily::Name, TextStyle};
    ctx.global_style_mut(|style| {
        let text = &mut style.text_styles;
        text.insert(TextStyle::Heading, FontId::new(28.0, Name(DISPLAY.into())));
        text.insert(TextStyle::Body, FontId::new(14.5, Name(MEDIUM.into())));
        text.insert(TextStyle::Button, FontId::new(14.5, Name(SEMIBOLD.into())));
        text.insert(TextStyle::Small, FontId::new(12.5, Name(MEDIUM.into())));
        text.insert(TextStyle::Monospace, FontId::new(13.0, Name(MONO.into())));
        text.insert(
            TextStyle::Name("display".into()),
            FontId::new(34.0, Name(DISPLAY.into())),
        );
        text.insert(
            TextStyle::Name("title".into()),
            FontId::new(22.0, Name(HEADING.into())),
        );
        text.insert(
            TextStyle::Name("label".into()),
            FontId::new(11.5, Name(SEMIBOLD.into())),
        );
        text.insert(
            TextStyle::Name("mono-big".into()),
            FontId::new(28.0, Name(MONO_BOLD.into())),
        );
    });
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY.into()))
}
pub fn heading(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(HEADING.into()))
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MEDIUM.into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO.into()))
}
pub fn mono_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(MONO_BOLD.into()))
}
