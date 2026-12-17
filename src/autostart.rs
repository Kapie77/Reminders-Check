// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - inicialização automática com o sistema.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

const APP_NAME: &str = "Reminders Check";
const AUTOSTART_ARG: &str = "--minimized";

fn launcher() -> Option<AutoLaunch> {
    let exe = std::env::current_exe().ok()?;
    let exe_str = exe.to_string_lossy().to_string();

    let mut builder = AutoLaunchBuilder::new();
    builder
        .set_app_name(APP_NAME)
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

/// O aplicativo está configurado para iniciar junto com o sistema?
pub fn is_enabled() -> bool {
    launcher()
        .and_then(|l| l.is_enabled().ok())
        .unwrap_or(false)
}

/// Liga ou desliga a inicialização automática.
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let launcher = launcher().ok_or_else(|| {
        "Não foi possível localizar o executável para configurar a inicialização automática."
            .to_string()
    })?;
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|e| format!("O sistema recusou a alteração: {e}"))
}
