// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - persistência local, exportação e importação de backups.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Tr;
use crate::model::{
    days_in_month, CalendarEvent, CalendarRule, NotificationKind, NotificationRecord, Reminder,
    Store,
};

pub const APP_NAME: &str = "Memori";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Tamanho máximo aceito para a imagem embutida de um evento (data URL).
pub const MAX_IMAGE_DATA_URL: usize = 8 * 1024 * 1024;

/// Diretório de dados do aplicativo (criado sob demanda).
/// Mantém o identificador original para preservar dados de instalações anteriores.
pub fn data_dir() -> PathBuf {
    if let Some(dirs) = ProjectDirs::from("com", "Kapie77", "RemindersCheck") {
        dirs.data_dir().to_path_buf()
    } else {
        PathBuf::from(".reminders-check")
    }
}

/// Caminho do arquivo principal de dados.
pub fn data_file() -> PathBuf {
    data_dir().join("reminders.json")
}

/// Caminho de um arquivo auxiliar dentro do diretório de dados.
pub fn asset_file(name: &str) -> PathBuf {
    data_dir().join(name)
}

/// Aviso estruturado para ser formatado no idioma ativo da interface.
pub enum LoadWarning {
    Corrupt {
        detail: String,
        backup: Option<PathBuf>,
    },
    ReadError(String),
}

/// Resultado do carregamento: o store e um possível aviso para o usuário.
pub struct LoadOutcome {
    pub store: Store,
    pub warning: Option<LoadWarning>,
}

/// Carrega os dados do disco. Um arquivo corrompido é preservado como backup
/// e o app começa vazio, avisando o usuário.
pub fn load(path: &Path) -> LoadOutcome {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<Store>(&text) {
            Ok(mut store) => {
                let tr = store.settings.language.tr();
                sanitize_reminders(&mut store.reminders, tr);
                sanitize_calendar_events(&mut store.calendar_events, tr);
                sanitize_notifications_history(&mut store.notifications_history);
                store.settings.notification_sounds.normalize();
                crate::freegames::sanitize_settings(&mut store.settings.free_games);
                LoadOutcome {
                    store,
                    warning: None,
                }
            }
            Err(err) => {
                let backup = preserve_corrupt_file(path);
                LoadOutcome {
                    store: Store::default(),
                    warning: Some(LoadWarning::Corrupt {
                        detail: err.to_string(),
                        backup,
                    }),
                }
            }
        },
        Err(err) if err.kind() == io::ErrorKind::NotFound => LoadOutcome {
            store: Store::default(),
            warning: None,
        },
        Err(err) => LoadOutcome {
            store: Store::default(),
            warning: Some(LoadWarning::ReadError(err.to_string())),
        },
    }
}

fn preserve_corrupt_file(path: &Path) -> Option<PathBuf> {
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let backup = path.with_file_name(format!("reminders.corrupted-{stamp}.json"));
    fs::copy(path, &backup).ok()?;
    Some(backup)
}

/// Garante que dados importados ou antigos sejam válidos.
pub fn sanitize_reminders(reminders: &mut [Reminder], tr: &Tr) {
    for r in reminders {
        r.title = r.title.trim().to_string();
        if r.title.is_empty() {
            r.title = tr.untitled_reminder.to_string();
        }
        r.notes = r.notes.trim().to_string();
        r.link = r.link.trim().to_string();
        r.interval_value = r.interval_value.max(1);
        if r.one_time {
            r.repeat_every_minutes = 0;
            r.repeat_max = 0;
        }
        if r.repeat_max > 0 && r.repeat_every_minutes == 0 {
            r.repeat_max = 0;
        }
        r.repeat_every_minutes = r.repeat_every_minutes.min(60 * 24 * 30);
        r.repeat_max = r.repeat_max.min(100);
    }
}

/// Garante que eventos de calendário importados ou antigos sejam válidos.
pub fn sanitize_calendar_events(events: &mut [CalendarEvent], tr: &Tr) {
    for e in events {
        e.title = e.title.trim().to_string();
        if e.title.is_empty() {
            e.title = tr.untitled_event.to_string();
        }
        e.description = e.description.trim().to_string();
        e.hour = e.hour.min(23);
        e.minute = e.minute.min(59);
        match &mut e.rule {
            CalendarRule::Annual { month, day } => {
                *month = (*month).clamp(1, 12);
                let max_day = days_in_month(2024, *month);
                *day = (*day).clamp(1, max_day);
            }
            CalendarRule::Easter { offset_days } => {
                *offset_days = (*offset_days).clamp(-366, 366);
            }
        }
        if let Some(image) = &e.image {
            let trimmed = image.trim();
            if trimmed.is_empty() || trimmed.len() > MAX_IMAGE_DATA_URL {
                e.image = None;
            } else {
                e.image = Some(trimmed.to_string());
            }
        }
        if let Some(source) = &e.source {
            let trimmed = source.trim();
            if trimmed.is_empty() {
                e.source = None;
            } else {
                e.source = Some(trimmed.chars().take(64).collect());
            }
        }
        if let Some(custom) = &e.sound_custom {
            let trimmed = custom.trim();
            if trimmed.is_empty() {
                e.sound_custom = None;
            } else {
                e.sound_custom = Some(trimmed.to_string());
            }
        }
        if let Some(sound) = e.sound {
            e.sound = Some(sound.normalized_for(NotificationKind::Calendar));
        }
    }
}

/// Normaliza registros antigos de jogos grátis no histórico: remove os
/// presentes do nome do jogo e o tipo ("Game"/"Jogo"/"Juego") do corpo.
pub fn sanitize_notifications_history(history: &mut [NotificationRecord]) {
    const OLD_KIND_LABELS: [&str; 9] = [
        "Game",
        "Jogo",
        "Juego",
        "Early Access",
        "Acesso Antecipado",
        "Acceso Anticipado",
        "Key giveaway",
        "Sorteio de chave",
        "Sorteo de clave",
    ];
    for record in history {
        if record.kind != NotificationKind::FreeGame {
            continue;
        }
        let title = record
            .title
            .trim_matches(|c: char| c == '🎁' || c.is_whitespace());
        if !title.is_empty() {
            record.title = title.to_string();
        }
        let body = record
            .body
            .split(" · ")
            .filter(|part| {
                let part = part.trim();
                !OLD_KIND_LABELS
                    .iter()
                    .any(|label| label.eq_ignore_ascii_case(part))
            })
            .collect::<Vec<_>>()
            .join(" · ");
        record.body = body;
    }
}

/// Grava os dados de forma atômica (arquivo temporário + rename).
pub fn save(path: &Path, store: &Store) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_vec_pretty(store)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, &json)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Em alguns sistemas o rename sobre um arquivo existente pode falhar.
            let _ = fs::remove_file(path);
            fs::rename(&tmp, path)
        }
    }
}

/// Estrutura do arquivo de backup exportado.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFile {
    pub app: String,
    pub format: u32,
    pub exported_at: DateTime<Utc>,
    #[serde(default)]
    pub reminders: Vec<Reminder>,
    #[serde(default)]
    pub calendar_events: Vec<CalendarEvent>,
}

/// Escopo de um backup: tudo, somente calendário ou somente lembretes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupScope {
    Everything,
    Calendar,
    Reminders,
}

impl BackupScope {
    pub const ALL: [BackupScope; 3] = [
        BackupScope::Everything,
        BackupScope::Calendar,
        BackupScope::Reminders,
    ];

    pub fn includes_reminders(self) -> bool {
        matches!(self, BackupScope::Everything | BackupScope::Reminders)
    }

    pub fn includes_calendar(self) -> bool {
        matches!(self, BackupScope::Everything | BackupScope::Calendar)
    }
}

/// Contagem do que foi exportado em um backup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupCounts {
    pub reminders: usize,
    pub events: usize,
}

/// Conteúdo lido de um backup.
pub struct ImportedBackup {
    pub reminders: Vec<Reminder>,
    pub calendar_events: Vec<CalendarEvent>,
}

/// Exporta lembretes e eventos do calendário para `path` (formato JSON legível).
/// As credenciais dos canais remotos nunca são incluídas.
pub fn export_backup(
    store: &Store,
    path: &Path,
    scope: BackupScope,
) -> Result<BackupCounts, String> {
    let backup = BackupFile {
        app: APP_NAME.to_string(),
        format: 2,
        exported_at: Utc::now(),
        reminders: if scope.includes_reminders() {
            store.reminders.clone()
        } else {
            Vec::new()
        },
        calendar_events: if scope.includes_calendar() {
            store.calendar_events.clone()
        } else {
            Vec::new()
        },
    };
    let mut json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
    json.push('\n');
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(BackupCounts {
        reminders: backup.reminders.len(),
        events: backup.calendar_events.len(),
    })
}

/// Lê um backup exportado pelo Memori (ou pelo antigo Reminders Check). Aceita também:
/// - um `Store` completo (arquivo interno `reminders.json`);
/// - uma lista simples de lembretes;
/// - backups antigos, só com lembretes.
pub fn import_backup(path: &Path, tr: &Tr) -> Result<ImportedBackup, String> {
    let text = fs::read_to_string(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| tr.import_invalid_json.to_string())?;

    let mut reminders: Vec<Reminder> = Vec::new();
    let mut calendar_events: Vec<CalendarEvent> = Vec::new();

    if value.is_array() {
        reminders = serde_json::from_value(value)
            .map_err(|e| tr.import_invalid_reminders(&e.to_string()))?;
    } else if value.is_object() {
        let has_reminders = value.get("reminders").is_some();
        let events_key = value.get("calendar_events").or_else(|| value.get("events"));
        if !has_reminders && events_key.is_none() {
            return Err(tr.import_not_backup.to_string());
        }
        if let Some(list) = value.get("reminders") {
            reminders = serde_json::from_value(list.clone())
                .map_err(|e| tr.import_invalid_reminders(&e.to_string()))?;
        }
        if let Some(list) = events_key {
            calendar_events = serde_json::from_value(list.clone())
                .map_err(|e| tr.import_invalid_events(&e.to_string()))?;
        }
    } else {
        return Err(tr.import_not_backup.to_string());
    }

    if reminders.len() > 10_000 {
        return Err(tr.import_too_many.to_string());
    }
    if calendar_events.len() > 10_000 {
        return Err(tr.import_too_many_events.to_string());
    }
    sanitize_reminders(&mut reminders, tr);
    sanitize_calendar_events(&mut calendar_events, tr);
    Ok(ImportedBackup {
        reminders,
        calendar_events,
    })
}

/// Junta lembretes importados aos atuais, sem duplicar IDs.
/// Retorna (adicionados, ignorados).
pub fn merge_reminders(current: &mut Vec<Reminder>, incoming: Vec<Reminder>) -> (usize, usize) {
    let mut added = 0;
    let mut skipped = 0;
    for r in incoming {
        if current.iter().any(|c| c.id == r.id) {
            skipped += 1;
        } else {
            current.push(r);
            added += 1;
        }
    }
    (added, skipped)
}

/// Junta eventos de calendário importados aos atuais, sem duplicar IDs.
/// Retorna (adicionados, ignorados).
pub fn merge_calendar_events(
    current: &mut Vec<CalendarEvent>,
    incoming: Vec<CalendarEvent>,
) -> (usize, usize) {
    let mut added = 0;
    let mut skipped = 0;
    for e in incoming {
        if current.iter().any(|c| c.id == e.id) {
            skipped += 1;
        } else {
            current.push(e);
            added += 1;
        }
    }
    (added, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use crate::model::{CalendarEvent, CalendarRule, IntervalUnit};
    use chrono::Utc;

    fn temp_path(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("reminders-check-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn old_free_game_history_is_normalized() {
        let mut history = vec![NotificationRecord {
            id: uuid::Uuid::new_v4(),
            kind: NotificationKind::FreeGame,
            title: "🎁 Dungeon Clawler 🎁".to_string(),
            body: "Epic Games · Game · Ends Dec 23, 2026 at 1:00 PM".to_string(),
            occurred_at: Utc::now(),
            image_url: None,
            link: None,
        }];
        sanitize_notifications_history(&mut history);
        assert_eq!(history[0].title, "Dungeon Clawler");
        assert_eq!(history[0].body, "Epic Games · Ends Dec 23, 2026 at 1:00 PM");
    }

    #[test]
    fn save_and_load_roundtrip() {
        let path = temp_path("reminders.json");
        let mut store = Store::default();
        store.reminders.push(Reminder::new(
            "E-mail",
            "",
            "https://mail.example.com",
            6,
            IntervalUnit::Months,
            0,
            0,
            Utc::now(),
        ));
        save(&path, &store).unwrap();
        let loaded = load(&path);
        assert!(loaded.warning.is_none());
        assert_eq!(loaded.store.reminders.len(), 1);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn export_and_import_backup() {
        let path = temp_path("backup.json");
        let base = Utc::now();
        let mut store = Store::default();
        store.reminders.push(Reminder::new(
            "A",
            "",
            "",
            1,
            IntervalUnit::Days,
            0,
            0,
            base,
        ));
        store.reminders.push(Reminder::new(
            "B",
            "",
            "",
            2,
            IntervalUnit::Weeks,
            0,
            0,
            base,
        ));
        store.calendar_events.push(CalendarEvent::new_annual(
            "Natal",
            "Feliz Natal!",
            12,
            25,
            9,
            0,
            None,
            Some("western".into()),
            base,
        ));
        let counts = export_backup(&store, &path, BackupScope::Everything).unwrap();
        assert_eq!(counts.reminders, 2);
        assert_eq!(counts.events, 1);

        let imported = import_backup(&path, Language::En.tr()).unwrap();
        assert_eq!(imported.reminders.len(), 2);
        assert_eq!(imported.calendar_events.len(), 1);
        assert_eq!(imported.calendar_events[0].title, "Natal");

        // Exportação somente de calendário.
        let calendar_path = temp_path("calendar-backup.json");
        let calendar_counts = export_backup(&store, &calendar_path, BackupScope::Calendar).unwrap();
        assert_eq!(calendar_counts.reminders, 0);
        assert_eq!(calendar_counts.events, 1);
        let calendar_import = import_backup(&calendar_path, Language::En.tr()).unwrap();
        assert!(calendar_import.reminders.is_empty());
        assert_eq!(calendar_import.calendar_events.len(), 1);

        // Exportação somente de lembretes.
        let reminders_path = temp_path("reminders-backup.json");
        let reminders_counts =
            export_backup(&store, &reminders_path, BackupScope::Reminders).unwrap();
        assert_eq!(reminders_counts.reminders, 2);
        assert_eq!(reminders_counts.events, 0);
        let reminders_import = import_backup(&reminders_path, Language::En.tr()).unwrap();
        assert_eq!(reminders_import.reminders.len(), 2);
        assert!(reminders_import.calendar_events.is_empty());
        assert!(BackupScope::Everything.includes_calendar());
        assert!(BackupScope::Everything.includes_reminders());
        assert!(!BackupScope::Calendar.includes_reminders());
        assert!(!BackupScope::Reminders.includes_calendar());

        let mut current = vec![imported.reminders[0].clone()];
        let (added, skipped) = merge_reminders(&mut current, imported.reminders);
        assert_eq!((added, skipped), (1, 1));

        let mut events = vec![imported.calendar_events[0].clone()];
        let (added, skipped) = merge_calendar_events(&mut events, imported.calendar_events);
        assert_eq!((added, skipped), (0, 1));

        // Também aceita uma lista simples.
        let list_path = temp_path("list.json");
        fs::write(&list_path, serde_json::to_string(&store.reminders).unwrap()).unwrap();
        let imported_list = import_backup(&list_path, Language::En.tr()).unwrap();
        assert_eq!(imported_list.reminders.len(), 2);
        assert!(imported_list.calendar_events.is_empty());

        // Backups antigos (só lembretes) continuam válidos.
        let old_path = temp_path("old-backup.json");
        let old = serde_json::json!({
            "app": "Reminders Check",
            "format": 1,
            "exported_at": base,
            "reminders": store.reminders,
        });
        fs::write(&old_path, old.to_string()).unwrap();
        let old_import = import_backup(&old_path, Language::En.tr()).unwrap();
        assert_eq!(old_import.reminders.len(), 2);
        assert!(old_import.calendar_events.is_empty());

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn calendar_event_sanitization_clamps_fields() {
        let mut events = vec![CalendarEvent {
            id: uuid::Uuid::new_v4(),
            title: "  ".into(),
            description: "  hi  ".into(),
            rule: CalendarRule::Annual { month: 13, day: 40 },
            hour: 99,
            minute: 99,
            image: Some("   ".into()),
            sound: None,
            sound_custom: Some("   ".into()),
            last_fired_year: None,
            source: Some("  ".into()),
            created_at: Utc::now(),
        }];
        sanitize_calendar_events(&mut events, Language::En.tr());
        assert_eq!(events[0].title, "Untitled event");
        assert_eq!(events[0].description, "hi");
        assert_eq!(events[0].hour, 23);
        assert_eq!(events[0].minute, 59);
        assert!(events[0].image.is_none());
        assert!(events[0].sound_custom.is_none());
        assert!(events[0].source.is_none());
        assert_eq!(events[0].rule, CalendarRule::Annual { month: 12, day: 31 });
    }

    #[test]
    fn corrupt_file_is_backed_up() {
        let path = temp_path("reminders.json");
        fs::write(&path, "{ isto não é json").unwrap();
        let outcome = load(&path);
        assert!(outcome.store.reminders.is_empty());
        assert!(outcome.warning.is_some());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
