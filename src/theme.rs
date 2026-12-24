// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - paletas de cores (escuro inspirado na Epic Games e claro),
// tipografia e estilo visual.

use std::sync::{Arc, LazyLock, RwLock};

use egui::{
    Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, ThemePreference, Vec2, Visuals,
};
use serde::{Deserialize, Serialize};

/// Tema visual do aplicativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub const ALL: [ThemeMode; 2] = [ThemeMode::Dark, ThemeMode::Light];
}

// ---------------------------------------------------------------------------
// Paleta dinâmica
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_3: Color32,
    pub input: Color32,
    pub border: Color32,
    pub border_strong: Color32,

    pub text: Color32,
    pub text_soft: Color32,
    pub muted: Color32,
    pub faint: Color32,

    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub cyan: Color32,
    pub success: Color32,
    pub success_bright: Color32,
    pub success_pressed: Color32,
    pub success_fg: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub danger_bright: Color32,
    pub danger_solid: Color32,
    pub danger_pressed: Color32,

    pub secondary_pressed: Color32,
    pub toggle_track: Color32,
    pub progress_track: Color32,
    pub nav_bg: Color32,
    pub nav_hover: Color32,
    pub nav_active_bg: Color32,
    pub selected_bg: Color32,
    pub selected_fg: Color32,
    pub selected_badge_bg: Color32,
    pub selected_badge_fg: Color32,
    pub chip_selected_bg: Color32,
    pub chip_selected_hover: Color32,
    pub chip_selected_fg: Color32,

    pub backdrop: Color32,
    pub shadow: Color32,
    pub toast_shadow: Color32,

    /// Fator aplicado aos cantos arredondados (o tema escuro é mais reto,
    /// no estilo do launcher da Epic Games).
    pub radius_scale: f32,
}

impl Palette {
    /// Tema escuro inspirado no launcher da Epic Games: fundos em carvão
    /// quase preto, bordas discretas, texto branco e azul Epic como destaque.
    pub fn dark() -> Self {
        let accent = Color32::from_rgb(0x00, 0xAC, 0xFF);
        let white = Color32::WHITE;
        Self {
            dark: true,
            bg: Color32::from_rgb(0x10, 0x10, 0x14),
            // Um pouco mais claro que o fundo principal para destacar o menu lateral.
            sidebar: Color32::from_rgb(0x17, 0x17, 0x1E),
            surface: Color32::from_rgb(0x18, 0x18, 0x1D),
            surface_2: Color32::from_rgb(0x22, 0x22, 0x2A),
            surface_3: Color32::from_rgb(0x2E, 0x2E, 0x38),
            input: Color32::from_rgb(0x0D, 0x0D, 0x11),
            border: Color32::from_rgb(0x32, 0x32, 0x3D),
            border_strong: Color32::from_rgb(0x45, 0x45, 0x53),

            text: Color32::from_rgb(0xF5, 0xF5, 0xF7),
            text_soft: Color32::from_rgb(0xD2, 0xD2, 0xDA),
            muted: Color32::from_rgb(0xAD, 0xAD, 0xBA),
            faint: Color32::from_rgb(0x8E, 0x8E, 0x9C),

            accent,
            accent_hover: Color32::from_rgb(0x33, 0xBD, 0xFF),
            accent_pressed: Color32::from_rgb(0x00, 0x8C, 0xD6),
            cyan: Color32::from_rgb(0x26, 0xBB, 0xFF),
            success: Color32::from_rgb(0x2F, 0xCB, 0x7C),
            success_bright: Color32::from_rgb(0x4A, 0xDE, 0x9A),
            success_pressed: Color32::from_rgb(0x22, 0xA8, 0x62),
            success_fg: Color32::from_rgb(0x06, 0x2A, 0x19),
            warning: Color32::from_rgb(0xF5, 0xB9, 0x42),
            danger: Color32::from_rgb(0xF2, 0x6B, 0x6B),
            danger_bright: Color32::from_rgb(0xFF, 0x8A, 0x8A),
            danger_solid: Color32::from_rgb(0xE5, 0x48, 0x4D),
            danger_pressed: Color32::from_rgb(0xC9, 0x3A, 0x3F),

            secondary_pressed: Color32::from_rgb(0x3A, 0x3A, 0x47),
            toggle_track: Color32::from_rgb(0x3A, 0x3A, 0x46),
            progress_track: alpha(white, 18),
            nav_bg: Color32::from_rgb(0x1E, 0x1E, 0x27),
            nav_hover: Color32::from_rgb(0x28, 0x28, 0x33),
            nav_active_bg: Color32::from_rgb(0x24, 0x24, 0x2E),
            selected_bg: Color32::from_rgb(0x2E, 0x2E, 0x3A),
            selected_fg: white,
            selected_badge_bg: alpha(white, 26),
            selected_badge_fg: white,
            // Preto do antigo sidebar, usado nos chips selecionados (ex.: Upcoming).
            chip_selected_bg: Color32::from_rgb(0x0B, 0x0B, 0x0F),
            chip_selected_hover: Color32::from_rgb(0x17, 0x17, 0x1E),
            chip_selected_fg: white,

            backdrop: Color32::from_black_alpha(180),
            shadow: Color32::from_black_alpha(160),
            toast_shadow: Color32::from_black_alpha(130),
            radius_scale: 0.55,
        }
    }

    /// Tema claro, limpo e de alto contraste.
    pub fn light() -> Self {
        let accent = Color32::from_rgb(0x00, 0xAC, 0xFF);
        Self {
            dark: false,
            bg: Color32::from_rgb(0xF1, 0xF3, 0xF6),
            sidebar: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_2: Color32::from_rgb(0xF4, 0xF6, 0xF9),
            surface_3: Color32::from_rgb(0xE7, 0xEB, 0xF1),
            input: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            border: Color32::from_rgb(0xD9, 0xDF, 0xE8),
            border_strong: Color32::from_rgb(0xBE, 0xC7, 0xD4),

            text: Color32::from_rgb(0x15, 0x17, 0x1C),
            text_soft: Color32::from_rgb(0x30, 0x36, 0x41),
            muted: Color32::from_rgb(0x4F, 0x58, 0x67),
            faint: Color32::from_rgb(0x69, 0x73, 0x84),

            accent,
            accent_hover: Color32::from_rgb(0x26, 0xBB, 0xFF),
            accent_pressed: Color32::from_rgb(0x00, 0x8F, 0xD6),
            cyan: Color32::from_rgb(0x0B, 0x7F, 0xAD),
            success: Color32::from_rgb(0x12, 0x9A, 0x63),
            success_bright: Color32::from_rgb(0x0E, 0x84, 0x55),
            success_pressed: Color32::from_rgb(0x0B, 0x6F, 0x47),
            success_fg: Color32::WHITE,
            warning: Color32::from_rgb(0xA8, 0x65, 0x0A),
            danger: Color32::from_rgb(0xD1, 0x43, 0x43),
            danger_bright: Color32::from_rgb(0xB8, 0x30, 0x30),
            danger_solid: Color32::from_rgb(0xDC, 0x3B, 0x3B),
            danger_pressed: Color32::from_rgb(0xBF, 0x2E, 0x2E),

            secondary_pressed: Color32::from_rgb(0xD5, 0xDC, 0xE6),
            toggle_track: Color32::from_rgb(0xC4, 0xCC, 0xD8),
            progress_track: Color32::from_black_alpha(26),
            nav_bg: Color32::from_rgb(0xF3, 0xF5, 0xF8),
            nav_hover: Color32::from_rgb(0xEA, 0xED, 0xF2),
            nav_active_bg: Color32::from_rgb(0xEC, 0xEF, 0xF4),
            selected_bg: Color32::from_rgb(0xDF, 0xE3, 0xEA),
            selected_fg: Color32::from_rgb(0x15, 0x17, 0x1C),
            selected_badge_bg: Color32::from_rgb(0xCB, 0xD1, 0xDC),
            selected_badge_fg: Color32::from_rgb(0x30, 0x36, 0x41),
            chip_selected_bg: Color32::from_rgb(0xD9, 0xDD, 0xE4),
            chip_selected_hover: Color32::from_rgb(0xCC, 0xD2, 0xDB),
            chip_selected_fg: Color32::from_rgb(0x15, 0x17, 0x1C),

            backdrop: Color32::from_black_alpha(90),
            shadow: Color32::from_black_alpha(55),
            toast_shadow: Color32::from_black_alpha(45),
            radius_scale: 1.0,
        }
    }
}

static CURRENT: LazyLock<RwLock<Palette>> = LazyLock::new(|| RwLock::new(Palette::dark()));

pub const WHITE: Color32 = Color32::WHITE;

/// Paleta ativa no momento.
pub fn p() -> Palette {
    *CURRENT.read().unwrap_or_else(|err| err.into_inner())
}

/// Raio de canto adaptado ao tema atual.
pub fn rounded(base: u8) -> CornerRadius {
    let scale = p().radius_scale;
    let value = (f32::from(base) * scale)
        .round()
        .clamp(3.0, f32::from(base)) as u8;
    CornerRadius::same(value)
}

/// Cor com transparência (alfa não pré-multiplicado).
pub fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn accent_soft() -> Color32 {
    let palette = p();
    alpha(palette.accent, if palette.dark { 40 } else { 28 })
}

pub fn danger_soft() -> Color32 {
    let palette = p();
    alpha(palette.danger, if palette.dark { 32 } else { 24 })
}

pub fn success_soft() -> Color32 {
    let palette = p();
    alpha(palette.success, if palette.dark { 32 } else { 24 })
}

/// Verde do selo "FREE" nos cartões de jogos grátis (igual nos dois temas).
pub fn free_tag_bg() -> Color32 {
    Color32::from_rgb(0x22, 0xA8, 0x62)
}

/// Laranja/marrom da tag "Key giveaway", com contraste nos dois temas.
pub fn key_giveaway_fg() -> Color32 {
    if p().dark {
        Color32::from_rgb(0xFF, 0xC0, 0x7A)
    } else {
        Color32::from_rgb(0x9A, 0x46, 0x0C)
    }
}

pub fn key_giveaway_soft() -> Color32 {
    let base = if p().dark {
        Color32::from_rgb(0xE0, 0x82, 0x2E)
    } else {
        Color32::from_rgb(0xC9, 0x6A, 0x12)
    };
    alpha(base, if p().dark { 46 } else { 26 })
}

pub fn key_giveaway_stroke() -> Color32 {
    let base = if p().dark {
        Color32::from_rgb(0xE8, 0x98, 0x4A)
    } else {
        Color32::from_rgb(0xC9, 0x6A, 0x12)
    };
    alpha(base, if p().dark { 110 } else { 95 })
}

pub fn cyan_soft() -> Color32 {
    let palette = p();
    alpha(palette.cyan, if palette.dark { 30 } else { 22 })
}

/// Mistura duas cores (0.0 = `a`, 1.0 = `b`).
pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix =
        |x: u8, y: u8| -> u8 { (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

// ---------------------------------------------------------------------------
// Tipografia
// ---------------------------------------------------------------------------

pub fn family_regular() -> FontFamily {
    FontFamily::Proportional
}

pub fn family_medium() -> FontFamily {
    FontFamily::Name("inter-medium".into())
}

pub fn family_semibold() -> FontFamily {
    FontFamily::Name("inter-semibold".into())
}

pub fn family_bold() -> FontFamily {
    FontFamily::Name("inter-bold".into())
}

pub fn regular(size: f32) -> FontId {
    FontId::new(size, family_regular())
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, family_medium())
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, family_semibold())
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, family_bold())
}

pub fn code(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Aplica fontes (Inter + emojis do egui) e o tema escolhido.
pub fn setup(ctx: &Context, mode: ThemeMode) {
    let mut fonts = FontDefinitions::default();
    let inter: [(&str, &'static [u8]); 4] = [
        (
            "inter-regular",
            include_bytes!("../assets/fonts/Inter-Regular.ttf"),
        ),
        (
            "inter-medium",
            include_bytes!("../assets/fonts/Inter-Medium.ttf"),
        ),
        (
            "inter-semibold",
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        ),
        (
            "inter-bold",
            include_bytes!("../assets/fonts/Inter-Bold.ttf"),
        ),
    ];
    for (name, bytes) in inter {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    let fallback: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    if let Some(proportional) = fonts.families.get_mut(&FontFamily::Proportional) {
        let mut chain = vec![
            "inter-regular".to_owned(),
            "inter-medium".to_owned(),
            "inter-semibold".to_owned(),
            "inter-bold".to_owned(),
        ];
        chain.extend(fallback.iter().cloned());
        *proportional = chain;
    }

    for (family, name) in [
        ("inter-medium", "inter-medium"),
        ("inter-semibold", "inter-semibold"),
        ("inter-bold", "inter-bold"),
    ] {
        let mut chain = vec![name.to_owned(), "inter-regular".to_owned()];
        chain.extend(fallback.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), chain);
    }

    ctx.set_fonts(fonts);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.interact_size = Vec2::new(40.0, 34.0);
        style.spacing.window_margin = Margin::same(20);
        style.spacing.menu_margin = Margin::same(8);

        style.text_styles.insert(TextStyle::Body, regular(14.5));
        style.text_styles.insert(TextStyle::Button, semibold(14.0));
        style.text_styles.insert(TextStyle::Small, regular(12.0));
        style.text_styles.insert(TextStyle::Heading, semibold(22.0));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        );
    });

    apply(ctx, mode);
}

/// Aplica a paleta do tema escolhido e atualiza os estilos do egui na hora.
pub fn apply(ctx: &Context, mode: ThemeMode) {
    let palette = match mode {
        ThemeMode::Dark => Palette::dark(),
        ThemeMode::Light => Palette::light(),
    };
    {
        let mut current = CURRENT.write().unwrap_or_else(|err| err.into_inner());
        *current = palette;
    }

    ctx.set_theme(match mode {
        ThemeMode::Dark => ThemePreference::Dark,
        ThemeMode::Light => ThemePreference::Light,
    });

    ctx.all_styles_mut(|style| {
        let mut visuals = if palette.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.override_text_color = Some(palette.text);
        visuals.panel_fill = palette.bg;
        visuals.window_fill = palette.surface;
        visuals.window_stroke = Stroke::new(1.0, palette.border);
        visuals.window_corner_radius = rounded(18);
        visuals.menu_corner_radius = rounded(12);
        visuals.extreme_bg_color = palette.input;
        visuals.faint_bg_color = palette.surface;
        visuals.hyperlink_color = palette.cyan;
        visuals.warn_fg_color = palette.warning;
        visuals.error_fg_color = palette.danger;
        visuals.selection.bg_fill = alpha(palette.accent, 96);
        visuals.selection.stroke = Stroke::new(1.0, palette.accent_hover);
        visuals.text_cursor.stroke = Stroke::new(2.0, palette.accent_hover);

        let radius = rounded(10);
        visuals.widgets.noninteractive.bg_fill = palette.surface;
        visuals.widgets.noninteractive.weak_bg_fill = palette.surface;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.noninteractive.corner_radius = radius;
        visuals.widgets.noninteractive.expansion = 0.0;

        visuals.widgets.inactive.bg_fill = palette.surface_2;
        visuals.widgets.inactive.weak_bg_fill = palette.surface_2;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.inactive.corner_radius = radius;
        visuals.widgets.inactive.expansion = 0.0;

        visuals.widgets.hovered.bg_fill = palette.surface_3;
        visuals.widgets.hovered.weak_bg_fill = palette.surface_3;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border_strong);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.hovered.corner_radius = radius;
        visuals.widgets.hovered.expansion = 0.0;

        visuals.widgets.active.bg_fill = palette.secondary_pressed;
        visuals.widgets.active.weak_bg_fill = palette.secondary_pressed;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.border_strong);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.active.corner_radius = radius;
        visuals.widgets.active.expansion = 0.0;

        visuals.widgets.open.bg_fill = palette.surface_3;
        visuals.widgets.open.weak_bg_fill = palette.surface_3;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0, palette.border_strong);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0, palette.text);
        visuals.widgets.open.corner_radius = radius;
        visuals.widgets.open.expansion = 0.0;

        style.visuals = visuals;
    });
}
