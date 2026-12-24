// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - internacionalização (English, Português do Brasil, Español).

use chrono::{DateTime, Datelike, Local, Months, NaiveDate, NaiveDateTime, Timelike, Utc};
use serde::{Deserialize, Serialize};

use crate::model::{DateFormat, IntervalUnit, NotificationKind, NotificationSound, TimeFormat};

/// Idiomas suportados pela interface. Inglês é o padrão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    En,
    PtBr,
    Es,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::En, Language::PtBr, Language::Es];

    /// Tabela de textos do idioma.
    pub fn tr(self) -> &'static Tr {
        match self {
            Language::En => &EN,
            Language::PtBr => &PT,
            Language::Es => &ES,
        }
    }
}

#[derive(Clone, Copy)]
enum TimeUnit {
    Minute,
    Hour,
    Day,
    Month,
}

/// Define a estrutura `Tr` e as três tabelas de tradução a partir de uma única
/// lista de campos (inglês, português, espanhol), garantindo que nenhum texto
/// fique faltando em algum idioma.
macro_rules! define_tr {
    ($( $field:ident : $en:expr, $pt:expr, $es:expr; )*) => {
        pub struct Tr {
            pub lang: Language,
            $(pub $field: &'static str,)*
        }

        static EN: Tr = Tr { lang: Language::En, $($field: $en,)* };
        static PT: Tr = Tr { lang: Language::PtBr, $($field: $pt,)* };
        static ES: Tr = Tr { lang: Language::Es, $($field: $es,)* };
    };
}

impl Tr {
    // ----- Pluralização e unidades de tempo --------------------------------

    fn unit_word(&self, unit: TimeUnit, n: u32) -> &'static str {
        let one = n == 1;
        match (self.lang, unit, one) {
            (Language::En, TimeUnit::Minute, true) => "minute",
            (Language::En, TimeUnit::Minute, false) => "minutes",
            (Language::En, TimeUnit::Hour, true) => "hour",
            (Language::En, TimeUnit::Hour, false) => "hours",
            (Language::En, TimeUnit::Day, true) => "day",
            (Language::En, TimeUnit::Day, false) => "days",
            (Language::En, TimeUnit::Month, true) => "month",
            (Language::En, TimeUnit::Month, false) => "months",
            (Language::PtBr, TimeUnit::Minute, true) => "minuto",
            (Language::PtBr, TimeUnit::Minute, false) => "minutos",
            (Language::PtBr, TimeUnit::Hour, true) => "hora",
            (Language::PtBr, TimeUnit::Hour, false) => "horas",
            (Language::PtBr, TimeUnit::Day, true) => "dia",
            (Language::PtBr, TimeUnit::Day, false) => "dias",
            (Language::PtBr, TimeUnit::Month, true) => "mês",
            (Language::PtBr, TimeUnit::Month, false) => "meses",
            (Language::Es, TimeUnit::Minute, true) => "minuto",
            (Language::Es, TimeUnit::Minute, false) => "minutos",
            (Language::Es, TimeUnit::Hour, true) => "hora",
            (Language::Es, TimeUnit::Hour, false) => "horas",
            (Language::Es, TimeUnit::Day, true) => "día",
            (Language::Es, TimeUnit::Day, false) => "días",
            (Language::Es, TimeUnit::Month, true) => "mes",
            (Language::Es, TimeUnit::Month, false) => "meses",
        }
    }

    fn plural(&self, n: u32, unit: TimeUnit) -> String {
        format!("{n} {}", self.unit_word(unit, n))
    }

    pub fn interval_word(&self, unit: IntervalUnit, n: u32) -> &'static str {
        let one = n == 1;
        match (self.lang, unit, one) {
            (Language::En, IntervalUnit::Days, true) => "day",
            (Language::En, IntervalUnit::Days, false) => "days",
            (Language::En, IntervalUnit::Weeks, true) => "week",
            (Language::En, IntervalUnit::Weeks, false) => "weeks",
            (Language::En, IntervalUnit::Months, true) => "month",
            (Language::En, IntervalUnit::Months, false) => "months",
            (Language::En, IntervalUnit::Years, true) => "year",
            (Language::En, IntervalUnit::Years, false) => "years",
            (Language::PtBr, IntervalUnit::Days, true) => "dia",
            (Language::PtBr, IntervalUnit::Days, false) => "dias",
            (Language::PtBr, IntervalUnit::Weeks, true) => "semana",
            (Language::PtBr, IntervalUnit::Weeks, false) => "semanas",
            (Language::PtBr, IntervalUnit::Months, true) => "mês",
            (Language::PtBr, IntervalUnit::Months, false) => "meses",
            (Language::PtBr, IntervalUnit::Years, true) => "ano",
            (Language::PtBr, IntervalUnit::Years, false) => "anos",
            (Language::Es, IntervalUnit::Days, true) => "día",
            (Language::Es, IntervalUnit::Days, false) => "días",
            (Language::Es, IntervalUnit::Weeks, true) => "semana",
            (Language::Es, IntervalUnit::Weeks, false) => "semanas",
            (Language::Es, IntervalUnit::Months, true) => "mes",
            (Language::Es, IntervalUnit::Months, false) => "meses",
            (Language::Es, IntervalUnit::Years, true) => "año",
            (Language::Es, IntervalUnit::Years, false) => "años",
        }
    }

    pub fn interval_button(&self, unit: IntervalUnit) -> &'static str {
        match (self.lang, unit) {
            (Language::En, IntervalUnit::Days) => "Days",
            (Language::En, IntervalUnit::Weeks) => "Weeks",
            (Language::En, IntervalUnit::Months) => "Months",
            (Language::En, IntervalUnit::Years) => "Years",
            (Language::PtBr, IntervalUnit::Days) => "Dias",
            (Language::PtBr, IntervalUnit::Weeks) => "Semanas",
            (Language::PtBr, IntervalUnit::Months) => "Meses",
            (Language::PtBr, IntervalUnit::Years) => "Anos",
            (Language::Es, IntervalUnit::Days) => "Días",
            (Language::Es, IntervalUnit::Weeks) => "Semanas",
            (Language::Es, IntervalUnit::Months) => "Meses",
            (Language::Es, IntervalUnit::Years) => "Años",
        }
    }

    pub fn interval_phrase(&self, n: u32, unit: IntervalUnit) -> String {
        let n = n.max(1);
        format!("{} {n} {}", self.every_prefix, self.interval_word(unit, n))
    }

    // ----- Tempo relativo ---------------------------------------------------

    pub fn humanize_minutes(&self, total_minutes: u32) -> String {
        let minutes = total_minutes.max(1);
        let hours = minutes / 60;
        let mins = minutes % 60;
        match (hours, mins) {
            (0, m) => self.plural(m, TimeUnit::Minute),
            (h, 0) => self.plural(h, TimeUnit::Hour),
            (h, m) => format!(
                "{} {} {}",
                self.plural(h, TimeUnit::Hour),
                self.and_word,
                self.plural(m, TimeUnit::Minute)
            ),
        }
    }

    /// Diferença legível entre duas datas (`to` deve ser posterior a `from`).
    /// Ex.: "5 months and 12 days", "3 days and 4 hours".
    pub fn humanize_span(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> String {
        let diff = to - from;
        if diff.num_minutes() < 1 {
            return self.less_than_minute.to_string();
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
                    "{} {} {}",
                    self.plural(months, TimeUnit::Month),
                    self.and_word,
                    self.plural(days as u32, TimeUnit::Day)
                )
            } else {
                self.plural(months, TimeUnit::Month)
            }
        } else if days > 0 {
            if hours > 0 {
                format!(
                    "{} {} {}",
                    self.plural(days as u32, TimeUnit::Day),
                    self.and_word,
                    self.plural(hours as u32, TimeUnit::Hour)
                )
            } else {
                self.plural(days as u32, TimeUnit::Day)
            }
        } else if hours > 0 {
            if minutes > 0 {
                format!(
                    "{} {} {}",
                    self.plural(hours as u32, TimeUnit::Hour),
                    self.and_word,
                    self.plural(minutes as u32, TimeUnit::Minute)
                )
            } else {
                self.plural(hours as u32, TimeUnit::Hour)
            }
        } else {
            self.plural(minutes.max(1) as u32, TimeUnit::Minute)
        }
    }

    /// Versão compacta para o pill de status: "5 months", "12 days".
    pub fn compact_span(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> String {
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
                return self.plural(days as u32, TimeUnit::Day);
            }
            return self.plural(guess, TimeUnit::Month);
        }
        if days >= 1 {
            return self.plural(days as u32, TimeUnit::Day);
        }
        let hours = diff.num_hours();
        if hours >= 1 {
            self.plural(hours as u32, TimeUnit::Hour)
        } else {
            self.few_minutes.to_string()
        }
    }

    pub fn countdown_due(&self, span: &str) -> String {
        match self.lang {
            Language::En => format!("Overdue by {span}"),
            Language::PtBr => format!("Vencido há {span}"),
            Language::Es => format!("Vencido hace {span}"),
        }
    }

    pub fn countdown_in(&self, span: &str) -> String {
        format!("{} {span}", self.in_lower)
    }

    pub fn status_in_days(&self, days: i64) -> String {
        format!(
            "{} {}",
            self.in_cap,
            self.plural(days.max(1) as u32, TimeUnit::Day)
        )
    }

    pub fn status_in_hours(&self, hours: i64) -> String {
        format!("{} {hours} h", self.in_cap)
    }

    pub fn status_in_compact(&self, span: &str) -> String {
        format!("{} {span}", self.in_cap)
    }

    // ----- Datas ------------------------------------------------------------

    /// Resolve `Auto` para a ordem usada tradicionalmente pelo idioma.
    #[allow(dead_code)]
    pub fn resolve_date_format(&self, format: DateFormat) -> DateFormat {
        match format {
            DateFormat::Auto => match self.lang {
                Language::En => DateFormat::Mdy,
                Language::PtBr | Language::Es => DateFormat::Dmy,
            },
            other => other,
        }
    }

    /// Resolve `Auto` para 12h em inglês e 24h em português/espanhol.
    pub fn resolve_time_format(&self, format: TimeFormat) -> TimeFormat {
        match format {
            TimeFormat::Auto => match self.lang {
                Language::En => TimeFormat::TwelveHour,
                Language::PtBr | Language::Es => TimeFormat::TwentyFourHour,
            },
            other => other,
        }
    }

    fn time_connector(&self) -> &'static str {
        match self.lang {
            Language::En => "at",
            Language::PtBr => "às",
            Language::Es => "a las",
        }
    }

    pub fn format_time_with(&self, hour: u32, minute: u32, format: TimeFormat) -> String {
        let hour = hour.min(23);
        let minute = minute.min(59);
        match self.resolve_time_format(format) {
            TimeFormat::TwelveHour => {
                let (h12, suffix) = match hour {
                    0 => (12, "AM"),
                    1..=11 => (hour, "AM"),
                    12 => (12, "PM"),
                    _ => (hour - 12, "PM"),
                };
                format!("{h12}:{minute:02} {suffix}")
            }
            TimeFormat::TwentyFourHour | TimeFormat::Auto => format!("{hour:02}:{minute:02}"),
        }
    }

    pub fn format_naive_full_with(
        &self,
        local: NaiveDateTime,
        date_format: DateFormat,
        time_format: TimeFormat,
    ) -> String {
        let date = local.date();
        let date_text = match date_format {
            DateFormat::Auto => match self.lang {
                Language::En => format!(
                    "{} {}, {}",
                    self.month_short(date.month()),
                    date.day(),
                    date.year()
                ),
                Language::PtBr | Language::Es => {
                    format!("{:02}/{:02}/{}", date.day(), date.month(), date.year())
                }
            },
            other => self.format_date_short_with(date, other),
        };
        let time_text = self.format_time_with(local.hour(), local.minute(), time_format);
        format!("{date_text} {} {time_text}", self.time_connector())
    }

    #[allow(dead_code)]
    pub fn format_naive_full(&self, local: NaiveDateTime) -> String {
        self.format_naive_full_with(local, DateFormat::Auto, TimeFormat::Auto)
    }

    pub fn format_local_full_with(
        &self,
        dt: DateTime<Utc>,
        date_format: DateFormat,
        time_format: TimeFormat,
    ) -> String {
        self.format_naive_full_with(
            dt.with_timezone(&Local).naive_local(),
            date_format,
            time_format,
        )
    }

    #[allow(dead_code)]
    pub fn format_local_full(&self, dt: DateTime<Utc>) -> String {
        self.format_local_full_with(dt, DateFormat::Auto, TimeFormat::Auto)
    }

    pub fn today_label_with(&self, format: DateFormat) -> String {
        if format == DateFormat::Auto {
            return self.today_label();
        }
        let today = Local::now().date_naive();
        let weekday = self.weekday_name(today.weekday().num_days_from_monday() as usize);
        format!("{weekday}, {}", self.format_date_short_with(today, format))
    }

    pub fn today_label(&self) -> String {
        let today = Local::now().date_naive();
        let weekday_index = today.weekday().num_days_from_monday() as usize;
        let month_index = (today.month() - 1) as usize;
        let (weekday, month) = match self.lang {
            Language::En => {
                const WEEKDAYS: [&str; 7] = [
                    "Monday",
                    "Tuesday",
                    "Wednesday",
                    "Thursday",
                    "Friday",
                    "Saturday",
                    "Sunday",
                ];
                const MONTHS: [&str; 12] = [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December",
                ];
                (WEEKDAYS[weekday_index], MONTHS[month_index])
            }
            Language::PtBr => {
                const WEEKDAYS: [&str; 7] = [
                    "segunda-feira",
                    "terça-feira",
                    "quarta-feira",
                    "quinta-feira",
                    "sexta-feira",
                    "sábado",
                    "domingo",
                ];
                const MONTHS: [&str; 12] = [
                    "janeiro",
                    "fevereiro",
                    "março",
                    "abril",
                    "maio",
                    "junho",
                    "julho",
                    "agosto",
                    "setembro",
                    "outubro",
                    "novembro",
                    "dezembro",
                ];
                (WEEKDAYS[weekday_index], MONTHS[month_index])
            }
            Language::Es => {
                const WEEKDAYS: [&str; 7] = [
                    "lunes",
                    "martes",
                    "miércoles",
                    "jueves",
                    "viernes",
                    "sábado",
                    "domingo",
                ];
                const MONTHS: [&str; 12] = [
                    "enero",
                    "febrero",
                    "marzo",
                    "abril",
                    "mayo",
                    "junio",
                    "julio",
                    "agosto",
                    "septiembre",
                    "octubre",
                    "noviembre",
                    "diciembre",
                ];
                (WEEKDAYS[weekday_index], MONTHS[month_index])
            }
        };
        match self.lang {
            Language::En => format!("{weekday}, {month} {}", today.day()),
            Language::PtBr | Language::Es => format!("{weekday}, {} de {month}", today.day()),
        }
    }

    // ----- Contagens e frases dinâmicas ------------------------------------

    pub fn reminders_count(&self, n: usize) -> String {
        let word = match (self.lang, n == 1) {
            (Language::En, true) => "reminder",
            (Language::En, false) => "reminders",
            (Language::PtBr, true) => "lembrete",
            (Language::PtBr, false) => "lembretes",
            (Language::Es, true) => "recordatorio",
            (Language::Es, false) => "recordatorios",
        };
        format!("{n} {word}")
    }

    pub fn needs_attention(&self, n: usize) -> String {
        let text = self.reminders_count(n);
        match (self.lang, n == 1) {
            (Language::En, true) => format!("{text} needs your attention"),
            (Language::En, false) => format!("{text} need your attention"),
            (Language::PtBr, true) => format!("{text} precisa da sua atenção"),
            (Language::PtBr, false) => format!("{text} precisam da sua atenção"),
            (Language::Es, true) => format!("{text} necesita tu atención"),
            (Language::Es, false) => format!("{text} necesitan tu atención"),
        }
    }

    pub fn total_with_due(&self, total_text: &str, due_text: &str) -> String {
        format!("{total_text} {}  •  {due_text}", self.in_total)
    }

    pub fn all_caught_up_sub(&self, total_text: &str) -> String {
        format!("{total_text}  •  {}", self.all_caught_up_suffix)
    }

    pub fn waiting_check(&self, n: usize) -> String {
        format!("{} {}", self.reminders_count(n), self.waiting_check_suffix)
    }

    pub fn active_sub(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, _) => format!("{n} active, {}", self.active_suffix),
            (Language::PtBr, true) => format!("1 ativo, {}", self.active_suffix),
            (Language::PtBr, false) => format!("{n} ativos, {}", self.active_suffix),
            (Language::Es, true) => format!("1 activo, {}", self.active_suffix),
            (Language::Es, false) => format!("{n} activos, {}", self.active_suffix),
        }
    }

    pub fn paused_sub(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => format!("1 paused — {}", self.paused_suffix),
            (Language::En, false) => format!("{n} paused — {}", self.paused_suffix),
            (Language::PtBr, true) => format!("1 pausado — {}", self.paused_suffix),
            (Language::PtBr, false) => format!("{n} pausados — {}", self.paused_suffix),
            (Language::Es, true) => format!("1 pausado — {}", self.paused_suffix),
            (Language::Es, false) => format!("{n} pausados — {}", self.paused_suffix),
        }
    }

    pub fn search_empty_body(&self, query: &str) -> String {
        match self.lang {
            Language::En => format!("No reminder matches the search “{query}”."),
            Language::PtBr => format!("Nenhum lembrete corresponde à busca “{query}”."),
            Language::Es => format!("Ningún recordatorio coincide con la búsqueda “{query}”."),
        }
    }

    pub fn times_word(&self, n: u32) -> String {
        let word = match (self.lang, n == 1) {
            (Language::En, true) => "time",
            (Language::En, false) => "times",
            (Language::PtBr, true) => "vez",
            (Language::PtBr, false) => "vezes",
            (Language::Es, true) => "vez",
            (Language::Es, false) => "veces",
        };
        format!("{n} {word}")
    }

    pub fn extra_times(&self, n: u32) -> String {
        match self.lang {
            Language::En if n == 1 => "1 more time".to_string(),
            Language::En => format!("{n} more times"),
            Language::PtBr | Language::Es => self.times_word(n),
        }
    }

    pub fn alerts_count(&self, n: u32) -> String {
        let word = match (self.lang, n == 1) {
            (Language::En, true) => "alert",
            (Language::En, false) => "alerts",
            (Language::PtBr, true) => "aviso",
            (Language::PtBr, false) => "avisos",
            (Language::Es, true) => "aviso",
            (Language::Es, false) => "avisos",
        };
        format!("{n} {word}")
    }

    pub fn repeat_phrase(&self, n: u32, every: &str) -> String {
        match self.lang {
            Language::En if n == 1 => format!("repeats 1 more time every {every}"),
            Language::En => format!("repeats {n} more times every {every}"),
            Language::PtBr => format!("repete mais {} a cada {every}", self.times_word(n)),
            Language::Es => format!("se repite {} más cada {every}", self.times_word(n)),
        }
    }

    pub fn repeat_more_suffix(&self, n: u32) -> String {
        match self.lang {
            Language::En => format!("{}, in addition to the first alert", self.times_word(n)),
            Language::PtBr => format!("{}, além do primeiro aviso", self.times_word(n)),
            Language::Es => format!("{}, además del primer aviso", self.times_word(n)),
        }
    }

    pub fn repeat_total(&self, total: u32, extra: u32, every_human: &str) -> String {
        let total_text = self.alerts_count(total);
        let extra_text = self.extra_times(extra);
        match self.lang {
            Language::En => format!(
                "Total: up to {total_text} per cycle — the first when due and {extra_text} every {every_human}."
            ),
            Language::PtBr => format!(
                "Total: até {total_text} por ciclo — o primeiro ao vencer e mais {extra_text} a cada {every_human}."
            ),
            Language::Es => format!(
                "Total: hasta {total_text} por ciclo — el primero al vencer y {extra_text} más cada {every_human}."
            ),
        }
    }

    pub fn next_reminder_label(&self, dt: &str) -> String {
        match self.lang {
            Language::En => format!("Next reminder: {dt}"),
            Language::PtBr => format!("Próximo lembrete: {dt}"),
            Language::Es => format!("Próximo recordatorio: {dt}"),
        }
    }

    pub fn next_preview_sub(&self, span: &str, n: u32, unit: IntervalUnit) -> String {
        let unit_word = self.interval_word(unit, n);
        match self.lang {
            Language::En => format!("in {span}  •  every {n} {unit_word}"),
            Language::PtBr => format!("em {span}  •  a cada {n} {unit_word}"),
            Language::Es => format!("en {span}  •  cada {n} {unit_word}"),
        }
    }

    pub fn alert_progress(&self, seq: u32, total: u32) -> String {
        match self.lang {
            Language::En => format!("Alert {seq} of {total} in this cycle"),
            Language::PtBr => format!("Aviso {seq} de {total} neste ciclo"),
            Language::Es => format!("Aviso {seq} de {total} en este ciclo"),
        }
    }

    pub fn due_body(&self, due_text: &str, seq: u32, total: u32) -> String {
        match self.lang {
            Language::En => {
                if total > 1 {
                    format!(
                        "Due on {due_text} (alert {seq} of {total}).\nMark as done when resolved."
                    )
                } else {
                    format!("Due on {due_text}.\nMark as done when resolved.")
                }
            }
            Language::PtBr => {
                if total > 1 {
                    format!(
                        "Venceu em {due_text} (aviso {seq} de {total}).\nMarque como conferido quando resolver."
                    )
                } else {
                    format!("Venceu em {due_text}.\nMarque como conferido quando resolver.")
                }
            }
            Language::Es => {
                if total > 1 {
                    format!(
                        "Venció el {due_text} (aviso {seq} de {total}).\nMárcalo como hecho cuando lo resuelvas."
                    )
                } else {
                    format!("Venció el {due_text}.\nMárcalo como hecho cuando lo resuelvas.")
                }
            }
        }
    }

    // ----- Modais e mensagens ----------------------------------------------

    pub fn delete_body(&self, title: &str) -> String {
        match self.lang {
            Language::En => {
                format!("“{title}” will be removed from your list. This action cannot be undone.")
            }
            Language::PtBr => {
                format!("“{title}” será removido da sua lista. Essa ação não pode ser desfeita.")
            }
            Language::Es => {
                format!("“{title}” se eliminará de tu lista. Esta acción no se puede deshacer.")
            }
        }
    }

    pub fn merge_button(&self, new_count: usize) -> String {
        if new_count == 0 {
            self.merge_button_none.to_string()
        } else {
            match self.lang {
                Language::En => format!("Merge with current  (+{new_count})"),
                Language::PtBr => format!("Mesclar com os atuais  (+{new_count})"),
                Language::Es => format!("Combinar con los actuales  (+{new_count})"),
            }
        }
    }

    pub fn merge_note_none(&self, incoming_count: usize) -> String {
        match self.lang {
            Language::En => format!(
                "No new items: all {incoming_count} in the file are already in your list (by identifier)."
            ),
            Language::PtBr => format!(
                "Nenhum item novo: todos os {incoming_count} do arquivo já estão na sua lista (pelo identificador)."
            ),
            Language::Es => format!(
                "Ningún elemento nuevo: todos los {incoming_count} del archivo ya están en tu lista (por identificador)."
            ),
        }
    }

    pub fn merge_note_some(&self, duplicates: usize) -> String {
        match self.lang {
            Language::En => format!(
                "Adds the new items (by identifier). Already in your list: {duplicates}."
            ),
            Language::PtBr => format!(
                "Adiciona os itens novos (pelo identificador). Já presentes na sua lista: {duplicates}."
            ),
            Language::Es => format!(
                "Añade los elementos nuevos (por identificador). Ya están en tu lista: {duplicates}."
            ),
        }
    }

    pub fn replace_note(&self, current_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "Deletes {current_text} from your list and uses only the backup content."
            ),
            Language::PtBr => format!(
                "Apaga {current_text} da sua lista e usa apenas o conteúdo do backup."
            ),
            Language::Es => format!(
                "Elimina {current_text} de tu lista y usa solo el contenido de la copia de seguridad."
            ),
        }
    }

    pub fn import_counts(&self, incoming_text: &str, current_text: &str) -> String {
        match self.lang {
            Language::En => {
                format!("{incoming_text} found in the file  •  {current_text} in your current list")
            }
            Language::PtBr => format!(
                "{incoming_text} encontrados no arquivo  •  {current_text} na sua lista atual"
            ),
            Language::Es => format!(
                "{incoming_text} encontrados en el archivo  •  {current_text} en tu lista actual"
            ),
        }
    }

    pub fn checked_toast(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” checked! Next reminder on {dt}."),
            Language::PtBr => format!("“{title}” conferido! Próximo lembrete em {dt}."),
            Language::Es => format!("“{title}” hecho. Próximo recordatorio: {dt}."),
        }
    }

    pub fn completed_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” completed."),
            Language::PtBr => format!("“{title}” concluído."),
            Language::Es => format!("“{title}” completado."),
        }
    }

    pub fn resumed_due(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” resumed — it is already overdue."),
            Language::PtBr => format!("“{title}” retomado — ele já está vencido."),
            Language::Es => format!("“{title}” reanudado — ya está vencido."),
        }
    }

    pub fn resumed(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” resumed. Next reminder on {dt}."),
            Language::PtBr => format!("“{title}” retomado. Próximo lembrete em {dt}."),
            Language::Es => format!("“{title}” reanudado. Próximo recordatorio: {dt}."),
        }
    }

    pub fn paused_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("“{title}” paused. Alerts are suspended until you resume it."),
            Language::PtBr => {
                format!("“{title}” pausado. Os avisos ficam suspensos até você retomar.")
            }
            Language::Es => {
                format!("“{title}” pausado. Los avisos quedan suspendidos hasta que lo reanudes.")
            }
        }
    }

    pub fn deleted_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” deleted."),
            Language::PtBr => format!("Lembrete “{title}” excluído."),
            Language::Es => format!("Recordatorio “{title}” eliminado."),
        }
    }

    pub fn created_toast(&self, title: &str, dt: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” created. Next alert on {dt}."),
            Language::PtBr => format!("Lembrete “{title}” criado. Próximo aviso em {dt}."),
            Language::Es => format!("Recordatorio “{title}” creado. Próximo aviso: {dt}."),
        }
    }

    pub fn updated_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Reminder “{title}” updated."),
            Language::PtBr => format!("Lembrete “{title}” atualizado."),
            Language::Es => format!("Recordatorio “{title}” actualizado."),
        }
    }

    pub fn export_done(&self, count_text: &str, path: &str) -> String {
        match self.lang {
            Language::En => format!("Backup exported: {count_text} saved to {path}."),
            Language::PtBr => format!("Backup exportado com {count_text} em {path}."),
            Language::Es => format!("Copia de seguridad exportada: {count_text} en {path}."),
        }
    }

    pub fn import_merged(&self, added_text: &str, skipped_text: Option<&str>) -> String {
        match (self.lang, skipped_text) {
            (Language::En, Some(skipped)) => {
                format!("Backup imported: {added_text}, {skipped} already existed.")
            }
            (Language::En, None) => format!("Backup imported: {added_text}."),
            (Language::PtBr, Some(skipped)) => {
                format!("Backup importado: {added_text}, {skipped} já existiam.")
            }
            (Language::PtBr, None) => format!("Backup importado: {added_text}."),
            (Language::Es, Some(skipped)) => {
                format!("Copia importada: {added_text}, {skipped} ya existían.")
            }
            (Language::Es, None) => format!("Copia importada: {added_text}."),
        }
    }

    pub fn import_replaced(&self, count_text: &str) -> String {
        match self.lang {
            Language::En => format!("Backup restored: {count_text} are now part of your list."),
            Language::PtBr => {
                format!("Backup restaurado: {count_text} agora fazem parte da sua lista.")
            }
            Language::Es => {
                format!("Copia restaurada: {count_text} ahora forman parte de tu lista.")
            }
        }
    }

    pub fn save_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not save data: {err}"),
            Language::PtBr => format!("Não foi possível salvar os dados: {err}"),
            Language::Es => format!("No se pudieron guardar los datos: {err}"),
        }
    }

    pub fn open_link_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not open the link: {err}"),
            Language::PtBr => format!("Não foi possível abrir o link: {err}"),
            Language::Es => format!("No se pudo abrir el enlace: {err}"),
        }
    }

    pub fn notify_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not show the system notification: {err}"),
            Language::PtBr => format!("Não foi possível mostrar a notificação do sistema: {err}"),
            Language::Es => format!("No se pudo mostrar la notificación del sistema: {err}"),
        }
    }

    pub fn export_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not export the backup: {err}"),
            Language::PtBr => format!("Não foi possível exportar o backup: {err}"),
            Language::Es => format!("No se pudo exportar la copia de seguridad: {err}"),
        }
    }

    pub fn import_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not import the backup: {err}"),
            Language::PtBr => format!("Não foi possível importar o backup: {err}"),
            Language::Es => format!("No se pudo importar la copia de seguridad: {err}"),
        }
    }

    pub fn autostart_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not change automatic startup: {err}"),
            Language::PtBr => format!("Não foi possível alterar a inicialização automática: {err}"),
            Language::Es => format!("No se pudo cambiar el inicio automático: {err}"),
        }
    }

    pub fn status_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Failed: {err}"),
            Language::PtBr => format!("Falha: {err}"),
            Language::Es => format!("Error: {err}"),
        }
    }

    pub fn remote_delivery_failed(&self, channel: &str, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not send to {channel}: {err}"),
            Language::PtBr => format!("Não foi possível enviar para {channel}: {err}"),
            Language::Es => format!("No se pudo enviar a {channel}: {err}"),
        }
    }

    pub fn about_version(&self, version: &str) -> String {
        match self.lang {
            Language::En => format!("Version {version}  •  Licensed under GNU GPL v3.0"),
            Language::PtBr => format!("Versão {version}  •  Licenciado sob GNU GPL v3.0"),
            Language::Es => format!("Versión {version}  •  Licenciado bajo GNU GPL v3.0"),
        }
    }

    pub fn warning_corrupt(&self, err: &str, backup: &str) -> String {
        match self.lang {
            Language::En => format!(
                "The data file was corrupted ({err}). A copy was saved to {backup} and the app started empty."
            ),
            Language::PtBr => format!(
                "O arquivo de dados estava corrompido ({err}). Uma cópia foi guardada em {backup} e o app começou vazio."
            ),
            Language::Es => format!(
                "El archivo de datos estaba dañado ({err}). Se guardó una copia en {backup} y la app se inició vacía."
            ),
        }
    }

    pub fn warning_read(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not read the saved data: {err}"),
            Language::PtBr => format!("Não foi possível ler os dados salvos: {err}"),
            Language::Es => format!("No se pudieron leer los datos guardados: {err}"),
        }
    }

    pub fn import_read_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not read the file: {err}"),
            Language::PtBr => format!("Não foi possível ler o arquivo: {err}"),
            Language::Es => format!("No se pudo leer el archivo: {err}"),
        }
    }

    pub fn import_invalid_reminders(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("The file does not contain valid reminders: {err}"),
            Language::PtBr => format!("O arquivo não contém lembretes válidos: {err}"),
            Language::Es => format!("El archivo no contiene recordatorios válidos: {err}"),
        }
    }

    pub fn import_invalid_events(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("The file does not contain valid calendar events: {err}"),
            Language::PtBr => format!("O arquivo não contém eventos de calendário válidos: {err}"),
            Language::Es => format!("El archivo no contiene eventos de calendario válidos: {err}"),
        }
    }

    // ----- Calendário --------------------------------------------------------

    pub fn events_count(&self, n: usize) -> String {
        let word = match (self.lang, n == 1) {
            (Language::En, true) => "event",
            (Language::En, false) => "events",
            (Language::PtBr, true) => "evento",
            (Language::PtBr, false) => "eventos",
            (Language::Es, true) => "evento",
            (Language::Es, false) => "eventos",
        };
        format!("{n} {word}")
    }

    pub fn counts_pair(&self, reminders: usize, events: usize) -> String {
        format!(
            "{} {} {}",
            self.reminders_count(reminders),
            self.and_word,
            self.events_count(events)
        )
    }

    /// Resumo dos itens ignorados por já existirem (omite a categoria zerada).
    pub fn skipped_summary(&self, reminders: usize, events: usize) -> String {
        match (reminders > 0, events > 0) {
            (true, true) => self.counts_pair(reminders, events),
            (true, false) => self.reminders_count(reminders),
            (false, true) => self.events_count(events),
            (false, false) => self.counts_pair(0, 0),
        }
    }

    pub fn calendar_sub(&self, n: usize) -> String {
        let events = self.events_count(n);
        match self.lang {
            Language::En => {
                format!("{events}  •  annual dates that open a popup at the scheduled time")
            }
            Language::PtBr => {
                format!("{events}  •  datas anuais que abrem um popup no horário programado")
            }
            Language::Es => {
                format!("{events}  •  fechas anuales que abren un popup a la hora programada")
            }
        }
    }

    pub fn month_name(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const EN: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        const PT: [&str; 12] = [
            "janeiro",
            "fevereiro",
            "março",
            "abril",
            "maio",
            "junho",
            "julho",
            "agosto",
            "setembro",
            "outubro",
            "novembro",
            "dezembro",
        ];
        const ES: [&str; 12] = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
        }
    }

    /// Nome do mês com inicial maiúscula (para seletores).
    pub fn month_name_cap(&self, month: u32) -> String {
        let name = self.month_name(month);
        let mut chars = name.chars();
        match chars.next() {
            Some(first) => {
                let mut out: String = first.to_uppercase().collect();
                out.push_str(chars.as_str());
                out
            }
            None => String::new(),
        }
    }

    pub fn month_short(&self, month: u32) -> &'static str {
        let index = (month.clamp(1, 12) - 1) as usize;
        const EN: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        const PT: [&str; 12] = [
            "Jan", "Fev", "Mar", "Abr", "Mai", "Jun", "Jul", "Ago", "Set", "Out", "Nov", "Dez",
        ];
        const ES: [&str; 12] = [
            "Ene", "Feb", "Mar", "Abr", "May", "Jun", "Jul", "Ago", "Sep", "Oct", "Nov", "Dic",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
        }
    }

    /// Dia da semana abreviado, com índice 0 = segunda-feira.
    pub fn weekday_short(&self, index_from_monday: usize) -> &'static str {
        let index = index_from_monday % 7;
        const EN: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        const PT: [&str; 7] = ["Seg", "Ter", "Qua", "Qui", "Sex", "Sáb", "Dom"];
        const ES: [&str; 7] = ["Lun", "Mar", "Mié", "Jue", "Vie", "Sáb", "Dom"];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
        }
    }

    /// Dia da semana por extenso, com índice 0 = segunda-feira.
    pub fn weekday_name(&self, index_from_monday: usize) -> &'static str {
        let index = index_from_monday % 7;
        const EN: [&str; 7] = [
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
            "Sunday",
        ];
        const PT: [&str; 7] = [
            "segunda-feira",
            "terça-feira",
            "quarta-feira",
            "quinta-feira",
            "sexta-feira",
            "sábado",
            "domingo",
        ];
        const ES: [&str; 7] = [
            "lunes",
            "martes",
            "miércoles",
            "jueves",
            "viernes",
            "sábado",
            "domingo",
        ];
        match self.lang {
            Language::En => EN[index],
            Language::PtBr => PT[index],
            Language::Es => ES[index],
        }
    }

    /// Ex.: "Friday, December 25, 2026" / "sexta-feira, 25 de dezembro de 2026".
    pub fn format_date_long_with(&self, date: NaiveDate, format: DateFormat) -> String {
        let weekday = self.weekday_name(date.weekday().num_days_from_monday() as usize);
        if format == DateFormat::Auto {
            let month = self.month_name(date.month());
            match self.lang {
                Language::En => format!("{weekday}, {month} {}, {}", date.day(), date.year()),
                Language::PtBr | Language::Es => {
                    format!("{weekday}, {} de {month} de {}", date.day(), date.year())
                }
            }
        } else {
            format!("{weekday}, {}", self.format_date_short_with(date, format))
        }
    }

    #[allow(dead_code)]
    pub fn format_date_long(&self, date: NaiveDate) -> String {
        self.format_date_long_with(date, DateFormat::Auto)
    }

    /// Ex.: "Dec 25, 2026" (EN) / "25/12/2026" (PT/ES).
    pub fn format_date_short_with(&self, date: NaiveDate, format: DateFormat) -> String {
        match format {
            DateFormat::Auto => match self.lang {
                Language::En => format!(
                    "{} {}, {}",
                    self.month_short(date.month()),
                    date.day(),
                    date.year()
                ),
                Language::PtBr | Language::Es => {
                    format!("{:02}/{:02}/{}", date.day(), date.month(), date.year())
                }
            },
            DateFormat::Mdy => format!("{:02}/{:02}/{}", date.month(), date.day(), date.year()),
            DateFormat::Dmy => format!("{:02}/{:02}/{}", date.day(), date.month(), date.year()),
            DateFormat::Ymd => format!("{}-{:02}-{:02}", date.year(), date.month(), date.day()),
        }
    }

    #[allow(dead_code)]
    pub fn format_date_short(&self, date: NaiveDate) -> String {
        self.format_date_short_with(date, DateFormat::Auto)
    }

    /// Horário em formato 24h: "09:30".
    #[allow(dead_code)]
    pub fn format_time(&self, hour: u32, minute: u32) -> String {
        format!("{:02}:{:02}", hour.min(23), minute.min(59))
    }

    pub fn event_created_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” added to your calendar."),
            Language::PtBr => format!("Evento “{title}” adicionado ao seu calendário."),
            Language::Es => format!("Evento “{title}” añadido a tu calendario."),
        }
    }

    pub fn event_updated_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” updated."),
            Language::PtBr => format!("Evento “{title}” atualizado."),
            Language::Es => format!("Evento “{title}” actualizado."),
        }
    }

    pub fn event_deleted_toast(&self, title: &str) -> String {
        match self.lang {
            Language::En => format!("Event “{title}” deleted."),
            Language::PtBr => format!("Evento “{title}” excluído."),
            Language::Es => format!("Evento “{title}” eliminado."),
        }
    }

    pub fn delete_event_body(&self, title: &str) -> String {
        match self.lang {
            Language::En => {
                format!(
                    "“{title}” will be removed from your calendar. This action cannot be undone."
                )
            }
            Language::PtBr => {
                format!(
                    "“{title}” será removido do seu calendário. Essa ação não pode ser desfeita."
                )
            }
            Language::Es => {
                format!(
                    "“{title}” se eliminará de tu calendario. Esta acción no se puede deshacer."
                )
            }
        }
    }

    pub fn pack_activated_toast(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!("“{name}” activated: {count_text} added to your calendar."),
            Language::PtBr => {
                format!("“{name}” ativado: {count_text} adicionados ao seu calendário.")
            }
            Language::Es => format!("“{name}” activado: {count_text} añadidos a tu calendario."),
        }
    }

    pub fn pack_removed_toast(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!("“{name}” removed: {count_text} deleted from your calendar."),
            Language::PtBr => {
                format!("“{name}” removido: {count_text} excluídos do seu calendário.")
            }
            Language::Es => format!("“{name}” quitado: {count_text} eliminados de tu calendario."),
        }
    }

    pub fn remove_pack_body(&self, name: &str, count_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "This removes {count_text} from “{name}” from your calendar. You can activate it again later."
            ),
            Language::PtBr => format!(
                "Isso remove {count_text} de “{name}” do seu calendário. Você pode ativá-lo de novo depois."
            ),
            Language::Es => format!(
                "Esto elimina {count_text} de “{name}” de tu calendario. Puedes activarlo de nuevo más tarde."
            ),
        }
    }

    pub fn calendar_imported_toast(&self, count_text: &str, source: &str) -> String {
        match self.lang {
            Language::En => format!("Calendar imported from {source}: {count_text} added."),
            Language::PtBr => {
                format!("Calendário importado de {source}: {count_text} adicionados.")
            }
            Language::Es => format!("Calendario importado desde {source}: {count_text} añadidos."),
        }
    }

    pub fn calendar_exported_toast(&self, count_text: &str, path: &str) -> String {
        match self.lang {
            Language::En => format!("Calendar exported: {count_text} saved to {path}."),
            Language::PtBr => format!("Calendário exportado: {count_text} salvos em {path}."),
            Language::Es => format!("Calendario exportado: {count_text} guardados en {path}."),
        }
    }

    pub fn calendar_import_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not import the calendar: {err}"),
            Language::PtBr => format!("Não foi possível importar o calendário: {err}"),
            Language::Es => format!("No se pudo importar el calendario: {err}"),
        }
    }

    pub fn calendar_export_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not export the calendar: {err}"),
            Language::PtBr => format!("Não foi possível exportar o calendário: {err}"),
            Language::Es => format!("No se pudo exportar el calendario: {err}"),
        }
    }

    pub fn event_image_failed(&self, err: &str) -> String {
        match self.lang {
            Language::En => format!("Could not load the image: {err}"),
            Language::PtBr => format!("Não foi possível carregar a imagem: {err}"),
            Language::Es => format!("No se pudo cargar la imagen: {err}"),
        }
    }

    pub fn calendar_merge_note_none(&self, incoming_count: usize) -> String {
        match self.lang {
            Language::En => format!(
                "No new events: all {incoming_count} in this calendar are already in yours (by identifier)."
            ),
            Language::PtBr => format!(
                "Nenhum evento novo: todos os {incoming_count} deste calendário já estão no seu (pelo identificador)."
            ),
            Language::Es => format!(
                "Ningún evento nuevo: todos los {incoming_count} de este calendario ya están en el tuyo (por identificador)."
            ),
        }
    }

    pub fn calendar_merge_note_all_new(&self) -> String {
        match self.lang {
            Language::En => "Adds only the new events (by identifier).".to_string(),
            Language::PtBr => "Adiciona apenas os eventos novos (pelo identificador).".to_string(),
            Language::Es => "Añade solo los eventos nuevos (por identificador).".to_string(),
        }
    }

    pub fn calendar_merge_note_some(&self, duplicates: usize) -> String {
        match self.lang {
            Language::En => format!(
                "Adds only the new events (by identifier). Already in your calendar: {duplicates}."
            ),
            Language::PtBr => format!(
                "Adiciona apenas os eventos novos (pelo identificador). Já presentes no seu calendário: {duplicates}."
            ),
            Language::Es => format!(
                "Añade solo los eventos nuevos (por identificador). Ya están en tu calendario: {duplicates}."
            ),
        }
    }

    pub fn calendar_replace_note(&self, current_text: &str) -> String {
        match self.lang {
            Language::En => format!(
                "Deletes {current_text} from your calendar and uses only the imported events."
            ),
            Language::PtBr => format!(
                "Apaga {current_text} do seu calendário e usa apenas os eventos importados."
            ),
            Language::Es => format!(
                "Elimina {current_text} de tu calendario y usa solo los eventos importados."
            ),
        }
    }

    pub fn free_games_active_count(&self, n: usize) -> String {
        let word = match (self.lang, n == 1) {
            (Language::En, true) => "offer",
            (Language::En, false) => "offers",
            (Language::PtBr, true) => "oferta",
            (Language::PtBr, false) => "ofertas",
            (Language::Es, true) => "oferta",
            (Language::Es, false) => "ofertas",
        };
        format!("{n} {word}")
    }

    pub fn popup_more_waiting(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 more notification waiting".to_string(),
            (Language::En, false) => format!("{n} more notifications waiting"),
            (Language::PtBr, true) => "Mais 1 notificação aguardando".to_string(),
            (Language::PtBr, false) => format!("Mais {n} notificações aguardando"),
            (Language::Es, true) => "1 notificación más esperando".to_string(),
            (Language::Es, false) => format!("{n} notificaciones más esperando"),
        }
    }

    pub fn popup_notifications_count(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 notification".to_string(),
            (Language::En, false) => format!("{n} notifications"),
            (Language::PtBr, true) => "1 notificação".to_string(),
            (Language::PtBr, false) => format!("{n} notificações"),
            (Language::Es, true) => "1 notificación".to_string(),
            (Language::Es, false) => format!("{n} notificaciones"),
        }
    }

    /// Título da janela com a contagem de notificações pendentes.
    pub fn app_title(&self, pending: usize) -> String {
        if pending == 0 {
            "Memori".to_string()
        } else {
            format!("Memori ({pending})")
        }
    }

    /// Tooltip do ícone da bandeja com a contagem de notificações pendentes.
    pub fn tray_tooltip(&self, pending: usize) -> String {
        if pending == 0 {
            return "Memori".to_string();
        }
        match (self.lang, pending == 1) {
            (Language::En, true) => "Memori — 1 pending notification".to_string(),
            (Language::En, false) => format!("Memori — {pending} pending notifications"),
            (Language::PtBr, true) => "Memori — 1 notificação pendente".to_string(),
            (Language::PtBr, false) => format!("Memori — {pending} notificações pendentes"),
            (Language::Es, true) => "Memori — 1 notificación pendiente".to_string(),
            (Language::Es, false) => format!("Memori — {pending} notificaciones pendientes"),
        }
    }

    pub fn free_games_last_checked_line(&self, time: &str) -> String {
        format!("{}: {time}", self.free_games_last_checked)
    }

    fn minute_phrase(&self, minutes: u32) -> String {
        let minutes = minutes.max(1);
        match self.lang {
            Language::En if minutes == 1 => "1 minute".to_string(),
            Language::En => format!("{minutes} minutes"),
            Language::PtBr if minutes == 1 => "1 minuto".to_string(),
            Language::PtBr => format!("{minutes} minutos"),
            Language::Es if minutes == 1 => "1 minuto".to_string(),
            Language::Es => format!("{minutes} minutos"),
        }
    }

    pub fn free_games_auto_note_for(&self, minutes: u32) -> String {
        let span = self.minute_phrase(minutes);
        match self.lang {
            Language::En => format!(
                "Offers are checked automatically every {span} while the app is running, including in the background."
            ),
            Language::PtBr => format!(
                "As ofertas são verificadas automaticamente a cada {span} enquanto o app estiver rodando, inclusive em segundo plano."
            ),
            Language::Es => format!(
                "Las ofertas se comprueban automáticamente cada {span} mientras la app esté abierta, incluso en segundo plano."
            ),
        }
    }

    pub fn free_games_alerts_desc_for(&self, minutes: u32) -> String {
        let span = self.minute_phrase(minutes);
        match self.lang {
            Language::En => format!(
                "When enabled, the app checks for new offers every {span} and alerts you here, through system notifications and through the remote channels you configured."
            ),
            Language::PtBr => format!(
                "Quando ativado, o app verifica novas ofertas a cada {span} e avisa você aqui, nas notificações do sistema e nos canais remotos que você configurou."
            ),
            Language::Es => format!(
                "Cuando está activado, la app comprueba nuevas ofertas cada {span} y te avisa aquí, en las notificaciones del sistema y en los canales remotos que configuraste."
            ),
        }
    }

    /// Título da oferta: apenas o nome do jogo. Os presentes ficam no
    /// título/categoria "FREE GAME".
    pub fn free_game_alert_title(&self, title: &str) -> String {
        title.to_string()
    }

    /// Categoria da oferta com os presentes ao redor de "FREE GAME".
    pub fn free_game_category_title(&self) -> String {
        format!("🎁  {}  🎁", self.notify_category_free_game)
    }

    pub fn sound_label(&self, sound: NotificationSound) -> &'static str {
        match sound {
            NotificationSound::Reminder1
            | NotificationSound::Calendar1
            | NotificationSound::FreeGame1 => self.sound_audio_1,
            NotificationSound::Reminder2
            | NotificationSound::Calendar2
            | NotificationSound::FreeGame2 => self.sound_audio_2,
            NotificationSound::Reminder3
            | NotificationSound::Calendar3
            | NotificationSound::FreeGame3 => self.sound_audio_3,
            NotificationSound::Reminder4
            | NotificationSound::Calendar4
            | NotificationSound::FreeGame4 => self.sound_audio_4,
            NotificationSound::FreeGame5 => self.sound_audio_5,
            NotificationSound::Silent => self.sound_silent,
        }
    }

    pub fn notification_kind_label(&self, kind: NotificationKind) -> &'static str {
        match kind {
            NotificationKind::Reminder => self.history_kind_reminder,
            NotificationKind::Calendar => self.history_kind_calendar,
            NotificationKind::FreeGame => self.history_kind_free_game,
        }
    }

    pub fn history_count(&self, n: usize) -> String {
        match (self.lang, n == 1) {
            (Language::En, true) => "1 notification".to_string(),
            (Language::En, false) => format!("{n} notifications"),
            (Language::PtBr, true) => "1 notificação".to_string(),
            (Language::PtBr, false) => format!("{n} notificações"),
            (Language::Es, true) => "1 notificación".to_string(),
            (Language::Es, false) => format!("{n} notificaciones"),
        }
    }

    pub fn free_game_details_line(
        &self,
        store: &str,
        worth: Option<&str>,
        ends: Option<&str>,
    ) -> String {
        let mut parts = vec![store.to_string()];
        if let Some(worth) = worth {
            parts.push(worth.to_string());
        }
        if let Some(ends) = ends {
            parts.push(format!("{} {ends}", self.free_games_ends_label));
        }
        parts.join(" · ")
    }

    pub fn free_game_remote_text(
        &self,
        title: &str,
        store: &str,
        worth: Option<&str>,
        ends: Option<&str>,
        url: &str,
    ) -> String {
        let category = self.free_game_category_title();
        let header = self.free_game_alert_title(title);
        let details = self.free_game_details_line(store, worth, ends);
        format!("{category}\n{header}\n{details}\n\n🔗 {url}")
    }

    pub fn event_source(&self, source: Option<&str>) -> Option<String> {
        match source {
            Some("western") => Some(self.builtin_western_name.to_string()),
            Some("brazil") => Some(self.builtin_brazil_name.to_string()),
            Some("import") => Some(self.event_source_imported.to_string()),
            Some(other) if !other.is_empty() => Some(other.to_string()),
            _ => None,
        }
    }
}

define_tr! {
    // ----- Barra lateral / navegação -----
    app_tagline: "Never miss what matters.", "Nunca perca o que importa.", "Nunca dejes pasar lo que importa.";
    new_reminder: "New reminder", "Novo lembrete", "Nuevo recordatorio";
    new_event: "New event", "Novo evento", "Nuevo evento";
    section_calendar: "CALENDAR", "CALENDÁRIO", "CALENDARIO";
    section_reminders: "REMINDERS", "LEMBRETES", "RECORDATORIOS";
    section_free_games: "FREE GAMES", "JOGOS GRÁTIS", "JUEGOS GRATIS";
    nav_free_games: "Offers", "Ofertas", "Ofertas";
    nav_month: "Month", "Mês", "Mes";
    nav_events: "Events", "Eventos", "Eventos";
    nav_calendars: "Calendars", "Calendários", "Calendarios";
    every_year: "Every year", "Todo ano", "Cada año";
    search_hint: "Search reminders...", "Buscar lembretes...", "Buscar recordatorios...";
    license_short: "GPL-3.0 License", "Licença GPL-3.0", "Licencia GPL-3.0";
    settings: "Settings", "Configurações", "Configuración";
    import_backup: "Import backup", "Importar backup", "Importar copia de seguridad";
    export_backup: "Export backup", "Exportar backup", "Exportar copia de seguridad";
    filter_all: "All", "Todos", "Todos";
    filter_due: "Overdue", "Vencidos", "Vencidos";
    filter_active: "Active", "Ativos", "Activos";
    filter_paused: "Paused", "Pausados", "Pausados";
    filter_title_all: "All reminders", "Todos os lembretes", "Todos los recordatorios";
    filter_title_due: "Overdue", "Vencidos", "Vencidos";
    filter_title_active: "Active", "Ativos", "Activos";
    filter_title_paused: "Paused", "Pausados", "Pausados";
    section_history: "HISTORY", "HISTÓRICO", "HISTORIAL";
    nav_history: "Notifications", "Notificações", "Notificaciones";
    history_title: "Notification history", "Histórico de notificações", "Historial de notificaciones";
    history_subtitle: "Notifications that already appeared, so you can review anything you may have missed.", "Notificações que já apareceram, para você rever algo que possa ter perdido.", "Notificaciones que ya aparecieron, para que revises algo que hayas podido perder.";
    history_clear: "Clear history", "Limpar histórico", "Limpiar historial";
    history_remove: "Remove", "Remover", "Quitar";
    history_removed_toast: "Notification removed from history.", "Notificação removida do histórico.", "Notificación eliminada del historial.";
    history_clear_title: "Clear history?", "Limpar histórico?", "¿Limpiar historial?";
    history_clear_body: "This removes all stored notifications from the history. Your reminders and calendar events are not affected.", "Isso remove todas as notificações salvas do histórico. Seus lembretes e eventos do calendário não são afetados.", "Esto elimina todas las notificaciones guardadas del historial. Tus recordatorios y eventos del calendario no se ven afectados.";
    history_cleared_toast: "Notification history cleared.", "Histórico de notificações limpo.", "Historial de notificaciones borrado.";
    history_empty_title: "No notifications yet", "Nenhuma notificação ainda", "Aún no hay notificaciones";
    history_empty_body: "When a reminder, calendar event or free game alert appears, it will be recorded here.", "Quando um lembrete, evento do calendário ou alerta de jogo grátis aparecer, ele será registrado aqui.", "Cuando aparezca un recordatorio, un evento del calendario o una alerta de juego gratis, quedará registrado aquí.";
    history_no_match: "No notifications match these filters.", "Nenhuma notificação corresponde a estes filtros.", "Ninguna notificación coincide con estos filtros.";
    history_filter_kind: "Type", "Tipo", "Tipo";
    history_filter_date: "Date", "Data", "Fecha";
    history_kind_all: "All", "Todos", "Todos";
    history_kind_reminder: "Reminders", "Lembretes", "Recordatorios";
    history_kind_calendar: "Calendar", "Calendário", "Calendario";
    history_kind_free_game: "Free games", "Jogos grátis", "Juegos gratis";
    history_date_all: "All dates", "Todas as datas", "Todas las fechas";
    history_date_today: "Today", "Hoje", "Hoy";
    history_date_7d: "Last 7 days", "Últimos 7 dias", "Últimos 7 días";
    history_date_30d: "Last 30 days", "Últimos 30 dias", "Últimos 30 días";
    history_date_year: "This year", "Este ano", "Este año";

    // ----- Cabeçalho / lista -----
    first_reminder_hint: "Start by creating your first recurring reminder.", "Comece criando seu primeiro lembrete recorrente.", "Empieza creando tu primer recordatorio recurrente.";
    none_due: "No overdue reminders. All caught up!", "Nenhum lembrete vencido. Tudo em dia!", "No hay recordatorios vencidos. ¡Todo al día!";
    view_due: "View overdue", "Ver vencidos", "Ver vencidos";
    hero_title: "Take care of what matters, without having to remember", "Cuide do que importa, sem precisar lembrar", "Cuida lo que importa, sin tener que recordarlo";
    hero_body: "Create recurring reminders for tasks that need to be done from time to time — like signing in to your email account every 6 months. When the time comes, Memori lets you know. Once you are done, click Done and the count starts over.", "Crie lembretes recorrentes para tarefas que precisam ser feitas de tempos em tempos — como entrar na sua conta de e-mail a cada 6 meses. Quando o prazo chegar, o Memori avisa. Depois de fazer, clique em Conferido e a contagem recomeça.", "Crea recordatorios recurrentes para tareas que hay que hacer cada cierto tiempo, como iniciar sesión en tu correo cada 6 meses. Cuando llegue el momento, Memori te avisa. Cuando lo hagas, haz clic en Hecho y la cuenta vuelve a empezar.";
    hero_cta: "Create my first reminder", "Criar meu primeiro lembrete", "Crear mi primer recordatorio";
    search_empty_title: "Nothing found", "Nada encontrado", "Nada encontrado";
    clear_search: "Clear search", "Limpar busca", "Limpiar búsqueda";
    empty_due_title: "All caught up!", "Tudo em dia!", "¡Todo al día!";
    empty_due_body: "No overdue reminders here. When a due date arrives, it shows up in this list and you get a notification.", "Nenhum lembrete vencido por aqui. Quando algum prazo chegar, ele aparece nesta lista e você recebe uma notificação.", "No hay recordatorios vencidos por aquí. Cuando llegue una fecha límite, aparecerá en esta lista y recibirás una notificación.";
    empty_active_title: "No active reminders", "Nenhum lembrete ativo", "Ningún recordatorio activo";
    empty_active_body: "Resume a paused reminder or create a new one to start getting alerts again.", "Retome um lembrete pausado ou crie um novo para voltar a receber avisos.", "Reanuda un recordatorio pausado o crea uno nuevo para volver a recibir avisos.";
    empty_paused_title: "No paused reminders", "Nenhum lembrete pausado", "Ningún recordatorio pausado";
    empty_paused_body: "All your reminders are active. Use the pause button on one of them if you want to suspend alerts temporarily.", "Todos os seus lembretes estão ativos. Use o botão de pausar em um deles se quiser suspender os avisos temporariamente.", "Todos tus recordatorios están activos. Usa el botón de pausa en uno de ellos si quieres suspender los avisos temporalmente.";
    empty_all_title: "Nothing here", "Nada por aqui", "Nada por aquí";
    empty_all_body: "Create a new reminder to get started.", "Crie um novo lembrete para começar.", "Crea un nuevo recordatorio para empezar.";
    view_all: "View all reminders", "Ver todos os lembretes", "Ver todos los recordatorios";

    // ----- Cartão de lembrete -----
    status_paused: "Paused", "Pausado", "Pausado";
    status_completed: "Completed", "Concluído", "Completado";
    one_time_chip: "One-time", "Único", "Único";
    status_due: "Overdue", "Vencido", "Vencido";
    status_soon: "Soon", "Em breve", "Pronto";
    open_link_hint: "Open link in browser", "Abrir link no navegador", "Abrir enlace en el navegador";
    edit: "Edit", "Editar", "Editar";
    checked: "Done", "Conferido", "Hecho";
    checked_hint: "I have done this — restart the count from now", "Já fiz isso — reiniciar a contagem a partir de agora", "Ya lo hice — reiniciar la cuenta desde ahora";
    delete_hint: "Delete reminder", "Excluir lembrete", "Eliminar recordatorio";
    pause_hint: "Pause reminder", "Pausar lembrete", "Pausar recordatorio";
    resume_hint: "Resume reminder", "Retomar lembrete", "Reanudar recordatorio";

    // ----- Editor -----
    editor_new_title: "New reminder", "Novo lembrete", "Nuevo recordatorio";
    editor_new_subtitle: "Give it a name, choose how often, and the app will take care of alerting you.", "Dê um nome, escolha a frequência e o app cuida de avisar você.", "Ponle un nombre, elige la frecuencia y la app se encargará de avisarte.";
    editor_edit_title: "Edit reminder", "Editar lembrete", "Editar recordatorio";
    editor_edit_subtitle: "Adjust the details or frequency. The current cycle is kept.", "Ajuste os dados ou a frequência. O ciclo atual é mantido.", "Ajusta los datos o la frecuencia. El ciclo actual se mantiene.";
    label_title: "Title", "Título", "Título";
    title_hint: "E.g.: Sign in to email account", "Ex.: Entrar na conta de e-mail", "Ej.: Iniciar sesión en el correo";
    label_notes: "Notes (optional)", "Notas (opcional)", "Notas (opcional)";
    notes_hint: "Something to remember later...", "Alguma observação para lembrar depois...", "Alguna observación para recordar después...";
    label_link: "Link (optional)", "Link (opcional)", "Enlace (opcional)";
    link_hint: "https://... (opens in the browser with one click)", "https://... (abre no navegador com um clique)", "https://... (se abre en el navegador con un clic)";
    label_frequency: "Frequency", "Frequência", "Frecuencia";
    every_prefix: "every", "a cada", "cada";
    one_time_toggle_title: "Remind me only once", "Avisar apenas uma vez", "Avisarme solo una vez";
    one_time_toggle_desc: "Sends a single alert at the scheduled time. When you mark it as done, the reminder is completed and does not start a new cycle.", "Envia um único aviso no horário programado. Ao marcar como conferido, o lembrete é concluído e não inicia um novo ciclo.", "Envía un solo aviso a la hora programada. Al marcarlo como hecho, el recordatorio se completa y no inicia un nuevo ciclo.";
    repeat_toggle_title: "Repeat alert until I check it", "Repetir o aviso até eu conferir", "Repetir el aviso hasta que lo marque";
    repeat_toggle_desc: "If you have not marked it as done yet, the app alerts you again.", "Se você ainda não tiver marcado como conferido, o app avisa de novo.", "Si aún no lo has marcado como hecho, la app te avisa de nuevo.";
    minutes_word: "minutes", "minutos", "minutos";
    repeat_more_label: "Repeat", "Repetir mais", "Repetir";
    save_new: "Save reminder", "Salvar lembrete", "Guardar recordatorio";
    save_edit: "Save changes", "Salvar alterações", "Guardar cambios";
    cancel: "Cancel", "Cancelar", "Cancelar";
    esc_cancel: "Esc to cancel", "Esc para cancelar", "Esc para cancelar";
    error_title_required: "Give the reminder a name.", "Dê um nome ao lembrete.", "Ponle un nombre al recordatorio.";
    error_link_spaces: "The link cannot contain spaces.", "O link não pode conter espaços.", "El enlace no puede contener espacios.";

    // ----- Excluir / importar -----
    delete_title: "Delete reminder?", "Excluir lembrete?", "¿Eliminar recordatorio?";
    delete_confirm: "Delete", "Excluir", "Eliminar";
    import_title: "Import backup", "Importar backup", "Importar copia de seguridad";
    import_subtitle: "Choose how the reminders and calendar events from the file should enter your list.", "Escolha como os lembretes e eventos do calendário do arquivo devem entrar na sua lista.", "Elige cómo deben entrar los recordatorios y eventos del calendario del archivo en tu lista.";
    merge_button_none: "Merge with current  (none new)", "Mesclar com os atuais  (nenhum novo)", "Combinar con los actuales  (ninguno nuevo)";
    merge_note_all_new: "Adds only items that are not yet in your list (by identifier).", "Adiciona apenas itens que ainda não existem na sua lista (pelo identificador).", "Añade solo elementos que aún no están en tu lista (por identificador).";
    replace_button: "Replace all reminders and events", "Substituir todos os lembretes e eventos", "Reemplazar todos los recordatorios y eventos";

    // ----- Configurações -----
    settings_title: "Settings", "Configurações", "Configuración";
    settings_subtitle: "Adjust appearance, language, calendar date and time formats, startup, notification delivery, free game alerts, remote notifications, and where your data is stored.", "Ajuste aparência, idioma, formatos de data e horário do calendário, inicialização, entrega das notificações, alertas de jogos grátis, notificações remotas e onde seus dados ficam salvos.", "Ajusta apariencia, idioma, formatos de fecha y hora del calendario, inicio, entrega de notificaciones, alertas de juegos gratis, notificaciones remotas y dónde se guardan tus datos.";
    settings_tab_all: "All", "Todos", "Todos";
    settings_tab_app: "App", "App", "App";
    settings_tab_calendar: "Calendar", "Calendário", "Calendario";
    settings_tab_reminders: "Reminders", "Lembretes", "Recordatorios";
    settings_tab_free_games: "Free games", "Jogos grátis", "Juegos gratis";
    menu_import: "Import", "Importar", "Importar";
    menu_export: "Export", "Exportar", "Exportar";
    menu_more_actions: "Import / Export", "Importar / Exportar", "Importar / Exportar";
    section_calendar_settings: "CALENDAR", "CALENDÁRIO", "CALENDARIO";
    date_format_title: "Date format", "Formato da data", "Formato de fecha";
    date_format_desc: "Choose the order in which dates are shown.", "Escolha a ordem em que as datas são exibidas.", "Elige el orden en que se muestran las fechas.";
    date_format_auto: "Automatic", "Automático", "Automático";
    date_format_mdy: "Month / Day / Year", "Mês / Dia / Ano", "Mes / Día / Año";
    date_format_dmy: "Day / Month / Year", "Dia / Mês / Ano", "Día / Mes / Año";
    date_format_ymd: "Year / Month / Day", "Ano / Mês / Dia", "Año / Mes / Día";
    time_format_title: "Time format", "Formato do horário", "Formato de hora";
    time_format_desc: "Choose between 12-hour (1 PM) and 24-hour (13:00) time.", "Escolha entre horário de 12 horas (1 PM) e 24 horas (13:00).", "Elige entre formato de 12 horas (1 PM) y 24 horas (13:00).";
    time_format_auto: "Automatic", "Automático", "Automático";
    time_format_12h: "12-hour (1 PM)", "12 horas (1 PM)", "12 horas (1 PM)";
    time_format_24h: "24-hour (13:00)", "24 horas (13:00)", "24 horas (13:00)";
    time_format_12h_short: "12h", "12h", "12h";
    time_format_24h_short: "24h", "24h", "24h";
    time_am: "AM", "AM", "AM";
    time_pm: "PM", "PM", "PM";
    date_format_preview: "Preview", "Prévia", "Vista previa";
    section_startup: "STARTUP & BACKGROUND", "INICIALIZAÇÃO E SEGUNDO PLANO", "INICIO Y SEGUNDO PLANO";
    autostart_title: "Start with the computer", "Iniciar com o computador", "Iniciar con el equipo";
    autostart_desc: "Opens Memori minimized in the tray when you turn on the computer.", "Abre o Memori minimizado na bandeja ao ligar o computador.", "Abre Memori minimizado en la bandeja al encender el equipo.";
    close_to_tray_title: "Keep running in the background when closed", "Continuar em segundo plano ao fechar", "Seguir en segundo plano al cerrar";
    close_to_tray_desc: "When you close the window, the app stays active in the tray to alert you about reminders. To exit, use “Quit” in the tray menu.", "Ao fechar a janela, o app segue ativo na bandeja para avisar dos lembretes. Para encerrar, use “Sair” no menu da bandeja.", "Al cerrar la ventana, la app sigue activa en la bandeja para avisarte de los recordatorios. Para salir, usa “Salir” en el menú de la bandeja.";
    close_to_tray_desc_no_tray: "The system tray is not available in this environment, so the app will need to exit when the window is closed.", "A bandeja do sistema não está disponível neste ambiente, então o app precisará ser encerrado ao fechar a janela.", "La bandeja del sistema no está disponible en este entorno, así que la app tendrá que cerrarse al cerrar la ventana.";
    tray_unavailable_tip: "System tray unavailable", "Bandeja do sistema indisponível", "Bandeja del sistema no disponible";
    section_notification_delivery: "NOTIFICATIONS", "NOTIFICAÇÕES", "NOTIFICACIONES";
    notification_delivery_title: "How notifications are shown", "Como as notificações são exibidas", "Cómo se muestran las notificaciones";
    notification_delivery_desc: "Choose whether local alerts appear as Windows notifications, in-app popups, or both. Free game alerts use the same delivery choice.", "Escolha se os avisos locais aparecem como notificações do Windows, popups no app ou ambos. Os alertas de jogos grátis usam a mesma escolha.", "Elige si los avisos locales aparecen como notificaciones de Windows, ventanas emergentes en la app o ambos. Los avisos de juegos gratis usan la misma elección.";
    notification_delivery_both: "Both", "Ambos", "Ambos";
    notification_delivery_system: "Windows only", "Somente Windows", "Solo Windows";
    notification_delivery_app: "App only", "Somente app", "Solo app";
    notification_open_title: "Open Memori when notified", "Abrir o Memori ao notificar", "Abrir Memori al notificar";
    notification_open_desc: "Bring the Memori window to the front when a local notification arrives. Off by default so alerts do not interrupt what you are doing.", "Trazer a janela do Memori para a frente quando uma notificação local chegar. Desligado por padrão para os avisos não interromperem o que você está fazendo.", "Traer la ventana de Memori al frente cuando llegue una notificación local. Desactivado de forma predeterminada para que los avisos no interrumpan lo que estás haciendo.";
    notification_open_unavailable: "Available only when app popups are included in notification delivery.", "Disponível apenas quando os popups do app estão incluídos na entrega das notificações.", "Disponible solo cuando las ventanas emergentes de la app están incluidas en la entrega de notificaciones.";
    section_appearance: "APPEARANCE", "APARÊNCIA", "APARIENCIA";
    theme_title: "App theme", "Tema do app", "Tema de la app";
    theme_desc: "Switch between the dark (Epic-inspired) and light themes right away.", "Alterne entre o tema escuro (inspirado na Epic) e o tema claro na hora.", "Cambia entre el tema oscuro (inspirado en Epic) y el tema claro al instante.";
    theme_dark: "Dark", "Escuro", "Oscuro";
    theme_light: "Light", "Claro", "Claro";
    section_language: "LANGUAGE", "IDIOMA", "IDIOMA";
    language_title: "Interface language", "Idioma da interface", "Idioma de la interfaz";
    language_desc: "Changes the app, tray menu, notifications and dialogs right away.", "Muda o app, o menu da bandeja, as notificações e os diálogos na hora.", "Cambia la app, el menú de la bandeja, las notificaciones y los diálogos al instante.";
    language_en: "English", "English", "English";
    language_pt: "Português (Brasil)", "Português (Brasil)", "Português (Brasil)";
    language_es: "Español", "Español", "Español";
    section_sounds: "NOTIFICATION SOUNDS", "SONS DAS NOTIFICAÇÕES", "SONIDOS DE LAS NOTIFICACIONES";
    sounds_desc: "Choose the sound played for each notification type. Click an option to hear it right away; changes are saved automatically.", "Escolha o som tocado para cada tipo de notificação. Clique em uma opção para ouvir na hora; as alterações são salvas automaticamente.", "Elige el sonido que se reproduce para cada tipo de notificación. Haz clic en una opción para escucharlo al instante; los cambios se guardan automáticamente.";
    sound_reminder_title: "Reminder sound", "Som do lembrete", "Sonido del recordatorio";
    sound_calendar_title: "Calendar event sound", "Som do evento do calendário", "Sonido del evento del calendario";
    sound_free_game_title: "Free game sound", "Som do jogo grátis", "Sonido del juego gratis";
    sound_audio_1: "Audio 1", "Áudio 1", "Audio 1";
    sound_audio_2: "Audio 2", "Áudio 2", "Audio 2";
    sound_audio_3: "Audio 3", "Áudio 3", "Audio 3";
    sound_audio_4: "Audio 4", "Áudio 4", "Audio 4";
    sound_audio_5: "Audio 5", "Áudio 5", "Audio 5";
    sound_silent: "Silent", "Silencioso", "Silencioso";
    sound_custom_file: "Custom audio file", "Arquivo de áudio próprio", "Archivo de audio propio";
    sound_choose_file: "Choose audio file...", "Escolher arquivo de áudio...", "Elegir archivo de audio...";
    sound_remove_custom: "Remove custom file", "Remover arquivo próprio", "Quitar archivo propio";
    sound_file_dialog_title: "Choose notification sound", "Escolher som da notificação", "Elegir sonido de la notificación";
    sound_file_filter: "Audio files", "Arquivos de áudio", "Archivos de audio";
    sound_file_hint: "Pick an audio file from your computer (WAV, MP3 and other formats supported by your system). It replaces the built-in sound for this notification type. Built-in notification sounds were generated with Eleven Labs Sound Effects.", "Escolha um arquivo de áudio do seu computador (WAV, MP3 e outros formatos compatíveis com o sistema). Ele substitui o som padrão deste tipo de notificação. Os sons padrão das notificações foram gerados com Eleven Labs Sound Effects.", "Elige un archivo de audio de tu equipo (WAV, MP3 y otros formatos compatibles con tu sistema). Reemplaza el sonido predeterminado de este tipo de notificación. Los sonidos predeterminados de las notificaciones se generaron con Eleven Labs Sound Effects.";
    sound_custom_missing: "The selected audio file could not be found; using the built-in sound instead.", "O arquivo de áudio escolhido não foi encontrado; usando o som padrão.", "No se encontró el archivo de audio elegido; se usará el sonido predeterminado.";
    sound_custom_too_large: "The selected audio file is too large (maximum 16 MB).", "O arquivo de áudio escolhido é grande demais (máximo de 16 MB).", "El archivo de audio elegido es demasiado grande (máximo 16 MB).";
    sound_custom_unreadable: "Could not save the selected audio file.", "Não foi possível salvar o arquivo de áudio escolhido.", "No se pudo guardar el archivo de audio elegido.";
    sound_custom_saved: "Custom sound saved.", "Som próprio salvo.", "Sonido propio guardado.";
    section_notifications: "REMOTE NOTIFICATIONS", "NOTIFICAÇÕES REMOTAS", "NOTIFICACIONES REMOTAS";
    notifications_intro: "Get alerts on your phone or another device when a reminder is due or a new free game appears (if Free Games alerts are enabled). Messages are sent only when something fires.", "Receba avisos no celular ou em outro dispositivo quando um lembrete vencer ou um novo jogo grátis aparecer (se os alertas de Jogos Grátis estiverem ativados). As mensagens são enviadas só quando algo dispara.", "Recibe avisos en tu teléfono u otro dispositivo cuando venza un recordatorio o aparezca un nuevo juego gratis (si los alertas de Juegos Gratis están activados). Los mensajes se envían solo cuando algo se dispara.";
    telegram_title: "Telegram", "Telegram", "Telegram";
    telegram_desc: "Create a bot with @BotFather and send messages to your chat.", "Crie um bot com o @BotFather e envie mensagens para o seu chat.", "Crea un bot con @BotFather y envía mensajes a tu chat.";
    telegram_token_label: "Bot token", "Token do bot", "Token del bot";
    telegram_token_hint: "123456:ABC-DEF...", "123456:ABC-DEF...", "123456:ABC-DEF...";
    telegram_chat_label: "Chat ID", "ID do chat", "ID del chat";
    telegram_chat_hint: "e.g. 123456789", "ex.: 123456789", "p. ej. 123456789";
    tutorial_show: "📖 How to set up", "📖 Como configurar", "📖 Cómo configurar";
    tutorial_hide: "Hide instructions", "Ocultar instruções", "Ocultar instrucciones";
    telegram_help_create_title: "Create the bot", "Criar o bot", "Crear el bot";
    telegram_help_step_1: "In the Telegram chat, search for “BotFather” and click the verified one — it is an official Telegram bot used to create bots.", "No chat do Telegram, pesquise por “BotFather” e clique no verificado — ele é um bot oficial do Telegram que serve para usuários criarem bots.", "En el chat de Telegram, busca “BotFather” y haz clic en el verificado: es un bot oficial de Telegram para crear bots.";
    telegram_help_step_2: "Click “Start Bot”, then send /newbot and type a name for your bot.", "Clique em “Start Bot”, depois digite /newbot e digite um nome para o seu bot.", "Haz clic en “Start Bot”, luego envía /newbot y escribe un nombre para tu bot.";
    telegram_help_step_3: "Choose your bot's username. It must end in “bot” — for example tetris_bot, archivedbot or WipedBot. With Telegram Premium you can also use “agent”, “ai”, “app” or “game”.", "Escolha o username do seu bot. Ele deve terminar em “bot” — por exemplo tetris_bot, archivedbot ou WipedBot. Com Telegram Premium você também pode usar “agent”, “ai”, “app” ou “game”.", "Elige el nombre de usuario de tu bot. Debe terminar en “bot”, por ejemplo tetris_bot, archivedbot o WipedBot. Con Telegram Premium también puedes usar “agent”, “ai”, “app” o “game”.";
    telegram_help_step_4: "Copy the token that was generated.", "Agora copie o token que foi gerado.", "Ahora copia el token que se generó.";
    telegram_help_chat_title: "Get the Chat ID", "Pegar o Chat ID", "Obtener el Chat ID";
    telegram_help_chat_step_1: "Message the bot privately, or add it to a group and send /start@your_bot_name (using your bot's username).", "Converse com o bot no privado, ou adicione-o a um grupo e digite /start@nome_do_seu_bot.", "Habla con el bot en privado, o añádelo a un grupo y envía /start@nombre_de_tu_bot.";
    telegram_help_chat_step_2: "Open this address in your browser (replacing YOUR_TOKEN_HERE with your bot token):", "Abra o navegador e digite (trocando SEU_TOKEN_AQUI pelo token do seu bot):", "Abre el navegador e ingresa (cambiando TU_TOKEN_AQUI por el token de tu bot):";
    telegram_get_updates_url: "https://api.telegram.org/botYOUR_TOKEN_HERE/getUpdates", "https://api.telegram.org/botSEU_TOKEN_AQUI/getUpdates", "https://api.telegram.org/botTU_TOKEN_AQUI/getUpdates";
    telegram_help_chat_step_3: "Look for \"chat\":{\"id\": — that number is the Chat ID.", "Procure por \"chat\":{\"id\": — esse número é o Chat ID.", "Busca \"chat\":{\"id\": — ese número es el Chat ID.";
    telegram_chat_formats_title: "Chat ID formats", "Formatos dos Chat IDs", "Formatos de los Chat IDs";
    chat_id_type: "Chat type", "Tipo de chat", "Tipo de chat";
    chat_id_format: "ID format", "Formato do ID", "Formato del ID";
    chat_id_example: "Example", "Exemplo", "Ejemplo";
    chat_id_private: "Private chat", "Chat privado", "Chat privado";
    chat_id_private_format: "Positive number", "Número positivo", "Número positivo";
    chat_id_group: "Common group", "Grupo comum", "Grupo común";
    chat_id_group_format: "Negative number", "Número negativo", "Número negativo";
    chat_id_supergroup: "Supergroup / Channel", "Supergrupo / Canal", "Supergrupo / Canal";
    chat_id_supergroup_format: "Starts with -100", "Começa com -100", "Empieza con -100";
    discord_title: "Discord", "Discord", "Discord";
    discord_desc: "Send messages to a channel through a webhook.", "Envie mensagens para um canal através de um webhook.", "Envía mensajes a un canal mediante un webhook.";
    discord_webhook_label: "Webhook URL", "URL do webhook", "URL del webhook";
    discord_webhook_hint: "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...", "https://discord.com/api/webhooks/...";
    discord_help_title: "How to create the webhook", "Como criar o webhook", "Cómo crear el webhook";
    discord_help_step_1: "Open Server Settings → Integrations → Create Webhook (in some versions, “New Webhook”).", "Abra Server Settings → Integrations → Create Webhook (em algumas versões, “New Webhook”).", "Abre Server Settings → Integrations → Create Webhook (en algunas versiones, “New Webhook”).";
    discord_help_step_2: "Click “Copy Webhook URL”.", "Clique em “Copy Webhook URL”.", "Haz clic en “Copy Webhook URL”.";
    discord_help_step_3: "Paste the URL in the field above and click Send test.", "Cole a URL no campo acima e clique em Enviar teste.", "Pega la URL en el campo de arriba y haz clic en Enviar prueba.";
    enabled_label: "Enabled", "Ativado", "Activado";
    send_test: "Send test", "Enviar teste", "Enviar prueba";
    sending: "Sending...", "Enviando...", "Enviando...";
    test_message: "✅ Memori test message — remote notifications are working!", "✅ Mensagem de teste do Memori — as notificações remotas estão funcionando!", "✅ Mensaje de prueba de Memori — ¡las notificaciones remotas funcionan!";
    status_ok: "Sent successfully.", "Enviado com sucesso.", "Enviado correctamente.";
    test_missing_fields: "Fill in the fields to send a test.", "Preencha os campos para enviar um teste.", "Completa los campos para enviar una prueba.";
    credentials_note: "Credentials are stored locally in reminders.json and are not included in backups.", "As credenciais ficam salvas localmente em reminders.json e não entram nos backups.", "Las credenciales se guardan localmente en reminders.json y no se incluyen en las copias de seguridad.";
    unsupported_title: "Why WhatsApp and Signal are not supported", "Por que WhatsApp e Signal não têm suporte", "Por qué WhatsApp y Signal no son compatibles";
    unsupported_intro: "Memori only includes channels with an official, free and safe way to send automated messages.", "O Memori só inclui canais com um meio oficial, gratuito e seguro de enviar mensagens automáticas.", "Memori solo incluye canales con una forma oficial, gratuita y segura de enviar mensajes automáticos.";
    whatsapp_unsupported_title: "WhatsApp — not supported", "WhatsApp — sem suporte", "WhatsApp — no compatible";
    whatsapp_unsupported_body: "WhatsApp does not offer a free, open API for personal accounts. Official automated messages require the WhatsApp Business Platform (Meta), with a verified business account and paid message templates. Unofficial libraries that connect a personal number violate WhatsApp's terms and can get the number banned. For these reasons, Memori does not include WhatsApp.", "O WhatsApp não oferece uma API gratuita e aberta para contas pessoais. Mensagens automáticas oficiais exigem a Plataforma WhatsApp Business (Meta), com conta comercial verificada e modelos de mensagem pagos. Bibliotecas não oficiais que conectam um número pessoal violam os termos do WhatsApp e podem levar ao banimento do número. Por isso, o Memori não inclui o WhatsApp.", "WhatsApp no ofrece una API gratuita y abierta para cuentas personales. Los mensajes automáticos oficiales requieren la Plataforma WhatsApp Business (Meta), con una cuenta comercial verificada y plantillas de mensaje pagadas. Las bibliotecas no oficiales que conectan un número personal violan los términos de WhatsApp y pueden provocar el bloqueo del número. Por eso, Memori no incluye WhatsApp.";
    signal_unsupported_title: "Signal — not supported", "Signal — sem suporte", "Signal — no compatible";
    signal_unsupported_body: "Signal has no official bot API for sending automated messages. The only way to automate a Signal account is to self-host a bridge such as signal-cli linked to a phone number, which needs a computer or server running all the time and constant maintenance. For this reason, Memori does not include Signal.", "O Signal não tem uma API oficial de bots para enviar mensagens automáticas. A única forma de automatizar uma conta do Signal é hospedar por conta própria uma ponte como o signal-cli vinculada a um número de telefone, o que exige um computador ou servidor ligado o tempo todo e manutenção constante. Por isso, o Memori não inclui o Signal.", "Signal no tiene una API oficial de bots para enviar mensajes automáticos. La única forma de automatizar una cuenta de Signal es alojar por cuenta propia un puente como signal-cli vinculado a un número de teléfono, lo que exige un equipo o servidor encendido todo el tiempo y mantenimiento constante. Por eso, Memori no incluye Signal.";
    unsupported_use_instead: "To receive alerts on your phone, use Telegram or Discord above.", "Para receber avisos no celular, use o Telegram ou o Discord acima.", "Para recibir avisos en tu teléfono, usa Telegram o Discord arriba.";
    section_data: "YOUR DATA", "SEUS DADOS", "TUS DATOS";
    data_location: "Your reminders and calendar events are saved on this computer at:", "Seus lembretes e eventos do calendário ficam salvos neste computador em:", "Tus recordatorios y eventos del calendario se guardan en este equipo en:";
    backup_hint: "The backup includes reminders and calendar events (credentials are never included). Use it to move your data to another computer or recover after formatting your PC.", "O backup inclui lembretes e eventos do calendário (as credenciais nunca entram). Use para levar seus dados para outro computador ou recuperar depois de formatar o PC.", "La copia de seguridad incluye recordatorios y eventos del calendario (las credenciales nunca se incluyen). Úsala para llevar tus datos a otro equipo o recuperarlos después de formatear el PC.";
    section_about: "ABOUT", "SOBRE", "ACERCA DE";
    about_tagline: "Never miss what matters. Recurring reminders, calendar events and free games — open source and free.", "Nunca perca o que importa. Lembretes recorrentes, eventos do calendário e jogos grátis — código aberto e gratuito.", "Nunca dejes pasar lo que importa. Recordatorios recurrentes, eventos del calendario y juegos gratis — código abierto y gratuito.";
    open_repo_hint: "Open the project page in the browser", "Abrir a página do projeto no navegador", "Abrir la página del proyecto en el navegador";
    github_button: "GitHub", "GitHub", "GitHub";
    close: "Close", "Fechar", "Cerrar";
    autosave_note: "Changes are saved automatically.", "As alterações são salvas automaticamente.", "Los cambios se guardan automáticamente.";

    // ----- Textos auxiliares / datas -----
    in_total: "in total", "no total", "en total";
    all_caught_up_suffix: "all caught up for now", "tudo em dia por enquanto", "todo al día por ahora";
    waiting_check_suffix: "waiting to be checked", "aguardando conferência", "esperando revisión";
    active_suffix: "sorted by soonest due date", "ordenados por proximidade do vencimento", "ordenados por proximidad del vencimiento";
    paused_suffix: "no alerts until resumed", "sem avisos até ser retomado", "sin avisos hasta reanudarlo";
    in_lower: "in", "em", "en";
    in_cap: "In", "Em", "En";
    and_word: "and", "e", "y";
    less_than_minute: "less than 1 minute", "menos de 1 minuto", "menos de 1 minuto";
    few_minutes: "a few minutes", "poucos minutos", "pocos minutos";

    // ----- Notificações / bandeja / toasts -----
    tray_open: "Open Memori", "Abrir Memori", "Abrir Memori";
    tray_new: "New reminder", "Novo lembrete", "Nuevo recordatorio";
    tray_quit: "Quit", "Sair", "Salir";
    toast_done: "Done", "Conferido", "Hecho";
    toast_open: "Open", "Abrir", "Abrir";
    notify_category_reminder: "REMINDER", "LEMBRETE", "RECORDATORIO";
    notify_category_calendar: "CALENDAR EVENT", "EVENTO DE CALENDÁRIO", "EVENTO DE CALENDARIO";
    notify_category_free_game: "FREE GAME", "JOGO GRÁTIS", "JUEGO GRATIS";
    notify_category_info: "INFORMATION", "INFORMAÇÃO", "INFORMACIÓN";
    popup_reminder_open: "Open reminder", "Abrir lembrete", "Abrir recordatorio";
    popup_notifications_title: "Notifications", "Notificações", "Notificaciones";
    popup_close_all: "Close all notifications", "Fechar todas as notificações", "Cerrar todas las notificaciones";
    popup_remove: "Remove", "Remover", "Quitar";
    nothing_to_export: "You do not have any reminders or calendar events to export yet.", "Você ainda não tem lembretes ou eventos de calendário para exportar.", "Aún no tienes recordatorios ni eventos de calendario para exportar.";
    nothing_to_export_reminders: "You do not have any reminders to export yet.", "Você ainda não tem lembretes para exportar.", "Aún no tienes recordatorios para exportar.";
    import_empty_file: "The file contains no reminders or calendar events.", "O arquivo não contém lembretes nem eventos de calendário.", "El archivo no contiene recordatorios ni eventos de calendario.";
    import_empty_scope: "The selected option found no items to import in this file.", "A opção selecionada não encontrou itens para importar neste arquivo.", "La opción seleccionada no encontró elementos para importar en este archivo.";
    backup_scope_everything: "Everything", "Tudo", "Todo";
    backup_scope_calendar: "Calendar only", "Somente o calendário", "Solo el calendario";
    backup_scope_reminders: "Reminders only", "Somente os lembretes", "Solo los recordatorios";
    autostart_on: "Memori will start with your computer, minimized in the tray.", "O Memori vai iniciar junto com o computador, minimizado na bandeja.", "Memori se iniciará con tu equipo, minimizado en la bandeja.";
    autostart_off: "Automatic startup disabled.", "Inicialização automática desativada.", "Inicio automático desactivado.";
    close_to_tray_on: "When you close the window, the app will keep running in the tray.", "Ao fechar a janela, o app continuará rodando na bandeja.", "Al cerrar la ventana, la app seguirá ejecutándose en la bandeja.";
    close_to_tray_off: "When you close the window, Memori will exit.", "Ao fechar a janela, o Memori será encerrado.", "Al cerrar la ventana, Memori se cerrará.";
    tray_hint_title: "Memori keeps running", "O Memori continua rodando", "Memori sigue ejecutándose";
    tray_hint_body: "Reminders stay active in the background. To open it again, click the tray icon. To exit, use “Quit” in the tray menu.", "Os lembretes seguem ativos em segundo plano. Para abrir de novo, clique no ícone da bandeja. Para encerrar, use “Sair” no menu da bandeja.", "Los recordatorios siguen activos en segundo plano. Para abrirla de nuevo, haz clic en el icono de la bandeja. Para salir, usa “Salir” en el menú de la bandeja.";

    // ----- Armazenamento / backups -----
    untitled_reminder: "Untitled", "Sem título", "Sin título";
    local_backup: "a local backup", "backup local", "una copia local";
    import_invalid_json: "The file is not valid JSON.", "O arquivo não é um JSON válido.", "El archivo no es un JSON válido.";
    import_too_many: "The file contains too many reminders.", "O arquivo contém lembretes demais.", "El archivo contiene demasiados recordatorios.";
    import_not_backup: "This file does not look like a Memori backup.", "Este arquivo não parece ser um backup do Memori.", "Este archivo no parece ser una copia de seguridad de Memori.";
    export_dialog_title: "Export backup", "Exportar backup", "Exportar copia de seguridad";
    import_dialog_title: "Import backup", "Importar backup", "Importar copia de seguridad";
    backup_filter_name: "Memori backup", "Backup do Memori", "Copia de seguridad de Memori";
    json_file_type: "JSON file", "Arquivo JSON", "Archivo JSON";

    // ----- Calendário / eventos -----
    calendar_title: "Calendar", "Calendário", "Calendario";
    calendar_today: "Today", "Hoje", "Hoy";
    prev_month_hint: "Previous month", "Mês anterior", "Mes anterior";
    next_month_hint: "Next month", "Próximo mês", "Mes siguiente";
    month_picker_hint: "Choose month and year", "Escolher mês e ano", "Elegir mes y año";
    prev_year_hint: "Previous year", "Ano anterior", "Año anterior";
    next_year_hint: "Next year", "Próximo ano", "Año siguiente";
    calendar_empty_title: "No events this month", "Nenhum evento neste mês", "Ningún evento este mes";
    calendar_empty_body: "Create an event or activate a ready-made calendar in Calendars to see dates with events here.", "Crie um evento ou ative um calendário pronto em Calendários para ver as datas com eventos aqui.", "Crea un evento o activa un calendario listo en Calendarios para ver aquí las fechas con eventos.";
    selected_day_empty: "No events on this day.", "Nenhum evento neste dia.", "Ningún evento este día.";
    new_event_on_day: "New event on this day", "Novo evento neste dia", "Nuevo evento este día";
    event_editor_new_title: "New calendar event", "Novo evento do calendário", "Nuevo evento del calendario";
    event_editor_new_subtitle: "It will open a popup every year on this date and time.", "Um popup será exibido todo ano nesta data e horário.", "Se mostrará un popup cada año en esta fecha y hora.";
    event_editor_edit_title: "Edit calendar event", "Editar evento do calendário", "Editar evento del calendario";
    event_editor_edit_subtitle: "Changes apply to this year and the next ones.", "As alterações valem para este ano e os próximos.", "Los cambios se aplican a este año y los siguientes.";
    label_event_description: "Description (optional)", "Descrição (opcional)", "Descripción (opcional)";
    event_title_hint: "E.g.: Mom's birthday", "Ex.: Aniversário da mãe", "Ej.: Cumpleaños de mamá";
    event_description_hint: "E.g.: Today is Christmas. Merry Christmas!", "Ex.: Hoje é Natal. Feliz Natal!", "Ej.: Hoy es Navidad. ¡Feliz Navidad!";
    label_event_date: "Date (repeats every year)", "Data (repete todo ano)", "Fecha (se repite cada año)";
    label_month: "Month", "Mês", "Mes";
    label_day: "Day", "Dia", "Día";
    label_time: "Time", "Horário", "Hora";
    event_repeats_note: "A popup opens every year on this date and time.", "Um popup abre todo ano nesta data e horário.", "Se abre un popup cada año en esta fecha y hora.";
    label_event_sound: "Sound (optional)", "Som (opcional)", "Sonido (opcional)";
    event_sound_default: "Default", "Padrão", "Predeterminado";
    event_sound_hint: "Leave on Default to use the calendar notification sound from Settings, or choose a specific sound for this event.", "Deixe em Padrão para usar o som de notificação de calendário das Configurações, ou escolha um som específico para este evento.", "Déjalo en Predeterminado para usar el sonido de notificación del calendario de Configuración, o elige un sonido específico para este evento.";
    label_event_image: "Image (optional)", "Imagem (opcional)", "Imagen (opcional)";
    event_image_choose: "Choose image...", "Escolher imagem...", "Elegir imagen...";
    event_image_remove: "Remove image", "Remover imagem", "Quitar imagen";
    event_image_hint: "PNG or JPEG. Large images are resized automatically.", "PNG ou JPEG. Imagens grandes são redimensionadas automaticamente.", "PNG o JPEG. Las imágenes grandes se redimensionan automáticamente.";
    event_movable_badge: "Movable date (based on Easter)", "Data móvel (baseada na Páscoa)", "Fecha móvil (basada en la Pascua)";
    event_movable_desc: "This event follows Easter Sunday, so its date changes every year.", "Este evento segue o Domingo de Páscoa, então a data muda a cada ano.", "Este evento sigue el Domingo de Pascua, así que la fecha cambia cada año.";
    event_use_fixed_date: "Use a fixed date", "Usar uma data fixa", "Usar una fecha fija";
    save_event_new: "Save event", "Salvar evento", "Guardar evento";
    error_event_title_required: "Give the event a title.", "Dê um título ao evento.", "Ponle un título al evento.";
    delete_event_title: "Delete event?", "Excluir evento?", "¿Eliminar evento?";
    event_source_imported: "Imported", "Importado", "Importado";
    popup_open_calendar: "Open in calendar", "Abrir no calendário", "Abrir en el calendario";
    popup_calendar_badge: "Calendar event", "Evento do calendário", "Evento del calendario";
    calendars_title: "Calendars", "Calendários", "Calendarios";
    calendars_subtitle: "Activate ready-made calendars and import or export events from the internet or a file.", "Ative calendários prontos e importe ou exporte eventos da internet ou de um arquivo.", "Activa calendarios listos e importa o exporta eventos de internet o de un archivo.";
    events_title: "Events", "Eventos", "Eventos";
    events_subtitle: "Manage your own calendar events. Each one opens a popup every year at the scheduled time.", "Gerencie seus próprios eventos do calendário. Cada um abre um popup todo ano no horário programado.", "Gestiona tus propios eventos del calendario. Cada uno abre un popup cada año a la hora programada.";
    events_sort_label: "Order by date", "Ordenar por data", "Ordenar por fecha";
    events_sort_upcoming: "Upcoming (default)", "Próximos (padrão)", "Próximos (predeterminado)";
    events_sort_month_asc: "Ascending (Jan → Dec)", "Crescente (Jan → Dez)", "Ascendente (Ene → Dic)";
    section_builtin_calendars: "READY-MADE CALENDARS", "CALENDÁRIOS PRONTOS", "CALENDARIOS LISTOS";
    section_import_calendar: "IMPORT A CALENDAR", "IMPORTAR UM CALENDÁRIO", "IMPORTAR UN CALENDARIO";
    section_my_events: "MY EVENTS", "MEUS EVENTOS", "MIS EVENTOS";
    builtin_active: "Active", "Ativo", "Activo";
    builtin_activate: "Activate", "Ativar", "Activar";
    builtin_remove: "Remove", "Remover", "Quitar";
    builtin_western_name: "Western Calendar", "Calendário Ocidental", "Calendario Occidental";
    builtin_western_desc: "New Year, Valentine's Day, Easter, Halloween and Christmas, with illustrations.", "Ano Novo, Dia de São Valentim, Páscoa, Halloween e Natal, com ilustrações.", "Año Nuevo, Día de San Valentín, Pascua, Halloween y Navidad, con ilustraciones.";
    builtin_brazil_name: "Brazil Holidays", "Feriados do Brasil", "Días Festivos de Brasil";
    builtin_brazil_desc: "Brazilian national holidays and traditional dates, including Easter and Christmas.", "Feriados nacionais e datas tradicionais do Brasil, incluindo Páscoa e Natal.", "Feriados nacionales y fechas tradicionales de Brasil, incluida la Pascua y la Navidad.";
    import_url_label: "Calendar address (JSON or ICS)", "Endereço do calendário (JSON ou ICS)", "Dirección del calendario (JSON o ICS)";
    import_url_hint: "https://example.com/calendar.ics", "https://exemplo.com/calendario.ics", "https://ejemplo.com/calendario.ics";
    import_url_button: "Import from URL", "Importar da internet", "Importar desde URL";
    import_file_button: "Import file...", "Importar arquivo...", "Importar archivo...";
    export_events_button: "Export my events", "Exportar meus eventos", "Exportar mis eventos";
    import_fetching: "Downloading calendar...", "Baixando calendário...", "Descargando calendario...";
    import_url_empty: "Enter the address of a calendar to import.", "Digite o endereço de um calendário para importar.", "Ingresa la dirección de un calendario para importar.";
    import_url_invalid: "Enter a valid http:// or https:// address.", "Digite um endereço http:// ou https:// válido.", "Ingresa una dirección http:// o https:// válida.";
    import_fetch_failed: "Could not download the calendar. Check your connection and try again.", "Não foi possível baixar o calendário. Verifique a conexão e tente de novo.", "No se pudo descargar el calendario. Comprueba la conexión e inténtalo de nuevo.";
    import_fetch_too_large: "The calendar file is too large.", "O arquivo do calendário é grande demais.", "El archivo del calendario es demasiado grande.";
    import_fetch_empty: "The address returned an empty calendar.", "O endereço retornou um calendário vazio.", "La dirección devolvió un calendario vacío.";
    calendar_invalid: "The file does not contain valid calendar events.", "O arquivo não contém eventos de calendário válidos.", "El archivo no contiene eventos de calendario válidos.";
    calendar_too_many: "The calendar contains too many events.", "O calendário contém eventos demais.", "El calendario contiene demasiados eventos.";
    calendar_too_large: "The calendar file is too large.", "O arquivo do calendário é grande demais.", "El archivo del calendario es demasiado grande.";
    calendar_import_title: "Import calendar", "Importar calendário", "Importar calendario";
    calendar_import_subtitle: "Choose how the events from this calendar should enter your calendar.", "Escolha como os eventos deste calendário devem entrar no seu calendário.", "Elige cómo deben entrar los eventos de este calendario en tu calendario.";
    calendar_import_hint: "Imported events repeat every year on their month and day, at the scheduled time.", "Os eventos importados repetem todo ano no mês e dia deles, no horário programado.", "Los eventos importados se repiten cada año en su mes y día, a la hora programada.";
    calendar_replace_button: "Replace all events", "Substituir todos os eventos", "Reemplazar todos los eventos";
    no_events_yet: "You have no calendar events yet.", "Você ainda não tem eventos no calendário.", "Aún no tienes eventos en el calendario.";
    no_events_to_export: "You have no calendar events to export yet.", "Você ainda não tem eventos do calendário para exportar.", "Aún no tienes eventos del calendario para exportar.";
    calendar_export_dialog_title: "Export calendar events", "Exportar eventos do calendário", "Exportar eventos del calendario";
    calendar_import_dialog_title: "Import calendar", "Importar calendário", "Importar calendario";
    calendar_file_filter: "Calendar files (JSON, ICS)", "Arquivos de calendário (JSON, ICS)", "Archivos de calendario (JSON, ICS)";
    image_dialog_title: "Choose an image", "Escolher uma imagem", "Elegir una imagen";
    image_filter_name: "Images (PNG, JPEG)", "Imagens (PNG, JPEG)", "Imágenes (PNG, JPEG)";
    remove_pack_title: "Remove calendar?", "Remover calendário?", "¿Quitar calendario?";
    untitled_event: "Untitled event", "Evento sem título", "Evento sin título";
    import_too_many_events: "The file contains too many calendar events.", "O arquivo contém eventos de calendário demais.", "El archivo contiene demasiados eventos de calendario.";
    pack_newyear_title: "New Year", "Ano Novo", "Año Nuevo";
    pack_newyear_desc: "Happy New Year! A fresh year begins today.", "Feliz Ano Novo! Um novo ano começa hoje.", "¡Feliz Año Nuevo! Hoy comienza un año nuevo.";
    pack_valentine_title: "Valentine's Day", "Dia de São Valentim", "Día de San Valentín";
    pack_valentine_desc: "Happy Valentine's Day! Celebrate the people you love.", "Feliz Dia de São Valentim! Celebre quem você ama.", "¡Feliz Día de San Valentín! Celebra a quienes quieres.";
    pack_easter_title: "Easter Sunday", "Páscoa", "Domingo de Pascua";
    pack_easter_desc: "Happy Easter! Enjoy this special Sunday.", "Feliz Páscoa! Aproveite este domingo especial.", "¡Feliz Pascua! Disfruta de este domingo especial.";
    pack_halloween_title: "Halloween", "Halloween", "Halloween";
    pack_halloween_desc: "Happy Halloween! Trick or treat!", "Feliz Halloween! Doces ou travessuras!", "¡Feliz Halloween! ¡Truco o trato!";
    pack_christmas_title: "Christmas", "Natal", "Navidad";
    pack_christmas_desc: "Today is Christmas. Merry Christmas!", "Hoje é Natal. Feliz Natal!", "Hoy es Navidad. ¡Feliz Navidad!";
    pack_tiradentes_title: "Tiradentes' Day", "Dia de Tiradentes", "Día de Tiradentes";
    pack_tiradentes_desc: "National holiday in honor of Tiradentes, a symbol of Brazilian independence.", "Feriado nacional em homenagem a Tiradentes, símbolo da independência do Brasil.", "Feriado nacional en homenaje a Tiradentes, símbolo de la independencia de Brasil.";
    pack_independence_title: "Independence Day", "Dia da Independência", "Día de la Independencia";
    pack_independence_desc: "Brazil's Independence Day. Viva o Brasil!", "Dia da Independência do Brasil. Viva o Brasil!", "Día de la Independencia de Brasil. ¡Viva Brasil!";
    pack_aparecida_title: "Our Lady of Aparecida", "Nossa Senhora Aparecida", "Nuestra Señora de Aparecida";
    pack_aparecida_desc: "Patroness of Brazil — a national holiday.", "Padroeira do Brasil — feriado nacional.", "Patrona de Brasil — feriado nacional.";
    pack_finados_title: "All Souls' Day", "Finados", "Día de los Difuntos";
    pack_finados_desc: "A day to remember and honor those who have passed away.", "Dia para lembrar e homenagear quem já partiu.", "Día para recordar y honrar a quienes ya partieron.";
    pack_republic_title: "Republic Proclamation Day", "Proclamação da República", "Día de la Proclamación de la República";
    pack_republic_desc: "National holiday celebrating the proclamation of the Brazilian Republic.", "Feriado nacional que celebra a proclamação da República no Brasil.", "Feriado nacional que celebra la proclamación de la República en Brasil.";

    // ----- Free Games -----
    free_games_title: "Free Games", "Jogos Grátis", "Juegos Gratis";
    free_games_subtitle: "Free games, early access and key giveaways from Epic Games, Steam, GOG and other stores.", "Jogos grátis, acesso antecipado e sorteios de chaves da Epic Games, Steam, GOG e outras lojas.", "Juegos gratis, acceso anticipado y sorteos de claves de Epic Games, Steam, GOG y otras tiendas.";
    free_games_alerts_title: "Free game alerts", "Alertas de jogos grátis", "Alertas de juegos gratis";
    free_games_alerts_on: "Free game alerts enabled. Current offers were recorded and you will be alerted when a new one appears.", "Alertas de jogos grátis ativados. As ofertas atuais foram registradas e você será avisado quando uma nova aparecer.", "Alertas de juegos gratis activados. Las ofertas actuales quedaron registradas y te avisaremos cuando aparezca una nueva.";
    free_games_alerts_off: "Free game alerts disabled.", "Alertas de jogos grátis desativados.", "Alertas de juegos gratis desactivados.";
    free_games_sources_note: "Sources: GamerPower, the official Epic Games Store feed and Lenovo Game Key Drops. Claiming may require a free account on the store.", "Fontes: GamerPower, o feed oficial da Epic Games Store e os Game Key Drops da Lenovo. Resgatar pode exigir uma conta gratuita na loja.", "Fuentes: GamerPower, el feed oficial de Epic Games Store y los Game Key Drops de Lenovo. Canjear puede requerir una cuenta gratuita en la tienda.";
    free_games_refresh: "Refresh", "Atualizar", "Actualizar";
    free_games_refreshing: "Checking...", "Verificando...", "Comprobando...";
    free_games_last_checked: "Last checked", "Última verificação", "Última comprobación";
    free_games_never_checked: "Not checked yet", "Ainda não verificado", "Aún no comprobado";
    free_games_fetch_failed: "Could not check for free games right now. The app will try again automatically.", "Não foi possível verificar os jogos grátis agora. O app vai tentar de novo automaticamente.", "No se pudieron comprobar los juegos gratis ahora. La app lo intentará de nuevo automáticamente.";
    free_games_active_section: "ACTIVE OFFERS", "OFERTAS ATIVAS", "OFERTAS ACTIVAS";
    free_games_upcoming_section: "UPCOMING", "EM BREVE", "PRÓXIMAMENTE";
    free_games_empty_title: "No free offers right now", "Nenhuma oferta grátis no momento", "No hay ofertas gratis ahora";
    free_games_empty_body: "When a store gives away a game, early access or key, it will show up here. You can also click Refresh to check again.", "Quando uma loja liberar um jogo, acesso antecipado ou chave, ele aparece aqui. Você também pode clicar em Atualizar para verificar de novo.", "Cuando una tienda regale un juego, acceso anticipado o clave, aparecerá aquí. También puedes hacer clic en Actualizar para comprobar de nuevo.";
    free_games_loading: "Checking offers...", "Verificando ofertas...", "Comprobando ofertas...";
    free_games_load_hint: "The first check may take a few seconds.", "A primeira verificação pode levar alguns segundos.", "La primera comprobación puede tardar unos segundos.";
    free_games_open_offer: "Redeem", "Resgatar", "Canjear";
    free_games_free_label: "FREE", "GRÁTIS", "GRATIS";
    free_games_ends_label: "Ends", "Termina", "Termina";
    free_games_starts_label: "Starts", "Começa", "Empieza";
    free_games_no_end: "No end date", "Sem data de término", "Sin fecha de fin";
    free_games_kind_game: "Game", "Jogo", "Juego";
    free_games_kind_early_access: "Early Access", "Acesso Antecipado", "Acceso Anticipado";
    free_games_kind_key: "Key giveaway", "Sorteio de chave", "Sorteo de clave";
    free_games_coming_soon: "Coming soon", "Em breve", "Próximamente";
    free_games_online_title: "Online feature", "Recurso online", "Función en línea";
    free_games_online_body: "Free Games works online: it needs an internet connection to check the GamerPower, Epic Games Store and Lenovo Game Key Drops feeds and to load game images. While Memori is running, offers are checked automatically at the interval set in Settings, and new offers that match your platform and store filters appear here and can trigger notifications.", "Jogos Grátis funciona online: precisa de conexão com a internet para consultar as fontes do GamerPower, da Epic Games Store e dos Game Key Drops da Lenovo e carregar as imagens dos jogos. Enquanto o Memori estiver rodando, as ofertas são verificadas automaticamente no intervalo definido nas Configurações, e as novas ofertas que correspondem aos filtros de plataforma e loja aparecem aqui e podem gerar notificações.", "Juegos Gratis funciona en línea: necesita conexión a internet para consultar las fuentes de GamerPower, Epic Games Store y los Game Key Drops de Lenovo y cargar las imágenes de los juegos. Mientras Memori está abierto, las ofertas se comprueban automáticamente en el intervalo definido en Configuración, y las nuevas ofertas que coinciden con tus filtros de plataforma y tienda aparecen aquí y pueden generar notificaciones.";
    free_games_no_match_title: "No offers match your filters", "Nenhuma oferta corresponde aos seus filtros", "Ninguna oferta coincide con tus filtros";
    free_games_no_match_body: "Change the platform or store filters in Settings to see more offers.", "Altere os filtros de plataforma ou loja nas Configurações para ver mais ofertas.", "Cambia los filtros de plataforma o tienda en Configuración para ver más ofertas.";
    free_games_filters_active: "Filters active", "Filtros ativos", "Filtros activos";
    free_games_check_interval_title: "Check interval", "Intervalo de verificação", "Intervalo de comprobación";
    free_games_check_interval_desc: "How often the app checks for new offers while running (5 to 1440 minutes).", "Com que frequência o app verifica novas ofertas enquanto está rodando (5 a 1440 minutos).", "Con qué frecuencia la app comprueba nuevas ofertas mientras está abierta (5 a 1440 minutos).";
    free_games_interval_unit: "minutes", "minutos", "minutos";
    free_games_platform_title: "Platform", "Plataforma", "Plataforma";
    free_games_platform_desc: "Show and alert only offers for the selected platform.", "Exiba e alerte apenas ofertas para a plataforma selecionada.", "Muestra y avisa solo las ofertas de la plataforma seleccionada.";
    platform_all: "All", "Todas", "Todas";
    platform_pc: "PC", "PC", "PC";
    platform_console: "Console", "Console", "Consola";
    platform_mobile: "Mobile", "Celular", "Móvil";
    free_games_stores_title: "Stores", "Lojas", "Tiendas";
    free_games_stores_desc: "Choose which stores to include. Unchecked stores are hidden from the list and do not trigger alerts.", "Escolha quais lojas incluir. Lojas desmarcadas ficam ocultas na lista e não geram alertas.", "Elige qué tiendas incluir. Las tiendas desmarcadas se ocultan de la lista y no generan avisos.";

    // ----- Diálogos de arquivo -----
    fd_title_select_directory: "Select folder", "Selecionar pasta", "Seleccionar carpeta";
    fd_title_select_file: "Open backup", "Abrir backup", "Abrir copia de seguridad";
    fd_title_select_multiple: "Select files", "Selecionar arquivos", "Seleccionar archivos";
    fd_title_save_file: "Save backup", "Salvar backup", "Guardar copia de seguridad";
    fd_cancel: "Cancel", "Cancelar", "Cancelar";
    fd_overwrite: "Overwrite", "Substituir", "Sobrescribir";
    fd_reload: "Reload", "Atualizar", "Actualizar";
    fd_working_directory: "Go to working directory", "Ir para a pasta de trabalho", "Ir a la carpeta de trabajo";
    fd_select_all: "Select all", "Selecionar tudo", "Seleccionar todo";
    fd_show_hidden: "Show hidden", "Mostrar ocultos", "Mostrar ocultos";
    fd_show_system_files: "Show system files", "Mostrar arquivos do sistema", "Mostrar archivos del sistema";
    fd_heading_pinned: "Pinned", "Fixados", "Fijados";
    fd_heading_places: "Places", "Locais", "Lugares";
    fd_heading_devices: "Devices", "Unidades", "Unidades";
    fd_heading_removable_devices: "Removable devices", "Dispositivos removíveis", "Dispositivos extraíbles";
    fd_home_dir: "Home", "Início", "Inicio";
    fd_desktop_dir: "Desktop", "Área de Trabalho", "Escritorio";
    fd_documents_dir: "Documents", "Documentos", "Documentos";
    fd_downloads_dir: "Downloads", "Downloads", "Descargas";
    fd_audio_dir: "Music", "Músicas", "Música";
    fd_pictures_dir: "Pictures", "Imagens", "Imágenes";
    fd_videos_dir: "Videos", "Vídeos", "Vídeos";
    fd_pin_folder: "Pin", "Fixar", "Fijar";
    fd_unpin_folder: "Unpin", "Desafixar", "Desfijar";
    fd_rename_pinned_folder: "Rename", "Renomear", "Renombrar";
    fd_selected_directory: "Selected folder:", "Pasta selecionada:", "Carpeta seleccionada:";
    fd_selected_file: "Selected file:", "Arquivo selecionado:", "Archivo seleccionado:";
    fd_selected_items: "Selected items:", "Itens selecionados:", "Elementos seleccionados:";
    fd_file_name: "File name:", "Nome do arquivo:", "Nombre del archivo:";
    fd_file_filter_all_files: "All files", "Todos os arquivos", "Todos los archivos";
    fd_save_extension_any: "Any", "Qualquer", "Cualquiera";
    fd_open_button: "Open", "Abrir", "Abrir";
    fd_save_button: "Save", "Salvar", "Guardar";
    fd_cancel_button: "Cancel", "Cancelar", "Cancelar";
    fd_overwrite_file_modal_text: "already exists. Do you want to overwrite it?", "já existe. Deseja substituí-lo?", "ya existe. ¿Quieres sobrescribirlo?";
    fd_err_empty_folder_name: "Folder name cannot be empty", "O nome da pasta não pode ficar vazio", "El nombre de la carpeta no puede estar vacío";
    fd_err_empty_file_name: "File name cannot be empty", "O nome do arquivo não pode ficar vazio", "El nombre del archivo no puede estar vacío";
    fd_err_directory_exists: "A folder with that name already exists", "Já existe uma pasta com esse nome", "Ya existe una carpeta con ese nombre";
    fd_err_file_exists: "A file with that name already exists", "Já existe um arquivo com esse nome", "Ya existe un archivo con ese nombre";
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, TimeZone};

    fn dt(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    #[test]
    fn language_defaults_to_english_and_serializes() {
        assert_eq!(Language::default(), Language::En);
        let json = serde_json::to_string(&Language::PtBr).unwrap();
        assert_eq!(json, "\"pt_br\"");
        let back: Language = serde_json::from_str("\"es\"").unwrap();
        assert_eq!(back, Language::Es);
    }

    #[test]
    fn date_format_is_localized() {
        let local = NaiveDate::from_ymd_opt(2026, 12, 17)
            .unwrap()
            .and_hms_opt(14, 30, 0)
            .unwrap();
        assert_eq!(
            Language::En.tr().format_naive_full(local),
            "Dec 17, 2026 at 2:30 PM"
        );
        assert_eq!(
            Language::PtBr.tr().format_naive_full(local),
            "17/12/2026 às 14:30"
        );
        assert_eq!(
            Language::Es.tr().format_naive_full(local),
            "17/12/2026 a las 14:30"
        );
        let midnight = NaiveDate::from_ymd_opt(2026, 1, 5)
            .unwrap()
            .and_hms_opt(0, 5, 0)
            .unwrap();
        assert_eq!(
            Language::En.tr().format_naive_full(midnight),
            "Jan 5, 2026 at 12:05 AM"
        );
    }

    #[test]
    fn date_and_time_formats_follow_settings() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        let local = date.and_hms_opt(14, 30, 0).unwrap();
        let en = Language::En.tr();
        let pt = Language::PtBr.tr();

        assert_eq!(
            en.format_date_short_with(date, DateFormat::Mdy),
            "12/17/2026"
        );
        assert_eq!(
            en.format_date_short_with(date, DateFormat::Dmy),
            "17/12/2026"
        );
        assert_eq!(
            pt.format_date_short_with(date, DateFormat::Ymd),
            "2026-12-17"
        );
        assert_eq!(
            en.format_date_short_with(date, DateFormat::Auto),
            "Dec 17, 2026"
        );
        assert_eq!(
            pt.format_date_short_with(date, DateFormat::Auto),
            "17/12/2026"
        );
        assert_eq!(
            en.format_naive_full_with(local, DateFormat::Dmy, TimeFormat::TwentyFourHour),
            "17/12/2026 at 14:30"
        );
        assert_eq!(
            pt.format_naive_full_with(local, DateFormat::Mdy, TimeFormat::TwelveHour),
            "12/17/2026 às 2:30 PM"
        );
        assert_eq!(
            en.format_time_with(0, 5, TimeFormat::TwelveHour),
            "12:05 AM"
        );
        assert_eq!(
            en.format_time_with(13, 5, TimeFormat::TwentyFourHour),
            "13:05"
        );
        assert_eq!(
            en.format_date_long_with(date, DateFormat::Ymd),
            "Thursday, 2026-12-17"
        );
        assert_eq!(
            pt.format_date_long_with(date, DateFormat::Auto),
            "quinta-feira, 17 de dezembro de 2026"
        );
    }

    #[test]
    fn free_game_notification_text_keeps_gifts_in_category() {
        let en = Language::En.tr();
        assert_eq!(
            en.free_game_alert_title("Dungeon Clawler"),
            "Dungeon Clawler"
        );
        assert_eq!(en.free_game_category_title(), "🎁  FREE GAME  🎁");
        assert_eq!(
            en.free_game_details_line("Epic Games", None, Some("Dec 23, 2026 at 1:00 PM")),
            "Epic Games · Ends Dec 23, 2026 at 1:00 PM"
        );
        assert_eq!(
            en.free_game_details_line("Epic Games", None, Some("Dec 23, 2026")),
            "Epic Games · Ends Dec 23, 2026"
        );
    }

    #[test]
    fn free_games_interval_strings_are_dynamic() {
        assert_eq!(
            Language::En.tr().free_games_auto_note_for(30),
            "Offers are checked automatically every 30 minutes while the app is running, including in the background."
        );
        assert!(Language::PtBr
            .tr()
            .free_games_alerts_desc_for(60)
            .contains("a cada 60 minutos"));
        assert!(Language::Es
            .tr()
            .free_games_auto_note_for(5)
            .contains("cada 5 minutos"));
    }

    #[test]
    fn humanized_text_in_all_languages() {
        let a = dt(2026, 1, 15, 10, 0);
        assert_eq!(
            Language::En.tr().humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 months and 12 days"
        );
        assert_eq!(
            Language::PtBr.tr().humanize_span(a, dt(2026, 6, 27, 10, 0)),
            "5 meses e 12 dias"
        );
        assert_eq!(
            Language::Es.tr().humanize_span(a, dt(2026, 1, 18, 14, 0)),
            "3 días y 4 horas"
        );
        assert_eq!(
            Language::En.tr().humanize_span(a, dt(2026, 1, 15, 10, 0)),
            "less than 1 minute"
        );
        assert_eq!(
            Language::En.tr().humanize_minutes(90),
            "1 hour and 30 minutes"
        );
        assert_eq!(
            Language::Es.tr().humanize_minutes(90),
            "1 hora y 30 minutos"
        );
        assert_eq!(
            Language::En.tr().interval_phrase(6, IntervalUnit::Months),
            "every 6 months"
        );
        assert_eq!(
            Language::PtBr.tr().interval_phrase(1, IntervalUnit::Days),
            "a cada 1 dia"
        );
        assert_eq!(
            Language::Es.tr().interval_phrase(2, IntervalUnit::Years),
            "cada 2 años"
        );
    }
}
