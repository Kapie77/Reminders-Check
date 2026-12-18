// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - ícone na bandeja do sistema (Windows, macOS e Linux/StatusNotifierItem).

use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

use egui::Context;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::i18n::Tr;

/// Comandos disparados pelo ícone da bandeja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Open,
    New,
    Quit,
}

pub struct TrayHandle {
    /// Mantém o ícone vivo enquanto o app estiver aberto.
    _tray: TrayIcon,
    rx: Receiver<TrayCommand>,
}

impl TrayHandle {
    pub fn poll(&self) -> Vec<TrayCommand> {
        self.rx.try_iter().collect()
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

    let icon = make_icon(icon_png)?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Reminders Check")
        .with_icon(icon)
        .with_menu_on_left_click(false)
        .build()
        .ok()?;

    Some(TrayHandle { _tray: tray, rx })
}

fn make_icon(png: &[u8]) -> Option<Icon> {
    let decoded = image::load_from_memory(png).ok()?.to_rgba8();
    let resized = image::imageops::resize(&decoded, 32, 32, image::imageops::FilterType::Lanczos3);
    let (width, height) = resized.dimensions();
    Icon::from_rgba(resized.into_raw(), width, height).ok()
}
