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

    let pad_x = (height * 0.44).max(12.0);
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

// ---------------------------------------------------------------------------
// Navegação lateral
// ---------------------------------------------------------------------------

/// Cabeçalho de grupo da navegação lateral, com seta de expandir/recolher.
pub fn nav_section(
    ui: &mut Ui,
    glyph: Option<&str>,
    label: &str,
    expanded: bool,
    active: bool,
) -> Response {
    let height = 28.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let radius = theme::rounded(8);
    if hover_t > 0.0 || active {
        painter.rect_filled(
            rect,
            radius,
            if active {
                theme::alpha(theme::p().accent, (34.0 * hover_t.max(0.6)) as u8)
            } else {
                theme::alpha(theme::p().surface_3, (255.0 * hover_t) as u8)
            },
        );
    }
    let fg = if active {
        theme::p().accent_hover
    } else {
        theme::p().muted
    };
    let mut text_x = rect.left() + 12.0;
    if let Some(glyph) = glyph {
        let icon = painter.layout_no_wrap(glyph.to_string(), theme::semibold(14.0), fg);
        painter.galley(
            pos2(rect.left() + 8.0, rect.center().y - icon.size().y / 2.0),
            icon,
            fg,
        );
        text_x = rect.left() + 30.0;
    }
    let text = painter.layout_no_wrap(label.to_string(), theme::semibold(12.0), fg);
    painter.galley(
        pos2(text_x, rect.center().y - text.size().y / 2.0),
        text,
        fg,
    );

    // Seta alinhada à direita, dentro de um pequeno selo, para deixar claro
    // que a seção pode ser expandida ou recolhida.
    let arrow_fg = if active {
        theme::p().accent_hover
    } else {
        theme::p().text_soft
    };
    let badge =
        Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(20.0, 20.0));
    let badge_bg = if active {
        theme::alpha(theme::p().accent, 40)
    } else {
        theme::p().surface_2
    };
    painter.rect_filled(badge, theme::rounded(6), badge_bg);
    let center = badge.center();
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
    danger: bool,
) -> Response {
    nav_item_indented(ui, label, count, selected, danger, 10.0)
}

fn nav_item_indented(
    ui: &mut Ui,
    label: &str,
    count: Option<usize>,
    selected: bool,
    danger: bool,
    indent: f32,
) -> Response {
    let height = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);

    let painter = ui.painter().clone();
    let radius = theme::rounded(10);
    if selected {
        painter.rect_filled(rect, radius, theme::p().selected_bg);
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, theme::p().selected_border),
            StrokeKind::Inside,
        );
    } else if hover_t > 0.0 {
        painter.rect_filled(
            rect,
            radius,
            theme::alpha(theme::p().surface_3, (255.0 * hover_t) as u8),
        );
    }

    let fg = if selected {
        theme::p().selected_fg
    } else if danger {
        theme::p().danger
    } else {
        theme::p().text
    };

    let font = if selected {
        theme::semibold(14.0)
    } else {
        theme::medium(14.0)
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
            theme::p().selected_badge_fg
        } else if danger {
            theme::p().danger
        } else {
            theme::p().muted
        };
        let badge_bg = if selected {
            theme::p().selected_badge_bg
        } else if danger {
            theme::alpha(theme::p().danger, 36)
        } else {
            theme::p().surface_2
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

/// Botão de rodapé da barra lateral (alinhado à esquerda).
pub fn side_button(ui: &mut Ui, glyph: Option<&str>, label: &str, danger: bool) -> Response {
    let height = 32.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let radius = theme::rounded(9);
    if hover_t > 0.0 {
        let hover = if danger {
            theme::alpha(theme::p().danger, 30)
        } else {
            theme::p().surface_3
        };
        painter.rect_filled(rect, radius, theme::alpha(hover, (255.0 * hover_t) as u8));
    }
    let fg = if danger {
        theme::p().danger
    } else if response.hovered() {
        theme::p().text
    } else {
        theme::p().text_soft
    };
    let icon_fg = if danger {
        theme::p().danger
    } else if response.hovered() {
        theme::p().accent_hover
    } else {
        theme::p().text_soft
    };
    let mut text_x = rect.left() + 12.0;
    if let Some(glyph) = glyph {
        let icon = painter.layout_no_wrap(glyph.to_string(), theme::semibold(15.0), icon_fg);
        painter.galley(
            pos2(rect.left() + 10.0, rect.center().y - icon.size().y / 2.0),
            icon,
            icon_fg,
        );
        text_x = rect.left() + 34.0;
    }
    let text = painter.layout_no_wrap(label.to_string(), theme::medium(13.5), fg);
    painter.galley(
        pos2(text_x, rect.center().y - text.size().y / 2.0),
        text,
        fg,
    );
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
pub fn selectable_chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    if selected {
        chip_core_with_font(
            ui,
            text,
            theme::WHITE,
            theme::p().accent,
            None,
            true,
            theme::p().accent_hover,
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
    let size = vec2(46.0, 26.0);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("t"), *on, 0.14);
    let track = theme::blend(theme::p().toggle_track, theme::p().accent, t);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(13), track);
    let pad = 3.0;
    let r = rect.height() / 2.0 - pad;
    let x = rect.left() + pad + r + (rect.width() - 2.0 * pad - 2.0 * r) * t;
    painter.circle_filled(pos2(x, rect.center().y), r, theme::WHITE);
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::CheckBox, *on, owned.clone()));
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

/// Campo numérico com setas/arraste, dentro de uma moldura estilizada.
///
/// O `DragValue` pinta a própria moldura/estado por padrão. Aqui o estilo é
/// isolado para deixar apenas a moldura externa, evitando a caixa duplicada.
pub fn number_input(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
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
                // O texto selecionado no `DragValue` usa `selection.stroke`
                // como cor; sem definir isto ele fica invisível.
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
                    egui::DragValue::new(value).range(range).speed(1.0),
                )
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

/// Desenha o ícone do app (PNG com cantos arredondados) no tamanho pedido.
pub fn app_mark(ui: &mut Ui, texture: &TextureHandle, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(texture.id(), rect, uv, Color32::WHITE);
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
