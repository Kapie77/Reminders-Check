// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - modelo de dados dos lembretes recorrentes.

use chrono::{DateTime, Duration, Months, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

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

    /// Rótulo no plural (usado em "a cada 6 meses").
    pub fn plural(self) -> &'static str {
        match self {
            IntervalUnit::Days => "dias",
            IntervalUnit::Weeks => "semanas",
            IntervalUnit::Months => "meses",
            IntervalUnit::Years => "anos",
        }
    }

    /// Rótulo no singular.
    pub fn singular(self) -> &'static str {
        match self {
            IntervalUnit::Days => "dia",
            IntervalUnit::Weeks => "semana",
            IntervalUnit::Months => "mês",
            IntervalUnit::Years => "ano",
        }
    }

    /// Rótulo curto para os botões de seleção.
    pub fn button_label(self) -> &'static str {
        match self {
            IntervalUnit::Days => "Dias",
            IntervalUnit::Weeks => "Semanas",
            IntervalUnit::Months => "Meses",
            IntervalUnit::Years => "Anos",
        }
    }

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

    /// "a cada 6 meses"
    pub fn interval_phrase(&self) -> String {
        let n = self.interval_value.max(1);
        let unit = if n == 1 {
            self.interval_unit.singular()
        } else {
            self.interval_unit.plural()
        };
        format!("a cada {n} {unit}")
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
    pub fn repeat_phrase(&self) -> Option<String> {
        if self.repeat_every_minutes == 0 || self.repeat_max == 0 {
            return None;
        }
        let n = self.repeat_max;
        let vezes = if n == 1 {
            "vez".to_string()
        } else {
            format!("{n} vezes")
        };
        Some(format!(
            "repete mais {vezes} a cada {}",
            humanize_minutes(self.repeat_every_minutes)
        ))
    }

    /// Reinicia o ciclo: a contagem recomeça a partir de `now`.
    pub fn check(&mut self, now: DateTime<Utc>) {
        self.anchor = now;
        self.notified = 0;
        self.next_notification_at = None;
    }

    /// Descrição do tempo restante (ou atraso) em relação a `now`.
    pub fn countdown_label(&self, now: DateTime<Utc>) -> String {
        if !self.active {
            return "Pausado".to_string();
        }
        let due = self.next_due();
        if now >= due {
            format!("Vencido há {}", humanize_span(due, now))
        } else {
            format!("em {}", humanize_span(now, due))
        }
    }

    /// Rótulo curto para o "pill" de status.
    pub fn status_label(&self, now: DateTime<Utc>) -> String {
        if !self.active {
            return "Pausado".to_string();
        }
        let due = self.next_due();
        if now >= due {
            return "Vencido".to_string();
        }
        let days = (due - now).num_days();
        if days >= 60 {
            format!("Em {}", compact_span(now, due))
        } else if days >= 1 {
            format!("Em {} dia{}", days, if days == 1 { "" } else { "s" })
        } else {
            let hours = (due - now).num_hours();
            if hours >= 1 {
                format!("Em {hours} h")
            } else {
                "Em breve".to_string()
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

/// Configurações persistidas do aplicativo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Ao fechar a janela, continuar rodando na bandeja do sistema.
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    /// Já explicamos ao usuário que o app continua na bandeja?
    #[serde(default)]
    pub tray_hint_shown: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            tray_hint_shown: false,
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

    pub fn label(self) -> &'static str {
        match self {
            Filter::All => "Todos",
            Filter::Due => "Vencidos",
            Filter::Active => "Ativos",
            Filter::Paused => "Pausados",
        }
    }
}

fn plural(n: u32, singular: &str, plural: &str) -> String {
    if n == 1 {
        format!("{n} {singular}")
    } else {
        format!("{n} {plural}")
    }
}

/// "15 minutos", "1 hora e 30 minutos" etc.
pub fn humanize_minutes(total_minutes: u32) -> String {
    let minutes = total_minutes.max(1);
    let hours = minutes / 60;
    let mins = minutes % 60;
    match (hours, mins) {
        (0, m) => plural(m, "minuto", "minutos"),
        (h, 0) => plural(h, "hora", "horas"),
        (h, m) => format!(
            "{} e {}",
            plural(h, "hora", "horas"),
            plural(m, "minuto", "minutos")
        ),
    }
}

/// Diferença legível entre duas datas (`to` deve ser posterior a `from`).
/// Ex.: "5 meses e 12 dias", "3 dias e 4 horas", "2 horas e 15 minutos".
pub fn humanize_span(from: DateTime<Utc>, to: DateTime<Utc>) -> String {
    let diff = to - from;
    if diff.num_minutes() < 1 {
        return "menos de 1 minuto".to_string();
    }

    let mut months = 0u32;
    if diff.num_days() >= 28 {
        let mut guess = ((diff.num_days() / 30) as u32).saturating_add(1).min(1200);
        while guess > 0 {
            match from.checked_add_months(Months::new(guess)) {
                Some(candidate) if candidate <= to => break,
                _ => guess -= 1,
            }
        }
        months = guess;
    }

    let after_months = from.checked_add_months(Months::new(months)).unwrap_or(from);
    let rem = to - after_months;
    let days = rem.num_days();
    let hours = rem.num_hours() - days * 24;
    let minutes = rem.num_minutes() - rem.num_hours() * 60;

    if months > 0 {
        if days > 0 {
            format!(
                "{} e {}",
                plural(months, "mês", "meses"),
                plural(days as u32, "dia", "dias")
            )
        } else {
            plural(months, "mês", "meses")
        }
    } else if days > 0 {
        if hours > 0 {
            format!(
                "{} e {}",
                plural(days as u32, "dia", "dias"),
                plural(hours as u32, "hora", "horas")
            )
        } else {
            plural(days as u32, "dia", "dias")
        }
    } else if hours > 0 {
        if minutes > 0 {
            format!(
                "{} e {}",
                plural(hours as u32, "hora", "horas"),
                plural(minutes as u32, "minuto", "minutos")
            )
        } else {
            plural(hours as u32, "hora", "horas")
        }
    } else {
        plural(minutes.max(1) as u32, "minuto", "minutos")
    }
}

/// Versão compacta para o pill de status: "Em 5 meses", "Em 12 dias".
pub fn compact_span(from: DateTime<Utc>, to: DateTime<Utc>) -> String {
    let diff = to - from;
    let days = diff.num_days();
    if days >= 28 {
        let mut guess = ((days / 30) as u32).saturating_add(1).min(1200);
        while guess > 1 {
            match from.checked_add_months(Months::new(guess)) {
                Some(candidate) if candidate <= to => break,
                _ => guess -= 1,
            }
        }
        if guess <= 1 && days < 45 {
            return plural(days as u32, "dia", "dias");
        }
        return plural(guess, "mês", "meses");
    }
    if days >= 1 {
        return plural(days as u32, "dia", "dias");
    }
    let hours = diff.num_hours();
    if hours >= 1 {
        plural(hours as u32, "hora", "horas")
    } else {
        "poucos minutos".to_string()
    }
}

/// Formata uma data no fuso local: "15/06/2027 às 14:30".
pub fn format_local(dt: DateTime<Utc>, fmt: &str) -> String {
    dt.with_timezone(&chrono::Local).format(fmt).to_string()
}

/// Data e hora local por extenso curto.
pub fn format_local_full(dt: DateTime<Utc>) -> String {
    format_local(dt, "%d/%m/%Y às %H:%M")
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
        assert_eq!(humanize_span(a, dt(2026, 7, 15, 10, 0)), "6 meses");
        assert_eq!(
            humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 meses e 12 dias"
        );
        assert_eq!(humanize_span(a, dt(2026, 1, 18, 14, 0)), "3 dias e 4 horas");
        assert_eq!(
            humanize_span(a, dt(2026, 1, 15, 12, 15)),
            "2 horas e 15 minutos"
        );
        assert_eq!(
            humanize_span(a, dt(2026, 1, 15, 10, 0)),
            "menos de 1 minuto"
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
