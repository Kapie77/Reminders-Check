// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - calendário anual: calendários prontos, imagens, importação
// (JSON/ICS e URL) e exportação de eventos.

use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use chrono::{DateTime, Local, Utc};
use serde_json::Value;
use uuid::Uuid;

use crate::i18n::{Language, Tr};
use crate::model::{CalendarEvent, CalendarRule, NotificationSound};
use crate::storage;

pub const WESTERN_PACK: &str = "western";
pub const BRAZIL_PACK: &str = "brazil";
pub const IMPORTED_SOURCE: &str = "import";

pub const MAX_IMPORT_EVENTS: usize = 2000;
pub const MAX_FETCH_BYTES: usize = 2 * 1024 * 1024;
const MAX_CALENDAR_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_IMAGE_FILE_BYTES: u64 = 15 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 900;

const IMG_NEWYEAR: &[u8] = include_bytes!("../assets/calendar/newyear.png");
const IMG_VALENTINE: &[u8] = include_bytes!("../assets/calendar/valentine.png");
const IMG_EASTER: &[u8] = include_bytes!("../assets/calendar/easter.png");
const IMG_HALLOWEEN: &[u8] = include_bytes!("../assets/calendar/halloween.png");
const IMG_CHRISTMAS: &[u8] = include_bytes!("../assets/calendar/christmas.png");
const IMG_TIRADENTES: &[u8] = include_bytes!("../assets/calendar/tiradentes.png");
const IMG_INDEPENDENCE: &[u8] = include_bytes!("../assets/calendar/independence.png");
const IMG_APARECIDA: &[u8] = include_bytes!("../assets/calendar/aparecida.png");
const IMG_FINADOS: &[u8] = include_bytes!("../assets/calendar/finados.png");
const IMG_REPUBLIC: &[u8] = include_bytes!("../assets/calendar/republic.png");

// ---------------------------------------------------------------------------
// Imagens (data URLs)
// ---------------------------------------------------------------------------

/// Converte bytes PNG em uma data URL embutível no evento.
pub fn png_data_url(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(22 + bytes.len() * 4 / 3);
    out.push_str("data:image/png;base64,");
    out.push_str(&base64::engine::general_purpose::STANDARD.encode(bytes));
    out
}

/// Decodifica os bytes de uma data URL `data:image/...;base64,...`.
pub fn decode_data_url(url: &str) -> Option<Vec<u8>> {
    let rest = url.trim().strip_prefix("data:")?;
    let (_, b64) = rest.split_once(',')?;
    base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .ok()
}

/// Decodifica uma data URL em imagem pronta para textura do egui.
pub fn decode_image(url: &str) -> Option<egui::ColorImage> {
    let bytes = decode_data_url(url)?;
    let decoded = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        decoded.as_raw(),
    ))
}

/// Lê um arquivo de imagem (PNG/JPEG), redimensiona se necessário e devolve
/// uma data URL PNG compacta para guardar dentro do evento.
pub fn load_image_file(path: &Path) -> Result<String, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_IMAGE_FILE_BYTES {
        return Err("image file is too large".to_string());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let img =
        image::load_from_memory(&bytes).map_err(|_| "unsupported image format".to_string())?;
    let img = if img.width() > MAX_IMAGE_DIMENSION || img.height() > MAX_IMAGE_DIMENSION {
        img.resize(
            MAX_IMAGE_DIMENSION,
            MAX_IMAGE_DIMENSION,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let mut cursor = Cursor::new(Vec::new());
    img.write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let bytes = cursor.into_inner();
    if bytes.len() > storage::MAX_IMAGE_DATA_URL * 3 / 4 {
        return Err("image file is too large".to_string());
    }
    Ok(png_data_url(&bytes))
}

// ---------------------------------------------------------------------------
// Calendários prontos
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct CalendarPack {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub events: Vec<CalendarEvent>,
}

/// Calendários prontos, com textos no idioma escolhido.
pub fn builtin_packs(lang: Language) -> Vec<CalendarPack> {
    let tr = lang.tr();
    let now = Utc::now();
    let src_western = Some(WESTERN_PACK.to_string());
    let src_brazil = Some(BRAZIL_PACK.to_string());

    let western = vec![
        CalendarEvent::new_annual(
            tr.pack_newyear_title,
            tr.pack_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_NEWYEAR)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_valentine_title,
            tr.pack_valentine_desc,
            2,
            14,
            9,
            0,
            Some(png_data_url(IMG_VALENTINE)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_easter_title,
            tr.pack_easter_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_EASTER)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_halloween_title,
            tr.pack_halloween_desc,
            10,
            31,
            9,
            0,
            Some(png_data_url(IMG_HALLOWEEN)),
            src_western.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_christmas_title,
            tr.pack_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_CHRISTMAS)),
            src_western.clone(),
            now,
        ),
    ];

    let brazil = vec![
        CalendarEvent::new_annual(
            tr.pack_newyear_title,
            tr.pack_newyear_desc,
            1,
            1,
            0,
            0,
            Some(png_data_url(IMG_NEWYEAR)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::with_easter(
            tr.pack_easter_title,
            tr.pack_easter_desc,
            0,
            9,
            0,
            Some(png_data_url(IMG_EASTER)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_tiradentes_title,
            tr.pack_tiradentes_desc,
            4,
            21,
            9,
            0,
            Some(png_data_url(IMG_TIRADENTES)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_independence_title,
            tr.pack_independence_desc,
            9,
            7,
            9,
            0,
            Some(png_data_url(IMG_INDEPENDENCE)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_aparecida_title,
            tr.pack_aparecida_desc,
            10,
            12,
            9,
            0,
            Some(png_data_url(IMG_APARECIDA)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_finados_title,
            tr.pack_finados_desc,
            11,
            2,
            9,
            0,
            Some(png_data_url(IMG_FINADOS)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_republic_title,
            tr.pack_republic_desc,
            11,
            15,
            9,
            0,
            Some(png_data_url(IMG_REPUBLIC)),
            src_brazil.clone(),
            now,
        ),
        CalendarEvent::new_annual(
            tr.pack_christmas_title,
            tr.pack_christmas_desc,
            12,
            25,
            9,
            0,
            Some(png_data_url(IMG_CHRISTMAS)),
            src_brazil.clone(),
            now,
        ),
    ];

    vec![
        CalendarPack {
            id: WESTERN_PACK,
            name: tr.builtin_western_name,
            description: tr.builtin_western_desc,
            events: western,
        },
        CalendarPack {
            id: BRAZIL_PACK,
            name: tr.builtin_brazil_name,
            description: tr.builtin_brazil_desc,
            events: brazil,
        },
    ]
}

/// O calendário pronto já está ativo (tem eventos com essa origem)?
pub fn pack_active(events: &[CalendarEvent], pack_id: &str) -> bool {
    events.iter().any(|e| e.source.as_deref() == Some(pack_id))
}

/// Adiciona os eventos do calendário pronto ao calendário do usuário.
pub fn activate_pack(
    events: &mut Vec<CalendarEvent>,
    pack: &CalendarPack,
    now: DateTime<Local>,
) -> usize {
    let mut added = 0;
    for mut event in pack.events.clone() {
        // Evita duplicar feriados que já existem no calendário (ex.: Natal nos
        // calendários Ocidental e do Brasil).
        let duplicate = events.iter().any(|e| {
            e.rule == event.rule
                && e.hour == event.hour
                && e.minute == event.minute
                && e.title == event.title
        });
        if duplicate {
            continue;
        }
        event.id = Uuid::new_v4();
        event.last_fired_year = None;
        event.suppress_if_passed_today(now);
        events.push(event);
        added += 1;
    }
    added
}

/// Remove todos os eventos de um calendário pronto. Retorna quantos saíram.
pub fn remove_pack(events: &mut Vec<CalendarEvent>, pack_id: &str) -> usize {
    let before = events.len();
    events.retain(|e| e.source.as_deref() != Some(pack_id));
    before - events.len()
}

// ---------------------------------------------------------------------------
// Exportação e importação de arquivos JSON / ICS
// ---------------------------------------------------------------------------

pub struct ImportedCalendar {
    pub name: Option<String>,
    pub events: Vec<CalendarEvent>,
}

/// Exporta eventos do calendário em JSON legível (reimportável pelo app).
/// Áudios próprios dos eventos são embutidos como data URLs para que o
/// arquivo continue funcionando em outro computador.
pub fn export_events(
    path: &Path,
    events: &[CalendarEvent],
    name: Option<&str>,
) -> Result<usize, String> {
    let mut portable = events.to_vec();
    for event in &mut portable {
        if let Some(custom) = event.sound_custom.as_deref() {
            event.sound_custom_data = storage::sound_file_data_url(Path::new(custom.trim()));
        }
    }
    let payload = serde_json::json!({
        "app": storage::APP_NAME,
        "format": 2,
        "kind": "calendar",
        "exported_at": Utc::now(),
        "name": name.unwrap_or("My calendar"),
        "events": portable,
    });
    let mut json = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    json.push('\n');
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(events.len())
}

/// Lê e interpreta um arquivo de calendário local (JSON ou ICS).
pub fn import_calendar_file(path: &Path, tr: &Tr) -> Result<ImportedCalendar, String> {
    let meta = fs::metadata(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    if meta.len() > MAX_CALENDAR_FILE_BYTES {
        return Err(tr.calendar_too_large.to_string());
    }
    let text = fs::read_to_string(path).map_err(|e| tr.import_read_failed(&e.to_string()))?;
    parse_calendar_text(&text, tr)
}

/// Interpreta o conteúdo de um calendário em JSON ou iCalendar (ICS).
pub fn parse_calendar_text(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let cleaned = text.trim_start_matches('\u{feff}').trim();
    if cleaned.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    let upper = cleaned.to_ascii_uppercase();
    if cleaned.starts_with('{') || cleaned.starts_with('[') {
        parse_json_calendar(cleaned, tr)
    } else if upper.contains("BEGIN:VCALENDAR") || upper.contains("BEGIN:VEVENT") {
        parse_ics_calendar(cleaned, tr)
    } else {
        Err(tr.calendar_invalid.to_string())
    }
}

fn parse_json_calendar(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|_| tr.import_invalid_json.to_string())?;
    let now = Utc::now();

    let (name, raw_events): (Option<String>, Vec<Value>) = if let Some(arr) = value.as_array() {
        (None, arr.clone())
    } else if let Some(obj) = value.as_object() {
        let name = obj
            .get("name")
            .or_else(|| obj.get("calendar"))
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if let Some(arr) = obj
            .get("events")
            .or_else(|| obj.get("calendar_events"))
            .and_then(|v| v.as_array())
        {
            (name, arr.clone())
        } else if obj.contains_key("title")
            || obj.contains_key("month")
            || obj.contains_key("date")
            || obj.contains_key("rule")
        {
            (name, vec![value.clone()])
        } else {
            return Err(tr.calendar_invalid.to_string());
        }
    } else {
        return Err(tr.calendar_invalid.to_string());
    };

    if raw_events.len() > MAX_IMPORT_EVENTS {
        return Err(tr.calendar_too_many.to_string());
    }

    let mut events = Vec::new();
    for raw in &raw_events {
        if let Some(event) = parse_event_value(raw, tr, now) {
            events.push(event);
        }
    }
    if events.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    storage::sanitize_calendar_events(&mut events, tr);
    storage::materialize_event_sounds(&mut events);
    Ok(ImportedCalendar { name, events })
}

fn parse_event_value(raw: &Value, tr: &Tr, now: DateTime<Utc>) -> Option<CalendarEvent> {
    let obj = raw.as_object()?;
    let title = obj
        .get("title")
        .or_else(|| obj.get("name"))
        .or_else(|| obj.get("summary"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if title.is_empty() {
        return None;
    }
    let description = obj
        .get("description")
        .or_else(|| obj.get("notes"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let image = obj
        .get("image")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| s.starts_with("data:image/") && s.len() <= storage::MAX_IMAGE_DATA_URL);

    let mut rule: Option<CalendarRule> = None;
    if let Some(r) = obj.get("rule") {
        if let Ok(parsed) = serde_json::from_value::<CalendarRule>(r.clone()) {
            rule = Some(parsed);
        }
    }
    if rule.is_none() {
        if let Some(offset) = obj.get("easter_offset").and_then(|v| v.as_i64()) {
            rule = Some(CalendarRule::Easter {
                offset_days: offset as i32,
            });
        }
    }
    if rule.is_none() {
        let month = obj.get("month").and_then(|v| v.as_u64());
        let day = obj.get("day").and_then(|v| v.as_u64());
        if let (Some(m), Some(d)) = (month, day) {
            rule = Some(CalendarRule::Annual {
                month: m as u32,
                day: d as u32,
            });
        }
    }
    if rule.is_none() {
        if let Some(date) = obj.get("date").and_then(|v| v.as_str()) {
            if let Some((m, d)) = parse_month_day(date) {
                rule = Some(CalendarRule::Annual { month: m, day: d });
            }
        }
    }
    let rule = rule?;

    let has_hour = obj.get("hour").is_some();
    let mut hour = obj.get("hour").and_then(|v| v.as_u64()).unwrap_or(9) as u32;
    let mut minute = obj.get("minute").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    if !has_hour {
        if let Some(time) = obj.get("time").and_then(|v| v.as_str()) {
            if let Some((h, m)) = parse_time(time) {
                hour = h;
                minute = m;
            }
        }
    }

    let id = obj
        .get("id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4);
    let last_fired_year = obj
        .get("last_fired_year")
        .and_then(|v| v.as_i64())
        .map(|y| y as i32);
    let source = obj
        .get("source")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| Some(IMPORTED_SOURCE.to_string()));
    let created_at = obj
        .get("created_at")
        .and_then(|v| serde_json::from_value::<DateTime<Utc>>(v.clone()).ok())
        .unwrap_or(now);
    let sound = obj
        .get("sound")
        .and_then(|v| serde_json::from_value::<NotificationSound>(v.clone()).ok());
    let sound_custom = obj
        .get("sound_custom")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let sound_custom_data = obj
        .get("sound_custom_data")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| {
            !s.is_empty() && s.len() <= storage::MAX_SOUND_DATA_URL && s.starts_with("data:audio/")
        });

    let _ = tr;
    Some(CalendarEvent {
        id,
        title,
        description,
        rule,
        hour: hour.min(23),
        minute: minute.min(59),
        image,
        sound,
        sound_custom,
        sound_custom_data,
        last_fired_year,
        source,
        created_at,
    })
}

fn parse_time(text: &str) -> Option<(u32, u32)> {
    let mut parts = text.trim().split(':');
    let hour = parts.next()?.trim().parse::<u32>().ok()?;
    let minute = parts.next().unwrap_or("0").trim().parse::<u32>().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some((hour, minute))
}

fn parse_month_day(text: &str) -> Option<(u32, u32)> {
    let trimmed = text.trim();
    let sep = if trimmed.contains('-') { '-' } else { '/' };
    let parts: Vec<&str> = trimmed.split(sep).collect();
    match parts.as_slice() {
        [a, b] => {
            let m = a.trim().parse::<u32>().ok()?;
            let d = b.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        [_y, m, d] if sep == '-' => {
            let m = m.trim().parse::<u32>().ok()?;
            let d = d.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        [d, m, _y] if sep == '/' => {
            let d = d.trim().parse::<u32>().ok()?;
            let m = m.trim().parse::<u32>().ok()?;
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                Some((m, d))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_ics_calendar(text: &str, tr: &Tr) -> Result<ImportedCalendar, String> {
    let now = Utc::now();
    let mut lines: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if (line.starts_with(' ') || line.starts_with('\t')) && !lines.is_empty() {
            if let Some(last) = lines.last_mut() {
                last.push_str(line.trim_start());
            }
        } else {
            lines.push(line.to_string());
        }
    }

    let mut events: Vec<CalendarEvent> = Vec::new();
    let mut calendar_name: Option<String> = None;
    let mut in_event = false;
    let mut summary = String::new();
    let mut description = String::new();
    let mut dtstart: Option<(u32, u32, u32, u32)> = None;
    let mut yearly_ok = true;
    let mut has_dtstart = false;

    for line in &lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:VEVENT") {
            in_event = true;
            summary.clear();
            description.clear();
            dtstart = None;
            yearly_ok = true;
            has_dtstart = false;
            continue;
        }
        if upper.starts_with("END:VEVENT") {
            if in_event {
                if let Some((month, day, hour, minute)) = dtstart {
                    if yearly_ok {
                        let title = if summary.trim().is_empty() {
                            tr.untitled_event.to_string()
                        } else {
                            summary.trim().to_string()
                        };
                        events.push(CalendarEvent {
                            id: Uuid::new_v4(),
                            title,
                            description: description.trim().to_string(),
                            rule: CalendarRule::Annual { month, day },
                            hour,
                            minute,
                            image: None,
                            sound: None,
                            sound_custom: None,
                            sound_custom_data: None,
                            last_fired_year: None,
                            source: Some(IMPORTED_SOURCE.to_string()),
                            created_at: now,
                        });
                    }
                }
                let _ = has_dtstart;
            }
            in_event = false;
            continue;
        }
        if !in_event {
            if upper.starts_with("X-WR-CALNAME:") {
                if let Some((_, value)) = line.split_once(':') {
                    let trimmed = unescape_ics(value).trim().to_string();
                    if !trimmed.is_empty() {
                        calendar_name = Some(trimmed);
                    }
                }
            }
            continue;
        }
        let Some((left, value)) = line.split_once(':') else {
            continue;
        };
        let prop = left
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        match prop.as_str() {
            "SUMMARY" => summary = unescape_ics(value),
            "DESCRIPTION" => description = unescape_ics(value),
            "DTSTART" => {
                has_dtstart = true;
                if let Some((year, month, day, hour, minute)) = parse_ics_datetime(value) {
                    let _ = year;
                    dtstart = Some((month, day, hour, minute));
                }
            }
            "RRULE" => {
                let rule_upper = value.to_ascii_uppercase();
                if rule_upper.contains("FREQ=") && !rule_upper.contains("FREQ=YEARLY") {
                    yearly_ok = false;
                }
            }
            _ => {}
        }
    }

    if events.len() > MAX_IMPORT_EVENTS {
        return Err(tr.calendar_too_many.to_string());
    }
    if events.is_empty() {
        return Err(tr.calendar_invalid.to_string());
    }
    storage::sanitize_calendar_events(&mut events, tr);
    Ok(ImportedCalendar {
        name: calendar_name,
        events,
    })
}

/// Interpreta `20261225` ou `20261225T093000` (com ou sem `Z`).
/// Eventos de dia inteiro recebem 09:00 como horário padrão.
fn parse_ics_datetime(value: &str) -> Option<(i32, u32, u32, u32, u32)> {
    let trimmed = value.trim().trim_end_matches('Z');
    let (date_part, time_part) = match trimmed.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (trimmed, None),
    };
    let digits: String = date_part.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return None;
    }
    let year = digits[0..4].parse::<i32>().ok()?;
    let month = digits[4..6].parse::<u32>().ok()?;
    let day = digits[6..8].parse::<u32>().ok()?;
    let (hour, minute) = match time_part {
        Some(t) => {
            let tdigits: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
            if tdigits.len() >= 4 {
                (
                    tdigits[0..2].parse::<u32>().ok()?,
                    tdigits[2..4].parse::<u32>().ok()?,
                )
            } else {
                (9, 0)
            }
        }
        None => (9, 0),
    };
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    Some((year, month, day, hour, minute))
}

fn unescape_ics(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(',') => out.push(','),
                Some(';') => out.push(';'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Download pela internet
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchError {
    InvalidUrl,
    Network,
    TooLarge,
    Empty,
}

/// Baixa o conteúdo de um calendário (JSON ou ICS) com limites de tempo e
/// tamanho. Mensagens de erro nunca incluem a URL.
pub fn fetch_calendar(url: &str) -> Result<String, FetchError> {
    let url = url.trim();
    if url.is_empty() || url.chars().any(|c| c.is_whitespace()) {
        return Err(FetchError::InvalidUrl);
    }
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err(FetchError::InvalidUrl);
    }
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout(Duration::from_secs(25))
        .user_agent(concat!("Memori/", env!("CARGO_PKG_VERSION")))
        .build();
    let response = agent.get(url).call().map_err(|_| FetchError::Network)?;
    let status = response.status();
    if !(200..300).contains(&status) {
        return Err(FetchError::Network);
    }
    if let Some(len) = response
        .header("Content-Length")
        .and_then(|v| v.trim().parse::<u64>().ok())
    {
        if len as usize > MAX_FETCH_BYTES {
            return Err(FetchError::TooLarge);
        }
    }
    let mut buf = Vec::new();
    response
        .into_reader()
        .take((MAX_FETCH_BYTES + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|_| FetchError::Network)?;
    if buf.len() > MAX_FETCH_BYTES {
        return Err(FetchError::TooLarge);
    }
    if buf.is_empty() {
        return Err(FetchError::Empty);
    }
    let text = String::from_utf8(buf).map_err(|_| FetchError::Empty)?;
    if text.trim().is_empty() {
        return Err(FetchError::Empty);
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easter_and_builtin_packs() {
        let packs_en = builtin_packs(Language::En);
        let packs_pt = builtin_packs(Language::PtBr);
        assert_eq!(packs_en.len(), 2);
        assert_eq!(packs_en[0].id, WESTERN_PACK);
        assert_eq!(packs_en[1].id, BRAZIL_PACK);
        assert_eq!(packs_en[0].events.len(), 5);
        assert_eq!(packs_en[1].events.len(), 8);
        assert_ne!(packs_en[0].name, packs_pt[0].name);

        let easter = packs_en[0]
            .events
            .iter()
            .find(|e| matches!(e.rule, CalendarRule::Easter { .. }))
            .unwrap();
        assert_eq!(
            easter.date_in_year(2026),
            chrono::NaiveDate::from_ymd_opt(2026, 4, 5)
        );
        assert!(packs_en[0].events.iter().all(|e| e.image.is_some()));
    }

    #[test]
    fn pack_activate_and_remove() {
        let packs = builtin_packs(Language::En);
        let mut events = Vec::new();
        let now = Local::now();
        let added = activate_pack(&mut events, &packs[0], now);
        assert_eq!(added, 5);
        assert!(pack_active(&events, WESTERN_PACK));
        assert!(!pack_active(&events, BRAZIL_PACK));
        // O calendário do Brasil compartilha Ano Novo, Páscoa e Natal com o
        // Ocidental; apenas os outros 5 feriados devem ser adicionados.
        let added_brazil = activate_pack(&mut events, &packs[1], now);
        assert_eq!(added_brazil, 5);
        assert_eq!(events.len(), 10);
        assert!(pack_active(&events, BRAZIL_PACK));
        let removed_brazil = remove_pack(&mut events, BRAZIL_PACK);
        assert_eq!(removed_brazil, 5);
        assert_eq!(events.len(), 5);
        let removed = remove_pack(&mut events, WESTERN_PACK);
        assert_eq!(removed, 5);
        assert!(events.is_empty());
    }

    #[test]
    fn image_data_url_roundtrip() {
        let url = png_data_url(IMG_CHRISTMAS);
        assert!(url.starts_with("data:image/png;base64,"));
        let image = decode_image(&url).expect("decode image");
        assert_eq!(image.resolution(), [400, 240]);
    }

    #[test]
    fn parse_json_calendar_flexible_formats() {
        let tr = Language::En.tr();
        let json = r#"{
            "name": "My calendar",
            "events": [
                {"title": "Christmas", "description": "Merry Christmas!", "date": "12-25", "time": "09:30", "sound": "bell", "sound_custom": "  C:\\sounds\\natal.mp3  "},
                {"title": "New Year", "month": 1, "day": 1, "hour": 0, "minute": 0},
                {"title": "Easter", "easter_offset": 0, "time": "10:00"}
            ]
        }"#;
        let parsed = parse_calendar_text(json, tr).unwrap();
        assert_eq!(parsed.name.as_deref(), Some("My calendar"));
        assert_eq!(parsed.events.len(), 3);
        assert_eq!(
            parsed.events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!((parsed.events[0].hour, parsed.events[0].minute), (9, 30));
        assert_eq!(parsed.events[0].sound, Some(NotificationSound::Calendar1));
        assert_eq!(
            parsed.events[0].sound_custom.as_deref(),
            Some(r"C:\sounds\natal.mp3")
        );
        assert!(parsed.events[1].sound.is_none());
        assert!(parsed.events[1].sound_custom.is_none());
        assert_eq!(
            parsed.events[2].rule,
            CalendarRule::Easter { offset_days: 0 }
        );
        assert_eq!(parsed.events[2].source.as_deref(), Some(IMPORTED_SOURCE));
    }

    #[test]
    fn parse_exported_calendar_roundtrip() {
        let tr = Language::En.tr();
        let packs = builtin_packs(Language::En);
        let dir = std::env::temp_dir().join(format!("rc-cal-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("calendar.json");
        export_events(&path, &packs[0].events, Some("Western")).unwrap();
        let imported = import_calendar_file(&path, tr).unwrap();
        assert_eq!(imported.events.len(), 5);
        assert_eq!(imported.events[0].id, packs[0].events[0].id);
        assert!(imported.events[0].image.is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn exported_calendar_embeds_custom_audio() {
        let tr = Language::En.tr();
        let dir = std::env::temp_dir().join(format!("rc-cal-audio-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let audio_path = dir.join("festa.mp3");
        let audio_bytes = b"ID3-calendar-audio-test";
        fs::write(&audio_path, audio_bytes).unwrap();
        let mut event =
            CalendarEvent::new_annual("Festa", "", 12, 31, 23, 30, None, None, Utc::now());
        event.sound_custom = Some(audio_path.display().to_string());
        let export_path = dir.join("calendar.json");
        export_events(
            &export_path,
            std::slice::from_ref(&event),
            Some("Minha agenda"),
        )
        .unwrap();
        let exported: Value =
            serde_json::from_str(&fs::read_to_string(&export_path).unwrap()).unwrap();
        assert!(exported["events"][0]["sound_custom_data"]
            .as_str()
            .is_some_and(|data| data.starts_with("data:audio/mpeg;base64,")));

        fs::remove_file(&audio_path).unwrap();
        let imported = import_calendar_file(&export_path, tr).unwrap();
        let restored = imported.events[0]
            .sound_custom
            .as_deref()
            .expect("custom event audio restored");
        assert!(restored.ends_with("festa.mp3"));
        assert_eq!(fs::read(restored).unwrap(), audio_bytes);
        assert!(imported.events[0].sound_custom_data.is_none());
        if let Some(parent) = Path::new(restored).parent() {
            let _ = fs::remove_dir_all(parent);
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn parse_ics_calendar() {
        let tr = Language::En.tr();
        let ics = "BEGIN:VCALENDAR\r\n\
VERSION:2.0\r\n\
X-WR-CALNAME:Internet calendar\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Christmas\r\n\
DESCRIPTION:Today is Christmas.\\nMerry Christmas!\r\n\
DTSTART;VALUE=DATE:20261225\r\n\
RRULE:FREQ=YEARLY\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Weekly thing\r\n\
DTSTART:20260101T100000Z\r\n\
RRULE:FREQ=WEEKLY\r\n\
END:VEVENT\r\n\
BEGIN:VEVENT\r\n\
SUMMARY:Party\r\n\
DTSTART:20261231T233000\r\n\
RRULE:FREQ=YEARLY\r\n\
END:VEVENT\r\n\
END:VCALENDAR\r\n";
        let parsed = parse_calendar_text(ics, tr).unwrap();
        assert_eq!(parsed.name.as_deref(), Some("Internet calendar"));
        assert_eq!(parsed.events.len(), 2);
        assert_eq!(parsed.events[0].title, "Christmas");
        assert_eq!(
            parsed.events[0].description,
            "Today is Christmas.\nMerry Christmas!"
        );
        assert_eq!(
            parsed.events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!((parsed.events[0].hour, parsed.events[0].minute), (9, 0));
        assert_eq!((parsed.events[1].hour, parsed.events[1].minute), (23, 30));
    }

    #[test]
    fn fetch_rejects_invalid_urls_without_echoing_them() {
        assert_eq!(fetch_calendar(""), Err(FetchError::InvalidUrl));
        assert_eq!(
            fetch_calendar("file:///etc/passwd"),
            Err(FetchError::InvalidUrl)
        );
        assert_eq!(
            fetch_calendar("https://example.com/has space"),
            Err(FetchError::InvalidUrl)
        );
    }

    #[test]
    fn invalid_calendar_is_rejected() {
        let tr = Language::En.tr();
        assert!(parse_calendar_text("hello world", tr).is_err());
        assert!(parse_calendar_text("{\"events\":[]}", tr).is_err());
    }
}
