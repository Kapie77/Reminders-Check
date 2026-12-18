// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - notificações nativas do sistema operacional.

use std::sync::Arc;

use uuid::Uuid;

use crate::i18n::Tr;

/// Ações que o usuário pode disparar diretamente de uma notificação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyAction {
    /// Abrir a janela do aplicativo.
    Open,
    /// Marcar um lembrete como conferido.
    Check(Uuid),
}

pub type ActionCallback = Arc<dyn Fn(NotifyAction) + Send + Sync>;

/// Identificador do aplicativo para as notificações do Windows.
#[cfg(target_os = "windows")]
pub const WINDOWS_APP_ID: &str = "Kapie77.RemindersCheck";

#[derive(Clone, Default)]
pub struct Notifier {
    #[cfg(target_os = "windows")]
    icon_path: Option<std::path::PathBuf>,
}

impl Notifier {
    /// Prepara o que for necessário no sistema operacional (no Windows,
    /// registra o AppUserModelID, o ícone e o protocolo das notificações).
    pub fn new(icon_path: Option<std::path::PathBuf>) -> Self {
        #[cfg(target_os = "windows")]
        {
            if let Some(path) = &icon_path {
                register_windows_aumid(path);
            }
            register_windows_protocol();
            Self { icon_path }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = icon_path;
            Self {}
        }
    }

    /// Notificação de um lembrete vencido. No Windows os botões "Conferido" e
    /// "Abrir" ativam o app pelo protocolo `reminders-check://`; nos demais
    /// sistemas é uma notificação comum.
    pub fn notify(
        &self,
        reminder_id: Uuid,
        title: &str,
        body: &str,
        on_action: ActionCallback,
        tr: &Tr,
    ) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = (on_action, &self.icon_path);
            windows_toast::show_reminder(reminder_id, title, body, tr.toast_done, tr.toast_open)
        }
        #[cfg(target_os = "linux")]
        {
            let _ = (reminder_id, on_action, tr);
            notify_rust::Notification::new()
                .appname("Reminders Check")
                .summary(&format!("⏰ {title}"))
                .body(body)
                .icon("appointment-soon")
                .timeout(notify_rust::Timeout::Milliseconds(20_000))
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = (reminder_id, on_action, tr);
            macos::show(title, body)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            let _ = (reminder_id, title, body, on_action, tr);
            Err("Notifications are not supported on this platform.".to_string())
        }
    }

    /// Notificação simples, sem botões (usada para avisos do próprio app).
    pub fn notify_message(&self, title: &str, body: &str) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = &self.icon_path;
            tauri_winrt_notification::Toast::new(WINDOWS_APP_ID)
                .title("Reminders Check")
                .text1(title)
                .text2(body)
                .duration(tauri_winrt_notification::Duration::Short)
                .sound(None)
                .show()
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "linux")]
        {
            notify_rust::Notification::new()
                .appname("Reminders Check")
                .summary(&format!("Reminders Check — {title}"))
                .body(body)
                .icon("dialog-information")
                .timeout(notify_rust::Timeout::Milliseconds(10_000))
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        {
            macos::show(title, body)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            let _ = (title, body);
            Err("Notifications are not supported on this platform.".to_string())
        }
    }
}

#[cfg(target_os = "windows")]
fn register_windows_aumid(icon_path: &std::path::Path) {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let subkey = format!("Software\\Classes\\AppUserModelId\\{WINDOWS_APP_ID}");
    if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(subkey) {
        let _ = key.set_value("DisplayName", &"Reminders Check");
        let _ = key.set_value("ShowInSettings", &1u32);
        if icon_path.exists() {
            if let Some(path_str) = icon_path.to_str() {
                let _ = key.set_value("IconUri", &path_str);
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn register_windows_protocol() {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let exe = exe.to_string_lossy().to_string();
    let base = format!("Software\\Classes\\{}", crate::instance::PROTOCOL);
    if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(base) {
        let _ = key.set_value("", &"URL:Reminders Check Protocol");
        let _ = key.set_value("URL Protocol", &"");
        if let Ok((command, _)) = key.create_subkey("shell\\open\\command") {
            let _ = command.set_value("", &format!("\"{exe}\" \"%1\""));
        }
    }
}

/// Notificações de lembrete do Windows com botões que ativam o app pelo
/// protocolo `reminders-check://` (funciona sem instalador, pois o Windows
/// entrega a ativação como parâmetro de linha de comando).
#[cfg(target_os = "windows")]
mod windows_toast {
    use uuid::Uuid;
    use windows::core::HSTRING;
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};

    use super::WINDOWS_APP_ID;

    fn escape(value: &str) -> String {
        value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }

    pub fn show_reminder(
        reminder_id: Uuid,
        title: &str,
        body: &str,
        done_label: &str,
        open_label: &str,
    ) -> Result<(), String> {
        let xml = format!(
            r#"<toast duration="long" scenario="reminder" activationType="protocol" launch="reminders-check://open">
  <visual>
    <binding template="ToastGeneric">
      <text>Reminders Check</text>
      <text>{title}</text>
      <text>{body}</text>
    </binding>
  </visual>
  <actions>
    <action content="{done_label}" activationType="protocol" arguments="reminders-check://check/{reminder_id}" />
    <action content="{open_label}" activationType="protocol" arguments="reminders-check://open" />
  </actions>
  <audio src="ms-winsoundevent:Notification.Reminder" />
</toast>"#,
            title = escape(title),
            body = escape(body),
            done_label = escape(done_label),
            open_label = escape(open_label),
        );

        let doc = XmlDocument::new().map_err(|e| e.to_string())?;
        doc.LoadXml(&HSTRING::from(xml))
            .map_err(|e| e.to_string())?;
        let toast = ToastNotification::CreateToastNotification(&doc).map_err(|e| e.to_string())?;
        let notifier =
            ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(WINDOWS_APP_ID))
                .map_err(|e| e.to_string())?;
        notifier.Show(&toast).map_err(|e| e.to_string())?;
        std::thread::sleep(std::time::Duration::from_millis(10));
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::process::Command;

    fn escape(value: &str) -> String {
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', " ")
    }

    pub fn show(title: &str, body: &str) -> Result<(), String> {
        let body = escape(body);
        let title = escape(title);
        let script = format!(
            "display notification \"{body}\" with title \"Reminders Check\" subtitle \"{title}\" sound name \"Glass\""
        );
        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(if err.is_empty() {
                "osascript failed".to_string()
            } else {
                err
            })
        }
    }
}
