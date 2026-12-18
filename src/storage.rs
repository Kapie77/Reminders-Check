// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - persistência local, exportação e importação de backups.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Tr;
use crate::model::{Reminder, Store};

pub const APP_NAME: &str = "Reminders Check";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Diretório de dados do aplicativo (criado sob demanda).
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
        if r.repeat_max > 0 && r.repeat_every_minutes == 0 {
            r.repeat_max = 0;
        }
        r.repeat_every_minutes = r.repeat_every_minutes.min(60 * 24 * 30);
        r.repeat_max = r.repeat_max.min(100);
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
    pub reminders: Vec<Reminder>,
}

/// Exporta todos os lembretes para `path` (formato JSON legível).
pub fn export_backup(store: &Store, path: &Path) -> Result<usize, String> {
    let backup = BackupFile {
        app: APP_NAME.to_string(),
        format: 1,
        exported_at: Utc::now(),
        reminders: store.reminders.clone(),
    };
    let mut json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
    json.push('\n');
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(backup.reminders.len())
}

/// Lê um backup exportado pelo Reminders Check. Aceita também:
/// - um `Store` completo (arquivo interno `reminders.json`);
/// - uma lista simples de lembretes.
pub fn import_backup(path: &Path, tr: &Tr) -> Result<Vec<Reminder>, String> {
    let text = fs::read_to_string(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| tr.import_invalid_json.to_string())?;

    let mut reminders: Vec<Reminder> = if let Some(list) = value.get("reminders") {
        serde_json::from_value(list.clone())
            .map_err(|e| tr.import_invalid_reminders(&e.to_string()))?
    } else if value.is_array() {
        serde_json::from_value(value).map_err(|e| tr.import_invalid_reminders(&e.to_string()))?
    } else {
        return Err(tr.import_not_backup.to_string());
    };

    if reminders.len() > 10_000 {
        return Err(tr.import_too_many.to_string());
    }
    sanitize_reminders(&mut reminders, tr);
    Ok(reminders)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;
    use crate::model::IntervalUnit;
    use chrono::Utc;

    fn temp_path(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("reminders-check-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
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
        let n = export_backup(&store, &path).unwrap();
        assert_eq!(n, 2);

        let imported = import_backup(&path, Language::En.tr()).unwrap();
        assert_eq!(imported.len(), 2);

        let mut current = vec![imported[0].clone()];
        let (added, skipped) = merge_reminders(&mut current, imported);
        assert_eq!((added, skipped), (1, 1));

        // Também aceita uma lista simples.
        let list_path = temp_path("list.json");
        fs::write(&list_path, serde_json::to_string(&store.reminders).unwrap()).unwrap();
        assert_eq!(
            import_backup(&list_path, Language::En.tr()).unwrap().len(),
            2
        );

        let _ = fs::remove_dir_all(path.parent().unwrap());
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
