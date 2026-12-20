// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - inicialização automática com o sistema.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

const APP_NAME: &str = "Memori";
const LEGACY_APP_NAME: &str = "Reminders Check";
const AUTOSTART_ARG: &str = "--minimized";

fn launcher_for(app_name: &str) -> Option<AutoLaunch> {
    let exe = std::env::current_exe().ok()?;
    let exe_str = exe.to_string_lossy().to_string();

    let mut builder = AutoLaunchBuilder::new();
    builder
        .set_app_name(app_name)
        .set_app_path(&exe_str)
        .set_args(&[AUTOSTART_ARG]);

    #[cfg(target_os = "windows")]
    builder.set_windows_enable_mode(auto_launch::WindowsEnableMode::CurrentUser);

    #[cfg(target_os = "macos")]
    builder.set_macos_launch_mode(auto_launch::MacOSLaunchMode::LaunchAgent);

    #[cfg(target_os = "linux")]
    builder.set_linux_launch_mode(auto_launch::LinuxLaunchMode::XdgAutostart);

    builder.build().ok()
}

fn launcher() -> Option<AutoLaunch> {
    launcher_for(APP_NAME)
}

fn legacy_launcher() -> Option<AutoLaunch> {
    launcher_for(LEGACY_APP_NAME)
}

/// Migra a entrada de inicialização automática do nome antigo para o novo.
pub fn migrate_legacy() {
    let legacy_enabled = legacy_launcher()
        .and_then(|l| l.is_enabled().ok())
        .unwrap_or(false);
    if !legacy_enabled {
        return;
    }
    let current_enabled = launcher()
        .and_then(|l| l.is_enabled().ok())
        .unwrap_or(false);
    if !current_enabled {
        if let Some(launcher) = launcher() {
            let _ = launcher.enable();
        }
    }
    if let Some(legacy) = legacy_launcher() {
        let _ = legacy.disable();
    }
}

/// O aplicativo está configurado para iniciar junto com o sistema?
pub fn is_enabled() -> bool {
    let current = launcher()
        .and_then(|l| l.is_enabled().ok())
        .unwrap_or(false);
    if current {
        return true;
    }
    legacy_launcher()
        .and_then(|l| l.is_enabled().ok())
        .unwrap_or(false)
}

/// Liga ou desliga a inicialização automática.
/// Em caso de erro, devolve o detalhe técnico para ser formatado pelo app.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    if let Some(legacy) = legacy_launcher() {
        let _ = legacy.disable();
    }
    let launcher = launcher().ok_or_else(|| "executable path unavailable".to_string())?;
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|e| e.to_string())
}
