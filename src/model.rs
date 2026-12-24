// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - modelo de dados dos lembretes recorrentes.

use chrono::{DateTime, Datelike, Duration, Local, Months, NaiveDate, Timelike, Utc};
use serde::{Deserialize, Deserializer, Serialize};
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
    /// Aviso único: dispara uma vez e é concluído ao ser marcado como feito.
    #[serde(default)]
    pub one_time: bool,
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
            one_time: false,
            notified: 0,
            next_notification_at: None,
            created_at: now,
        }
    }

    pub fn with_one_time(mut self, one_time: bool) -> Self {
        self.one_time = one_time;
        if one_time {
            self.repeat_every_minutes = 0;
            self.repeat_max = 0;
        }
        self
    }

    /// Aviso único já concluído pelo botão "Conferido".
    pub fn is_completed(&self) -> bool {
        self.one_time && !self.active && self.notified > 0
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
        if self.is_completed() {
            return 1.0;
        }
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
        if self.one_time {
            1
        } else if self.repeat_every_minutes > 0 {
            1 + self.repeat_max
        } else {
            1
        }
    }

    /// Resumo curto do plano de avisos, para exibição.
    pub fn repeat_phrase(&self, tr: &Tr) -> Option<String> {
        if self.one_time || self.repeat_every_minutes == 0 || self.repeat_max == 0 {
            return None;
        }
        Some(tr.repeat_phrase(
            self.repeat_max,
            &tr.humanize_minutes(self.repeat_every_minutes),
        ))
    }

    /// Reinicia o ciclo: a contagem recomeça a partir de `now`.
    /// Em um lembrete único, marca o aviso como concluído.
    pub fn check(&mut self, now: DateTime<Utc>) {
        if self.one_time {
            self.complete();
            return;
        }
        self.anchor = now;
        self.notified = 0;
        self.next_notification_at = None;
    }

    fn complete(&mut self) {
        self.active = false;
        self.notified = self.notified.max(1);
        self.next_notification_at = None;
    }

    /// Descrição do tempo restante (ou atraso) em relação a `now`.
    pub fn countdown_label(&self, now: DateTime<Utc>, tr: &Tr) -> String {
        if self.is_completed() {
            return tr.status_completed.to_string();
        }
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
        if self.is_completed() {
            return tr.status_completed.to_string();
        }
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
        if !self.active || self.is_completed() {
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

/// Regra de data de um evento anual do calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CalendarRule {
    /// Data fixa no ano (ex.: 25 de dezembro).
    Annual { month: u32, day: u32 },
    /// Data móvel calculada a partir do Domingo de Páscoa.
    Easter {
        #[serde(default)]
        offset_days: i32,
    },
}

impl Default for CalendarRule {
    fn default() -> Self {
        Self::Annual { month: 1, day: 1 }
    }
}

/// Quantidade de dias do mês (1-12) em um determinado ano.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (next_year, next_month) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    let first_next = NaiveDate::from_ymd_opt(next_year, next_month, 1);
    let first_this = NaiveDate::from_ymd_opt(year, month.clamp(1, 12), 1);
    match (first_this, first_next) {
        (Some(a), Some(b)) => (b - a).num_days().max(28) as u32,
        _ => 31,
    }
}

/// Domingo de Páscoa (calendário gregoriano) pelo algoritmo de Meeus/Jones/Butcher.
pub fn easter_date(year: i32) -> Option<NaiveDate> {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = ((h + l - 7 * m + 114) % 31) + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}

/// Um evento anual do calendário (separado dos lembretes recorrentes).
///
/// Dispara um popup uma vez por ano, na data e no horário programados.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: Uuid,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub rule: CalendarRule,
    #[serde(default)]
    pub hour: u32,
    #[serde(default)]
    pub minute: u32,
    /// Imagem opcional como data URL (base64).
    #[serde(default)]
    pub image: Option<String>,
    /// Som específico deste evento (opcional). Quando ausente, usa o som
    /// padrão de eventos do calendário definido nas configurações.
    #[serde(default)]
    pub sound: Option<NotificationSound>,
    /// Arquivo de áudio próprio opcional para este evento.
    #[serde(default)]
    pub sound_custom: Option<String>,
    /// Áudio próprio embutido como data URL apenas em exportações/importações.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound_custom_data: Option<String>,
    /// Ano em que o popup já foi exibido por último.
    #[serde(default)]
    pub last_fired_year: Option<i32>,
    /// Calendário de origem (ex.: `western`, `brazil`, `import`).
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default = "default_created_at")]
    pub created_at: DateTime<Utc>,
}

impl CalendarEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn new_annual(
        title: impl Into<String>,
        description: impl Into<String>,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        let month = month.clamp(1, 12);
        let max_day = days_in_month(2024, month);
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Annual {
                month,
                day: day.clamp(1, max_day),
            },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            source,
            created_at: now,
        }
    }

    pub fn with_easter(
        title: impl Into<String>,
        description: impl Into<String>,
        offset_days: i32,
        hour: u32,
        minute: u32,
        image: Option<String>,
        source: Option<String>,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            title: title.into().trim().to_string(),
            description: description.into().trim().to_string(),
            rule: CalendarRule::Easter { offset_days },
            hour: hour.min(23),
            minute: minute.min(59),
            image,
            sound: None,
            sound_custom: None,
            sound_custom_data: None,
            last_fired_year: None,
            source,
            created_at: now,
        }
    }

    /// Data do evento em um determinado ano (se a regra for válida).
    pub fn date_in_year(&self, year: i32) -> Option<NaiveDate> {
        match self.rule {
            CalendarRule::Annual { month, day } => {
                if !(1..=12).contains(&month) {
                    return None;
                }
                let max_day = days_in_month(year, month);
                NaiveDate::from_ymd_opt(year, month, day.clamp(1, max_day))
            }
            CalendarRule::Easter { offset_days } => {
                let easter = easter_date(year)?;
                easter.checked_add_signed(Duration::days(i64::from(offset_days)))
            }
        }
    }

    /// O evento acontece nessa data?
    pub fn occurs_on(&self, date: NaiveDate) -> bool {
        self.date_in_year(date.year()) == Some(date)
    }

    /// Próxima ocorrência a partir de `from` (inclusive).
    pub fn next_occurrence(&self, from: NaiveDate) -> Option<NaiveDate> {
        for offset in 0..=8 {
            let year = from.year() + offset;
            if let Some(date) = self.date_in_year(year) {
                if date >= from {
                    return Some(date);
                }
            }
        }
        None
    }

    /// Se o evento acontece hoje e o horário já passou, marca o ano como já
    /// exibido (evita um popup imediato ao criar um evento para hoje mais cedo).
    pub fn suppress_if_passed_today(&mut self, now: DateTime<Local>) {
        let today = now.date_naive();
        if self.occurs_on(today) && (self.hour, self.minute) <= (now.hour(), now.minute()) {
            self.last_fired_year = Some(today.year());
        }
    }

    /// Verifica se é hora de exibir o popup anual. Se for, marca o ano atual.
    pub fn take_due(&mut self, now: DateTime<Local>) -> bool {
        let today = now.date_naive();
        if self.last_fired_year == Some(today.year()) {
            return false;
        }
        if !self.occurs_on(today) {
            return false;
        }
        if (self.hour, self.minute) > (now.hour(), now.minute()) {
            return false;
        }
        self.last_fired_year = Some(today.year());
        true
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

/// Ordem de exibição das datas (Auto segue o idioma da interface).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DateFormat {
    #[default]
    Auto,
    Mdy,
    Dmy,
    Ymd,
}

impl DateFormat {
    pub const ALL: [DateFormat; 4] = [
        DateFormat::Auto,
        DateFormat::Mdy,
        DateFormat::Dmy,
        DateFormat::Ymd,
    ];
}

/// Formato de horário (Auto usa 12h em inglês e 24h em português/espanhol).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TimeFormat {
    #[default]
    Auto,
    TwelveHour,
    TwentyFourHour,
}

impl TimeFormat {
    pub const ALL: [TimeFormat; 3] = [
        TimeFormat::Auto,
        TimeFormat::TwelveHour,
        TimeFormat::TwentyFourHour,
    ];
}

/// Filtro de plataforma para ofertas de jogos grátis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PlatformFilter {
    #[default]
    All,
    Pc,
    Console,
    Mobile,
}

impl PlatformFilter {
    pub const ALL: [PlatformFilter; 4] = [
        PlatformFilter::All,
        PlatformFilter::Pc,
        PlatformFilter::Console,
        PlatformFilter::Mobile,
    ];
}

pub const DEFAULT_FREE_GAMES_INTERVAL_MINUTES: u32 = 15;

fn default_free_games_interval() -> u32 {
    DEFAULT_FREE_GAMES_INTERVAL_MINUTES
}

/// Configurações do recurso "Free Games" (alertas de jogos grátis).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreeGamesSettings {
    /// O usuário ativou os alertas de jogos grátis.
    #[serde(default)]
    pub enabled: bool,
    /// A primeira verificação já registrou as ofertas existentes sem alertar.
    #[serde(default)]
    pub initialized: bool,
    /// Ofertas já vistas (ids no formato `gamerpower:123` / `epic:abc`).
    #[serde(default)]
    pub seen: Vec<String>,
    /// Intervalo entre verificações automáticas, em minutos.
    #[serde(default = "default_free_games_interval")]
    pub check_interval_minutes: u32,
    /// Plataforma exibida/alertada: todas, PC, console ou celular.
    #[serde(default)]
    pub platform: PlatformFilter,
    /// Lojas ocultadas pelo usuário (vazio = todas as lojas).
    #[serde(default)]
    pub excluded_stores: Vec<String>,
}

impl Default for FreeGamesSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            initialized: false,
            seen: Vec::new(),
            check_interval_minutes: DEFAULT_FREE_GAMES_INTERVAL_MINUTES,
            platform: PlatformFilter::All,
            excluded_stores: Vec::new(),
        }
    }
}

/// Tipo de notificação registrada no histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationKind {
    Reminder,
    Calendar,
    FreeGame,
}

impl NotificationKind {
    pub const ALL: [NotificationKind; 3] = [
        NotificationKind::Reminder,
        NotificationKind::Calendar,
        NotificationKind::FreeGame,
    ];
}

/// Onde as notificações locais são entregues ao usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotificationDelivery {
    /// Notificação do sistema (Windows) e popup dentro do app.
    #[default]
    Both,
    /// Apenas notificação do sistema (Windows).
    System,
    /// Apenas popup dentro do app.
    App,
}

impl NotificationDelivery {
    pub const ALL: [NotificationDelivery; 3] = [
        NotificationDelivery::Both,
        NotificationDelivery::System,
        NotificationDelivery::App,
    ];

    pub fn includes_system(self) -> bool {
        matches!(
            self,
            NotificationDelivery::Both | NotificationDelivery::System
        )
    }

    pub fn includes_app(self) -> bool {
        matches!(self, NotificationDelivery::Both | NotificationDelivery::App)
    }
}

/// Registro de uma notificação que já foi exibida ao usuário.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationRecord {
    #[serde(default)]
    pub id: Uuid,
    pub kind: NotificationKind,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default = "default_created_at")]
    pub occurred_at: DateTime<Utc>,
    #[serde(default)]
    pub image_url: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
}

/// Limite de registros mantidos no histórico de notificações.
pub const MAX_NOTIFICATION_HISTORY: usize = 500;

/// Sons disponíveis para as notificações nativas e popups do app.
///
/// Cada tipo de notificação tem o próprio conjunto de áudios embutidos:
/// lembretes (4), eventos do calendário (4) e jogos grátis (5), além da opção
/// silenciosa. Os nomes antigos (`chime`, `bell`, `fanfare`) continuam sendo
/// aceitos na leitura para preservar configurações já salvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotificationSound {
    #[serde(alias = "chime")]
    #[default]
    Reminder1,
    Reminder2,
    Reminder3,
    Reminder4,
    #[serde(alias = "bell")]
    Calendar1,
    Calendar2,
    Calendar3,
    Calendar4,
    #[serde(alias = "fanfare")]
    FreeGame1,
    FreeGame2,
    FreeGame3,
    FreeGame4,
    FreeGame5,
    /// Sem som.
    Silent,
}

impl NotificationSound {
    pub const REMINDER_CLIPS: [NotificationSound; 4] = [
        NotificationSound::Reminder1,
        NotificationSound::Reminder2,
        NotificationSound::Reminder3,
        NotificationSound::Reminder4,
    ];

    pub const CALENDAR_CLIPS: [NotificationSound; 4] = [
        NotificationSound::Calendar1,
        NotificationSound::Calendar2,
        NotificationSound::Calendar3,
        NotificationSound::Calendar4,
    ];

    pub const FREE_GAME_CLIPS: [NotificationSound; 5] = [
        NotificationSound::FreeGame1,
        NotificationSound::FreeGame2,
        NotificationSound::FreeGame3,
        NotificationSound::FreeGame4,
        NotificationSound::FreeGame5,
    ];

    /// Áudios embutidos oferecidos para um tipo de notificação.
    pub fn clips(kind: NotificationKind) -> &'static [NotificationSound] {
        match kind {
            NotificationKind::Reminder => &Self::REMINDER_CLIPS,
            NotificationKind::Calendar => &Self::CALENDAR_CLIPS,
            NotificationKind::FreeGame => &Self::FREE_GAME_CLIPS,
        }
    }

    pub fn default_for(kind: NotificationKind) -> NotificationSound {
        match kind {
            NotificationKind::Reminder => NotificationSound::Reminder1,
            NotificationKind::Calendar => NotificationSound::Calendar1,
            NotificationKind::FreeGame => NotificationSound::FreeGame1,
        }
    }

    /// Indica se o áudio pertence ao conjunto do tipo informado (ou é silencioso).
    pub fn belongs_to(self, kind: NotificationKind) -> bool {
        match self {
            NotificationSound::Silent => true,
            NotificationSound::Reminder1
            | NotificationSound::Reminder2
            | NotificationSound::Reminder3
            | NotificationSound::Reminder4 => kind == NotificationKind::Reminder,
            NotificationSound::Calendar1
            | NotificationSound::Calendar2
            | NotificationSound::Calendar3
            | NotificationSound::Calendar4 => kind == NotificationKind::Calendar,
            NotificationSound::FreeGame1
            | NotificationSound::FreeGame2
            | NotificationSound::FreeGame3
            | NotificationSound::FreeGame4
            | NotificationSound::FreeGame5 => kind == NotificationKind::FreeGame,
        }
    }

    /// Ajusta um som antigo ou de outro tipo para o conjunto correto.
    pub fn normalized_for(self, kind: NotificationKind) -> NotificationSound {
        if self.belongs_to(kind) {
            self
        } else {
            Self::default_for(kind)
        }
    }
}

/// Sons escolhidos para cada tipo de notificação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationSounds {
    #[serde(
        default = "default_reminder_sound",
        deserialize_with = "deserialize_reminder_sound"
    )]
    pub reminder: NotificationSound,
    #[serde(
        default = "default_calendar_sound",
        deserialize_with = "deserialize_calendar_sound"
    )]
    pub calendar: NotificationSound,
    #[serde(
        default = "default_free_game_sound",
        deserialize_with = "deserialize_free_game_sound"
    )]
    pub free_game: NotificationSound,
    /// Arquivo de áudio próprio escolhido pelo usuário (substitui o som embutido).
    #[serde(default)]
    pub reminder_custom: Option<String>,
    #[serde(default)]
    pub calendar_custom: Option<String>,
    #[serde(default)]
    pub free_game_custom: Option<String>,
}

impl NotificationSounds {
    pub fn sound(&self, kind: NotificationKind) -> NotificationSound {
        let value = match kind {
            NotificationKind::Reminder => self.reminder,
            NotificationKind::Calendar => self.calendar,
            NotificationKind::FreeGame => self.free_game,
        };
        value.normalized_for(kind)
    }

    pub fn custom_path(&self, kind: NotificationKind) -> Option<&str> {
        match kind {
            NotificationKind::Reminder => self.reminder_custom.as_deref(),
            NotificationKind::Calendar => self.calendar_custom.as_deref(),
            NotificationKind::FreeGame => self.free_game_custom.as_deref(),
        }
    }

    pub fn slot_mut(
        &mut self,
        kind: NotificationKind,
    ) -> (&mut NotificationSound, &mut Option<String>) {
        match kind {
            NotificationKind::Reminder => (&mut self.reminder, &mut self.reminder_custom),
            NotificationKind::Calendar => (&mut self.calendar, &mut self.calendar_custom),
            NotificationKind::FreeGame => (&mut self.free_game, &mut self.free_game_custom),
        }
    }

    pub fn has_custom_file(&self, kind: NotificationKind) -> bool {
        self.custom_path(kind)
            .is_some_and(|path| !path.trim().is_empty())
    }

    /// Corrige escolhas antigas ou incompatíveis de acordo com o tipo.
    pub fn normalize(&mut self) {
        self.reminder = self.reminder.normalized_for(NotificationKind::Reminder);
        self.calendar = self.calendar.normalized_for(NotificationKind::Calendar);
        self.free_game = self.free_game.normalized_for(NotificationKind::FreeGame);
    }
}

fn deserialize_reminder_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::Reminder))
}

fn deserialize_calendar_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::Calendar))
}

fn deserialize_free_game_sound<'de, D>(deserializer: D) -> Result<NotificationSound, D::Error>
where
    D: Deserializer<'de>,
{
    let value = NotificationSound::deserialize(deserializer)?;
    Ok(value.normalized_for(NotificationKind::FreeGame))
}

fn default_reminder_sound() -> NotificationSound {
    NotificationSound::Reminder1
}

fn default_calendar_sound() -> NotificationSound {
    NotificationSound::Calendar1
}

fn default_free_game_sound() -> NotificationSound {
    NotificationSound::FreeGame1
}

impl Default for NotificationSounds {
    fn default() -> Self {
        Self {
            reminder: default_reminder_sound(),
            calendar: default_calendar_sound(),
            free_game: default_free_game_sound(),
            reminder_custom: None,
            calendar_custom: None,
            free_game_custom: None,
        }
    }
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
    /// Ordem de exibição das datas.
    #[serde(default)]
    pub date_format: DateFormat,
    /// Formato de exibição dos horários.
    #[serde(default)]
    pub time_format: TimeFormat,
    /// Canais de notificação remota (Telegram, Discord).
    #[serde(default)]
    pub remote: RemoteSettings,
    /// Se o calendário padrão já foi ativado automaticamente na primeira execução.
    #[serde(default)]
    pub calendar_seeded: bool,
    /// Alertas de jogos grátis.
    #[serde(default)]
    pub free_games: FreeGamesSettings,
    /// Sons das notificações (lembrete, calendário e jogo grátis).
    #[serde(default)]
    pub notification_sounds: NotificationSounds,
    /// Onde as notificações locais são entregues (padrão: sistema e app).
    #[serde(default)]
    pub notification_delivery: NotificationDelivery,
    /// Abrir/focar a janela do app quando uma notificação local chegar.
    #[serde(default)]
    pub show_window_on_notify: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            autostart: true,
            tray_hint_shown: false,
            language: Language::En,
            theme: ThemeMode::Dark,
            date_format: DateFormat::Auto,
            time_format: TimeFormat::Auto,
            remote: RemoteSettings::default(),
            calendar_seeded: false,
            free_games: FreeGamesSettings::default(),
            notification_sounds: NotificationSounds::default(),
            notification_delivery: NotificationDelivery::Both,
            show_window_on_notify: false,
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
    pub calendar_events: Vec<CalendarEvent>,
    #[serde(default)]
    pub notifications_history: Vec<NotificationRecord>,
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
            calendar_events: Vec::new(),
            notifications_history: Vec::new(),
            settings: Settings::default(),
        }
    }
}

/// Ordem de exibição da lista de eventos do calendário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventSort {
    /// Próxima ocorrência a partir de hoje (eventos que estão por vir primeiro).
    Upcoming,
    /// Ordem crescente no ano: janeiro → dezembro.
    MonthAscending,
}

impl Store {
    /// Ordena para exibição: vencidos primeiro (mais atrasados primeiro),
    /// depois os ativos por proximidade e, por fim, os pausados.
    pub fn sorted_reminders(&self, now: DateTime<Utc>) -> Vec<&Reminder> {
        let mut list: Vec<&Reminder> = self.reminders.iter().collect();
        list.sort_by_key(|r| {
            let bucket = if r.is_completed() {
                3
            } else if !r.active {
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
        self.reminders
            .iter()
            .filter(|r| !r.active && !r.is_completed())
            .count()
    }

    /// Eventos que acontecem na data informada, ordenados por horário.
    pub fn events_on(&self, date: NaiveDate) -> Vec<&CalendarEvent> {
        let mut list: Vec<&CalendarEvent> = self
            .calendar_events
            .iter()
            .filter(|e| e.occurs_on(date))
            .collect();
        list.sort_by_key(|e| (e.hour, e.minute, e.title.clone()));
        list
    }

    /// Ordena os eventos conforme o filtro escolhido na tela de eventos.
    pub fn sorted_events_by(&self, from: NaiveDate, sort: EventSort) -> Vec<&CalendarEvent> {
        let mut list: Vec<&CalendarEvent> = self.calendar_events.iter().collect();
        match sort {
            EventSort::Upcoming => list.sort_by_key(|e| {
                (
                    e.next_occurrence(from).unwrap_or(from),
                    e.hour,
                    e.minute,
                    e.title.clone(),
                )
            }),
            EventSort::MonthAscending => list.sort_by_key(|e| {
                let date = e.date_in_year(from.year()).unwrap_or(from);
                (date.month(), date.day(), e.hour, e.minute, e.title.clone())
            }),
        }
        list
    }

    /// Adiciona uma notificação ao histórico, mantendo apenas as mais recentes.
    pub fn record_notification(&mut self, record: NotificationRecord) {
        self.notifications_history.push(record);
        if self.notifications_history.len() > MAX_NOTIFICATION_HISTORY {
            let extra = self.notifications_history.len() - MAX_NOTIFICATION_HISTORY;
            self.notifications_history.drain(0..extra);
        }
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
            Filter::Paused => !r.active && !r.is_completed(),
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
    fn one_time_reminder_fires_once_and_completes() {
        let start = dt(2026, 1, 1, 0, 0);
        let mut r = Reminder::new("Passport", "", "", 1, IntervalUnit::Days, 10, 2, start)
            .with_one_time(true);
        assert_eq!(r.notifications_per_cycle(), 1);
        assert_eq!(r.repeat_every_minutes, 0);
        assert_eq!(r.repeat_max, 0);
        let due = r.next_due();
        assert_eq!(r.take_due_notification(due), Some(1));
        assert_eq!(r.take_due_notification(due + Duration::hours(1)), None);
        r.check(due);
        assert!(r.is_completed());
        assert!(!r.is_due(due + Duration::hours(2)));
        assert_eq!(r.take_due_notification(due + Duration::hours(3)), None);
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
        assert_eq!(settings.notification_delivery, NotificationDelivery::Both);
        assert!(!settings.show_window_on_notify);

        // Arquivo antigo, sem os campos novos, recebe os padrões.
        let old: Store = serde_json::from_str(r#"{"version":1,"reminders":[]}"#).unwrap();
        assert!(old.settings.autostart);
        assert!(old.settings.close_to_tray);
        assert_eq!(old.settings.language, Language::En);
        assert_eq!(old.settings.theme, ThemeMode::Dark);
        assert_eq!(
            old.settings.notification_delivery,
            NotificationDelivery::Both
        );
        assert!(!old.settings.show_window_on_notify);
    }

    #[test]
    fn notification_delivery_serializes_and_reports_channels() {
        let both = NotificationDelivery::default();
        assert!(both.includes_system());
        assert!(both.includes_app());
        assert!(!NotificationDelivery::System.includes_app());
        assert!(NotificationDelivery::System.includes_system());
        assert!(NotificationDelivery::App.includes_app());
        assert!(!NotificationDelivery::App.includes_system());

        let json = serde_json::to_string(&NotificationDelivery::App).unwrap();
        assert_eq!(json, "\"app\"");
        let back: NotificationDelivery = serde_json::from_str("\"system\"").unwrap();
        assert_eq!(back, NotificationDelivery::System);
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

    #[test]
    fn easter_dates_are_correct() {
        assert_eq!(easter_date(2025), NaiveDate::from_ymd_opt(2025, 4, 20));
        assert_eq!(easter_date(2026), NaiveDate::from_ymd_opt(2026, 4, 5));
        assert_eq!(easter_date(2027), NaiveDate::from_ymd_opt(2027, 3, 28));
        assert_eq!(easter_date(2024), NaiveDate::from_ymd_opt(2024, 3, 31));
    }

    #[test]
    fn calendar_event_annual_and_easter_occurrences() {
        let now = dt(2026, 1, 1, 0, 0);
        let christmas = CalendarEvent::new_annual(
            "Natal",
            "Feliz Natal!",
            12,
            25,
            9,
            30,
            None,
            Some("western".into()),
            now,
        );
        assert_eq!(
            christmas.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 12, 25)
        );
        assert!(christmas.occurs_on(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap()));
        assert!(!christmas.occurs_on(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()));
        assert_eq!(
            christmas.next_occurrence(NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()),
            NaiveDate::from_ymd_opt(2027, 12, 25)
        );

        let easter = CalendarEvent::with_easter("Páscoa", "", 0, 9, 0, None, None, now);
        assert_eq!(
            easter.date_in_year(2026),
            NaiveDate::from_ymd_opt(2026, 4, 5)
        );
        assert_eq!(
            easter.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 3, 28)
        );

        // 29 de fevereiro cai em 28/02 em anos não bissextos.
        let leap = CalendarEvent::new_annual("Bissexto", "", 2, 29, 0, 0, None, None, now);
        assert_eq!(
            leap.date_in_year(2027),
            NaiveDate::from_ymd_opt(2027, 2, 28)
        );
        assert_eq!(
            leap.date_in_year(2028),
            NaiveDate::from_ymd_opt(2028, 2, 29)
        );
    }

    #[test]
    fn calendar_event_fires_once_per_year_at_scheduled_time() {
        use chrono::TimeZone;
        let now = dt(2026, 1, 1, 0, 0);
        let mut event = CalendarEvent::new_annual("Natal", "", 12, 25, 9, 0, None, None, now);
        let before = Local.with_ymd_and_hms(2026, 12, 25, 8, 59, 0).unwrap();
        let at = Local.with_ymd_and_hms(2026, 12, 25, 9, 0, 0).unwrap();
        let next_year = Local.with_ymd_and_hms(2027, 12, 25, 9, 0, 0).unwrap();
        assert!(!event.take_due(before));
        assert!(event.take_due(at));
        assert!(!event.take_due(at));
        assert_eq!(event.last_fired_year, Some(2026));
        assert!(event.take_due(next_year));
        assert_eq!(event.last_fired_year, Some(2027));
    }

    #[test]
    fn store_roundtrip_with_calendar_events() {
        let mut store = Store::default();
        let mut event = CalendarEvent::new_annual(
            "Natal",
            "Feliz Natal!",
            12,
            25,
            9,
            0,
            None,
            Some("western".into()),
            dt(2026, 1, 1, 0, 0),
        );
        event.sound = Some(NotificationSound::Calendar1);
        event.sound_custom = Some("C:\\sounds\\natal.mp3".into());
        store.calendar_events.push(event);
        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.calendar_events.len(), 1);
        assert_eq!(back.calendar_events[0].title, "Natal");
        assert_eq!(
            back.calendar_events[0].rule,
            CalendarRule::Annual { month: 12, day: 25 }
        );
        assert_eq!(
            back.calendar_events[0].sound,
            Some(NotificationSound::Calendar1)
        );
        assert_eq!(
            back.calendar_events[0].sound_custom.as_deref(),
            Some("C:\\sounds\\natal.mp3")
        );

        // Arquivo antigo, sem calendário, carrega vazio.
        let old: Store =
            serde_json::from_str(r#"{"version":1,"reminders":[],"settings":{}}"#).unwrap();
        assert!(old.calendar_events.is_empty());
        assert!(!old.settings.calendar_seeded);
        assert!(old.notifications_history.is_empty());
        assert!(old.settings.notification_sounds.reminder_custom.is_none());
        assert!(old.settings.notification_sounds.calendar_custom.is_none());
        assert!(old.settings.notification_sounds.free_game_custom.is_none());
    }

    #[test]
    fn notification_sounds_have_distinct_category_clips_and_legacy_aliases() {
        assert_eq!(
            NotificationSound::clips(NotificationKind::Reminder).len(),
            4
        );
        assert_eq!(
            NotificationSound::clips(NotificationKind::Calendar).len(),
            4
        );
        assert_eq!(
            NotificationSound::clips(NotificationKind::FreeGame).len(),
            5
        );
        for sound in NotificationSound::REMINDER_CLIPS {
            assert!(sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::Calendar));
            assert!(!sound.belongs_to(NotificationKind::FreeGame));
        }
        for sound in NotificationSound::CALENDAR_CLIPS {
            assert!(sound.belongs_to(NotificationKind::Calendar));
            assert!(!sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::FreeGame));
        }
        for sound in NotificationSound::FREE_GAME_CLIPS {
            assert!(sound.belongs_to(NotificationKind::FreeGame));
            assert!(!sound.belongs_to(NotificationKind::Reminder));
            assert!(!sound.belongs_to(NotificationKind::Calendar));
        }

        // Configurações antigas (chime/bell/fanfare) migram para o primeiro áudio do tipo certo.
        let legacy: Settings = serde_json::from_str(
            r#"{"notification_sounds":{"reminder":"chime","calendar":"bell","free_game":"fanfare"}}"#,
        )
        .unwrap();
        assert_eq!(
            legacy.notification_sounds.reminder,
            NotificationSound::Reminder1
        );
        assert_eq!(
            legacy.notification_sounds.calendar,
            NotificationSound::Calendar1
        );
        assert_eq!(
            legacy.notification_sounds.free_game,
            NotificationSound::FreeGame1
        );

        // Valores de outro tipo são normalizados ao carregar.
        let mixed: NotificationSounds =
            serde_json::from_str(r#"{"reminder":"bell","calendar":"fanfare","free_game":"chime"}"#)
                .unwrap();
        assert_eq!(mixed.reminder, NotificationSound::Reminder1);
        assert_eq!(mixed.calendar, NotificationSound::Calendar1);
        assert_eq!(mixed.free_game, NotificationSound::FreeGame1);

        let custom: NotificationSounds = serde_json::from_str(
            r#"{"reminder":"reminder3","calendar":"calendar4","free_game":"free_game5"}"#,
        )
        .unwrap();
        assert_eq!(custom.reminder, NotificationSound::Reminder3);
        assert_eq!(custom.calendar, NotificationSound::Calendar4);
        assert_eq!(custom.free_game, NotificationSound::FreeGame5);
    }

    #[test]
    fn notification_history_caps_and_keeps_newest() {
        let base = dt(2026, 1, 1, 0, 0);
        let mut store = Store::default();
        let total = MAX_NOTIFICATION_HISTORY + 5;
        for index in 0..total {
            store.record_notification(NotificationRecord {
                id: Uuid::new_v4(),
                kind: NotificationKind::Reminder,
                title: format!("n-{index}"),
                body: String::new(),
                occurred_at: base + Duration::minutes(index as i64),
                image_url: None,
                link: None,
            });
        }
        assert_eq!(store.notifications_history.len(), MAX_NOTIFICATION_HISTORY);
        assert_eq!(store.notifications_history.first().unwrap().title, "n-5");
        assert_eq!(
            store.notifications_history.last().unwrap().title,
            format!("n-{}", total - 1)
        );

        let json = serde_json::to_string_pretty(&store).unwrap();
        let back: Store = serde_json::from_str(&json).unwrap();
        assert_eq!(back.notifications_history.len(), MAX_NOTIFICATION_HISTORY);
    }

    #[test]
    fn events_sort_upcoming_and_month_ascending() {
        let base = dt(2026, 1, 1, 0, 0);
        let mut store = Store::default();
        for (title, month, day) in [
            ("Marco", 3, 10),
            ("Janeiro", 1, 20),
            ("Natal", 12, 25),
            ("Junho", 6, 1),
        ] {
            store.calendar_events.push(CalendarEvent::new_annual(
                title, "", month, day, 9, 0, None, None, base,
            ));
        }
        let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        let upcoming: Vec<&str> = store
            .sorted_events_by(today, EventSort::Upcoming)
            .into_iter()
            .map(|event| event.title.as_str())
            .collect();
        assert_eq!(upcoming, ["Natal", "Janeiro", "Marco", "Junho"]);
        let ascending: Vec<&str> = store
            .sorted_events_by(today, EventSort::MonthAscending)
            .into_iter()
            .map(|event| event.title.as_str())
            .collect();
        assert_eq!(ascending, ["Janeiro", "Marco", "Junho", "Natal"]);
    }
}
