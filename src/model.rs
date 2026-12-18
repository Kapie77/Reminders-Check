// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - modelo de dados dos lembretes recorrentes.

use chrono::{DateTime, Duration, Months, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::i18n::{Language, Tr};
use crate::theme::ThemeMode;

/// Unidade de recorrência de um lembrete.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntervalUnit {
    Days,
    Weeks,
    Months,
    Years,
}

impl IntervalUnit {
    pub const ALL: [IntervalUnit; 4] = [
        IntervalUnit::Days,
        IntervalUnit::Weeks,
        IntervalUnit::Months,
        IntervalUnit::Years,
    ];

    /// Soma `amount` unidades a `base`, respeitando o calendário
    /// (ex.: 31/01 + 1 mês = 28/02 em anos não bissextos).
    pub fn add_to(self, base: DateTime<Utc>, amount: u32) -> DateTime<Utc> {
        let amount = amount.max(1);
        match self {
            IntervalUnit::Days => base + Duration::days(i64::from(amount)),
            IntervalUnit::Weeks => base + Duration::days(i64::from(amount) * 7),
            IntervalUnit::Months => base
                .checked_add_months(Months::new(amount))
                .unwrap_or(base + Duration::days(i64::from(amount) * 30)),
            IntervalUnit::Years => base
                .checked_add_months(Months::new(amount.saturating_mul(12)))
                .unwrap_or(base + Duration::days(i64::from(amount) * 365)),
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_created_at() -> DateTime<Utc> {
    Utc::now()
}

/// Um lembrete recorrente.
///
/// O ciclo atual começa em `anchor` (a última vez que o usuário deu "check",
/// ou o momento da criação) e vence em `anchor + interval`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub notes: String,
    /// Link opcional (ex.: página de login do e-mail).
    #[serde(default)]
    pub link: String,
    pub interval_value: u32,
    pub interval_unit: IntervalUnit,
    /// Início do ciclo atual (última conferência ou criação).
    pub anchor: DateTime<Utc>,
    #[serde(default = "default_true")]
    pub active: bool,
    /// A cada quantos minutos repetir o aviso depois que vencer (0 = não repetir).
    #[serde(default)]
    pub repeat_every_minutes: u32,
    /// Quantas vezes o aviso é repetido além do primeiro.
    #[serde(default)]
    pub repeat_max: u32,
    /// Quantos avisos já foram disparados no ciclo atual.
    #[serde(default)]
    pub notified: u32,
    /// Próximo aviso repetido agendado (se houver).
    #[serde(default)]
    pub next_notification_at: Option<DateTime<Utc>>,
    #[serde(default = "default_created_at")]
    pub created_at: DateTime<Utc>,
}

impl Reminder {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: impl Into<String>,
        notes: impl Into<String>,
        link: impl Into<String>,
        interval_value: u32,
        interval_unit: IntervalUnit,
        repeat_every_minutes: u32,
        repeat_max: u32,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            notes: notes.into().trim().to_string(),
            link: link.into().trim().to_string(),
            interval_value: interval_value.max(1),
            interval_unit,
            anchor: now,
            active: true,
            repeat_every_minutes,
            repeat_max,
            notified: 0,
            next_notification_at: None,
            created_at: now,
        }
    }

    /// Próxima data em que o lembrete vence.
    pub fn next_due(&self) -> DateTime<Utc> {
        self.interval_unit.add_to(self.anchor, self.interval_value)
    }

    /// Duração total do ciclo atual, em segundos (mínimo 1).
    pub fn cycle_seconds(&self) -> f64 {
        (self.next_due() - self.anchor).num_seconds().max(1) as f64
    }

    /// Fração do ciclo já percorrida (0.0 a 1.0). Vencido = 1.0.
    pub fn progress(&self, now: DateTime<Utc>) -> f32 {
        if !self.active {
            return 0.0;
        }
        let elapsed = (now - self.anchor).num_seconds() as f64;
        (elapsed / self.cycle_seconds()).clamp(0.0, 1.0) as f32
    }

    /// Está ativo e já passou (ou chegou) da data de vencimento?
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.active && now >= self.next_due()
    }

    /// "a cada 6 meses" / "every 6 months"
    pub fn interval_phrase(&self, tr: &Tr) -> String {
        tr.interval_phrase(self.interval_value, self.interval_unit)
    }

    /// Total de avisos por ciclo (o primeiro + as repetições).
    pub fn notifications_per_cycle(&self) -> u32 {
        if self.repeat_every_minutes > 0 {
            1 + self.repeat_max
        } else {
            1
        }
    }

    /// Resumo curto do plano de avisos, para exibição.
    pub fn repeat_phrase(&self, tr: &Tr) -> Option<String> {
        if self.repeat_every_minutes == 0 || self.repeat_max == 0 {
            return None;
        }
        Some(tr.repeat_phrase(
            self.repeat_max,
            &tr.humanize_minutes(self.repeat_every_minutes),
        ))
    }

    /// Reinicia o ciclo: a contagem recomeça a partir de `now`.
    pub fn check(&mut self, now: DateTime<Utc>) {
        self.anchor = now;
        self.notified = 0;
        self.next_notification_at = None;
    }

    /// Descrição do tempo restante (ou atraso) em relação a `now`.
    pub fn countdown_label(&self, now: DateTime<Utc>, tr: &Tr) -> String {
        if !self.active {
            return tr.status_paused.to_string();
        }
        let due = self.next_due();
        if now >= due {
            tr.countdown_due(&tr.humanize_span(due, now))
        } else {
            tr.countdown_in(&tr.humanize_span(now, due))
        }
    }

    /// Rótulo curto para o "pill" de status.
    pub fn status_label(&self, now: DateTime<Utc>, tr: &Tr) -> String {
        if !self.active {
            return tr.status_paused.to_string();
        }
        let due = self.next_due();
        if now >= due {
            return tr.status_due.to_string();
        }
        let days = (due - now).num_days();
        if days >= 60 {
            tr.status_in_compact(&tr.compact_span(now, due))
        } else if days >= 1 {
            tr.status_in_days(days)
        } else {
            let hours = (due - now).num_hours();
            if hours >= 1 {
                tr.status_in_hours(hours)
            } else {
                tr.status_soon.to_string()
            }
        }
    }

    /// Verifica se é hora de disparar um aviso. Se for, atualiza o estado
    /// interno e devolve quantos avisos já foram disparados no ciclo (incluindo este).
    pub fn take_due_notification(&mut self, now: DateTime<Utc>) -> Option<u32> {
        if !self.active {
            return None;
        }
        if now < self.next_due() {
            return None;
        }
        let should_fire = match self.next_notification_at {
            Some(at) => now >= at,
            None => self.notified == 0,
        };
        if !should_fire {
            return None;
        }

        let total = self.notifications_per_cycle();
        if self.notified >= total {
            self.next_notification_at = None;
            return None;
        }

        self.notified += 1;
        if self.notified < total {
            let every = self.repeat_every_minutes.max(1);
            self.next_notification_at = Some(now + Duration::minutes(i64::from(every)));
        } else {
            self.next_notification_at = None;
        }
        Some(self.notified)
    }
}

/// Configurações do Telegram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TelegramSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub bot_token: String,
    #[serde(default)]
    pub chat_id: String,
}

impl TelegramSettings {
    /// Ativado e com credenciais preenchidas.
    pub fn is_ready(&self) -> bool {
        self.enabled && !self.bot_token.trim().is_empty() && !self.chat_id.trim().is_empty()
    }
}

/// Configurações do Discord.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DiscordSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub webhook_url: String,
}

impl DiscordSettings {
    /// Ativado e com webhook preenchido.
    pub fn is_ready(&self) -> bool {
        self.enabled && !self.webhook_url.trim().is_empty()
    }
}

/// Configurações das notificações remotas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct RemoteSettings {
    #[serde(default)]
    pub telegram: TelegramSettings,
    #[serde(default)]
    pub discord: DiscordSettings,
}

/// Configurações persistidas do aplicativo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Ao fechar a janela, continuar rodando na bandeja do sistema.
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    /// Iniciar automaticamente com o sistema (padrão: ligado).
    #[serde(default = "default_true")]
    pub autostart: bool,
    /// Já explicamos ao usuário que o app continua na bandeja?
    #[serde(default)]
    pub tray_hint_shown: bool,
    /// Idioma da interface (padrão: inglês).
    #[serde(default)]
    pub language: Language,
    /// Tema visual (padrão: escuro).
    #[serde(default)]
    pub theme: ThemeMode,
    /// Canais de notificação remota (Telegram, Discord).
    #[serde(default)]
    pub remote: RemoteSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            autostart: true,
            tray_hint_shown: false,
            language: Language::En,
            theme: ThemeMode::Dark,
            remote: RemoteSettings::default(),
        }
    }
}

/// Conteúdo do arquivo de dados (`reminders.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Store {
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub reminders: Vec<Reminder>,
    #[serde(default)]
    pub settings: Settings,
}

fn default_version() -> u32 {
    1
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: 1,
            reminders: Vec::new(),
            settings: Settings::default(),
        }
    }
}

impl Store {
    /// Ordena para exibição: vencidos primeiro (mais atrasados primeiro),
    /// depois os ativos por proximidade e, por fim, os pausados.
    pub fn sorted_reminders(&self, now: DateTime<Utc>) -> Vec<&Reminder> {
        let mut list: Vec<&Reminder> = self.reminders.iter().collect();
        list.sort_by_key(|r| {
            let bucket = if !r.active {
                2
            } else if r.is_due(now) {
                0
            } else {
                1
            };
            (bucket, r.next_due())
        });
        list
    }

    pub fn due_count(&self, now: DateTime<Utc>) -> usize {
        self.reminders.iter().filter(|r| r.is_due(now)).count()
    }

    pub fn active_count(&self) -> usize {
        self.reminders.iter().filter(|r| r.active).count()
    }

    pub fn paused_count(&self) -> usize {
        self.reminders.iter().filter(|r| !r.active).count()
    }
}

/// Filtro da lista lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Due,
    Active,
    Paused,
}

impl Filter {
    pub fn matches(self, r: &Reminder, now: DateTime<Utc>) -> bool {
        match self {
            Filter::All => true,
            Filter::Due => r.is_due(now),
            Filter::Active => r.active,
            Filter::Paused => !r.active,
        }
    }

    pub fn label(self, tr: &Tr) -> &'static str {
        match self {
            Filter::All => tr.filter_all,
            Filter::Due => tr.filter_due,
            Filter::Active => tr.filter_active,
            Filter::Paused => tr.filter_paused,
        }
    }

    pub fn title(self, tr: &Tr) -> &'static str {
        match self {
            Filter::All => tr.filter_title_all,
            Filter::Due => tr.filter_title_due,
            Filter::Active => tr.filter_title_active,
            Filter::Paused => tr.filter_title_paused,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    #[test]
    fn months_clamp_to_end_of_month() {
        let jan31 = dt(2027, 1, 31, 12, 0);
        let result = IntervalUnit::Months.add_to(jan31, 1);
        assert_eq!(result, dt(2027, 2, 28, 12, 0));
        let six = IntervalUnit::Months.add_to(dt(2026, 8, 31, 9, 0), 6);
        assert_eq!(six, dt(2027, 2, 28, 9, 0));
    }

    #[test]
    fn due_and_check_reset_cycle() {
        let start = dt(2026, 1, 1, 0, 0);
        let now = dt(2026, 1, 1, 0, 0);
        let r = Reminder::new("E-mail", "", "", 6, IntervalUnit::Months, 0, 0, start);
        assert_eq!(r.next_due(), dt(2026, 7, 1, 0, 0));
        assert!(!r.is_due(now));
        assert!(r.is_due(dt(2026, 7, 2, 0, 0)));

        let mut r = r;
        let check_time = dt(2026, 7, 2, 10, 0);
        assert_eq!(r.take_due_notification(dt(2026, 6, 30, 0, 0)), None);
        assert_eq!(r.take_due_notification(check_time), Some(1));
        assert_eq!(r.take_due_notification(check_time), None);
        r.check(check_time);
        assert_eq!(r.next_due(), dt(2027, 1, 2, 10, 0));
        assert_eq!(r.notified, 0);
        assert!(r.next_notification_at.is_none());
    }

    #[test]
    fn repeat_notifications_up_to_limit() {
        let start = dt(2026, 1, 1, 0, 0);
        let mut r = Reminder::new("Backup", "", "", 1, IntervalUnit::Days, 10, 2, start);
        let due = r.next_due();
        assert_eq!(r.take_due_notification(due), Some(1));
        assert_eq!(r.next_notification_at, Some(due + Duration::minutes(10)));
        assert_eq!(r.take_due_notification(due + Duration::minutes(5)), None);
        assert_eq!(
            r.take_due_notification(due + Duration::minutes(10)),
            Some(2)
        );
        assert_eq!(
            r.take_due_notification(due + Duration::minutes(25)),
            Some(3)
        );
        assert_eq!(r.take_due_notification(due + Duration::minutes(90)), None);
        assert!(r.next_notification_at.is_none());
    }

    #[test]
    fn humanize_spans() {
        let a = dt(2026, 1, 15, 10, 0);
        let tr = Language::PtBr.tr();
        assert_eq!(tr.humanize_span(a, dt(2026, 7, 15, 10, 0)), "6 meses");
        assert_eq!(
            tr.humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 meses e 12 dias"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 18, 14, 0)),
            "3 dias e 4 horas"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 15, 12, 15)),
            "2 horas e 15 minutos"
        );
        assert_eq!(
            tr.humanize_span(a, dt(2026, 1, 15, 10, 0)),
            "menos de 1 minuto"
        );
    }

    #[test]
    fn settings_default_to_autostart_background_and_english() {
        let settings = Settings::default();
        assert!(settings.autostart);
        assert!(settings.close_to_tray);
        assert_eq!(settings.language, Language::En);
        assert_eq!(settings.theme, ThemeMode::Dark);
        assert!(!settings.remote.telegram.enabled);
        assert!(!settings.remote.discord.enabled);

        // Arquivo antigo, sem os campos novos, recebe os padrões.
        let old: Store = serde_json::from_str(r#"{"version":1,"reminders":[]}"#).unwrap();
        assert!(old.settings.autostart);
        assert!(old.settings.close_to_tray);
        assert_eq!(old.settings.language, Language::En);
        assert_eq!(old.settings.theme, ThemeMode::Dark);
    }

    #[test]
    fn theme_mode_serializes() {
        let json = serde_json::to_string(&ThemeMode::Light).unwrap();
        assert_eq!(json, "\"light\"");
        let back: ThemeMode = serde_json::from_str("\"dark\"").unwrap();
        assert_eq!(back, ThemeMode::Dark);
    }

    #[test]
    fn reminder_phrases_follow_language() {
        let base = dt(2026, 1, 1, 0, 0);
        let reminder = Reminder::new("Backup", "", "", 1, IntervalUnit::Days, 15, 3, base);
        let en = Language::En.tr();
        assert_eq!(reminder.interval_phrase(en), "every 1 day");
        assert_eq!(
            reminder.repeat_phrase(en).as_deref(),
            Some("repeats 3 more times every 15 minutes")
        );
        let es = Language::Es.tr();
        assert_eq!(
            reminder.repeat_phrase(es).as_deref(),
            Some("se repite 3 veces más cada 15 minutos")
        );
    }

    #[test]
    fn store_roundtrip_json() {
        let mut store = Store::default();
        store.reminders.push(Reminder::new(
            "Entrar no e-mail",
            "Para não perder a conta",
            "https://mail.google.com",
            6,
            IntervalUnit::Months,
            15,
            3,
            dt(2026, 12, 16, 12, 0),
        ));
        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.reminders.len(), 1);
        assert_eq!(back.reminders[0].title, "Entrar no e-mail");
        assert_eq!(back.reminders[0].interval_value, 6);
        assert_eq!(back.reminders[0].interval_unit, IntervalUnit::Months);
    }
}
