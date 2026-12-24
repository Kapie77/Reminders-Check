// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - ponto de entrada do aplicativo desktop.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod calendar;
mod freegames;
mod i18n;
mod instance;
mod model;
mod notify;
mod remote;
mod storage;
mod theme;
mod tray;
mod widgets;

use app::RemindersApp;
use notify::NotifyAction;

/// Ícone do app (também usado na janela e na bandeja do sistema).
pub const ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

/// Marca transparente usada dentro do app (barra lateral e estado vazio).
pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");

/// Ícones dos canais de notificação (redimensionados para 128x128).
pub const TELEGRAM_PNG: &[u8] = include_bytes!("../assets/channels/telegram.png");
pub const DISCORD_PNG: &[u8] = include_bytes!("../assets/channels/discord.png");
pub const WHATSAPP_PNG: &[u8] = include_bytes!("../assets/channels/whatsapp.png");
pub const SIGNAL_PNG: &[u8] = include_bytes!("../assets/channels/signal.png");

/// Ícones de marcas (redimensionados para 128x128). As variantes `-dark` são
/// usadas no tema escuro para manter o contraste dos logotipos monocromáticos.
pub const GITHUB_PNG: &[u8] = include_bytes!("../assets/icons/github.png");
pub const GITHUB_DARK_PNG: &[u8] = include_bytes!("../assets/icons/github-dark.png");
pub const EPIC_GAMES_PNG: &[u8] = include_bytes!("../assets/icons/epic-games.png");
pub const EPIC_GAMES_DARK_PNG: &[u8] = include_bytes!("../assets/icons/epic-games-dark.png");
pub const STEAM_PNG: &[u8] = include_bytes!("../assets/icons/steam.png");
pub const GOG_PNG: &[u8] = include_bytes!("../assets/icons/gog.png");
pub const GOG_DARK_PNG: &[u8] = include_bytes!("../assets/icons/gog-dark.png");
pub const ITCH_IO_PNG: &[u8] = include_bytes!("../assets/icons/itch-io.png");
pub const ITCH_IO_DARK_PNG: &[u8] = include_bytes!("../assets/icons/itch-io-dark.png");

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_minimized = args.iter().any(|arg| arg == "--minimized");
    let initial_action = args.iter().find_map(|arg| instance::parse_command(arg));

    // Se o app já estiver aberto, entrega o comando (abrir janela ou conferir um
    // lembrete vindo da notificação) para a instância em execução e encerra.
    let forward_action = initial_action.clone().or_else(|| {
        if start_minimized {
            None
        } else {
            Some(NotifyAction::Open)
        }
    });
    if let Some(action) = &forward_action {
        if instance::forward(action) {
            return Ok(());
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Memori")
        .with_app_id("com.kapie77.memori")
        .with_inner_size([1200.0, 780.0])
        .with_min_inner_size([960.0, 640.0]);

    // No Windows, o ícone vem do recurso embutido no executável e o
    // ViewportCommand::Icon atualiza o selo de pendências. O eframe tenta fixar
    // o ícone do viewport uma vez, sobrescrevendo esse selo; um IconData vazio
    // desativa essa sobrescrita. Nos demais sistemas mantemos o PNG explícito.
    #[cfg(target_os = "windows")]
    {
        viewport = viewport.with_icon(std::sync::Arc::new(egui::IconData::default()));
    }
    #[cfg(not(target_os = "windows"))]
    if let Ok(icon) = eframe::icon_data::from_png_bytes(ICON_PNG) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Memori",
        options,
        Box::new(move |cc| {
            Ok(Box::new(RemindersApp::new(
                cc,
                start_minimized,
                initial_action,
            )))
        }),
    )
}
