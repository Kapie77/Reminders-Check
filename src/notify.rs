// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - notificações nativas do sistema operacional.

use std::sync::Arc;

use uuid::Uuid;

use crate::i18n::Tr;
use crate::model::NotificationSound;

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
pub const WINDOWS_APP_ID: &str = "Kapie77.Memori";

const SOUND_CHIME: &[u8] = include_bytes!("../assets/sounds/chime.wav");
const SOUND_BELL: &[u8] = include_bytes!("../assets/sounds/bell.wav");
const SOUND_FANFARE: &[u8] = include_bytes!("../assets/sounds/fanfare.wav");

impl NotificationSound {
    /// WAV PCM embutido para o som escolhido (`None` quando silencioso).
    pub fn wav(self) -> Option<&'static [u8]> {
        match self {
            NotificationSound::Chime => Some(SOUND_CHIME),
            NotificationSound::Bell => Some(SOUND_BELL),
            NotificationSound::Fanfare => Some(SOUND_FANFARE),
            NotificationSound::Silent => None,
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn file_stem(self) -> &'static str {
        match self {
            NotificationSound::Chime => "chime",
            NotificationSound::Bell => "bell",
            NotificationSound::Fanfare => "fanfare",
            NotificationSound::Silent => "silent",
        }
    }
}

/// Toca o som escolhido para uma notificação.
///
/// No Windows usamos `PlaySoundW` com o WAV embutido em memória. Nos demais
/// sistemas gravamos o WAV em um arquivo temporário e chamamos o player do
/// sistema, quando disponível.
pub fn play_sound(sound: NotificationSound) {
    let Some(bytes) = sound.wav() else {
        return;
    };

    #[cfg(target_os = "windows")]
    {
        use windows::core::PCWSTR;
        use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

        // SAFETY: `bytes` é um `&'static [u8]` contendo um WAV PCM completo.
        // O Windows lê a memória de forma assíncrona e ela permanece válida
        // durante toda a execução do processo.
        unsafe {
            let _ = PlaySoundW(
                PCWSTR(bytes.as_ptr().cast::<u16>()),
                None,
                SND_ASYNC | SND_MEMORY | SND_NODEFAULT,
            );
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::process::Command;

        let path = std::env::temp_dir().join(format!("memori-sound-{}.wav", sound.file_stem()));
        if std::fs::write(&path, bytes).is_err() {
            return;
        }

        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("afplay").arg(&path).spawn();
        }

        #[cfg(target_os = "linux")]
        {
            if Command::new("paplay").arg(&path).spawn().is_err() {
                let _ = Command::new("aplay").arg("-q").arg(&path).spawn();
            }
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = bytes;
    }
}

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
    ///
    /// O som é tocado pelo próprio app (`play_sound`), então a notificação
    /// nativa fica silenciosa para não duplicar o áudio.
    pub fn notify(
        &self,
        reminder_id: Uuid,
        category: &str,
        title: &str,
        body: &str,
        on_action: ActionCallback,
        tr: &Tr,
    ) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = (on_action, &self.icon_path);
            windows_toast::show_reminder(
                reminder_id,
                category,
                title,
                body,
                tr.toast_done,
                tr.toast_open,
            )
        }
        #[cfg(target_os = "linux")]
        {
            let _ = (reminder_id, on_action, tr);
            notify_rust::Notification::new()
                .appname("Memori")
                .summary(&format!("{category} — {title}"))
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
            macos::show(category, title, body)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            let _ = (reminder_id, category, title, body, on_action, tr);
            Err("Notifications are not supported on this platform.".to_string())
        }
    }

    /// Notificação informativa, sem botões (calendário, jogos grátis e avisos
    /// do próprio app). `category` aparece em maiúsculas na primeira linha.
    pub fn notify_message(
        &self,
        category: &str,
        title: &str,
        body: &str,
        image_url: Option<&str>,
    ) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = &self.icon_path;
            windows_toast::show_message(category, title, body, image_url)
        }
        #[cfg(target_os = "linux")]
        {
            let _ = image_url;
            notify_rust::Notification::new()
                .appname("Memori")
                .summary(&format!("{category} — {title}"))
                .body(body)
                .icon("dialog-information")
                .timeout(notify_rust::Timeout::Milliseconds(10_000))
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = image_url;
            macos::show(category, title, body)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            let _ = (category, title, body, image_url);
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
        let _ = key.set_value("DisplayName", &"Memori");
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
        let _ = key.set_value("", &"URL:Memori Protocol");
        let _ = key.set_value("URL Protocol", &"");
        if let Ok((command, _)) = key.create_subkey("shell\\open\\command") {
            let _ = command.set_value("", &format!("\"{exe}\" \"%1\""));
        }
    }
}

/// Notificações do Windows. O XML é montado diretamente para controlar o
/// layout (categoria em maiúsculas/negrito, imagem do jogo e botões) e para
/// deixar o áudio silencioso, já que o app toca o som escolhido.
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

    fn show_xml(xml: String) -> Result<(), String> {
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

    pub fn show_reminder(
        reminder_id: Uuid,
        category: &str,
        title: &str,
        body: &str,
        done_label: &str,
        open_label: &str,
    ) -> Result<(), String> {
        let xml = format!(
            r#"<toast duration="long" scenario="reminder" activationType="protocol" launch="reminders-check://open">
  <visual>
    <binding template="ToastGeneric">
      <text>{category}</text>
      <text>{title}</text>
      <text>{body}</text>
    </binding>
  </visual>
  <actions>
    <action content="{done_label}" activationType="protocol" arguments="reminders-check://check/{reminder_id}" />
    <action content="{open_label}" activationType="protocol" arguments="reminders-check://open" />
  </actions>
  <audio silent="true" />
</toast>"#,
            category = escape(category),
            title = escape(title),
            body = escape(body),
            done_label = escape(done_label),
            open_label = escape(open_label),
        );
        show_xml(xml)
    }

    /// Baixa a imagem para um arquivo temporário e devolve uma URL `file:///`.
    ///
    /// O Windows não carrega imagens remotas em notificações de apps sem
    /// identidade de pacote; com um arquivo local a imagem do jogo aparece.
    fn local_image_src(url: &str) -> Option<String> {
        if !crate::freegames::is_safe_http_url(url) {
            return None;
        }
        let bytes = crate::freegames::fetch_image(url).ok()?;
        let ext = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            "png"
        } else if bytes.starts_with(&[0xFF, 0xD8]) {
            "jpg"
        } else {
            return None;
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        std::hash::Hash::hash(url, &mut hasher);
        let hash = std::hash::Hasher::finish(&hasher);
        let dir = std::env::temp_dir().join("memori-toast-images");
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join(format!("{hash:016x}.{ext}"));
        if !path.is_file() {
            std::fs::write(&path, &bytes).ok()?;
        }
        let path_str = path.to_string_lossy().replace('\\', "/");
        Some(format!("file:///{}", path_str.trim_start_matches('/')))
    }

    pub fn show_message(
        category: &str,
        title: &str,
        body: &str,
        image_url: Option<&str>,
    ) -> Result<(), String> {
        let image = image_url
            .and_then(local_image_src)
            .map(|src| {
                format!(
                    r#"<image placement="hero" src="{}" alt="" />"#,
                    escape(&src)
                )
            })
            .unwrap_or_default();
        let body_line = if body.trim().is_empty() {
            String::new()
        } else {
            format!("<text>{}</text>", escape(body))
        };
        let xml = format!(
            r#"<toast duration="short" activationType="protocol" launch="reminders-check://open">
  <visual>
    <binding template="ToastGeneric">
      <text>{category}</text>
      <text>{title}</text>
      {body_line}
      {image}
    </binding>
  </visual>
  <audio silent="true" />
</toast>"#,
            image = image,
            category = escape(category),
            title = escape(title),
            body_line = body_line,
        );
        show_xml(xml)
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

    pub fn show(category: &str, title: &str, body: &str) -> Result<(), String> {
        let body = escape(body);
        let category = escape(category);
        let title = escape(title);
        let script = if title.is_empty() {
            format!("display notification \"{body}\" with title \"{category}\"")
        } else {
            format!(
                "display notification \"{body}\" with title \"{category}\" subtitle \"{title}\""
            )
        };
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
