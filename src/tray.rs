// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - ícone na bandeja do sistema (Windows, macOS e Linux/StatusNotifierItem).

use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use egui::Context;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::i18n::Tr;

const TRAY_ICON_SIZE: u32 = 32;
const BADGE_FILL: [u8; 4] = [0xE5, 0x48, 0x4D, 0xFF];
const BADGE_RING: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
const BADGE_TEXT: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];

/// Comandos disparados pelo ícone da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Open,
    New,
    Quit,
}

pub struct TrayHandle {
    /// Mantém o ícone vivo enquanto o app estiver aberto.
    tray: TrayIcon,
    rx: Receiver<TrayCommand>,
    base_rgba: Vec<u8>,
    width: u32,
    height: u32,
}

impl TrayHandle {
    pub fn poll(&self) -> Vec<TrayCommand> {
        self.rx.try_iter().collect()
    }

    /// Atualiza o ícone com o selo de notificações pendentes (0 remove o selo).
    pub fn set_badge(&self, pending: usize) {
        let mut rgba = self.base_rgba.clone();
        if pending > 0 {
            draw_badge(&mut rgba, self.width, self.height, pending);
        }
        if let Ok(icon) = Icon::from_rgba(rgba, self.width, self.height) {
            let _ = self.tray.set_icon(Some(icon));
        }
    }

    pub fn set_tooltip(&self, tooltip: &str) {
        let _ = self.tray.set_tooltip(Some(tooltip));
    }
}

/// Cria o ícone da bandeja e registra os manipuladores de eventos.
/// Retorna `None` se o ambiente não suportar bandeja (ex.: Linux sem StatusNotifier).
pub fn setup(ctx: &Context, icon_png: &[u8], tr: &Tr) -> Option<TrayHandle> {
    let (tx, rx) = channel::<TrayCommand>();

    let icon_tx = tx.clone();
    let icon_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = icon_tx.send(TrayCommand::Open);
            icon_ctx.request_repaint();
        }
    }));

    let menu_tx = tx;
    let menu_ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let command = match event.id.0.as_str() {
            "tray-open" => Some(TrayCommand::Open),
            "tray-new" => Some(TrayCommand::New),
            "tray-quit" => Some(TrayCommand::Quit),
            _ => None,
        };
        if let Some(command) = command {
            let _ = menu_tx.send(command);
            menu_ctx.request_repaint();
        }
    })));

    let open_item = MenuItem::with_id("tray-open", tr.tray_open, true, None);
    let new_item = MenuItem::with_id("tray-new", tr.tray_new, true, None);
    let separator = PredefinedMenuItem::separator();
    let quit_item = MenuItem::with_id("tray-quit", tr.tray_quit, true, None);

    let menu = Menu::new();
    menu.append(&open_item).ok()?;
    menu.append(&new_item).ok()?;
    menu.append(&separator).ok()?;
    menu.append(&quit_item).ok()?;

    let (base_rgba, width, height) = render_icon_rgba(icon_png, TRAY_ICON_SIZE, 0)?;
    let icon = Icon::from_rgba(base_rgba.clone(), width, height).ok()?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Memori")
        .with_icon(icon)
        .with_menu_on_left_click(false)
        .build()
        .ok()?;

    Some(TrayHandle {
        tray,
        rx,
        base_rgba,
        width,
        height,
    })
}

/// Redimensiona o PNG do app e, opcionalmente, desenha o selo de pendências.
pub fn render_icon_rgba(icon_png: &[u8], size: u32, pending: usize) -> Option<(Vec<u8>, u32, u32)> {
    let decoded = image::load_from_memory(icon_png).ok()?.to_rgba8();
    let resized =
        image::imageops::resize(&decoded, size, size, image::imageops::FilterType::Lanczos3);
    let (width, height) = resized.dimensions();
    let mut rgba = resized.into_raw();
    if pending > 0 {
        draw_badge(&mut rgba, width, height, pending);
    }
    Some((rgba, width, height))
}

fn badge_label(pending: usize) -> String {
    if pending > 99 {
        "99+".to_string()
    } else {
        pending.to_string()
    }
}

fn glyph_bitmap(ch: char) -> Option<[u8; 5]> {
    match ch {
        '0' => Some([0b111, 0b101, 0b101, 0b101, 0b111]),
        '1' => Some([0b010, 0b110, 0b010, 0b010, 0b111]),
        '2' => Some([0b111, 0b001, 0b111, 0b100, 0b111]),
        '3' => Some([0b111, 0b001, 0b111, 0b001, 0b111]),
        '4' => Some([0b101, 0b101, 0b111, 0b001, 0b001]),
        '5' => Some([0b111, 0b100, 0b111, 0b001, 0b111]),
        '6' => Some([0b111, 0b100, 0b111, 0b101, 0b111]),
        '7' => Some([0b111, 0b001, 0b010, 0b010, 0b010]),
        '8' => Some([0b111, 0b101, 0b111, 0b101, 0b111]),
        '9' => Some([0b111, 0b101, 0b111, 0b001, 0b111]),
        '+' => Some([0b000, 0b010, 0b111, 0b010, 0b000]),
        _ => None,
    }
}

fn draw_badge(rgba: &mut [u8], width: u32, height: u32, pending: usize) {
    if pending == 0 || width == 0 || height == 0 {
        return;
    }
    let short_side = width.min(height) as f32;
    let radius = (short_side * 0.27).max(5.0);
    let ring_width = (short_side * 0.035).max(1.0);
    let outer_radius = radius + ring_width;
    let margin = short_side * 0.025;
    let cx = width as f32 - outer_radius - margin;
    let cy = height as f32 - outer_radius - margin;

    let min_x = (cx - outer_radius - 1.0).floor().max(0.0) as u32;
    let max_x = (cx + outer_radius + 1.0).ceil().min(width as f32) as u32;
    let min_y = (cy - outer_radius - 1.0).floor().max(0.0) as u32;
    let max_y = (cy + outer_radius + 1.0).ceil().min(height as f32) as u32;

    for y in min_y..max_y {
        for x in min_x..max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dist = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            let outer_cov = (outer_radius + 0.5 - dist).clamp(0.0, 1.0);
            if outer_cov > 0.0 {
                blend_pixel(rgba, width, height, x, y, BADGE_RING, outer_cov);
            }
            let inner_cov = (radius + 0.5 - dist).clamp(0.0, 1.0);
            if inner_cov > 0.0 {
                blend_pixel(rgba, width, height, x, y, BADGE_FILL, inner_cov);
            }
        }
    }

    let label = badge_label(pending);
    let chars: Vec<char> = label.chars().collect();
    let scale = if chars.len() <= 2 {
        (width.min(height) / 16).max(1) as i32
    } else {
        (width.min(height) / 32).max(1) as i32
    };
    let gap = (scale / 2).max(1);
    let text_w = chars.len() as i32 * 3 * scale + (chars.len() as i32 - 1) * gap;
    let text_h = 5 * scale;
    let start_x = (cx - text_w as f32 / 2.0).round() as i32;
    let start_y = (cy - text_h as f32 / 2.0).round() as i32;
    let mut cursor_x = start_x;
    for ch in chars {
        if let Some(bitmap) = glyph_bitmap(ch) {
            for (row, bits) in bitmap.iter().enumerate() {
                for col in 0..3 {
                    if bits & (1 << (2 - col)) != 0 {
                        fill_rect(
                            rgba,
                            width,
                            height,
                            cursor_x + col * scale,
                            start_y + row as i32 * scale,
                            scale,
                            scale,
                            BADGE_TEXT,
                        );
                    }
                }
            }
        }
        cursor_x += 3 * scale + gap;
    }
}

fn fill_rect(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    color: [u8; 4],
) {
    let max_x = width as i32;
    let max_y = height as i32;
    for y in y0.max(0)..(y0 + h).min(max_y) {
        for x in x0.max(0)..(x0 + w).min(max_x) {
            let idx = ((y as u32 * width + x as u32) * 4) as usize;
            if idx + 4 <= rgba.len() {
                rgba[idx..idx + 4].copy_from_slice(&color);
            }
        }
    }
}

fn blend_pixel(
    rgba: &mut [u8],
    width: u32,
    height: u32,
    x: u32,
    y: u32,
    color: [u8; 4],
    coverage: f32,
) {
    if x >= width || y >= height {
        return;
    }
    let idx = ((y * width + x) * 4) as usize;
    if idx + 4 > rgba.len() {
        return;
    }
    let src_a = coverage.clamp(0.0, 1.0) * (color[3] as f32 / 255.0);
    if src_a <= 0.0 {
        return;
    }
    let dst_a = rgba[idx + 3] as f32 / 255.0;
    let out_a = src_a + dst_a * (1.0 - src_a);
    if out_a <= 0.0 {
        return;
    }
    for channel in 0..3 {
        let src = color[channel] as f32;
        let dst = rgba[idx + channel] as f32;
        let out = (src * src_a + dst * dst_a * (1.0 - src_a)) / out_a;
        rgba[idx + channel] = out.round().clamp(0.0, 255.0) as u8;
    }
    rgba[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_label_caps_at_99_plus() {
        assert_eq!(badge_label(0), "0");
        assert_eq!(badge_label(7), "7");
        assert_eq!(badge_label(99), "99");
        assert_eq!(badge_label(100), "99+");
        assert_eq!(badge_label(2500), "99+");
    }

    #[test]
    fn badge_draws_colored_circle_without_touching_top_left() {
        let mut rgba = vec![0u8; (32 * 32 * 4) as usize];
        draw_badge(&mut rgba, 32, 32, 12);
        assert_eq!(&rgba[0..4], &[0, 0, 0, 0]);
        let idx = ((24 * 32 + 24) * 4) as usize;
        assert!(rgba[idx + 3] > 0);
        let mut has_fill = false;
        let mut has_white = false;
        for pixel in rgba.chunks_exact(4) {
            if pixel[3] > 200 && pixel[0] > 180 && pixel[1] < 120 && pixel[2] < 120 {
                has_fill = true;
            }
            if pixel == [255, 255, 255, 255] {
                has_white = true;
            }
        }
        assert!(has_fill && has_white);
    }
}
