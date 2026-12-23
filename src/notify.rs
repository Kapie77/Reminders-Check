// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - notificações nativas do sistema operacional.

use std::path::Path;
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

const SOUND_REMINDER_01: &[u8] = include_bytes!("../assets/sounds/reminder-01.mp3");
const SOUND_REMINDER_02: &[u8] = include_bytes!("../assets/sounds/reminder-02.mp3");
const SOUND_REMINDER_03: &[u8] = include_bytes!("../assets/sounds/reminder-03.mp3");
const SOUND_REMINDER_04: &[u8] = include_bytes!("../assets/sounds/reminder-04.mp3");
const SOUND_CALENDAR_01: &[u8] = include_bytes!("../assets/sounds/calendar-01.mp3");
const SOUND_CALENDAR_02: &[u8] = include_bytes!("../assets/sounds/calendar-02.mp3");
const SOUND_CALENDAR_03: &[u8] = include_bytes!("../assets/sounds/calendar-03.mp3");
const SOUND_CALENDAR_04: &[u8] = include_bytes!("../assets/sounds/calendar-04.mp3");
const SOUND_FREE_GAME_01: &[u8] = include_bytes!("../assets/sounds/free-game-01.mp3");
const SOUND_FREE_GAME_02: &[u8] = include_bytes!("../assets/sounds/free-game-02.mp3");
const SOUND_FREE_GAME_03: &[u8] = include_bytes!("../assets/sounds/free-game-03.mp3");
const SOUND_FREE_GAME_04: &[u8] = include_bytes!("../assets/sounds/free-game-04.mp3");
const SOUND_FREE_GAME_05: &[u8] = include_bytes!("../assets/sounds/free-game-05.mp3");

impl NotificationSound {
    /// Áudio MP3 embutido para o som escolhido (`None` quando silencioso).
    pub fn data(self) -> Option<&'static [u8]> {
        match self {
            NotificationSound::Reminder1 => Some(SOUND_REMINDER_01),
            NotificationSound::Reminder2 => Some(SOUND_REMINDER_02),
            NotificationSound::Reminder3 => Some(SOUND_REMINDER_03),
            NotificationSound::Reminder4 => Some(SOUND_REMINDER_04),
            NotificationSound::Calendar1 => Some(SOUND_CALENDAR_01),
            NotificationSound::Calendar2 => Some(SOUND_CALENDAR_02),
            NotificationSound::Calendar3 => Some(SOUND_CALENDAR_03),
            NotificationSound::Calendar4 => Some(SOUND_CALENDAR_04),
            NotificationSound::FreeGame1 => Some(SOUND_FREE_GAME_01),
            NotificationSound::FreeGame2 => Some(SOUND_FREE_GAME_02),
            NotificationSound::FreeGame3 => Some(SOUND_FREE_GAME_03),
            NotificationSound::FreeGame4 => Some(SOUND_FREE_GAME_04),
            NotificationSound::FreeGame5 => Some(SOUND_FREE_GAME_05),
            NotificationSound::Silent => None,
        }
    }

    fn file_stem(self) -> &'static str {
        match self {
            NotificationSound::Reminder1 => "reminder-01",
            NotificationSound::Reminder2 => "reminder-02",
            NotificationSound::Reminder3 => "reminder-03",
            NotificationSound::Reminder4 => "reminder-04",
            NotificationSound::Calendar1 => "calendar-01",
            NotificationSound::Calendar2 => "calendar-02",
            NotificationSound::Calendar3 => "calendar-03",
            NotificationSound::Calendar4 => "calendar-04",
            NotificationSound::FreeGame1 => "free-game-01",
            NotificationSound::FreeGame2 => "free-game-02",
            NotificationSound::FreeGame3 => "free-game-03",
            NotificationSound::FreeGame4 => "free-game-04",
            NotificationSound::FreeGame5 => "free-game-05",
            NotificationSound::Silent => "silent",
        }
    }
}

/// Extrai o áudio embutido para um arquivo temporário estável e retorna o caminho.
fn embedded_sound_file(sound: NotificationSound) -> Option<std::path::PathBuf> {
    let bytes = sound.data()?;
    let dir = std::env::temp_dir().join("memori-sounds");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.mp3", sound.file_stem()));
    let up_to_date = std::fs::metadata(&path)
        .map(|meta| meta.len() == bytes.len() as u64)
        .unwrap_or(false);
    if !up_to_date {
        let tmp = dir.join(format!("{}.{}.tmp", sound.file_stem(), std::process::id()));
        std::fs::write(&tmp, bytes).ok()?;
        if std::fs::rename(&tmp, &path).is_err() {
            let _ = std::fs::write(&path, bytes);
            let _ = std::fs::remove_file(&tmp);
        }
    }
    Some(path)
}

/// Toca o som escolhido para uma notificação.
///
/// Se `custom` apontar para um arquivo de áudio existente, ele substitui o som
/// embutido e é reproduzido pelo player/MCI do sistema. Caso contrário, usa o
/// MP3 embutido, extraído para um arquivo temporário e tocado pelo player/MCI.
pub fn play_sound(sound: NotificationSound, custom: Option<&str>) {
    if let Some(path) = custom.map(str::trim).filter(|path| !path.is_empty()) {
        let path = Path::new(path);
        if path.is_file() {
            play_custom_file(path);
            return;
        }
    }

    let Some(path) = embedded_sound_file(sound) else {
        return;
    };
    play_custom_file(&path);
}

#[cfg(target_os = "windows")]
fn play_custom_file(path: &Path) {
    custom_audio::play(path);
}

#[cfg(target_os = "macos")]
fn play_custom_file(path: &Path) {
    use std::process::Command;

    let path = path.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("memori-custom-sound".to_string())
        .spawn(move || {
            let _ = Command::new("afplay").arg(&path).status();
        });
}

#[cfg(target_os = "linux")]
fn play_custom_file(path: &Path) {
    use std::process::Command;

    let path = path.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("memori-custom-sound".to_string())
        .spawn(move || {
            let candidates: [(&str, &[&str]); 4] = [
                ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
                ("mpv", &["--no-video", "--really-quiet"]),
                ("paplay", &[]),
                ("aplay", &["-q"]),
            ];
            for (program, args) in candidates {
                let mut command = Command::new(program);
                command.args(args).arg(&path);
                if let Ok(mut child) = command.spawn() {
                    if child.wait().is_ok_and(|status| status.success()) {
                        return;
                    }
                }
            }
        });
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn play_custom_file(_path: &Path) {}

/// Reprodução de arquivos de áudio escolhidos pelo usuário no Windows via MCI,
/// que aceita WAV, MP3 e outros formatos suportados pelo sistema.
#[cfg(target_os = "windows")]
mod custom_audio {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Mutex, OnceLock};

    static CURRENT_ALIAS: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);

    #[link(name = "winmm")]
    extern "system" {
        fn mciSendStringW(
            command: *const u16,
            return_string: *mut u16,
            return_length: u32,
            callback: *mut core::ffi::c_void,
        ) -> u32;
    }

    fn mci(command: &str) -> u32 {
        let wide: Vec<u16> = std::ffi::OsStr::new(command)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: `wide` é uma string UTF-16 terminada em NUL, válida durante
        // a chamada; não há buffer de retorno nem callback.
        unsafe { mciSendStringW(wide.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut()) }
    }

    fn current_slot() -> &'static Mutex<Option<String>> {
        CURRENT_ALIAS.get_or_init(|| Mutex::new(None))
    }

    pub fn stop() {
        if let Some(alias) = current_slot()
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .take()
        {
            let _ = mci(&format!("close {alias}"));
        }
    }

    fn open_command(path: &str, alias: &str) -> String {
        let ext = Path::new(path)
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase())
            .unwrap_or_default();
        let kind = match ext.as_str() {
            "wav" | "wave" => " type waveaudio",
            "mp3" | "mpeg" | "mpg" | "mp4" | "m4a" | "aac" | "wma" => " type mpegvideo",
            "mid" | "midi" => " type sequencer",
            _ => "",
        };
        format!("open \"{path}\"{kind} alias {alias}")
    }

    pub fn play(path: &Path) {
        stop();
        let Some(path_str) = path.to_str().map(|value| value.replace('"', "")) else {
            return;
        };
        let alias = format!("memori_sound_{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
        {
            let mut slot = current_slot().lock().unwrap_or_else(|err| err.into_inner());
            *slot = Some(alias.clone());
        }
        let thread_alias = alias.clone();
        let spawned = std::thread::Builder::new()
            .name("memori-custom-sound".to_string())
            .spawn(move || {
                let mut opened = mci(&open_command(&path_str, &thread_alias)) == 0;
                if !opened {
                    opened = mci(&format!("open \"{path_str}\" alias {thread_alias}")) == 0;
                }
                if opened {
                    let _ = mci(&format!("play {thread_alias} wait"));
                    let _ = mci(&format!("close {thread_alias}"));
                }
                let mut slot = current_slot().lock().unwrap_or_else(|err| err.into_inner());
                if slot.as_deref() == Some(thread_alias.as_str()) {
                    *slot = None;
                }
            });
        if spawned.is_err() {
            let mut slot = current_slot().lock().unwrap_or_else(|err| err.into_inner());
            if slot.as_deref() == Some(alias.as_str()) {
                *slot = None;
            }
        }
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
                .timeout(notify_rust::Timeout::Never)
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = (reminder_id, on_action);
            macos::show(category, title, body, tr.close)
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
        tr: &Tr,
    ) -> Result<(), String> {
        #[cfg(target_os = "windows")]
        {
            let _ = &self.icon_path;
            windows_toast::show_message(category, title, body, image_url, tr.close)
        }
        #[cfg(target_os = "linux")]
        {
            let _ = (image_url, tr);
            notify_rust::Notification::new()
                .appname("Memori")
                .summary(&format!("{category} — {title}"))
                .body(body)
                .icon("dialog-information")
                .timeout(notify_rust::Timeout::Never)
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        #[cfg(target_os = "macos")]
        {
            let _ = image_url;
            macos::show(category, title, body, tr.close)
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
        {
            let _ = (category, title, body, image_url, tr);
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
        let bytes = if url.trim_start().starts_with("data:image/") {
            crate::calendar::decode_data_url(url)?
        } else {
            if !crate::freegames::is_safe_http_url(url) {
                return None;
            }
            crate::freegames::fetch_image(url).ok()?
        };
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
        close_label: &str,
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
        // O cenário "reminder" com um botão de ação mantém o popup visível
        // até o usuário clicar em Fechar (ou agir), sem sumir sozinho.
        let xml = format!(
            r#"<toast duration="long" scenario="reminder" activationType="protocol" launch="reminders-check://open">
  <visual>
    <binding template="ToastGeneric">
      <text>{category}</text>
      <text>{title}</text>
      {body_line}
      {image}
    </binding>
  </visual>
  <actions>
    <action content="{close_label}" activationType="system" arguments="dismiss" />
  </actions>
  <audio silent="true" />
</toast>"#,
            image = image,
            category = escape(category),
            title = escape(title),
            body_line = body_line,
            close_label = escape(close_label),
        );
        show_xml(xml)
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::process::{Command, Stdio};

    fn escape(value: &str) -> String {
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', " ")
    }

    pub fn show(category: &str, title: &str, body: &str, close_label: &str) -> Result<(), String> {
        let category = escape(category);
        let title = escape(title);
        let body = escape(body);
        let close_label = escape(close_label);
        let message = if title.is_empty() {
            format!("{category} — {body}")
        } else {
            format!("{category} — {title} — {body}")
        };
        // `display dialog` permanece aberto até o usuário clicar em Fechar,
        // diferente de `display notification`, que some sozinho. O processo
        // roda em segundo plano para não travar a interface enquanto o diálogo
        // está aberto.
        let script = format!(
            "display dialog \"{message}\" with title \"Memori\" buttons {{\"{close_label}\"}} default button \"{close_label}\""
        );
        let mut child = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        std::thread::Builder::new()
            .name("memori-macos-dialog".to_string())
            .spawn(move || {
                let _ = child.wait();
            })
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}
