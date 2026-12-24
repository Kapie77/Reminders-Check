// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - componentes visuais personalizados (botões, chips, toggle etc.).

use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Frame, Margin, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, WidgetInfo,
};

use crate::theme;

// ---------------------------------------------------------------------------
// Botões
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Success,
    Danger,
    DangerGhost,
}

/// Cor de destaque de um subitem da navegação lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTone {
    Neutral,
    Success,
    Danger,
}

struct ButtonPalette {
    bg: Color32,
    hover: Color32,
    pressed: Color32,
    fg: Color32,
    stroke: Option<Color32>,
}

fn button_palette(kind: ButtonKind) -> ButtonPalette {
    match kind {
        ButtonKind::Primary => ButtonPalette {
            bg: theme::p().accent,
            hover: theme::p().accent_hover,
            pressed: theme::p().accent_pressed,
            fg: theme::WHITE,
            stroke: None,
        },
        ButtonKind::Secondary => ButtonPalette {
            bg: theme::p().surface_2,
            hover: theme::p().surface_3,
            pressed: theme::p().secondary_pressed,
            fg: theme::p().text,
            stroke: Some(theme::p().border),
        },
        ButtonKind::Ghost => ButtonPalette {
            bg: Color32::TRANSPARENT,
            hover: theme::p().surface_2,
            pressed: theme::p().surface_3,
            fg: theme::p().text_soft,
            stroke: None,
        },
        ButtonKind::Success => ButtonPalette {
            bg: theme::p().success,
            hover: theme::p().success_bright,
            pressed: theme::p().success_pressed,
            fg: theme::p().success_fg,
            stroke: None,
        },
        ButtonKind::Danger => ButtonPalette {
            bg: theme::p().danger_solid,
            hover: theme::p().danger_bright,
            pressed: theme::p().danger_pressed,
            fg: theme::WHITE,
            stroke: None,
        },
        ButtonKind::DangerGhost => ButtonPalette {
            bg: Color32::TRANSPARENT,
            hover: theme::alpha(theme::p().danger, 34),
            pressed: theme::alpha(theme::p().danger, 54),
            fg: theme::p().danger,
            stroke: None,
        },
    }
}

fn button_core(
    ui: &mut Ui,
    label: &str,
    icon: Option<&TextureHandle>,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
    full_width: bool,
    min_width: f32,
    enabled: bool,
) -> Response {
    button_core_padded(
        ui, label, icon, kind, height, font_size, full_width, min_width, enabled, None,
    )
}

fn button_core_padded(
    ui: &mut Ui,
    label: &str,
    icon: Option<&TextureHandle>,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
    full_width: bool,
    min_width: f32,
    enabled: bool,
    pad_x_override: Option<f32>,
) -> Response {
    let heavy = matches!(
        kind,
        ButtonKind::Primary | ButtonKind::Success | ButtonKind::Danger
    );
    let font = if heavy {
        theme::semibold(font_size)
    } else {
        theme::medium(font_size)
    };

    let palette = button_palette(kind);
    let measured = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), palette.fg);
    let text_w = measured.size().x;
    let icon_size = (font_size * 1.15).clamp(14.0, 18.0);
    let icon_gap = if icon.is_some() { 7.0 } else { 0.0 };
    let content_w = text_w
        + if icon.is_some() {
            icon_size + icon_gap
        } else {
            0.0
        };

    let pad_x = pad_x_override.unwrap_or_else(|| (height * 0.44).max(12.0));
    let width = if full_width {
        ui.available_width().max(min_width)
    } else {
        (content_w + pad_x * 2.0).max(min_width)
    };

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);

    let hover_t = if enabled {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12)
    } else {
        0.0
    };
    let pressed = enabled && response.is_pointer_button_down_on();

    let mut bg = theme::blend(palette.bg, palette.hover, hover_t);
    if pressed {
        bg = palette.pressed;
    }
    let fg = if enabled {
        palette.fg
    } else {
        theme::p().faint
    };
    let radius = theme::rounded((height * 0.3).clamp(6.0, 13.0) as u8);

    let painter = ui.painter().clone();
    if bg.a() > 0 {
        painter.rect_filled(rect, radius, bg);
    }
    if let Some(stroke) = palette.stroke {
        if enabled {
            painter.rect_stroke(rect, radius, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
    }
    if kind == ButtonKind::Secondary && enabled {
        // realce sutil na borda superior
        let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
        painter.line_segment(
            [
                pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
                pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
            ],
            Stroke::new(1.0, highlight),
        );
    }

    let galley = painter.layout_no_wrap(label.to_string(), font, fg);
    let start_x = rect.center().x - content_w / 2.0;
    if let Some(texture) = icon {
        let icon_rect = Rect::from_min_size(
            pos2(start_x, rect.center().y - icon_size / 2.0),
            Vec2::splat(icon_size),
        );
        painter.image(
            texture.id(),
            icon_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    let text_pos = pos2(
        start_x
            + if icon.is_some() {
                icon_size + icon_gap
            } else {
                0.0
            },
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, fg);

    let mut response = response;
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, owned.clone()));
    response
}

pub fn button_sized(
    ui: &mut Ui,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core(ui, label, None, kind, height, font_size, false, 0.0, true)
}

pub fn button_icon_sized(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core(ui, label, icon, kind, height, font_size, false, 0.0, true)
}

/// Botão com menos espaço lateral, usado nos controles compactos de backup.
pub fn button_compact(
    ui: &mut Ui,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core_padded(
        ui,
        label,
        None,
        kind,
        height,
        font_size,
        false,
        0.0,
        true,
        Some(10.0),
    )
}

pub fn button_disabled(ui: &mut Ui, label: &str, height: f32, font_size: f32) -> Response {
    button_core(
        ui,
        label,
        None,
        ButtonKind::Secondary,
        height,
        font_size,
        false,
        0.0,
        false,
    )
}

pub fn button_full(ui: &mut Ui, label: &str, kind: ButtonKind, height: f32) -> Response {
    button_core(ui, label, None, kind, height, 14.0, true, 0.0, true)
}

pub fn icon_button(ui: &mut Ui, glyph: &str, kind: ButtonKind, size: f32) -> Response {
    button_core(ui, glyph, None, kind, size, size * 0.46, false, size, true)
}

/// Botão de ações com três pontos verticais desenhados diretamente, evitando
/// glifos de fonte que ficam desalinhados ou cortados.
pub fn three_dots_button(ui: &mut Ui, kind: ButtonKind, size: f32) -> Response {
    let palette = button_palette(kind);
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();

    let mut bg = theme::blend(palette.bg, palette.hover, hover_t);
    if pressed {
        bg = palette.pressed;
    }
    let radius = theme::rounded((size * 0.3).clamp(6.0, 13.0) as u8);
    let painter = ui.painter().clone();
    if bg.a() > 0 {
        painter.rect_filled(rect, radius, bg);
    }
    if let Some(stroke) = palette.stroke {
        painter.rect_stroke(rect, radius, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
    if kind == ButtonKind::Secondary {
        let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
        painter.line_segment(
            [
                pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
                pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
            ],
            Stroke::new(1.0, highlight),
        );
    }

    let dot_radius = (size * 0.048).clamp(1.5, 2.0);
    let spacing = dot_radius * 3.4;
    let color = palette.fg;
    for offset in [-spacing, 0.0, spacing] {
        painter.circle_filled(
            pos2(rect.center().x, rect.center().y + offset),
            dot_radius,
            color,
        );
    }

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "More actions".to_string()));
    response
}

// ---------------------------------------------------------------------------
// Navegação lateral
// ---------------------------------------------------------------------------

/// Caixa de grupo da navegação lateral: agrupa o cabeçalho da seção e seus
/// subitens dentro de um único cartão.
pub fn nav_group<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = theme::p();
    Frame::new()
        .fill(palette.nav_bg)
        .corner_radius(theme::rounded(11))
        .inner_margin(Margin::symmetric(6, 5))
        .stroke(Stroke::new(1.0, palette.border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            add_contents(ui)
        })
        .inner
}

/// Cabeçalho de grupo da navegação lateral, com seta de expandir/recolher
/// à esquerda (no lugar onde ficavam os ícones).
pub fn nav_section(ui: &mut Ui, label: &str, expanded: bool, active: bool) -> Response {
    let height = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let palette = theme::p();
    let radius = theme::rounded(9);
    let fill = if active && !expanded {
        theme::blend(palette.nav_active_bg, palette.nav_hover, hover_t)
    } else {
        theme::blend(palette.nav_bg, palette.nav_hover, hover_t)
    };
    painter.rect_filled(rect, radius, fill);

    let fg = if active {
        palette.text
    } else {
        palette.text_soft
    };
    let arrow_fg = if active { palette.text } else { palette.muted };
    let center = pos2(rect.left() + 18.0, rect.center().y);
    let chevron = Stroke::new(1.8, arrow_fg);
    if expanded {
        painter.line_segment(
            [
                pos2(center.x - 4.0, center.y - 2.0),
                pos2(center.x, center.y + 2.0),
            ],
            chevron,
        );
        painter.line_segment(
            [
                pos2(center.x, center.y + 2.0),
                pos2(center.x + 4.0, center.y - 2.0),
            ],
            chevron,
        );
    } else {
        painter.line_segment(
            [
                pos2(center.x - 2.0, center.y - 4.0),
                pos2(center.x + 2.0, center.y),
            ],
            chevron,
        );
        painter.line_segment(
            [
                pos2(center.x + 2.0, center.y),
                pos2(center.x - 2.0, center.y + 4.0),
            ],
            chevron,
        );
    }

    let text = painter.layout_no_wrap(label.to_string(), theme::semibold(12.0), fg);
    painter.galley(
        pos2(rect.left() + 34.0, rect.center().y - text.size().y / 2.0),
        text,
        fg,
    );

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, owned.clone()));
    response
}

/// Subitem de navegação (levemente recuado em relação ao grupo).
pub fn nav_sub_item(
    ui: &mut Ui,
    label: &str,
    count: Option<usize>,
    selected: bool,
    tone: NavTone,
) -> Response {
    nav_item_indented(ui, label, count, selected, tone, 22.0)
}

fn nav_item_indented(
    ui: &mut Ui,
    label: &str,
    count: Option<usize>,
    selected: bool,
    tone: NavTone,
    indent: f32,
) -> Response {
    let height = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);

    let painter = ui.painter().clone();
    let palette = theme::p();
    let radius = theme::rounded(9);
    let fill = if selected {
        theme::blend(palette.selected_bg, palette.nav_hover, hover_t * 0.45)
    } else {
        theme::blend(palette.nav_bg, palette.nav_hover, hover_t)
    };
    painter.rect_filled(rect, radius, fill);

    let tone_color = match tone {
        NavTone::Neutral => None,
        NavTone::Success => Some(palette.success),
        NavTone::Danger => Some(palette.danger),
    };
    let fg = if selected {
        palette.selected_fg
    } else if let Some(color) = tone_color {
        color
    } else {
        palette.text_soft
    };

    let font = if selected {
        theme::semibold(13.5)
    } else {
        theme::medium(13.5)
    };
    let text = painter.layout_no_wrap(label.to_string(), font, fg);
    painter.galley(
        pos2(
            rect.left() + 12.0 + indent,
            rect.center().y - text.size().y / 2.0,
        ),
        text,
        fg,
    );

    if let Some(n) = count {
        let badge_fg = if selected {
            palette.selected_badge_fg
        } else if let Some(color) = tone_color {
            color
        } else {
            palette.muted
        };
        let badge_bg = if selected {
            palette.selected_badge_bg
        } else if let Some(color) = tone_color {
            theme::alpha(color, 36)
        } else {
            palette.surface_3
        };
        let count_text = n.to_string();
        let measured = painter.layout_no_wrap(count_text.clone(), theme::semibold(11.5), badge_fg);
        let badge_w = (measured.size().x + 14.0).max(24.0);
        let badge_h = 20.0;
        let badge = Rect::from_min_size(
            pos2(
                rect.right() - 12.0 - badge_w,
                rect.center().y - badge_h / 2.0,
            ),
            vec2(badge_w, badge_h),
        );
        painter.rect_filled(badge, theme::rounded(10), badge_bg);
        let g = painter.layout_no_wrap(count_text, theme::semibold(11.5), badge_fg);
        painter.galley(
            pos2(
                badge.center().x - g.size().x / 2.0,
                badge.center().y - g.size().y / 2.0,
            ),
            g,
            badge_fg,
        );
    }

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, owned.clone()));
    response
}

// ---------------------------------------------------------------------------
// Chips, pills e barra de progresso
// ---------------------------------------------------------------------------

pub fn pill(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) -> Response {
    let font = theme::semibold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(20.0, 10.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(((size.y * 0.5) as u8).min(60));
    ui.painter().rect_filled(rect, radius, bg);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

pub fn chip(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    chip_core(ui, text, fg, bg, stroke, false, theme::p().surface_3)
}

/// Chip de categoria com texto em negrito (ex.: `JOGO GRÁTIS`, `LEMBRETE`).
pub fn category_chip(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let font = theme::bold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(18.0, 12.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

/// Chip com um ícone opcional à esquerda. Sem ícone, usa o glifo de reserva
/// (por exemplo, um emoji) antes do texto.
pub fn chip_icon(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    fallback_glyph: &str,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let Some(texture) = icon else {
        return chip(ui, &format!("{fallback_glyph}  {text}"), fg, bg, stroke);
    };
    let font = theme::medium(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let icon_size = 15.0;
    let gap = 6.0;
    let pad_left = 8.0;
    let pad_right = 10.0;
    let size = vec2(
        pad_left + icon_size + gap + galley.size().x + pad_right,
        galley.size().y.max(icon_size) + 12.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    let icon_rect = Rect::from_min_size(
        pos2(rect.left() + pad_left, rect.center().y - icon_size / 2.0),
        Vec2::splat(icon_size),
    );
    painter.image(
        texture.id(),
        icon_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    let text_pos = pos2(
        icon_rect.right() + gap,
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, fg);
    response
}

pub fn chip_link(ui: &mut Ui, text: &str, fg: Color32, bg: Color32, hover_bg: Color32) -> Response {
    chip_core(ui, text, fg, bg, Some(theme::alpha(fg, 70)), true, hover_bg)
}

/// Chip clicável com estado selecionado (abas, filtros e lojas).
/// O selecionado usa preto (tema escuro) ou cinza (tema claro), sem azul.
pub fn selectable_chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    if selected {
        chip_core_with_font(
            ui,
            text,
            theme::p().chip_selected_fg,
            theme::p().chip_selected_bg,
            None,
            true,
            theme::p().chip_selected_hover,
            theme::semibold(12.0),
        )
    } else {
        chip_core_with_font(
            ui,
            text,
            theme::p().text_soft,
            theme::p().surface_2,
            None,
            true,
            theme::p().surface_3,
            theme::medium(12.0),
        )
    }
}

fn chip_core(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
    clickable: bool,
    hover_bg: Color32,
) -> Response {
    chip_core_with_font(
        ui,
        text,
        fg,
        bg,
        stroke,
        clickable,
        hover_bg,
        theme::medium(12.0),
    )
}

#[allow(clippy::too_many_arguments)]
fn chip_core_with_font(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
    clickable: bool,
    hover_bg: Color32,
    font: egui::FontId,
) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(18.0, 12.0);
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let t = if clickable {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12)
    } else {
        0.0
    };
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    let fill = if clickable {
        theme::blend(bg, hover_bg, t)
    } else {
        bg
    };
    painter.rect_filled(rect, radius, fill);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    if clickable {
        let owned = text.to_string();
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Link, true, owned.clone()));
        response
    } else {
        response
    }
}

pub fn progress_bar(ui: &mut Ui, fraction: f32, color: Color32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let radius = CornerRadius::same(((height * 0.5) as u8).max(2));
    let painter = ui.painter();
    painter.rect_filled(rect, radius, theme::p().progress_track);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill_w = (rect.width() * f).max(height).min(rect.width());
        let fill = Rect::from_min_size(rect.min, vec2(fill_w, height));
        painter.rect_filled(fill, radius, color);
    }
}

// ---------------------------------------------------------------------------
// Controles de formulário
// ---------------------------------------------------------------------------

pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    toggle_enabled(ui, on, true, label)
}

/// Toggle com estado habilitado/desabilitado explícito.
pub fn toggle_enabled(ui: &mut Ui, on: &mut bool, enabled: bool, label: &str) -> Response {
    let size = vec2(46.0, 26.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    if enabled && response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let active = *on && enabled;
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("t"), active, 0.14);
    let palette = theme::p();
    let track_off = if enabled {
        palette.toggle_track
    } else {
        theme::alpha(palette.toggle_track, 110)
    };
    let track_on = if enabled {
        palette.accent
    } else {
        theme::alpha(palette.accent, 80)
    };
    let track = theme::blend(track_off, track_on, t);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(13), track);
    let pad = 3.0;
    let r = rect.height() / 2.0 - pad;
    let x = rect.left() + pad + r + (rect.width() - 2.0 * pad - 2.0 * r) * t;
    let thumb = if enabled {
        theme::WHITE
    } else {
        theme::alpha(theme::WHITE, 150)
    };
    painter.circle_filled(pos2(x, rect.center().y), r, thumb);
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::CheckBox, enabled, owned.clone()));
    response
}

pub fn input_frame() -> Frame {
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, theme::p().border))
}

pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).color(theme::p().faint))
            .font(theme::regular(14.0))
            .text_color(theme::p().text)
            .desired_width(f32::INFINITY)
            .frame(input_frame()),
    )
}

/// Campo de texto para credenciais (exibe os caracteres mascarados).
pub fn secret_input(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).color(theme::p().faint))
            .font(theme::regular(13.5))
            .text_color(theme::p().text)
            .password(true)
            .desired_width(f32::INFINITY)
            .frame(input_frame()),
    )
}

pub fn text_area(ui: &mut Ui, value: &mut String, hint: &str, rows: usize) -> Response {
    ui.add(
        egui::TextEdit::multiline(value)
            .hint_text(RichText::new(hint).color(theme::p().faint))
            .font(theme::regular(14.0))
            .text_color(theme::p().text)
            .desired_rows(rows)
            .desired_width(f32::INFINITY)
            .frame(input_frame()),
    )
}

/// Campo numérico somente de digitação, dentro de uma moldura estilizada.
///
/// Não aceita arraste nem setas: apenas dígitos. O valor é aplicado quando o
/// número digitado está dentro do intervalo e normalizado (com ajuste para o
/// limite mais próximo) ao perder o foco ou pressionar Enter.
pub fn number_input(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let max_digits = max.to_string().len();
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.scope(|ui| {
                let id = ui.next_auto_id();
                ui.skip_ahead_auto_ids(1);
                let was_focused = ui.memory(|memory| memory.has_focus(id));
                let mut text = if was_focused {
                    ui.data_mut(|data| data.get_temp::<String>(id))
                        .unwrap_or_else(|| value.to_string())
                } else {
                    value.to_string()
                };

                let visuals = ui.visuals_mut();
                visuals.selection.bg_fill = theme::alpha(theme::p().accent, 96);
                visuals.selection.stroke = Stroke::new(1.0, theme::p().accent_hover);
                ui.spacing_mut().interact_size.y = 26.0;

                let response = ui.add(
                    egui::TextEdit::singleline(&mut text)
                        .id(id)
                        .font(theme::regular(13.5))
                        .text_color(theme::p().text)
                        .frame(Frame::NONE)
                        .margin(Margin::symmetric(3, 4))
                        .desired_width(width)
                        .char_limit(max_digits)
                        .align(egui::Align2::CENTER_CENTER),
                );
                let mut response = response;

                if response.changed() {
                    let filtered: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
                    if filtered != text {
                        text = filtered;
                    }
                    if let Ok(parsed) = text.parse::<u32>() {
                        if parsed >= min && parsed <= max && parsed != *value {
                            *value = parsed;
                            response.mark_changed();
                        }
                    }
                }

                if response.lost_focus() {
                    let parsed = text.parse::<u32>().unwrap_or(*value);
                    let clamped = parsed.clamp(min, max);
                    if clamped != *value {
                        *value = clamped;
                        response.mark_changed();
                    }
                    text = clamped.to_string();
                } else if !response.has_focus() {
                    text = value.to_string();
                }

                ui.data_mut(|data| data.insert_temp(id, text));
                response
            })
            .inner
        })
        .inner
}

/// Campo de horário (hora/minuto) com preenchimento de dois dígitos quando
/// necessário (ex.: `09:00`).
pub fn time_input(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
    pad: bool,
) -> Response {
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.scope(|ui| {
                let visuals = ui.visuals_mut();
                visuals.extreme_bg_color = Color32::TRANSPARENT;
                visuals.text_edit_bg_color = Some(Color32::TRANSPARENT);
                visuals.selection.bg_fill = theme::alpha(theme::p().accent, 96);
                visuals.selection.stroke = Stroke::new(1.0, theme::p().accent_hover);
                for widget in [
                    &mut visuals.widgets.inactive,
                    &mut visuals.widgets.hovered,
                    &mut visuals.widgets.active,
                    &mut visuals.widgets.open,
                ] {
                    widget.bg_fill = Color32::TRANSPARENT;
                    widget.weak_bg_fill = Color32::TRANSPARENT;
                    widget.bg_stroke = Stroke::NONE;
                    widget.expansion = 0.0;
                }
                ui.spacing_mut().interact_size.y = 26.0;
                ui.spacing_mut().button_padding = vec2(4.0, 0.0);
                ui.add_sized(
                    [width, 26.0],
                    egui::DragValue::new(value)
                        .range(range)
                        .speed(1.0)
                        .custom_formatter(move |n, _| {
                            let value = n.round().max(0.0) as u32;
                            if pad {
                                format!("{value:02}")
                            } else {
                                value.to_string()
                            }
                        }),
                )
            })
            .inner
        })
        .inner
}

/// Controle segmentado (ex.: Dias | Semanas | Meses | Anos).
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    options: &[(T, &'static str)],
    selected: &mut T,
) -> bool {
    let height = 38.0;
    let font_selected = theme::semibold(13.0);
    let font_unselected = theme::medium(13.0);

    let mut widths = Vec::with_capacity(options.len());
    for (_, label) in options {
        let g = ui.painter().layout_no_wrap(
            (*label).to_string(),
            font_unselected.clone(),
            theme::p().muted,
        );
        widths.push(g.size().x + 24.0);
    }
    let base_width: f32 = widths.iter().sum::<f32>() + 8.0;
    let total_width = ui.available_width().max(base_width);
    let (rect, base_response) = ui.allocate_exact_size(vec2(total_width, height), Sense::hover());
    let painter = ui.painter().clone();
    let outer_radius = theme::rounded(11);
    painter.rect_filled(rect, outer_radius, theme::p().input);
    painter.rect_stroke(
        rect,
        outer_radius,
        Stroke::new(1.0, theme::p().border),
        StrokeKind::Inside,
    );

    let extra = (rect.width() - 8.0 - widths.iter().sum::<f32>()).max(0.0);
    let per_option = extra / options.len() as f32;
    let mut x = rect.left() + 4.0;
    let mut changed = false;

    for (index, (value, label)) in options.iter().enumerate() {
        let w = widths[index] + per_option;
        let option_rect = Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(w, height - 8.0));
        let response = ui.interact(option_rect, base_response.id.with(index), Sense::click());
        let is_selected = *selected == *value;
        let radius = theme::rounded(8);
        if is_selected {
            painter.rect_filled(option_rect, radius, theme::p().accent);
        } else if response.hovered() {
            painter.rect_filled(option_rect, radius, theme::p().surface_2);
        }
        let fg = if is_selected {
            theme::WHITE
        } else if response.hovered() {
            theme::p().text
        } else {
            theme::p().muted
        };
        let font = if is_selected {
            font_selected.clone()
        } else {
            font_unselected.clone()
        };
        let galley = painter.layout_no_wrap((*label).to_string(), font, fg);
        painter.galley(option_rect.center() - galley.size() / 2.0, galley, fg);
        if response.clicked() && !is_selected {
            *selected = *value;
            changed = true;
        }
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let owned = (*label).to_string();
        response.widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, owned.clone()));
        x += w;
    }

    changed
}

// ---------------------------------------------------------------------------
// Marca do aplicativo
// ---------------------------------------------------------------------------

/// Ícone do app sobre um fundo arredondado, destacando a marca do menu lateral.
pub fn app_mark_framed(
    ui: &mut Ui,
    texture: &TextureHandle,
    size: f32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let radius = theme::rounded((size * 0.3).clamp(8.0, 16.0) as u8);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    let pad = (size * 0.11).max(3.0);
    let inner = rect.shrink(pad);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(texture.id(), inner, uv, Color32::WHITE);
    response
}

/// Rótulo de seção em maiúsculas discretas.
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(11.5))
            .color(theme::p().faint),
    );
}
