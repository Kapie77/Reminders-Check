// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - interface, lógica de execução e integração com o sistema.

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Duration as ChronoDuration, Local, NaiveDate, Utc};
use eframe::Frame;
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, Id, Key, Label, Layout, Margin, Order, Rect,
    RichText, ScrollArea, Sense, Shadow, Stroke, TextureHandle, Ui, Vec2, ViewportCommand,
};
use egui_file_dialog::{DialogState, FileDialog, FileDialogLabels};
use uuid::Uuid;

use crate::autostart;
use crate::calendar::{self, CalendarPack};
use crate::freegames::{self, FreeGame, FreeGameKind};
use crate::i18n::{Language, Tr};
use crate::model::{
    days_in_month, CalendarEvent, CalendarRule, DateFormat, EventSort, Filter, IntervalUnit,
    NotificationDelivery, NotificationKind, NotificationRecord, NotificationSound, PlatformFilter,
    Reminder, Store, TimeFormat,
};
use crate::notify::{ActionCallback, Notifier, NotifyAction};
use crate::remote::{self, Channel};
use crate::storage;
use crate::theme::{self, ThemeMode};
use crate::tray::{self, TrayCommand, TrayHandle};
use crate::widgets::{self, ButtonKind, NavTone};
use crate::{
    DISCORD_PNG, EPIC_GAMES_DARK_PNG, EPIC_GAMES_PNG, GITHUB_DARK_PNG, GITHUB_PNG, GOG_DARK_PNG,
    GOG_PNG, ICON_PNG, ITCH_IO_DARK_PNG, ITCH_IO_PNG, LOGO_PNG, SIGNAL_PNG, STEAM_PNG,
    TELEGRAM_PNG, WHATSAPP_PNG,
};

const ICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

const GAME_IMAGE_WORKERS: usize = 4;
const GAME_CARD_IMAGE_W: f32 = 168.0;
const GAME_CARD_IMAGE_H: f32 = 94.0;
const GAME_POPUP_IMAGE_H: f32 = 210.0;

// ---------------------------------------------------------------------------
// Tipos auxiliares da interface
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogMode {
    Export(storage::BackupScope),
    Import(storage::BackupScope),
    ExportCalendar,
    ImportCalendar,
    EventImage,
    EventSound,
    SoundFile(NotificationKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum View {
    Calendar,
    Events,
    Calendars,
    Reminders,
    FreeGames,
    History,
}

/// Filtro por tipo na tela de histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryKindFilter {
    All,
    Kind(NotificationKind),
}

impl HistoryKindFilter {
    const ALL: [HistoryKindFilter; 4] = [
        HistoryKindFilter::All,
        HistoryKindFilter::Kind(NotificationKind::Reminder),
        HistoryKindFilter::Kind(NotificationKind::Calendar),
        HistoryKindFilter::Kind(NotificationKind::FreeGame),
    ];

    fn label(self, tr: &Tr) -> &'static str {
        match self {
            HistoryKindFilter::All => tr.history_kind_all,
            HistoryKindFilter::Kind(kind) => tr.notification_kind_label(kind),
        }
    }
}

/// Filtro por data na tela de histórico.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryDateFilter {
    All,
    Today,
    Last7Days,
    Last30Days,
    ThisYear,
}

impl HistoryDateFilter {
    const ALL: [HistoryDateFilter; 5] = [
        HistoryDateFilter::All,
        HistoryDateFilter::Today,
        HistoryDateFilter::Last7Days,
        HistoryDateFilter::Last30Days,
        HistoryDateFilter::ThisYear,
    ];

    fn label(self, tr: &Tr) -> &'static str {
        match self {
            HistoryDateFilter::All => tr.history_date_all,
            HistoryDateFilter::Today => tr.history_date_today,
            HistoryDateFilter::Last7Days => tr.history_date_7d,
            HistoryDateFilter::Last30Days => tr.history_date_30d,
            HistoryDateFilter::ThisYear => tr.history_date_year,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    All,
    App,
    Calendar,
    Reminders,
    FreeGames,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorTarget {
    New,
    Existing(Uuid),
}

struct EventEditorState {
    target: EditorTarget,
    session: u64,
    title: String,
    description: String,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    easter_offset: Option<i32>,
    image: Option<String>,
    sound: Option<NotificationSound>,
    sound_custom: Option<String>,
    error: Option<String>,
    focus_title: bool,
}

impl EventEditorState {
    fn new(date: NaiveDate) -> Self {
        Self {
            target: EditorTarget::New,
            session: next_editor_session(),
            title: String::new(),
            description: String::new(),
            month: date.month(),
            day: date.day(),
            hour: 9,
            minute: 0,
            easter_offset: None,
            image: None,
            sound: None,
            sound_custom: None,
            error: None,
            focus_title: true,
        }
    }

    fn from_event(event: &CalendarEvent) -> Self {
        let today = Local::now().date_naive();
        let fallback_date = event.date_in_year(today.year()).unwrap_or(today);
        let (month, day, easter_offset) = match event.rule {
            CalendarRule::Annual { month, day } => (month, day, None),
            CalendarRule::Easter { offset_days } => (
                fallback_date.month(),
                fallback_date.day(),
                Some(offset_days),
            ),
        };
        Self {
            target: EditorTarget::Existing(event.id),
            session: next_editor_session(),
            title: event.title.clone(),
            description: event.description.clone(),
            month,
            day,
            hour: event.hour.min(23),
            minute: event.minute.min(59),
            easter_offset,
            image: event.image.clone(),
            sound: event.sound,
            sound_custom: event.sound_custom.clone(),
            error: None,
            focus_title: true,
        }
    }
}

#[derive(Default)]
struct ChannelIcons {
    telegram: Option<TextureHandle>,
    discord: Option<TextureHandle>,
    whatsapp: Option<TextureHandle>,
    signal: Option<TextureHandle>,
}

#[derive(Default)]
struct BrandIcons {
    github: Option<TextureHandle>,
    github_dark: Option<TextureHandle>,
    epic_games: Option<TextureHandle>,
    epic_games_dark: Option<TextureHandle>,
    steam: Option<TextureHandle>,
    gog: Option<TextureHandle>,
    gog_dark: Option<TextureHandle>,
    itch_io: Option<TextureHandle>,
    itch_io_dark: Option<TextureHandle>,
}

impl BrandIcons {
    fn github(&self) -> Option<&TextureHandle> {
        if theme::p().dark {
            self.github_dark.as_ref().or(self.github.as_ref())
        } else {
            self.github.as_ref()
        }
    }

    fn store(&self, store: &str) -> Option<&TextureHandle> {
        let lower = store.to_lowercase();
        let dark = theme::p().dark;
        if lower.contains("epic") {
            if dark {
                self.epic_games_dark.as_ref().or(self.epic_games.as_ref())
            } else {
                self.epic_games.as_ref()
            }
        } else if lower.contains("steam") {
            self.steam.as_ref()
        } else if lower.contains("gog") {
            if dark {
                self.gog_dark.as_ref().or(self.gog.as_ref())
            } else {
                self.gog.as_ref()
            }
        } else if lower.contains("itch") {
            if dark {
                self.itch_io_dark.as_ref().or(self.itch_io.as_ref())
            } else {
                self.itch_io.as_ref()
            }
        } else {
            None
        }
    }
}

struct PendingEventImport {
    name: Option<String>,
    events: Vec<CalendarEvent>,
}

enum CalendarFetchResult {
    Done(String),
    Failed(calendar::FetchError),
}

enum FreeGamesFetchResult {
    Done(Vec<FreeGame>),
    Failed,
}

enum GameImageResult {
    Done {
        id: String,
        url: String,
        image: egui::ColorImage,
    },
    Failed {
        id: String,
        url: String,
    },
}

static EDITOR_SESSION: AtomicU64 = AtomicU64::new(1);

fn next_editor_session() -> u64 {
    EDITOR_SESSION.fetch_add(1, Ordering::Relaxed)
}

struct EditorState {
    target: EditorTarget,
    session: u64,
    title: String,
    notes: String,
    link: String,
    interval_value: u32,
    interval_unit: IntervalUnit,
    one_time: bool,
    repeat_enabled: bool,
    repeat_every_minutes: u32,
    repeat_extra: u32,
    error: Option<String>,
    focus_title: bool,
}

impl EditorState {
    fn new(now: DateTime<Utc>) -> Self {
        let _ = now;
        Self {
            target: EditorTarget::New,
            session: next_editor_session(),
            title: String::new(),
            notes: String::new(),
            link: String::new(),
            interval_value: 6,
            interval_unit: IntervalUnit::Months,
            one_time: false,
            repeat_enabled: false,
            repeat_every_minutes: 15,
            repeat_extra: 3,
            error: None,
            focus_title: true,
        }
    }

    fn from_reminder(reminder: &Reminder) -> Self {
        let repeat_enabled = reminder.repeat_every_minutes > 0 && reminder.repeat_max > 0;
        Self {
            target: EditorTarget::Existing(reminder.id),
            session: next_editor_session(),
            title: reminder.title.clone(),
            notes: reminder.notes.clone(),
            link: reminder.link.clone(),
            interval_value: reminder.interval_value.max(1),
            interval_unit: reminder.interval_unit,
            one_time: reminder.one_time,
            repeat_enabled,
            repeat_every_minutes: if repeat_enabled {
                reminder.repeat_every_minutes.max(1)
            } else {
                15
            },
            repeat_extra: if repeat_enabled {
                reminder.repeat_max.max(1)
            } else {
                3
            },
            error: None,
            focus_title: true,
        }
    }
}

struct PendingImport {
    path: PathBuf,
    scope: storage::BackupScope,
    reminders: Vec<Reminder>,
    calendar_events: Vec<CalendarEvent>,
    reminder_sound: Option<String>,
    calendar_sound: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Success,
    Info,
    Error,
}

impl ToastKind {
    fn color(self) -> Color32 {
        match self {
            ToastKind::Success => theme::p().success,
            ToastKind::Info => theme::p().accent_hover,
            ToastKind::Error => theme::p().danger,
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            ToastKind::Success => "✔",
            ToastKind::Info => "ℹ",
            ToastKind::Error => "⚠",
        }
    }

    fn lifetime(self) -> Duration {
        match self {
            ToastKind::Success => Duration::from_millis(4500),
            ToastKind::Info => Duration::from_millis(5000),
            ToastKind::Error => Duration::from_millis(8000),
        }
    }
}

struct Toast {
    kind: ToastKind,
    message: String,
    created: Instant,
}

enum CardAction {
    Check(Uuid),
    Edit(Uuid),
    Delete(Uuid),
    Toggle(Uuid),
    OpenLink(String),
}

enum ImportChoice {
    Merge,
    Replace,
    Cancel,
}

#[derive(Clone)]
struct Fired {
    id: Uuid,
    title: String,
    body: String,
    notes: String,
    link: String,
    seq: u32,
}

/// Ação disparada por um cartão da lista de notificações pendentes.
enum PopupAction {
    CloseAll,
    DismissEvent(Uuid),
    OpenEvent(Uuid),
    DismissReminder { id: Uuid, seq: u32 },
    DoneReminder(Uuid),
    OpenReminder(Uuid),
    DismissGame(String),
    OpenGame(String),
    OpenLink(String),
}

enum RemoteEvent {
    Test {
        channel: Channel,
        result: Result<(), String>,
    },
    Delivery {
        channel: Channel,
        result: Result<(), String>,
    },
}

// ---------------------------------------------------------------------------
// Aplicativo
// ---------------------------------------------------------------------------

/// Transição visual exibida quando o ano do calendário muda.
#[derive(Debug, Clone, Copy)]
struct YearTransition {
    old_year: i32,
    direction: i32,
    started: Instant,
}

pub struct RemindersApp {
    store: Store,
    data_path: PathBuf,
    view: View,
    calendar_expanded: bool,
    reminders_expanded: bool,
    history_expanded: bool,
    history_kind: HistoryKindFilter,
    history_date: HistoryDateFilter,
    confirm_clear_history: bool,
    event_sort: EventSort,
    calendar_year: i32,
    last_year: i32,
    year_transition: Option<YearTransition>,
    calendar_month: u32,
    calendar_picker_open: bool,
    calendar_picker_year: i32,
    calendar_picker_transition: Option<YearTransition>,
    selected_date: NaiveDate,
    event_editor: Option<EventEditorState>,
    confirm_delete_event: Option<Uuid>,
    confirm_remove_pack: Option<String>,
    pending_event_import: Option<PendingEventImport>,
    event_popups: VecDeque<Uuid>,
    reminder_popups: VecDeque<Fired>,
    calendar_url: String,
    calendar_fetching: bool,
    calendar_tx: Sender<CalendarFetchResult>,
    calendar_rx: Receiver<CalendarFetchResult>,
    free_games_expanded: bool,
    free_games: Vec<FreeGame>,
    free_games_fetching: bool,
    free_games_error: bool,
    free_games_last_checked: Option<DateTime<Utc>>,
    free_games_last_attempt: Option<Instant>,
    free_games_manual: bool,
    free_games_tx: Sender<FreeGamesFetchResult>,
    free_games_rx: Receiver<FreeGamesFetchResult>,
    free_games_popups: VecDeque<FreeGame>,
    game_images: HashMap<String, (String, TextureHandle)>,
    history_images: HashMap<String, (String, TextureHandle)>,
    game_image_pending: HashMap<String, String>,
    game_image_failed: HashSet<String>,
    game_image_queue: VecDeque<(String, String)>,
    game_image_in_flight: usize,
    game_image_tx: Sender<GameImageResult>,
    game_image_rx: Receiver<GameImageResult>,
    builtin_packs: Vec<CalendarPack>,
    image_textures: HashMap<u64, TextureHandle>,
    channel_icons: ChannelIcons,
    brand_icons: BrandIcons,
    filter: Filter,
    search: String,
    editor: Option<EditorState>,
    confirm_delete: Option<Uuid>,
    pending_import: Option<PendingImport>,
    settings_open: bool,
    settings_tab: SettingsTab,
    toasts: Vec<Toast>,
    file_dialog: Option<FileDialog>,
    dialog_mode: Option<DialogMode>,
    now: DateTime<Utc>,
    autostart_enabled: bool,
    notifier: Notifier,
    tray: Option<TrayHandle>,
    action_tx: Sender<NotifyAction>,
    action_rx: Receiver<NotifyAction>,
    remote_tx: Sender<RemoteEvent>,
    remote_rx: Receiver<RemoteEvent>,
    remote_testing: [bool; 2],
    remote_status: [Option<Result<(), String>>; 2],
    remote_help: [bool; 2],
    allow_close: bool,
    start_hidden: bool,
    icon_texture: Option<TextureHandle>,
    badge_count: Option<usize>,
    window_title: Option<String>,
}

fn backup_scope_label(tr: &Tr, scope: storage::BackupScope) -> &'static str {
    match scope {
        storage::BackupScope::Everything => tr.backup_scope_everything,
        storage::BackupScope::Calendar => tr.backup_scope_calendar,
        storage::BackupScope::Reminders => tr.backup_scope_reminders,
    }
}

fn backup_scope_counts(
    tr: &Tr,
    scope: storage::BackupScope,
    reminders: usize,
    events: usize,
) -> String {
    match scope {
        storage::BackupScope::Everything => tr.counts_pair(reminders, events),
        storage::BackupScope::Calendar => tr.events_count(events),
        storage::BackupScope::Reminders => tr.reminders_count(reminders),
    }
}

/// Moldura de popup no mesmo estilo dos grupos da navegação lateral
/// (`Calendars`, `Reminders`, `Free games`, `History`).
fn sidebar_group_popup_frame(ui: &Ui) -> egui::Frame {
    let palette = theme::p();
    egui::Frame::menu(ui.style())
        .fill(palette.nav_bg)
        .corner_radius(theme::rounded(11))
        .stroke(Stroke::new(1.0, palette.border))
        .inner_margin(Margin::symmetric(6, 5))
}

/// Menu suspenso com os escopos de backup, aberto enquanto o ponteiro estiver
/// sobre o botão ou sobre o próprio menu.
fn backup_scope_menu(
    ui: &Ui,
    response: &egui::Response,
    tr: &Tr,
    align: egui::RectAlign,
    gap: f32,
    width: f32,
) -> Option<storage::BackupScope> {
    let ctx = response.ctx.clone();
    let popup_id = egui::Popup::default_response_id(response);
    let rect_key = popup_id.with("hover-rect");
    let pointer = ctx.pointer_hover_pos();
    let stored_rect = ctx.data(|d| d.get_temp::<Rect>(rect_key));
    let over_popup = match (pointer, stored_rect) {
        (Some(pos), Some(rect)) => rect.expand(gap + 4.0).contains(pos),
        _ => false,
    };
    let mut open = response.hovered() || over_popup;
    let mut chosen = None;
    let menu_frame = sidebar_group_popup_frame(ui);
    if let Some(inner) = egui::Popup::from_response(response)
        .id(popup_id)
        .align(align)
        .gap(gap)
        .open_bool(&mut open)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(menu_frame)
        .width(width)
        .show(|ui| {
            ui.set_min_width((width - 12.0).max(80.0));
            ui.spacing_mut().item_spacing.y = 2.0;
            let scopes = storage::BackupScope::ALL;
            for scope in scopes {
                if widgets::nav_sub_item(
                    ui,
                    backup_scope_label(tr, scope),
                    None,
                    false,
                    NavTone::Neutral,
                )
                .clicked()
                {
                    chosen = Some(scope);
                }
            }
        })
    {
        ctx.data_mut(|d| d.insert_temp(rect_key, inner.response.rect));
    } else {
        ctx.data_mut(|d| d.remove::<Rect>(rect_key));
    }
    if chosen.is_some() {
        ctx.data_mut(|d| d.remove::<Rect>(rect_key));
        egui::Popup::close_id(&ctx, popup_id);
    }
    chosen
}

impl RemindersApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        start_minimized: bool,
        initial_action: Option<NotifyAction>,
    ) -> Self {
        let ctx = &cc.egui_ctx;

        let data_path = storage::data_file();
        let storage::LoadOutcome { mut store, warning } = storage::load(&data_path);
        theme::setup(ctx, store.settings.theme);

        // Na primeira execução da versão com calendário, ativa o calendário ocidental.
        if !store.settings.calendar_seeded {
            store.settings.calendar_seeded = true;
            let packs = calendar::builtin_packs(store.settings.language);
            if let Some(western) = packs.iter().find(|p| p.id == calendar::WESTERN_PACK) {
                calendar::activate_pack(&mut store.calendar_events, western, Local::now());
            }
            let _ = storage::save(&data_path, &store);
        }

        // Garante o diretório de dados e grava o ícone usado pelas notificações do Windows.
        let ico_path = storage::asset_file("icon.ico");
        if let Some(parent) = ico_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&ico_path, ICON_ICO);

        // Iniciar com o sistema é o padrão: a cada execução, sincroniza o caminho
        // do executável no registro/atalho de inicialização automática.
        autostart::migrate_legacy();
        if store.settings.autostart {
            let _ = autostart::set_enabled(true);
        }
        let autostart_enabled = autostart::is_enabled();

        let notifier = Notifier::new(Some(ico_path));
        let tray = tray::setup(ctx, ICON_PNG, store.settings.language.tr());

        let (action_tx, action_rx) = channel::<NotifyAction>();
        if let Some(action) = initial_action {
            let _ = action_tx.send(action);
        }
        // Escuta comandos de ativação (instância única / botões das notificações).
        crate::instance::start_listener(action_tx.clone(), ctx.clone());

        let (remote_tx, remote_rx) = channel::<RemoteEvent>();
        let (calendar_tx, calendar_rx) = channel::<CalendarFetchResult>();
        let (free_games_tx, free_games_rx) = channel::<FreeGamesFetchResult>();
        let (game_image_tx, game_image_rx) = channel::<GameImageResult>();
        let icon_texture = load_icon_texture(ctx);
        let channel_icons = ChannelIcons {
            telegram: load_texture_from_bytes(ctx, "channel-telegram", TELEGRAM_PNG),
            discord: load_texture_from_bytes(ctx, "channel-discord", DISCORD_PNG),
            whatsapp: load_texture_from_bytes(ctx, "channel-whatsapp", WHATSAPP_PNG),
            signal: load_texture_from_bytes(ctx, "channel-signal", SIGNAL_PNG),
        };
        let brand_icons = BrandIcons {
            github: load_texture_from_bytes(ctx, "brand-github", GITHUB_PNG),
            github_dark: load_texture_from_bytes(ctx, "brand-github-dark", GITHUB_DARK_PNG),
            epic_games: load_texture_from_bytes(ctx, "brand-epic-games", EPIC_GAMES_PNG),
            epic_games_dark: load_texture_from_bytes(
                ctx,
                "brand-epic-games-dark",
                EPIC_GAMES_DARK_PNG,
            ),
            steam: load_texture_from_bytes(ctx, "brand-steam", STEAM_PNG),
            gog: load_texture_from_bytes(ctx, "brand-gog", GOG_PNG),
            gog_dark: load_texture_from_bytes(ctx, "brand-gog-dark", GOG_DARK_PNG),
            itch_io: load_texture_from_bytes(ctx, "brand-itch-io", ITCH_IO_PNG),
            itch_io_dark: load_texture_from_bytes(ctx, "brand-itch-io-dark", ITCH_IO_DARK_PNG),
        };
        let today = Local::now().date_naive();
        let builtin_packs = calendar::builtin_packs(store.settings.language);

        // Thread que "acorda" a lógica periodicamente, mesmo com a janela escondida.
        {
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("reminders-tick".to_string())
                .spawn(move || loop {
                    std::thread::sleep(Duration::from_secs(5));
                    ctx.request_repaint();
                })
                .ok();
        }

        let mut app = Self {
            store,
            data_path,
            view: View::Calendar,
            calendar_expanded: true,
            reminders_expanded: true,
            history_expanded: true,
            history_kind: HistoryKindFilter::All,
            history_date: HistoryDateFilter::All,
            confirm_clear_history: false,
            event_sort: EventSort::Upcoming,
            calendar_year: today.year(),
            last_year: today.year(),
            year_transition: None,
            calendar_month: today.month(),
            calendar_picker_open: false,
            calendar_picker_year: today.year(),
            calendar_picker_transition: None,
            selected_date: today,
            event_editor: None,
            confirm_delete_event: None,
            confirm_remove_pack: None,
            pending_event_import: None,
            event_popups: VecDeque::new(),
            reminder_popups: VecDeque::new(),
            calendar_url: String::new(),
            calendar_fetching: false,
            calendar_tx,
            calendar_rx,
            free_games_expanded: true,
            free_games: Vec::new(),
            free_games_fetching: false,
            free_games_error: false,
            free_games_last_checked: None,
            free_games_last_attempt: None,
            free_games_manual: false,
            free_games_tx,
            free_games_rx,
            free_games_popups: VecDeque::new(),
            game_images: HashMap::new(),
            history_images: HashMap::new(),
            game_image_pending: HashMap::new(),
            game_image_failed: HashSet::new(),
            game_image_queue: VecDeque::new(),
            game_image_in_flight: 0,
            game_image_tx,
            game_image_rx,
            builtin_packs,
            image_textures: HashMap::new(),
            channel_icons,
            brand_icons,
            filter: Filter::All,
            search: String::new(),
            editor: None,
            confirm_delete: None,
            pending_import: None,
            settings_open: false,
            settings_tab: SettingsTab::All,
            toasts: Vec::new(),
            file_dialog: None,
            dialog_mode: None,
            now: Utc::now(),
            autostart_enabled,
            notifier,
            tray,
            action_tx,
            action_rx,
            remote_tx,
            remote_rx,
            remote_testing: [false; 2],
            remote_status: [None, None],
            remote_help: [false; 2],
            allow_close: false,
            start_hidden: start_minimized,
            icon_texture,
            badge_count: None,
            window_title: None,
        };

        if let Some(warning) = warning {
            let tr = app.tr();
            let message = match warning {
                storage::LoadWarning::Corrupt { detail, backup } => {
                    let backup_text = backup
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| tr.local_backup.to_string());
                    tr.warning_corrupt(&detail, &backup_text)
                }
                storage::LoadWarning::ReadError(err) => tr.warning_read(&err),
            };
            app.toast(ToastKind::Error, message);
        }

        // Se o app foi aberto minimizado mas não há bandeja, mostra a janela normalmente.
        if app.start_hidden && app.tray.is_none() {
            app.start_hidden = false;
        }

        app
    }

    // ----- utilidades internas ------------------------------------------------

    fn tr(&self) -> &'static Tr {
        self.store.settings.language.tr()
    }

    fn rebuild_tray(&mut self, ctx: &Context) {
        let tr = self.tr();
        self.tray = None;
        self.tray = tray::setup(ctx, ICON_PNG, tr);
        self.badge_count = None;
        self.sync_notification_indicators(ctx);
    }

    fn toast(&mut self, kind: ToastKind, message: impl Into<String>) {
        let toast = Toast {
            kind,
            message: message.into(),
            created: Instant::now(),
        };
        self.toasts.push(toast);
        if self.toasts.len() > 5 {
            let extra = self.toasts.len() - 5;
            self.toasts.drain(0..extra);
        }
    }

    fn persist(&mut self) {
        if let Err(err) = storage::save(&self.data_path, &self.store) {
            let message = self.tr().save_failed(&err.to_string());
            self.toast(ToastKind::Error, message);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn record_history(
        &mut self,
        kind: NotificationKind,
        title: String,
        body: String,
        image_url: Option<String>,
        link: Option<String>,
    ) {
        let record = NotificationRecord {
            id: Uuid::new_v4(),
            kind,
            title,
            body,
            occurred_at: Utc::now(),
            image_url,
            link,
        };
        self.store.record_notification(record);
    }

    fn show_window(&mut self, ctx: &Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    /// Abre a janela ao notificar somente quando o app está incluído na entrega
    /// e a opção correspondente nas Configurações está ligada.
    fn reveal_on_notify_if_enabled(&mut self, ctx: &Context) {
        let settings = &self.store.settings;
        if settings.notification_delivery.includes_app() && settings.show_window_on_notify {
            self.show_window(ctx);
        }
    }

    /// Total de popups de notificação aguardando (calendário, lembretes e jogos).
    fn pending_popups(&self) -> usize {
        self.event_popups.len() + self.reminder_popups.len() + self.free_games_popups.len()
    }

    fn clear_pending_popups(&mut self) {
        self.event_popups.clear();
        self.reminder_popups.clear();
        self.free_games_popups.clear();
    }

    /// Mantém título da janela, ícone da bandeja, tooltip e ícone da janela
    /// sincronizados com a quantidade de notificações pendentes.
    fn sync_notification_indicators(&mut self, ctx: &Context) {
        let pending = self.pending_popups();
        let tr = self.tr();
        let title = tr.app_title(pending);
        if self.window_title.as_deref() != Some(title.as_str()) {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            if let Some(icon) = window_icon_data(pending) {
                ctx.send_viewport_cmd(ViewportCommand::Icon(Some(icon)));
            }
            self.window_title = Some(title);
        }
        if self.badge_count != Some(pending) {
            if let Some(tray) = &self.tray {
                tray.set_badge(pending);
                tray.set_tooltip(&tr.tray_tooltip(pending));
            }
            self.badge_count = Some(pending);
        }
    }

    fn open_new_editor(&mut self) {
        self.editor = Some(EditorState::new(self.now));
    }

    fn open_edit_editor(&mut self, id: Uuid) {
        if let Some(reminder) = self.store.reminders.iter().find(|r| r.id == id) {
            self.editor = Some(EditorState::from_reminder(reminder));
        }
    }

    // ----- calendário ---------------------------------------------------------

    fn open_new_event_editor(&mut self, date: NaiveDate) {
        self.event_editor = Some(EventEditorState::new(date));
    }

    fn open_edit_event_editor(&mut self, id: Uuid) {
        if let Some(event) = self.store.calendar_events.iter().find(|e| e.id == id) {
            self.event_editor = Some(EventEditorState::from_event(event));
        }
    }

    fn texture_for_image(&mut self, ctx: &Context, data_url: &str) -> Option<TextureHandle> {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        data_url.hash(&mut hasher);
        let key = hasher.finish();
        if let Some(texture) = self.image_textures.get(&key) {
            return Some(texture.clone());
        }
        let image = calendar::decode_image(data_url)?;
        let texture = ctx.load_texture(
            format!("event-image-{key}"),
            image,
            egui::TextureOptions::LINEAR,
        );
        self.image_textures.insert(key, texture.clone());
        Some(texture)
    }

    fn delete_event(&mut self, id: Uuid) {
        let Some(position) = self.store.calendar_events.iter().position(|e| e.id == id) else {
            return;
        };
        let removed = self.store.calendar_events.remove(position);
        self.event_popups.retain(|queued| *queued != id);
        self.persist();
        let message = self.tr().event_deleted_toast(&removed.title);
        self.toast(ToastKind::Info, message);
    }

    fn activate_builtin(&mut self, pack_id: &str) {
        if calendar::pack_active(&self.store.calendar_events, pack_id) {
            return;
        }
        let Some(pack) = self.builtin_packs.iter().find(|p| p.id == pack_id).cloned() else {
            return;
        };
        let added = calendar::activate_pack(&mut self.store.calendar_events, &pack, Local::now());
        self.persist();
        let tr = self.tr();
        let message = tr.pack_activated_toast(pack.name, &tr.events_count(added));
        self.toast(ToastKind::Success, message);
    }

    fn remove_builtin(&mut self, pack_id: &str) {
        let name = self
            .builtin_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| p.name)
            .unwrap_or(pack_id)
            .to_string();
        let removed = calendar::remove_pack(&mut self.store.calendar_events, pack_id);
        let existing: Vec<Uuid> = self.store.calendar_events.iter().map(|e| e.id).collect();
        self.event_popups.retain(|id| existing.contains(id));
        self.persist();
        let tr = self.tr();
        let message = tr.pack_removed_toast(&name, &tr.events_count(removed));
        self.toast(ToastKind::Info, message);
    }

    fn submit_event_editor(&mut self) {
        let tr = self.tr();
        let now_local = Local::now();
        let prepared = {
            let Some(editor) = self.event_editor.as_mut() else {
                return;
            };
            let title = editor.title.trim().to_string();
            if title.is_empty() {
                editor.error = Some(tr.error_event_title_required.to_string());
                return;
            }
            let month = editor.month.clamp(1, 12);
            let max_day = days_in_month(2024, month);
            editor.month = month;
            editor.day = editor.day.clamp(1, max_day);
            let rule = match editor.easter_offset {
                Some(offset) => CalendarRule::Easter {
                    offset_days: offset.clamp(-366, 366),
                },
                None => CalendarRule::Annual {
                    month,
                    day: editor.day,
                },
            };
            editor.error = None;
            (
                editor.target,
                title,
                editor.description.trim().to_string(),
                rule,
                editor.hour.min(23),
                editor.minute.min(59),
                editor.image.clone(),
                editor.sound,
                editor.sound_custom.clone(),
            )
        };

        let (target, title, description, rule, hour, minute, image, sound, sound_custom) = prepared;
        let mut toast_message: Option<String> = None;

        match target {
            EditorTarget::New => {
                let mut event = CalendarEvent {
                    id: Uuid::new_v4(),
                    title: title.clone(),
                    description,
                    rule,
                    hour,
                    minute,
                    image,
                    sound,
                    sound_custom,
                    sound_custom_data: None,
                    last_fired_year: None,
                    source: None,
                    created_at: self.now,
                };
                event.suppress_if_passed_today(now_local);
                self.store.calendar_events.push(event);
                toast_message = Some(tr.event_created_toast(&title));
            }
            EditorTarget::Existing(id) => {
                if let Some(event) = self.store.calendar_events.iter_mut().find(|e| e.id == id) {
                    let schedule_changed =
                        event.rule != rule || event.hour != hour || event.minute != minute;
                    event.title = title.clone();
                    event.description = description;
                    event.rule = rule;
                    event.hour = hour;
                    event.minute = minute;
                    event.image = image;
                    event.sound = sound;
                    event.sound_custom = sound_custom;
                    if schedule_changed {
                        event.last_fired_year = None;
                        event.suppress_if_passed_today(now_local);
                    }
                    toast_message = Some(tr.event_updated_toast(&title));
                }
            }
        }

        self.event_editor = None;
        self.persist();
        if let Some(message) = toast_message {
            self.toast(ToastKind::Success, message);
        }
    }

    fn queue_imported_calendar(&mut self, name: Option<String>, events: Vec<CalendarEvent>) {
        if events.is_empty() {
            let message = self.tr().calendar_invalid;
            self.toast(ToastKind::Error, message);
            return;
        }
        self.pending_event_import = Some(PendingEventImport { name, events });
    }

    fn begin_calendar_export(&mut self) {
        let tr = self.tr();
        if self.store.calendar_events.is_empty() {
            self.toast(ToastKind::Info, tr.no_events_to_export);
            return;
        }
        let name = format!("memori-calendar-{}.json", Local::now().format("%Y-%m-%d"));
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.calendar_export_dialog_title)
            .default_file_name(&name)
            .add_file_filter_extensions(tr.calendar_file_filter, vec!["json"])
            .default_file_filter(tr.calendar_file_filter)
            .add_save_extension(tr.json_file_type, "json")
            .default_save_extension(tr.json_file_type)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::ExportCalendar);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.save_file();
        }
    }

    fn begin_calendar_import_file(&mut self) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.calendar_import_dialog_title)
            .add_file_filter_extensions(tr.calendar_file_filter, vec!["json", "ics"])
            .default_file_filter(tr.calendar_file_filter)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::ImportCalendar);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn begin_event_image_pick(&mut self) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.image_dialog_title)
            .add_file_filter_extensions(tr.image_filter_name, vec!["png", "jpg", "jpeg"])
            .default_file_filter(tr.image_filter_name)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::EventImage);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn begin_event_sound_pick(&mut self) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.sound_file_dialog_title)
            .add_file_filter_extensions(
                tr.sound_file_filter,
                vec![
                    "wav", "wave", "mp3", "ogg", "oga", "flac", "m4a", "aac", "wma", "opus", "mid",
                    "midi",
                ],
            )
            .default_file_filter(tr.sound_file_filter)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::EventSound);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn begin_sound_pick(&mut self, kind: NotificationKind) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.sound_file_dialog_title)
            .add_file_filter_extensions(
                tr.sound_file_filter,
                vec![
                    "wav", "wave", "mp3", "ogg", "oga", "flac", "m4a", "aac", "wma", "opus", "mid",
                    "midi",
                ],
            )
            .default_file_filter(tr.sound_file_filter)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::SoundFile(kind));
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn finish_calendar_export(&mut self, path: &Path) {
        let name = self.tr().calendar_title;
        match calendar::export_events(path, &self.store.calendar_events, Some(name)) {
            Ok(count) => {
                let tr = self.tr();
                let message = tr
                    .calendar_exported_toast(&tr.events_count(count), &path.display().to_string());
                self.toast(ToastKind::Success, message);
            }
            Err(err) => {
                let message = self.tr().calendar_export_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_calendar_import_file(&mut self, path: &Path) {
        let tr = self.tr();
        match calendar::import_calendar_file(path, tr) {
            Ok(imported) => self.queue_imported_calendar(imported.name, imported.events),
            Err(err) => {
                let message = tr.calendar_import_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_event_image(&mut self, path: &Path) {
        match calendar::load_image_file(path) {
            Ok(data_url) => {
                if let Some(editor) = self.event_editor.as_mut() {
                    editor.image = Some(data_url);
                    editor.error = None;
                }
            }
            Err(err) => {
                let message = self.tr().event_image_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_event_sound(&mut self, path: &Path) {
        if !path.is_file() {
            let message = self.tr().sound_custom_missing;
            self.toast(ToastKind::Error, message);
            return;
        }
        let path_text = match storage::store_custom_sound(path) {
            Ok(path) => path,
            Err(storage::StoreSoundError::TooLarge) => {
                let message = self.tr().sound_custom_too_large;
                self.toast(ToastKind::Error, message);
                return;
            }
            Err(storage::StoreSoundError::Unreadable) => {
                let message = self.tr().sound_custom_unreadable;
                self.toast(ToastKind::Error, message);
                return;
            }
        };
        if let Some(editor) = self.event_editor.as_mut() {
            editor.sound = None;
            editor.sound_custom = Some(path_text.clone());
            editor.error = None;
        }
        crate::notify::play_sound(NotificationSound::Silent, Some(&path_text));
        let message = self.tr().sound_custom_saved;
        self.toast(ToastKind::Success, message);
    }

    fn finish_sound_pick(&mut self, kind: NotificationKind, path: &Path) {
        if !path.is_file() {
            let message = self.tr().sound_custom_missing;
            self.toast(ToastKind::Error, message);
            return;
        }
        let path_text = match storage::store_custom_sound(path) {
            Ok(path) => path,
            Err(storage::StoreSoundError::TooLarge) => {
                let message = self.tr().sound_custom_too_large;
                self.toast(ToastKind::Error, message);
                return;
            }
            Err(storage::StoreSoundError::Unreadable) => {
                let message = self.tr().sound_custom_unreadable;
                self.toast(ToastKind::Error, message);
                return;
            }
        };
        let sound = {
            let (value, custom) = self.store.settings.notification_sounds.slot_mut(kind);
            *custom = Some(path_text.clone());
            *value
        };
        crate::notify::play_sound(sound, Some(&path_text));
        self.persist();
        let message = self.tr().sound_custom_saved;
        self.toast(ToastKind::Success, message);
    }

    fn start_calendar_fetch(&mut self, ctx: &Context) {
        if self.calendar_fetching {
            return;
        }
        let tr = self.tr();
        let url = self.calendar_url.trim().to_string();
        if url.is_empty() {
            self.toast(ToastKind::Info, tr.import_url_empty);
            return;
        }
        let lower = url.to_ascii_lowercase();
        if !(lower.starts_with("http://") || lower.starts_with("https://"))
            || url.chars().any(|c| c.is_whitespace())
        {
            self.toast(ToastKind::Error, tr.import_url_invalid);
            return;
        }
        let tx = self.calendar_tx.clone();
        let repaint_ctx = ctx.clone();
        self.calendar_fetching = true;
        let spawned = std::thread::Builder::new()
            .name("reminders-calendar-fetch".to_string())
            .spawn(move || {
                let result = match calendar::fetch_calendar(&url) {
                    Ok(text) => CalendarFetchResult::Done(text),
                    Err(err) => CalendarFetchResult::Failed(err),
                };
                let _ = tx.send(result);
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.calendar_fetching = false;
            self.toast(ToastKind::Error, tr.import_fetch_failed);
        }
    }

    fn process_calendar_fetch(&mut self) {
        while let Ok(result) = self.calendar_rx.try_recv() {
            self.calendar_fetching = false;
            match result {
                CalendarFetchResult::Done(text) => {
                    let tr = self.tr();
                    match calendar::parse_calendar_text(&text, tr) {
                        Ok(parsed) => {
                            self.calendar_url.clear();
                            self.queue_imported_calendar(parsed.name, parsed.events);
                        }
                        Err(err) => {
                            let message = tr.calendar_import_failed(&err);
                            self.toast(ToastKind::Error, message);
                        }
                    }
                }
                CalendarFetchResult::Failed(err) => {
                    let tr = self.tr();
                    let message = match err {
                        calendar::FetchError::InvalidUrl => tr.import_url_invalid,
                        calendar::FetchError::Network => tr.import_fetch_failed,
                        calendar::FetchError::TooLarge => tr.import_fetch_too_large,
                        calendar::FetchError::Empty => tr.import_fetch_empty,
                    };
                    self.toast(ToastKind::Error, message);
                }
            }
        }
    }

    fn process_calendar_due(&mut self, ctx: &Context) {
        let now_local = Local::now();
        let mut due_ids: Vec<Uuid> = Vec::new();
        for event in &mut self.store.calendar_events {
            if event.take_due(now_local) {
                due_ids.push(event.id);
            }
        }
        if due_ids.is_empty() {
            return;
        }
        let tr = self.tr();
        let delivery = self.store.settings.notification_delivery;
        let sounds = self.store.settings.notification_sounds.clone();
        let mut resolved_sound: Option<(NotificationSound, Option<String>)> = None;
        for id in due_ids {
            if delivery.includes_app() && !self.event_popups.contains(&id) {
                self.event_popups.push_back(id);
            }
            let info = self
                .store
                .calendar_events
                .iter()
                .find(|e| e.id == id)
                .map(|event| {
                    let custom = event
                        .sound_custom
                        .as_deref()
                        .map(str::trim)
                        .filter(|path| !path.is_empty())
                        .map(str::to_string);
                    let sound = match (event.sound, custom) {
                        (sound, Some(custom)) => (
                            sound
                                .unwrap_or(sounds.calendar)
                                .normalized_for(NotificationKind::Calendar),
                            Some(custom),
                        ),
                        (Some(sound), None) => {
                            (sound.normalized_for(NotificationKind::Calendar), None)
                        }
                        (None, None) => (sounds.calendar, sounds.calendar_custom.clone()),
                    };
                    (
                        event.title.clone(),
                        event.description.clone(),
                        event.image.clone(),
                        sound,
                    )
                });
            if let Some((title, description, image, sound)) = info {
                if resolved_sound.is_none() {
                    resolved_sound = Some(sound);
                }
                let body = if description.is_empty() {
                    tr.popup_calendar_badge.to_string()
                } else {
                    description
                };
                if delivery.includes_system() {
                    let _ = self.notifier.notify_message(
                        tr.notify_category_calendar,
                        &title,
                        &body,
                        image.as_deref(),
                        tr,
                    );
                }
                self.record_history(NotificationKind::Calendar, title, body, image, None);
            }
        }
        self.persist();
        if let Some((sound, custom)) = resolved_sound {
            crate::notify::play_sound(sound, custom.as_deref());
        }
        self.reveal_on_notify_if_enabled(ctx);
    }

    // ----- free games ---------------------------------------------------------

    fn start_free_games_fetch(&mut self, ctx: &Context, manual: bool) {
        if self.free_games_fetching {
            return;
        }
        let tx = self.free_games_tx.clone();
        let repaint_ctx = ctx.clone();
        self.free_games_fetching = true;
        self.free_games_manual = manual;
        self.free_games_last_attempt = Some(Instant::now());
        let spawned = std::thread::Builder::new()
            .name("reminders-free-games-fetch".to_string())
            .spawn(move || {
                let result = match freegames::fetch_games() {
                    Ok(games) => FreeGamesFetchResult::Done(games),
                    Err(_) => FreeGamesFetchResult::Failed,
                };
                let _ = tx.send(result);
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.free_games_fetching = false;
            self.free_games_manual = false;
            self.free_games_error = true;
            if manual {
                let message = self.tr().free_games_fetch_failed;
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn tick_free_games(&mut self, ctx: &Context) {
        if !self.store.settings.free_games.enabled || self.free_games_fetching {
            return;
        }
        let interval =
            freegames::poll_interval(self.store.settings.free_games.check_interval_minutes);
        let due = self
            .free_games_last_attempt
            .is_none_or(|at| at.elapsed() >= interval);
        if due {
            self.start_free_games_fetch(ctx, false);
        }
    }

    fn process_free_games(&mut self, ctx: &Context, now: DateTime<Utc>) {
        while let Ok(result) = self.free_games_rx.try_recv() {
            self.free_games_fetching = false;
            let manual = self.free_games_manual;
            self.free_games_manual = false;
            match result {
                FreeGamesFetchResult::Done(games) => {
                    self.free_games = games;
                    self.free_games_error = false;
                    self.free_games_last_checked = Some(now);
                    self.prune_game_images();
                    self.queue_game_images(ctx);
                    if self.store.settings.free_games.enabled {
                        let batch = freegames::collect_alerts(
                            &mut self.store.settings.free_games,
                            &self.free_games,
                            now,
                        );
                        if batch.baselined || !batch.new_alerts.is_empty() {
                            self.persist();
                        }
                        if !batch.new_alerts.is_empty() {
                            self.dispatch_free_game_alerts(ctx, batch.new_alerts);
                        }
                    }
                }
                FreeGamesFetchResult::Failed => {
                    self.free_games_error = true;
                    if manual {
                        let message = self.tr().free_games_fetch_failed;
                        self.toast(ToastKind::Error, message);
                    }
                }
            }
        }
    }

    fn queue_game_images(&mut self, ctx: &Context) {
        let requests: Vec<(String, String)> = self
            .free_games
            .iter()
            .filter_map(|game| {
                game.image_url
                    .as_ref()
                    .map(|url| (game.id.clone(), url.clone()))
            })
            .collect();
        for (id, url) in requests {
            self.request_game_image(ctx, &id, &url);
        }
    }

    fn request_game_image(&mut self, ctx: &Context, id: &str, url: &str) {
        if !freegames::is_safe_http_url(url)
            || self
                .game_images
                .get(id)
                .is_some_and(|(cached, _)| cached == url)
            || self.game_image_failed.contains(url)
            || self
                .game_image_pending
                .get(id)
                .is_some_and(|pending| pending == url)
        {
            return;
        }
        self.game_image_pending
            .insert(id.to_string(), url.to_string());
        self.game_image_queue
            .push_back((id.to_string(), url.to_string()));
        self.pump_game_image_queue(ctx);
    }

    /// Baixa a imagem de capa de um registro do histórico de notificações.
    fn request_history_image(&mut self, ctx: &Context, id: Uuid, url: &str) {
        if !freegames::is_safe_http_url(url) {
            return;
        }
        let key = history_image_key(id);
        if self
            .history_images
            .get(&key)
            .is_some_and(|(cached, _)| cached == url)
            || self.game_image_failed.contains(url)
            || self
                .game_image_pending
                .get(&key)
                .is_some_and(|pending| pending == url)
        {
            return;
        }
        self.game_image_pending.insert(key.clone(), url.to_string());
        self.game_image_queue.push_back((key, url.to_string()));
        self.pump_game_image_queue(ctx);
    }

    fn history_image_still_needed(&self, id: &str, url: &str) -> bool {
        self.store.notifications_history.iter().any(|record| {
            history_image_key(record.id) == id && record.image_url.as_deref() == Some(url)
        })
    }

    fn pump_game_image_queue(&mut self, ctx: &Context) {
        while self.game_image_in_flight < GAME_IMAGE_WORKERS {
            let Some((id, url)) = self.game_image_queue.pop_front() else {
                break;
            };
            if self.game_image_pending.get(&id) != Some(&url)
                || self.game_image_failed.contains(&url)
                || self
                    .game_images
                    .get(&id)
                    .is_some_and(|(cached, _)| cached == &url)
                || self
                    .history_images
                    .get(&id)
                    .is_some_and(|(cached, _)| cached == &url)
            {
                if self.game_image_pending.get(&id) == Some(&url) {
                    self.game_image_pending.remove(&id);
                }
                continue;
            }
            let tx = self.game_image_tx.clone();
            let repaint_ctx = ctx.clone();
            self.game_image_in_flight += 1;
            let worker_id = id.clone();
            let worker_url = url.clone();
            let spawned = std::thread::Builder::new()
                .name("reminders-free-games-image".to_string())
                .spawn(move || {
                    let result = match freegames::fetch_thumbnail(&worker_url) {
                        Ok(image) => GameImageResult::Done {
                            id: worker_id,
                            url: worker_url,
                            image,
                        },
                        Err(_) => GameImageResult::Failed {
                            id: worker_id,
                            url: worker_url,
                        },
                    };
                    let _ = tx.send(result);
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.game_image_in_flight = self.game_image_in_flight.saturating_sub(1);
                self.game_image_pending.remove(&id);
                self.game_image_failed.insert(url);
            }
        }
    }

    fn process_game_images(&mut self, ctx: &Context) {
        while let Ok(result) = self.game_image_rx.try_recv() {
            self.game_image_in_flight = self.game_image_in_flight.saturating_sub(1);
            match result {
                GameImageResult::Done { id, url, image } => {
                    let is_current = self.game_image_pending.get(&id) == Some(&url);
                    if is_current {
                        self.game_image_pending.remove(&id);
                    }
                    let is_history = id.starts_with("history-");
                    let still_needed = if is_history {
                        self.history_image_still_needed(&id, &url)
                    } else {
                        self.free_games.iter().any(|game| {
                            game.id == id && game.image_url.as_deref() == Some(url.as_str())
                        })
                    };
                    if is_current && still_needed {
                        let texture = ctx.load_texture(
                            format!("notification-image-{id}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.game_image_failed.remove(&url);
                        if is_history {
                            self.history_images.insert(id, (url, texture));
                        } else {
                            self.game_images.insert(id, (url, texture));
                        }
                    }
                }
                GameImageResult::Failed { id, url } => {
                    if self.game_image_pending.get(&id) == Some(&url) {
                        self.game_image_pending.remove(&id);
                        let is_history = id.starts_with("history-");
                        let still_needed = if is_history {
                            self.history_image_still_needed(&id, &url)
                        } else {
                            self.free_games.iter().any(|game| {
                                game.id == id && game.image_url.as_deref() == Some(url.as_str())
                            })
                        };
                        if still_needed {
                            self.game_image_failed.insert(url);
                        }
                    }
                }
            }
        }
        self.pump_game_image_queue(ctx);
    }

    fn prune_game_images(&mut self) {
        let current: HashMap<String, String> = self
            .free_games
            .iter()
            .filter_map(|game| {
                game.image_url
                    .as_ref()
                    .map(|url| (game.id.clone(), url.clone()))
            })
            .collect();
        let history_current: HashMap<String, String> = self
            .store
            .notifications_history
            .iter()
            .filter_map(|record| {
                record
                    .image_url
                    .as_ref()
                    .map(|url| (history_image_key(record.id), url.clone()))
            })
            .collect();
        let matches = |map: &HashMap<String, String>, id: &str, url: &str| {
            map.get(id).is_some_and(|current_url| current_url == url)
        };
        self.game_images
            .retain(|id, value| matches(&current, id, &value.0));
        self.history_images
            .retain(|id, value| matches(&history_current, id, &value.0));
        self.game_image_pending
            .retain(|id, url| matches(&current, id, url) || matches(&history_current, id, url));
        self.game_image_queue
            .retain(|(id, url)| matches(&current, id, url) || matches(&history_current, id, url));
        self.game_image_failed.retain(|url| {
            current.values().any(|current_url| current_url == url)
                || history_current
                    .values()
                    .any(|current_url| current_url == url)
        });
    }

    fn dispatch_free_game_alerts(&mut self, ctx: &Context, alerts: Vec<FreeGame>) {
        let tr = self.tr();
        let delivery = self.store.settings.notification_delivery;
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let sounds = self.store.settings.notification_sounds.clone();
        let sound = sounds.free_game;
        let custom = sounds.free_game_custom.clone();
        let mut should_show = false;
        for game in alerts {
            if delivery.includes_app()
                && !self
                    .free_games_popups
                    .iter()
                    .any(|queued| queued.id == game.id)
            {
                self.free_games_popups.push_back(game.clone());
            }
            let ends = game
                .end_at
                .map(|end| tr.format_local_full_with(end, date_format, time_format));
            let category = tr.free_game_category_title();
            let title = tr.free_game_alert_title(&game.title);
            // A notificação mostra apenas a loja e a data de término.
            let body = tr.free_game_details_line(game.store, None, ends.as_deref());
            let image_url = game
                .image_url
                .as_deref()
                .filter(|url| freegames::is_safe_http_url(url));
            if delivery.includes_system() {
                let _ = self
                    .notifier
                    .notify_message(&category, &title, &body, image_url, tr);
            }
            let history_link = freegames::is_safe_http_url(&game.url).then(|| game.url.clone());
            self.record_history(
                NotificationKind::FreeGame,
                title,
                body,
                image_url.map(str::to_string),
                history_link,
            );
            self.dispatch_free_game_remote(ctx, &game);
            should_show = true;
        }
        if should_show {
            self.persist();
            crate::notify::play_sound(sound, custom.as_deref());
            self.reveal_on_notify_if_enabled(ctx);
        }
    }

    fn dispatch_free_game_remote(&mut self, ctx: &Context, game: &FreeGame) {
        let settings = self.store.settings.remote.clone();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let tr = self.tr();
        let ends = game
            .end_at
            .map(|end| tr.format_local_full_with(end, date_format, time_format));
        let text = tr.free_game_remote_text(
            &game.title,
            game.store,
            game.worth.as_deref(),
            ends.as_deref(),
            &game.url,
        );
        for channel in Channel::ALL {
            let ready = match channel {
                Channel::Telegram => settings.telegram.is_ready(),
                Channel::Discord => settings.discord.is_ready(),
            };
            if !ready {
                continue;
            }
            let tx = self.remote_tx.clone();
            let repaint_ctx = ctx.clone();
            let text = text.clone();
            let settings = settings.clone();
            self.remote_testing[channel.index()] = true;
            let spawned = std::thread::Builder::new()
                .name(format!("reminders-free-games-remote-{}", channel.index()))
                .spawn(move || {
                    let result = match channel {
                        Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                        Channel::Discord => remote::send_discord(&settings.discord, &text),
                    };
                    let _ = tx.send(RemoteEvent::Delivery { channel, result });
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.remote_testing[channel.index()] = false;
                let message = tr.remote_delivery_failed(channel.label(tr), "thread error");
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn apply_free_games_enabled(&mut self, ctx: &Context, enabled: bool) {
        if self.store.settings.free_games.enabled == enabled {
            return;
        }
        self.store.settings.free_games.enabled = enabled;
        if enabled {
            self.store.settings.free_games.initialized = false;
            self.free_games_last_attempt = None;
        } else {
            self.free_games_popups.clear();
        }
        self.persist();
        let tr = self.tr();
        if enabled {
            self.toast(ToastKind::Success, tr.free_games_alerts_on);
            if !self.free_games_fetching {
                self.start_free_games_fetch(ctx, false);
            }
        } else {
            self.toast(ToastKind::Info, tr.free_games_alerts_off);
        }
    }

    fn check_reminder(&mut self, id: Uuid) {
        let now = self.now;
        let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) else {
            return;
        };
        reminder.check(now);
        let completed = reminder.is_completed();
        let title = reminder.title.clone();
        let next_due = reminder.next_due();
        self.reminder_popups.retain(|queued| queued.id != id);
        self.persist();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let message = if completed {
            tr.completed_toast(&title)
        } else {
            tr.checked_toast(
                &title,
                &tr.format_local_full_with(next_due, date_format, time_format),
            )
        };
        self.toast(ToastKind::Success, message);
    }

    fn toggle_active(&mut self, id: Uuid) {
        let now = self.now;
        let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) else {
            return;
        };
        reminder.active = !reminder.active;
        let active = reminder.active;
        let title = reminder.title.clone();
        let next_due = reminder.next_due();
        let due_now = reminder.is_due(now);
        self.persist();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        if active {
            let message = if due_now {
                tr.resumed_due(&title)
            } else {
                tr.resumed(
                    &title,
                    &tr.format_local_full_with(next_due, date_format, time_format),
                )
            };
            self.toast(ToastKind::Info, message);
        } else {
            let message = tr.paused_toast(&title);
            self.toast(ToastKind::Info, message);
        }
    }

    fn delete_reminder(&mut self, id: Uuid) {
        let Some(position) = self.store.reminders.iter().position(|r| r.id == id) else {
            return;
        };
        let removed = self.store.reminders.remove(position);
        self.reminder_popups.retain(|queued| queued.id != id);
        self.persist();
        let message = self.tr().deleted_toast(&removed.title);
        self.toast(ToastKind::Info, message);
    }

    fn open_link(&mut self, link: &str) {
        let url = link_url(link);
        if let Err(err) = open::that(&url) {
            let message = self.tr().open_link_failed(&err.to_string());
            self.toast(ToastKind::Error, message);
        }
    }

    // ----- notificações remotas ----------------------------------------------

    fn spawn_remote_test(&mut self, ctx: &Context, channel: Channel) {
        let settings = self.store.settings.remote.clone();
        let text = self.tr().test_message.to_string();
        let tx = self.remote_tx.clone();
        let repaint_ctx = ctx.clone();
        self.remote_testing[channel.index()] = true;
        self.remote_status[channel.index()] = None;
        let spawned = std::thread::Builder::new()
            .name(format!("reminders-remote-test-{}", channel.index()))
            .spawn(move || {
                let result = match channel {
                    Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                    Channel::Discord => remote::send_discord(&settings.discord, &text),
                };
                let _ = tx.send(RemoteEvent::Test { channel, result });
                repaint_ctx.request_repaint();
            });
        if spawned.is_err() {
            self.remote_testing[channel.index()] = false;
            self.remote_status[channel.index()] = Some(Err("thread error".to_string()));
        }
    }

    fn dispatch_remote(&mut self, ctx: &Context, item: &Fired) {
        let settings = self.store.settings.remote.clone();
        let tr = self.tr();
        let mut text = format!("⏰ {}\n\n{}", item.title, item.body);
        if !item.notes.is_empty() {
            text.push_str("\n\n");
            text.push_str(&item.notes);
        }
        if !item.link.is_empty() {
            text.push_str("\n\n🔗 ");
            text.push_str(&item.link);
        }
        for channel in Channel::ALL {
            let ready = match channel {
                Channel::Telegram => settings.telegram.is_ready(),
                Channel::Discord => settings.discord.is_ready(),
            };
            if !ready {
                continue;
            }
            let tx = self.remote_tx.clone();
            let repaint_ctx = ctx.clone();
            let text = text.clone();
            let settings = settings.clone();
            self.remote_testing[channel.index()] = true;
            let spawned = std::thread::Builder::new()
                .name(format!("reminders-remote-{}", channel.index()))
                .spawn(move || {
                    let result = match channel {
                        Channel::Telegram => remote::send_telegram(&settings.telegram, &text),
                        Channel::Discord => remote::send_discord(&settings.discord, &text),
                    };
                    let _ = tx.send(RemoteEvent::Delivery { channel, result });
                    repaint_ctx.request_repaint();
                });
            if spawned.is_err() {
                self.remote_testing[channel.index()] = false;
                let message = tr.remote_delivery_failed(channel.label(tr), "thread error");
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn process_remote_events(&mut self) {
        while let Ok(event) = self.remote_rx.try_recv() {
            match event {
                RemoteEvent::Test { channel, result } => {
                    self.remote_testing[channel.index()] = false;
                    match &result {
                        Ok(()) => {
                            let message = self.tr().status_ok;
                            self.toast(ToastKind::Success, message);
                        }
                        Err(err) => {
                            let message = self.tr().status_failed(err);
                            self.toast(ToastKind::Error, message);
                        }
                    }
                    self.remote_status[channel.index()] = Some(result);
                }
                RemoteEvent::Delivery { channel, result } => {
                    self.remote_testing[channel.index()] = false;
                    if let Err(err) = &result {
                        let tr = self.tr();
                        let message = tr.remote_delivery_failed(channel.label(tr), err);
                        self.toast(ToastKind::Error, message);
                    }
                    self.remote_status[channel.index()] = Some(result);
                }
            }
        }
    }

    // ----- lógica periódica ---------------------------------------------------

    fn process_due(&mut self, ctx: &Context, now: DateTime<Utc>) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let mut fired: Vec<Fired> = Vec::new();
        for reminder in &mut self.store.reminders {
            if let Some(seq) = reminder.take_due_notification(now) {
                let total = reminder.notifications_per_cycle();
                let due = reminder.next_due();
                let due_text = tr.format_local_full_with(due, date_format, time_format);
                let body = tr.due_body(&due_text, seq, total);
                fired.push(Fired {
                    id: reminder.id,
                    title: reminder.title.clone(),
                    body,
                    notes: reminder.notes.clone(),
                    link: reminder.link.clone(),
                    seq,
                });
            }
        }

        if fired.is_empty() {
            return;
        }

        let delivery = self.store.settings.notification_delivery;
        let sounds = self.store.settings.notification_sounds.clone();
        let sound = sounds.reminder;
        let custom = sounds.reminder_custom.clone();
        let mut fired_any = false;
        for item in fired {
            fired_any = true;
            if delivery.includes_app()
                && !self
                    .reminder_popups
                    .iter()
                    .any(|queued| queued.id == item.id && queued.seq == item.seq)
            {
                self.reminder_popups.push_back(item.clone());
            }

            if delivery.includes_system() {
                let tx = self.action_tx.clone();
                let repaint_ctx = ctx.clone();
                let callback: ActionCallback = Arc::new(move |action| {
                    let _ = tx.send(action);
                    repaint_ctx.request_repaint();
                });

                if let Err(err) = self.notifier.notify(
                    item.id,
                    tr.notify_category_reminder,
                    &item.title,
                    &item.body,
                    callback,
                    tr,
                ) {
                    let message = tr.notify_failed(&err);
                    self.toast(ToastKind::Error, message);
                }
            }

            let history_body = if item.notes.trim().is_empty() {
                item.body.clone()
            } else {
                format!("{}\n{}", item.body, item.notes)
            };
            let history_link = if item.link.trim().is_empty() {
                None
            } else {
                Some(item.link.clone())
            };
            self.record_history(
                NotificationKind::Reminder,
                item.title.clone(),
                history_body,
                None,
                history_link,
            );

            self.dispatch_remote(ctx, &item);
        }
        self.persist();
        if fired_any {
            crate::notify::play_sound(sound, custom.as_deref());
            self.reveal_on_notify_if_enabled(ctx);
        }
    }

    fn expire_toasts(&mut self) {
        self.toasts
            .retain(|toast| toast.created.elapsed() < toast.kind.lifetime());
    }

    // ----- backups ------------------------------------------------------------

    fn begin_export(&mut self, scope: storage::BackupScope) {
        let tr = self.tr();
        let has_items = match scope {
            storage::BackupScope::Everything => {
                !self.store.reminders.is_empty() || !self.store.calendar_events.is_empty()
            }
            storage::BackupScope::Calendar => !self.store.calendar_events.is_empty(),
            storage::BackupScope::Reminders => !self.store.reminders.is_empty(),
        };
        if !has_items {
            let message = match scope {
                storage::BackupScope::Everything => tr.nothing_to_export,
                storage::BackupScope::Calendar => tr.no_events_to_export,
                storage::BackupScope::Reminders => tr.nothing_to_export_reminders,
            };
            self.toast(ToastKind::Info, message);
            return;
        }
        let prefix = match scope {
            storage::BackupScope::Everything => "memori-backup",
            storage::BackupScope::Calendar => "memori-calendar",
            storage::BackupScope::Reminders => "memori-reminders",
        };
        let name = format!("{prefix}-{}.json", Local::now().format("%Y-%m-%d"));
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.export_dialog_title)
            .default_file_name(&name)
            .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
            .default_file_filter(tr.backup_filter_name)
            .add_save_extension(tr.json_file_type, "json")
            .default_save_extension(tr.json_file_type)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Export(scope));
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.save_file();
        }
    }

    fn begin_import(&mut self, scope: storage::BackupScope) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .default_size([900.0, 620.0])
            .min_size([680.0, 460.0])
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .title(tr.import_dialog_title)
            .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
            .default_file_filter(tr.backup_filter_name)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Import(scope));
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn finish_export(&mut self, path: &Path, scope: storage::BackupScope) {
        let tr = self.tr();
        match storage::export_backup(&self.store, path, scope) {
            Ok(counts) => {
                let count_text = backup_scope_counts(&tr, scope, counts.reminders, counts.events);
                let message = tr.export_done(&count_text, &path.display().to_string());
                self.toast(ToastKind::Success, message);
            }
            Err(err) => {
                let message = tr.export_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_import(&mut self, path: &Path, scope: storage::BackupScope) {
        let tr = self.tr();
        match storage::import_backup(path, tr) {
            Ok(mut imported) => {
                let file_empty =
                    imported.reminders.is_empty() && imported.calendar_events.is_empty();
                if !scope.includes_reminders() {
                    imported.reminders.clear();
                }
                if !scope.includes_calendar() {
                    imported.calendar_events.clear();
                }
                if file_empty {
                    self.toast(ToastKind::Info, tr.import_empty_file);
                } else if imported.reminders.is_empty() && imported.calendar_events.is_empty() {
                    self.toast(ToastKind::Info, tr.import_empty_scope);
                } else {
                    let reminder_sound = if scope.includes_reminders() {
                        imported.notification_sounds.reminder
                    } else {
                        None
                    };
                    let calendar_sound = if scope.includes_calendar() {
                        imported.notification_sounds.calendar
                    } else {
                        None
                    };
                    self.pending_import = Some(PendingImport {
                        path: path.to_path_buf(),
                        scope,
                        reminders: imported.reminders,
                        calendar_events: imported.calendar_events,
                        reminder_sound,
                        calendar_sound,
                    });
                }
            }
            Err(err) => {
                let message = tr.import_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    /// Aplica os áudios próprios de lembrete/calendário trazidos pelo backup.
    /// Na mesclagem, só preenche se ainda não houver um áudio válido; na
    /// substituição, usa o do backup quando presente.
    fn apply_imported_sounds(
        &mut self,
        reminder_sound: Option<String>,
        calendar_sound: Option<String>,
        replace: bool,
    ) {
        let sounds = &mut self.store.settings.notification_sounds;
        let apply = |slot: &mut Option<String>, incoming: Option<String>, replace: bool| {
            let Some(path) = incoming else {
                return;
            };
            let has_valid_current = slot
                .as_deref()
                .map(str::trim)
                .filter(|current| !current.is_empty())
                .is_some_and(|current| Path::new(current).is_file());
            if replace || !has_valid_current {
                *slot = Some(path);
            }
        };
        apply(&mut sounds.reminder_custom, reminder_sound, replace);
        apply(&mut sounds.calendar_custom, calendar_sound, replace);
    }

    fn apply_import_merge(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let PendingImport {
            scope,
            reminders,
            calendar_events,
            reminder_sound,
            calendar_sound,
            ..
        } = pending;
        let (added_reminders, skipped_reminders) =
            storage::merge_reminders(&mut self.store.reminders, reminders);
        let (added_events, skipped_events) =
            storage::merge_calendar_events(&mut self.store.calendar_events, calendar_events);
        self.apply_imported_sounds(reminder_sound, calendar_sound, false);
        self.persist();
        let tr = self.tr();
        let added_text = backup_scope_counts(&tr, scope, added_reminders, added_events);
        let skipped_text = (skipped_reminders + skipped_events > 0)
            .then(|| tr.skipped_summary(skipped_reminders, skipped_events));
        let message = tr.import_merged(&added_text, skipped_text.as_deref());
        self.toast(ToastKind::Success, message);
    }

    fn apply_import_replace(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let PendingImport {
            scope,
            reminders,
            calendar_events,
            reminder_sound,
            calendar_sound,
            ..
        } = pending;
        let reminder_count = reminders.len();
        let events_count = calendar_events.len();
        if scope.includes_reminders() {
            self.store.reminders = reminders;
        }
        if scope.includes_calendar() {
            self.store.calendar_events = calendar_events;
        }
        self.apply_imported_sounds(reminder_sound, calendar_sound, true);
        self.persist();
        let tr = self.tr();
        let count_text = backup_scope_counts(&tr, scope, reminder_count, events_count);
        let message = tr.import_replaced(&count_text);
        self.toast(ToastKind::Success, message);
    }

    // ----- editor -------------------------------------------------------------

    fn submit_editor(&mut self) {
        let now = self.now;

        let tr = self.tr();
        let prepared = {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let title = editor.title.trim().to_string();
            if title.is_empty() {
                editor.error = Some(tr.error_title_required.to_string());
                return;
            }
            let link = match normalize_link(&editor.link, tr) {
                Ok(link) => link,
                Err(message) => {
                    editor.error = Some(message);
                    return;
                }
            };
            let notes = editor.notes.trim().to_string();
            let interval_value = editor.interval_value.clamp(1, 9999);
            let interval_unit = editor.interval_unit;
            let one_time = editor.one_time;
            let (repeat_every, repeat_max) = if one_time {
                (0, 0)
            } else if editor.repeat_enabled {
                (
                    editor.repeat_every_minutes.clamp(1, 43_200),
                    editor.repeat_extra.clamp(1, 100),
                )
            } else {
                (0, 0)
            };
            editor.error = None;
            (
                editor.target,
                title,
                notes,
                link,
                interval_value,
                interval_unit,
                one_time,
                repeat_every,
                repeat_max,
            )
        };

        let (
            target,
            title,
            notes,
            link,
            interval_value,
            interval_unit,
            one_time,
            repeat_every,
            repeat_max,
        ) = prepared;

        let mut toast_message: Option<String> = None;

        match target {
            EditorTarget::New => {
                let reminder = Reminder::new(
                    title.clone(),
                    notes,
                    link,
                    interval_value,
                    interval_unit,
                    repeat_every,
                    repeat_max,
                    now,
                )
                .with_one_time(one_time);
                let next_due = reminder.next_due();
                self.store.reminders.push(reminder);
                let date_format = self.store.settings.date_format;
                let time_format = self.store.settings.time_format;
                toast_message = Some(tr.created_toast(
                    &title,
                    &tr.format_local_full_with(next_due, date_format, time_format),
                ));
            }
            EditorTarget::Existing(id) => {
                if let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) {
                    let schedule_changed = reminder.interval_value != interval_value
                        || reminder.interval_unit != interval_unit
                        || reminder.one_time != one_time
                        || reminder.repeat_every_minutes != repeat_every
                        || reminder.repeat_max != repeat_max;
                    reminder.title = title.clone();
                    reminder.notes = notes;
                    reminder.link = link;
                    reminder.interval_value = interval_value;
                    reminder.interval_unit = interval_unit;
                    reminder.one_time = one_time;
                    reminder.repeat_every_minutes = repeat_every;
                    reminder.repeat_max = repeat_max;
                    if schedule_changed {
                        reminder.notified = 0;
                        reminder.next_notification_at = None;
                        if reminder.one_time && !reminder.active {
                            reminder.active = true;
                        }
                    }
                    toast_message = Some(tr.updated_toast(&title));
                }
            }
        }

        self.editor = None;
        if let Some(id) = self
            .store
            .reminders
            .iter()
            .find(|r| r.title == title)
            .map(|r| r.id)
        {
            let visible = self
                .store
                .reminders
                .iter()
                .find(|r| r.id == id)
                .map(|r| self.filter.matches(r, now))
                .unwrap_or(true);
            if !visible {
                self.filter = Filter::All;
            }
        }
        self.persist();
        if let Some(message) = toast_message {
            self.toast(ToastKind::Success, message);
        }
    }

    // ----- configurações ------------------------------------------------------

    fn apply_autostart(&mut self, enabled: bool) {
        match autostart::set_enabled(enabled) {
            Ok(()) => {
                self.autostart_enabled = autostart::is_enabled();
                self.store.settings.autostart = enabled;
                self.persist();
                let tr = self.tr();
                if enabled {
                    self.toast(ToastKind::Success, tr.autostart_on);
                } else {
                    self.toast(ToastKind::Info, tr.autostart_off);
                }
            }
            Err(err) => {
                self.autostart_enabled = autostart::is_enabled();
                self.store.settings.autostart = self.autostart_enabled;
                self.persist();
                let message = self.tr().autostart_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn apply_close_to_tray(&mut self, enabled: bool) {
        self.store.settings.close_to_tray = enabled;
        self.persist();
        let tr = self.tr();
        let message = if enabled {
            tr.close_to_tray_on
        } else {
            tr.close_to_tray_off
        };
        self.toast(ToastKind::Info, message);
    }

    fn apply_language(&mut self, ctx: &Context, language: Language) {
        if self.store.settings.language == language {
            return;
        }
        self.store.settings.language = language;
        self.persist();
        self.builtin_packs = calendar::builtin_packs(language);
        self.rebuild_tray(ctx);
    }

    fn apply_theme(&mut self, ctx: &Context, mode: ThemeMode) {
        if self.store.settings.theme == mode {
            return;
        }
        self.store.settings.theme = mode;
        self.persist();
        theme::apply(ctx, mode);
        ctx.request_repaint();
    }
}

// ---------------------------------------------------------------------------
// eframe::App
// ---------------------------------------------------------------------------

impl eframe::App for RemindersApp {
    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        let now = Utc::now();
        self.now = now;

        if self.start_hidden {
            self.start_hidden = false;
            if self.tray.is_some() {
                // O eframe mostra a janela depois de pintar o primeiro quadro e só então
                // processa os comandos de viewport; esconder aqui evita que ela apareça.
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }

        // Comandos vindos do menu da bandeja.
        let tray_commands = self.tray.as_ref().map(|t| t.poll()).unwrap_or_default();
        for command in tray_commands {
            match command {
                TrayCommand::Open => self.show_window(ctx),
                TrayCommand::New => {
                    self.show_window(ctx);
                    self.view = View::Reminders;
                    self.open_new_editor();
                }
                TrayCommand::Quit => {
                    self.allow_close = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }

        // Ações clicadas diretamente nas notificações do sistema.
        while let Ok(action) = self.action_rx.try_recv() {
            match action {
                NotifyAction::Open => self.show_window(ctx),
                NotifyAction::Check(id) => {
                    self.now = Utc::now();
                    self.check_reminder(id);
                }
            }
        }

        self.process_remote_events();
        self.process_calendar_fetch();
        self.process_free_games(ctx, self.now);
        self.process_game_images(ctx);

        // Fechar a janela: esconde na bandeja ou encerra de verdade.
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.allow_close && self.store.settings.close_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                if !self.store.settings.tray_hint_shown {
                    self.store.settings.tray_hint_shown = true;
                    let tr = self.tr();
                    let _ = self.notifier.notify_message(
                        tr.notify_category_info,
                        tr.tray_hint_title,
                        tr.tray_hint_body,
                        None,
                        tr,
                    );
                    self.persist();
                }
            } else if self.allow_close || !self.store.settings.close_to_tray {
                // Encerrando de verdade: garante que nada se perca.
                let _ = storage::save(&self.data_path, &self.store);
            }
        }

        self.tick_free_games(ctx);
        self.process_due(ctx, self.now);
        self.process_calendar_due(ctx);
        self.sync_notification_indicators(ctx);
        self.expire_toasts();
        ctx.request_repaint_after(Duration::from_secs(5));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        self.now = Utc::now();
        let ctx = ui.ctx().clone();

        egui::Panel::left("sidebar-panel")
            .exact_size(286.0)
            .resizable(false)
            .show_separator_line(true)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().sidebar)
                    .inner_margin(Margin::symmetric(18, 20)),
            )
            .show(ui, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::p().bg).inner_margin(Margin {
                left: 32,
                right: 32,
                top: 26,
                bottom: 22,
            }))
            .show(ui, |ui| self.main_area(ui));

        self.editor_modal(&ctx);
        self.event_editor_modal(&ctx);
        self.confirm_delete_modal(&ctx);
        self.confirm_delete_event_modal(&ctx);
        self.confirm_remove_pack_modal(&ctx);
        self.confirm_clear_history_modal(&ctx);
        self.pending_import_modal(&ctx);
        self.pending_event_import_modal(&ctx);
        self.settings_modal(&ctx);
        self.multi_popup_modal(&ctx);
        self.event_popup_modal(&ctx);
        self.reminder_popup_modal(&ctx);
        self.free_game_popup_modal(&ctx);
        self.file_dialog_ui(&ctx);
        self.toasts_ui(&ctx);

        self.expire_toasts();
        self.sync_notification_indicators(&ctx);
    }
}

// ---------------------------------------------------------------------------
// Barra lateral
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn sidebar(&mut self, ui: &mut Ui) {
        let tr = self.tr();
        let mut menu_import: Option<storage::BackupScope> = None;
        let mut menu_export: Option<storage::BackupScope> = None;

        egui::Panel::bottom("sidebar-footer")
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().sidebar)
                    .inner_margin(Margin {
                        left: 0,
                        right: 0,
                        top: 8,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let dots_size = 36.0;
                    let settings_width = (ui.available_width() - dots_size - 6.0).max(80.0);
                    let settings_clicked = ui
                        .allocate_ui_with_layout(
                            vec2(settings_width, 36.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.set_width(settings_width);
                                widgets::button_full(
                                    ui,
                                    &format!("⚙  {}", tr.settings),
                                    ButtonKind::Secondary,
                                    36.0,
                                )
                                .clicked()
                            },
                        )
                        .inner;
                    if settings_clicked {
                        self.settings_open = true;
                        self.settings_tab = SettingsTab::All;
                    }
                    let dots = widgets::three_dots_button(ui, ButtonKind::Secondary, dots_size)
                        .on_hover_text(tr.menu_more_actions);
                    let menu_frame = sidebar_group_popup_frame(ui);
                    egui::Popup::menu(&dots)
                        .align(egui::RectAlign::TOP_END)
                        .gap(6.0)
                        .frame(menu_frame)
                        .width(188.0)
                        .show(|ui| {
                            ui.set_min_width(174.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let import_item = widgets::nav_sub_item(
                                ui,
                                tr.menu_import,
                                None,
                                false,
                                NavTone::Neutral,
                            );
                            if import_item.clicked() {
                                menu_import = Some(storage::BackupScope::Everything);
                                ui.close();
                            }
                            if let Some(scope) = backup_scope_menu(
                                ui,
                                &import_item,
                                tr,
                                egui::RectAlign::RIGHT_START,
                                6.0,
                                250.0,
                            ) {
                                menu_import = Some(scope);
                                ui.close();
                            }
                            let export_item = widgets::nav_sub_item(
                                ui,
                                tr.menu_export,
                                None,
                                false,
                                NavTone::Neutral,
                            );
                            if export_item.clicked() {
                                menu_export = Some(storage::BackupScope::Everything);
                                ui.close();
                            }
                            if let Some(scope) = backup_scope_menu(
                                ui,
                                &export_item,
                                tr,
                                egui::RectAlign::RIGHT_START,
                                6.0,
                                250.0,
                            ) {
                                menu_export = Some(scope);
                                ui.close();
                            }
                        });
                });
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "v{}  •  {}",
                            storage::APP_VERSION,
                            tr.license_short
                        ))
                        .font(theme::regular(11.5))
                        .color(theme::p().faint),
                    );
                });
            });

        // Marca do app no topo da barra lateral.
        ui.horizontal(|ui| {
            if let Some(texture) = self.icon_texture.clone() {
                widgets::app_mark_framed(
                    ui,
                    &texture,
                    48.0,
                    theme::p().surface_3,
                    Some(theme::p().border_strong),
                );
            }
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Memori")
                        .font(theme::semibold(16.5))
                        .color(theme::p().text),
                );
                ui.label(
                    RichText::new(tr.app_tagline)
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );
            });
        });

        ui.add_space(8.0);

        if widgets::button_full(
            ui,
            &format!("+  {}", tr.new_event),
            ButtonKind::Primary,
            38.0,
        )
        .clicked()
        {
            self.open_new_event_editor(self.selected_date);
        }
        ui.add_space(6.0);
        if widgets::button_full(
            ui,
            &format!("+  {}", tr.new_reminder),
            ButtonKind::Secondary,
            38.0,
        )
        .clicked()
        {
            self.open_new_editor();
        }

        ui.add_space(6.0);

        let calendar_active = matches!(self.view, View::Calendar | View::Events | View::Calendars);
        let nav_height = ui.available_height().max(120.0);
        ScrollArea::vertical()
            .id_salt("sidebar-nav")
            .max_height(nav_height)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                widgets::nav_group(ui, |ui| {
                    if widgets::nav_section(
                        ui,
                        tr.section_calendar,
                        self.calendar_expanded,
                        calendar_active,
                    )
                    .clicked()
                    {
                        self.calendar_expanded = !self.calendar_expanded;
                    }
                    if self.calendar_expanded {
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_month,
                            None,
                            self.view == View::Calendar,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Calendar;
                        }
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_events,
                            Some(self.store.calendar_events.len()),
                            self.view == View::Events,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Events;
                        }
                        let active_packs = self
                            .builtin_packs
                            .iter()
                            .filter(|pack| {
                                calendar::pack_active(&self.store.calendar_events, pack.id)
                            })
                            .count();
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_calendars,
                            Some(active_packs),
                            self.view == View::Calendars,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::Calendars;
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let reminders_active = self.view == View::Reminders;
                    if widgets::nav_section(
                        ui,
                        tr.section_reminders,
                        self.reminders_expanded,
                        reminders_active,
                    )
                    .clicked()
                    {
                        self.reminders_expanded = !self.reminders_expanded;
                    }
                    if self.reminders_expanded {
                        let now = self.now;
                        let due_count = self.store.due_count(now);
                        let active_count = self.store.active_count();
                        let entries = [
                            (Filter::All, self.store.reminders.len()),
                            (Filter::Active, active_count),
                            (Filter::Paused, self.store.paused_count()),
                            (Filter::Due, due_count),
                        ];
                        for (filter, count) in entries {
                            let tone = if filter == Filter::Due && due_count > 0 {
                                NavTone::Danger
                            } else if filter == Filter::Active && active_count > 0 {
                                NavTone::Success
                            } else {
                                NavTone::Neutral
                            };
                            let selected = self.view == View::Reminders && self.filter == filter;
                            if widgets::nav_sub_item(
                                ui,
                                filter.label(tr),
                                Some(count),
                                selected,
                                tone,
                            )
                            .clicked()
                            {
                                self.view = View::Reminders;
                                self.filter = filter;
                            }
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let free_games_active = self.view == View::FreeGames;
                    if widgets::nav_section(
                        ui,
                        tr.section_free_games,
                        self.free_games_expanded,
                        free_games_active,
                    )
                    .clicked()
                    {
                        self.free_games_expanded = !self.free_games_expanded;
                    }
                    if self.free_games_expanded {
                        let active_offers = self
                            .free_games
                            .iter()
                            .filter(|game| game.is_active(self.now))
                            .count();
                        if widgets::nav_sub_item(
                            ui,
                            tr.nav_free_games,
                            Some(active_offers),
                            self.view == View::FreeGames,
                            NavTone::Neutral,
                        )
                        .clicked()
                        {
                            self.view = View::FreeGames;
                        }
                    }
                });

                widgets::nav_group(ui, |ui| {
                    let history_active = self.view == View::History;
                    if widgets::nav_section(
                        ui,
                        tr.section_history,
                        self.history_expanded,
                        history_active,
                    )
                    .clicked()
                    {
                        self.history_expanded = !self.history_expanded;
                    }
                    if self.history_expanded
                        && widgets::nav_sub_item(
                            ui,
                            tr.nav_history,
                            Some(self.store.notifications_history.len()),
                            history_active,
                            NavTone::Neutral,
                        )
                        .clicked()
                    {
                        self.view = View::History;
                    }
                });
                ui.add_space(4.0);
            });

        if let Some(scope) = menu_import {
            self.begin_import(scope);
        }
        if let Some(scope) = menu_export {
            self.begin_export(scope);
        }
    }
}

// ---------------------------------------------------------------------------
// Área principal
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn main_area(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if !matches!(self.view, View::Calendar) {
            self.calendar_picker_open = false;
        }
        match self.view {
            View::Calendar => self.calendar_view(ui, &ctx),
            View::Events => self.events_view(ui, &ctx),
            View::Calendars => self.calendars_view(ui, &ctx),
            View::Reminders => self.reminders_view(ui),
            View::FreeGames => self.free_games_view(ui, &ctx),
            View::History => self.history_view(ui, &ctx),
        }
    }

    fn reminders_view(&mut self, ui: &mut Ui) {
        let now = self.now;
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let due_count = self.store.due_count(now);
        let total = self.store.reminders.len();

        // Cabeçalho
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(self.filter.title(tr))
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
                let subtitle = match self.filter {
                    Filter::All => {
                        if total == 0 {
                            tr.first_reminder_hint.to_string()
                        } else if due_count > 0 {
                            let due_text = tr.needs_attention(due_count);
                            tr.total_with_due(&tr.reminders_count(total), &due_text)
                        } else {
                            tr.all_caught_up_sub(&tr.reminders_count(total))
                        }
                    }
                    Filter::Due => {
                        if due_count == 0 {
                            tr.none_due.to_string()
                        } else {
                            tr.waiting_check(due_count)
                        }
                    }
                    Filter::Active => tr.active_sub(self.store.active_count()),
                    Filter::Paused => tr.paused_sub(self.store.paused_count()),
                };
                ui.add_space(2.0);
                ui.label(
                    RichText::new(subtitle)
                        .font(theme::regular(13.5))
                        .color(theme::p().muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::chip(
                    ui,
                    &format!("📅  {}", tr.today_label_with(date_format)),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
            });
        });

        // Busca dentro da área principal, disponível em todos os filtros
        // (All, Overdue, Active e Paused).
        if total > 0 {
            ui.add_space(12.0);
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(
                        RichText::new(format!("🔍  {}", tr.search_hint))
                            .font(theme::regular(13.5))
                            .color(theme::p().faint),
                    )
                    .font(theme::regular(13.5))
                    .text_color(theme::p().text)
                    .desired_width(f32::INFINITY)
                    .frame(widgets::input_frame()),
            );
        }

        ui.add_space(16.0);

        // Banner de lembretes vencidos
        if due_count > 0 && self.filter != Filter::Due {
            let frame = egui::Frame::new()
                .fill(theme::danger_soft())
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::symmetric(16, 12))
                .stroke(Stroke::new(1.0, theme::alpha(theme::p().danger, 90)));
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("⏰")
                            .font(theme::semibold(17.0))
                            .color(theme::p().danger_bright),
                    );
                    let text = tr.needs_attention(due_count);
                    ui.label(
                        RichText::new(text)
                            .font(theme::semibold(14.0))
                            .color(theme::p().danger_bright),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.view_due,
                            ButtonKind::DangerGhost,
                            32.0,
                            12.5,
                        )
                        .clicked()
                        {
                            self.filter = Filter::Due;
                        }
                    });
                });
            });
            ui.add_space(14.0);
        }

        // Lista de lembretes
        let query = self.search.trim().to_lowercase();
        let reminders: Vec<Reminder> = {
            let mut list: Vec<Reminder> = self
                .store
                .sorted_reminders(now)
                .into_iter()
                .filter(|r| self.filter.matches(r, now))
                .filter(|r| query.is_empty() || matches_search(r, &query))
                .cloned()
                .collect();
            list.shrink_to_fit();
            list
        };

        if reminders.is_empty() {
            self.empty_state(ui, total == 0, &query);
            return;
        }

        let mut action: Option<CardAction> = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(2.0);
                for reminder in &reminders {
                    if let Some(chosen) =
                        reminder_card_ui(ui, reminder, now, tr, date_format, time_format)
                    {
                        action = Some(chosen);
                    }
                    ui.add_space(12.0);
                }
                ui.add_space(8.0);
            });

        if let Some(action) = action {
            match action {
                CardAction::Check(id) => self.check_reminder(id),
                CardAction::Edit(id) => self.open_edit_editor(id),
                CardAction::Delete(id) => self.confirm_delete = Some(id),
                CardAction::Toggle(id) => self.toggle_active(id),
                CardAction::OpenLink(link) => self.open_link(&link),
            }
        }
    }

    fn calendar_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let total_events = self.store.calendar_events.len();

        // Dispara uma transição visual sempre que o ano exibido muda.
        if self.calendar_year != self.last_year {
            let direction = if self.calendar_year > self.last_year {
                1
            } else {
                -1
            };
            self.year_transition = Some(YearTransition {
                old_year: self.last_year,
                direction,
                started: Instant::now(),
            });
            self.last_year = self.calendar_year;
        }
        let year_anim = self.year_transition.and_then(|transition| {
            let progress = (transition.started.elapsed().as_secs_f32() / 0.55).clamp(0.0, 1.0);
            if progress >= 1.0 {
                self.year_transition = None;
                None
            } else {
                ctx.request_repaint();
                let eased = 1.0 - (1.0 - progress).powi(3);
                Some((transition.old_year, transition.direction, eased))
            }
        });

        // Cabeçalho
        let mut month_button_rect: Option<Rect> = None;
        let mut suppress_calendar_click = false;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr.calendar_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.new_event),
                    ButtonKind::Primary,
                    38.0,
                    13.0,
                )
                .clicked()
                {
                    self.calendar_picker_open = false;
                    self.open_new_event_editor(self.selected_date);
                }
                ui.add_space(6.0);
                if widgets::button_sized(ui, tr.calendar_today, ButtonKind::Secondary, 38.0, 13.0)
                    .clicked()
                {
                    let now = Local::now().date_naive();
                    self.selected_date = now;
                    self.calendar_year = now.year();
                    self.calendar_month = now.month();
                    self.calendar_picker_open = false;
                }
                ui.add_space(8.0);
                if widgets::icon_button(ui, "›", ButtonKind::Ghost, 34.0)
                    .on_hover_text(tr.next_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 12 {
                        self.calendar_month = 1;
                        self.calendar_year += 1;
                    } else {
                        self.calendar_month += 1;
                    }
                    self.calendar_picker_open = false;
                }
                let month_response = month_year_button(
                    ui,
                    &tr.month_name_cap(self.calendar_month),
                    self.calendar_year,
                    year_anim,
                )
                .on_hover_text(tr.month_picker_hint);
                if month_response.clicked() {
                    self.calendar_picker_open = !self.calendar_picker_open;
                    self.calendar_picker_year = self.calendar_year;
                    self.calendar_picker_transition = None;
                }
                month_button_rect = Some(month_response.rect);
                if widgets::icon_button(ui, "‹", ButtonKind::Ghost, 34.0)
                    .on_hover_text(tr.prev_month_hint)
                    .clicked()
                {
                    if self.calendar_month == 1 {
                        self.calendar_month = 12;
                        self.calendar_year -= 1;
                    } else {
                        self.calendar_month -= 1;
                    }
                    self.calendar_picker_open = false;
                }
            });
        });
        ui.add_space(3.0);
        ui.add(
            Label::new(
                RichText::new(tr.calendar_sub(total_events))
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );

        if self.calendar_picker_open {
            if self.settings_open
                || self.editor.is_some()
                || self.event_editor.is_some()
                || self.file_dialog.is_some()
            {
                self.calendar_picker_open = false;
                self.calendar_picker_transition = None;
            } else if let Some(anchor) = month_button_rect {
                let picker_width = 292.0;
                let inner_width = picker_width - 24.0;
                let screen = ctx.content_rect();
                let x = (anchor.center().x - picker_width / 2.0).clamp(
                    screen.left() + 8.0,
                    (screen.right() - picker_width - 8.0).max(screen.left() + 8.0),
                );
                let y =
                    (anchor.bottom() + 6.0).min((screen.bottom() - 230.0).max(screen.top() + 8.0));
                let picker_anim = self.calendar_picker_transition.and_then(|transition| {
                    let progress =
                        (transition.started.elapsed().as_secs_f32() / 0.35).clamp(0.0, 1.0);
                    if progress >= 1.0 {
                        self.calendar_picker_transition = None;
                        None
                    } else {
                        ctx.request_repaint();
                        let eased = 1.0 - (1.0 - progress).powi(3);
                        Some((transition.old_year, transition.direction, eased))
                    }
                });
                let mut picker_year = self.calendar_picker_year;
                let mut chosen_month: Option<u32> = None;
                let area_response = egui::Area::new(Id::unique("calendar-month-picker"))
                    .order(Order::Foreground)
                    .fixed_pos(pos2(x, y))
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::same(12))
                            .stroke(Stroke::new(1.0, theme::p().border_strong))
                            .shadow(Shadow {
                                offset: [0, 10],
                                blur: 30,
                                spread: 0,
                                color: theme::p().shadow,
                            })
                            .show(ui, |ui| {
                                ui.set_width(inner_width);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 4.0;
                                    if widgets::icon_button(ui, "‹", ButtonKind::Ghost, 30.0)
                                        .on_hover_text(tr.prev_year_hint)
                                        .clicked()
                                    {
                                        picker_year -= 1;
                                    }
                                    let center_width = (ui.available_width() - 34.0).max(60.0);
                                    ui.allocate_ui_with_layout(
                                        vec2(center_width, 30.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            picker_year_label(ui, picker_year, picker_anim);
                                        },
                                    );
                                    if widgets::icon_button(ui, "›", ButtonKind::Ghost, 30.0)
                                        .on_hover_text(tr.next_year_hint)
                                        .clicked()
                                    {
                                        picker_year += 1;
                                    }
                                });
                                ui.add_space(6.0);
                                let cell_width = ((inner_width - 12.0) / 3.0).floor();
                                for row in 0..4u32 {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        for col in 0..3u32 {
                                            let month = row * 3 + col + 1;
                                            let selected = month == self.calendar_month
                                                && picker_year == self.calendar_year;
                                            let kind = if selected {
                                                ButtonKind::Primary
                                            } else {
                                                ButtonKind::Secondary
                                            };
                                            ui.allocate_ui_with_layout(
                                                vec2(cell_width, 32.0),
                                                Layout::left_to_right(Align::Center),
                                                |ui| {
                                                    if widgets::button_full(
                                                        ui,
                                                        &tr.month_name_cap(month),
                                                        kind,
                                                        32.0,
                                                    )
                                                    .clicked()
                                                    {
                                                        chosen_month = Some(month);
                                                    }
                                                },
                                            );
                                        }
                                    });
                                    if row < 3 {
                                        ui.add_space(6.0);
                                    }
                                }
                            });
                    });
                let popup_rect = area_response.response.rect;
                if let Some(month) = chosen_month {
                    self.calendar_year = picker_year;
                    self.calendar_month = month;
                    self.calendar_picker_year = picker_year;
                    self.calendar_picker_open = false;
                    self.calendar_picker_transition = None;
                } else {
                    if picker_year != self.calendar_picker_year {
                        self.calendar_picker_transition = Some(YearTransition {
                            old_year: self.calendar_picker_year,
                            direction: if picker_year > self.calendar_picker_year {
                                1
                            } else {
                                -1
                            },
                            started: Instant::now(),
                        });
                    }
                    self.calendar_picker_year = picker_year;
                    let escape = ctx.input(|i| i.key_pressed(Key::Escape));
                    let clicked_outside = ctx.input(|i| {
                        i.pointer.any_click()
                            && i.pointer.interact_pos().is_some_and(|pos| {
                                !popup_rect.contains(pos) && !anchor.contains(pos)
                            })
                    });
                    if escape || clicked_outside {
                        self.calendar_picker_open = false;
                        self.calendar_picker_transition = None;
                        suppress_calendar_click = clicked_outside;
                    }
                }
            }
        } else {
            self.calendar_picker_year = self.calendar_year;
            self.calendar_picker_transition = None;
        }

        ui.add_space(14.0);

        let year = self.calendar_year;
        let month = self.calendar_month;
        let selected_date = self.selected_date;
        let available = ui.available_width();
        let panel_width = 300.0;
        let gap = 20.0;
        let grid_width = (available - panel_width - gap).max(380.0);
        let cell_gap = 5.0;
        let cell_width = ((grid_width - cell_gap * 6.0) / 7.0).floor().max(36.0);
        let cell_height = 76.0;
        let grid_height = 22.0 + 4.0 + 6.0 * (cell_height + cell_gap);

        let mut clicked_date: Option<NaiveDate> = None;
        let mut new_event_date: Option<NaiveDate> = None;
        let mut card_action: Option<CardAction> = None;
        let mut grid_rect = Rect::NOTHING;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let grid_response = ui.scope(|ui| {
                if let Some((_, _, eased)) = year_anim {
                    ui.set_opacity(0.25 + 0.75 * eased);
                }
                ui.allocate_ui_with_layout(
                    vec2(grid_width, grid_height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // Dias da semana
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = cell_gap;
                            for index in 0..7 {
                                let (rect, _) =
                                    ui.allocate_exact_size(vec2(cell_width, 22.0), Sense::hover());
                                let galley = ui.painter().layout_no_wrap(
                                    tr.weekday_short(index).to_string(),
                                    theme::semibold(11.5),
                                    theme::p().muted,
                                );
                                ui.painter().galley(
                                    pos2(
                                        rect.center().x - galley.size().x / 2.0,
                                        rect.center().y - galley.size().y / 2.0,
                                    ),
                                    galley,
                                    theme::p().muted,
                                );
                            }
                        });
                        ui.add_space(4.0);

                        let first = NaiveDate::from_ymd_opt(year, month, 1)
                            .unwrap_or_else(|| Local::now().date_naive());
                        let offset = first.weekday().num_days_from_monday() as i64;
                        let grid_start = first - ChronoDuration::days(offset);
                        let palette = theme::p();

                        for week in 0..6 {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = cell_gap;
                                for day in 0..7 {
                                    let date = grid_start
                                        + ChronoDuration::days(i64::from(week * 7 + day));
                                    let events: Vec<(String, u32, u32)> = self
                                        .store
                                        .events_on(date)
                                        .into_iter()
                                        .map(|e| (e.title.clone(), e.hour, e.minute))
                                        .collect();
                                    let (rect, response) = ui.allocate_exact_size(
                                        vec2(cell_width, cell_height),
                                        Sense::click(),
                                    );
                                    let selected = date == selected_date;
                                    let is_today = date == today;
                                    let in_month = date.month() == month && date.year() == year;
                                    let hovered = response.hovered();

                                    let fill = if selected {
                                        theme::alpha(
                                            palette.accent,
                                            if palette.dark { 46 } else { 26 },
                                        )
                                    } else if hovered {
                                        palette.surface_2
                                    } else if in_month {
                                        palette.surface
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let painter = ui.painter().clone();
                                    if fill != Color32::TRANSPARENT {
                                        painter.rect_filled(rect, theme::rounded(10), fill);
                                    }
                                    let stroke = if selected {
                                        Some(Stroke::new(1.5, palette.accent))
                                    } else if is_today {
                                        Some(Stroke::new(1.0, theme::alpha(palette.accent, 160)))
                                    } else if in_month {
                                        Some(Stroke::new(1.0, palette.border))
                                    } else {
                                        None
                                    };
                                    if let Some(stroke) = stroke {
                                        painter.rect_stroke(
                                            rect,
                                            theme::rounded(10),
                                            stroke,
                                            egui::StrokeKind::Inside,
                                        );
                                    }

                                    let day_color = if selected {
                                        palette.text
                                    } else if is_today {
                                        palette.accent_hover
                                    } else if in_month {
                                        palette.text_soft
                                    } else {
                                        palette.faint
                                    };
                                    let number_font = if is_today || selected {
                                        theme::semibold(13.5)
                                    } else {
                                        theme::regular(13.0)
                                    };
                                    let number = painter.layout_no_wrap(
                                        date.day().to_string(),
                                        number_font,
                                        day_color,
                                    );
                                    painter.galley(
                                        pos2(rect.left() + 8.0, rect.top() + 5.0),
                                        number,
                                        day_color,
                                    );
                                    if is_today {
                                        let dot = pos2(rect.right() - 10.0, rect.top() + 12.0);
                                        painter.circle_filled(dot, 2.6, palette.accent);
                                    }

                                    let max_chars =
                                        (((cell_width - 18.0) / 5.7).floor() as usize).max(3);
                                    for (index, (title, _, _)) in events.iter().take(2).enumerate()
                                    {
                                        let chip_top = rect.top() + 26.0 + index as f32 * 17.0;
                                        let chip_rect = Rect::from_min_max(
                                            pos2(rect.left() + 5.0, chip_top),
                                            pos2(rect.right() - 5.0, chip_top + 14.0),
                                        );
                                        let chip_bg = if selected {
                                            theme::alpha(palette.accent, 90)
                                        } else {
                                            theme::accent_soft()
                                        };
                                        painter.rect_filled(chip_rect, theme::rounded(5), chip_bg);
                                        let chip_text = truncate_chars(title, max_chars);
                                        let chip_color = if selected {
                                            palette.text
                                        } else {
                                            palette.accent_hover
                                        };
                                        let galley = painter.layout_no_wrap(
                                            chip_text,
                                            theme::medium(9.8),
                                            chip_color,
                                        );
                                        let clipped = painter.with_clip_rect(chip_rect);
                                        clipped.galley(
                                            pos2(
                                                chip_rect.left() + 4.0,
                                                chip_rect.center().y - galley.size().y / 2.0,
                                            ),
                                            galley,
                                            chip_color,
                                        );
                                    }
                                    if events.len() > 2 {
                                        let more = painter.layout_no_wrap(
                                            format!("+{}", events.len() - 2),
                                            theme::semibold(9.5),
                                            palette.muted,
                                        );
                                        painter.galley(
                                            pos2(
                                                rect.left() + 8.0,
                                                rect.top() + 26.0 + 2.0 * 17.0 + 1.0,
                                            ),
                                            more,
                                            palette.muted,
                                        );
                                    }

                                    let response =
                                        response.on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if response.clicked() && !suppress_calendar_click {
                                        clicked_date = Some(date);
                                    }
                                    if response.double_clicked() && !suppress_calendar_click {
                                        new_event_date = Some(date);
                                    }
                                }
                            });
                            ui.add_space(cell_gap);
                        }

                        if total_events == 0 {
                            ui.add_space(10.0);
                            ui.add(
                                Label::new(
                                    RichText::new(format!(
                                        "{} — {}",
                                        tr.calendar_empty_title, tr.calendar_empty_body
                                    ))
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                        }
                    },
                )
            });
            grid_rect = grid_response.response.rect;
            if let Some((_, _, eased)) = year_anim {
                let glow = theme::alpha(theme::p().accent, ((1.0 - eased) * 140.0) as u8);
                ui.painter().rect_stroke(
                    grid_rect.expand(2.0),
                    theme::rounded(14),
                    Stroke::new(2.0, glow),
                    egui::StrokeKind::Outside,
                );
            }

            ui.add_space(gap);

            let day_events: Vec<CalendarEvent> = self
                .store
                .events_on(selected_date)
                .into_iter()
                .cloned()
                .collect();
            ui.allocate_ui_with_layout(
                vec2(panel_width, grid_height),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(panel_width);
                    ui.set_min_height(grid_height);
                    ui.set_max_height(grid_height);
                    ui.label(
                        RichText::new(tr.format_date_long_with(selected_date, date_format))
                            .font(theme::semibold(15.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(8.0);

                    let footer_height = 36.0 + 8.0;
                    let body_height = (ui.available_height() - footer_height).max(80.0);
                    ui.allocate_ui_with_layout(
                        vec2(panel_width, body_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(panel_width);
                            ui.set_min_height(body_height);
                            ui.set_max_height(body_height);
                            if day_events.is_empty() {
                                egui::Frame::new()
                                    .fill(theme::p().surface)
                                    .corner_radius(theme::rounded(14))
                                    .inner_margin(Margin::same(16))
                                    .stroke(Stroke::new(1.0, theme::p().border))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("📅")
                                                .font(theme::semibold(22.0))
                                                .color(theme::p().faint),
                                        );
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(tr.selected_day_empty)
                                                .font(theme::regular(13.0))
                                                .color(theme::p().muted),
                                        );
                                    });
                            } else {
                                ScrollArea::vertical()
                                    .id_salt("calendar-day-scroll")
                                    .auto_shrink([false, false])
                                    .max_height(body_height)
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        for event in &day_events {
                                            egui::Frame::new()
                                                .fill(theme::p().surface)
                                                .corner_radius(theme::rounded(14))
                                                .inner_margin(Margin::same(12))
                                                .stroke(Stroke::new(1.0, theme::p().border))
                                                .show(ui, |ui| {
                                                    ui.set_width(ui.available_width());
                                                    if let Some(url) = &event.image {
                                                        if let Some(texture) =
                                                            self.texture_for_image(ctx, url)
                                                        {
                                                            let width = ui.available_width();
                                                            draw_cover_image(
                                                                ui,
                                                                &texture,
                                                                vec2(width, 118.0),
                                                            );
                                                            ui.add_space(8.0);
                                                        }
                                                    }
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = 6.0;
                                                        widgets::chip(
                                                            ui,
                                                            &tr.format_time_with(
                                                                event.hour,
                                                                event.minute,
                                                                time_format,
                                                            ),
                                                            theme::p().accent_hover,
                                                            theme::accent_soft(),
                                                            Some(theme::alpha(
                                                                theme::p().accent,
                                                                70,
                                                            )),
                                                        );
                                                        if let Some(source) =
                                                            tr.event_source(event.source.as_deref())
                                                        {
                                                            widgets::chip(
                                                                ui,
                                                                &source,
                                                                theme::p().muted,
                                                                theme::p().surface_2,
                                                                Some(theme::p().border),
                                                            );
                                                        }
                                                    });
                                                    ui.add_space(6.0);
                                                    ui.add(
                                                        Label::new(
                                                            RichText::new(&event.title)
                                                                .font(theme::semibold(14.5))
                                                                .color(theme::p().text),
                                                        )
                                                        .wrap(),
                                                    );
                                                    if !event.description.is_empty() {
                                                        ui.add_space(3.0);
                                                        ui.add(
                                                            Label::new(
                                                                RichText::new(&event.description)
                                                                    .font(theme::regular(12.5))
                                                                    .color(theme::p().muted),
                                                            )
                                                            .wrap(),
                                                        );
                                                    }
                                                    ui.add_space(8.0);
                                                    ui.horizontal(|ui| {
                                                        if widgets::button_sized(
                                                            ui,
                                                            tr.edit,
                                                            ButtonKind::Secondary,
                                                            30.0,
                                                            12.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            card_action =
                                                                Some(CardAction::Edit(event.id));
                                                        }
                                                        if widgets::button_sized(
                                                            ui,
                                                            tr.delete_confirm,
                                                            ButtonKind::DangerGhost,
                                                            30.0,
                                                            12.0,
                                                        )
                                                        .clicked()
                                                        {
                                                            card_action =
                                                                Some(CardAction::Delete(event.id));
                                                        }
                                                    });
                                                });
                                            ui.add_space(10.0);
                                        }
                                    });
                            }
                        },
                    );

                    ui.add_space((ui.available_height() - 36.0).max(8.0));
                    if widgets::button_full(
                        ui,
                        &format!("+  {}", tr.new_event_on_day),
                        ButtonKind::Secondary,
                        36.0,
                    )
                    .clicked()
                    {
                        new_event_date = Some(selected_date);
                    }
                },
            );
        });

        if let Some(date) = clicked_date {
            self.selected_date = date;
            if date.month() != self.calendar_month || date.year() != self.calendar_year {
                self.calendar_year = date.year();
                self.calendar_month = date.month();
            }
        }
        if let Some(date) = new_event_date {
            self.selected_date = date;
            self.open_new_event_editor(date);
        }
        if let Some(action) = card_action {
            match action {
                CardAction::Edit(id) => self.open_edit_event_editor(id),
                CardAction::Delete(id) => self.confirm_delete_event = Some(id),
                _ => {}
            }
        }
    }

    fn calendars_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let total_events = self.store.calendar_events.len();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr.calendars_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::chip(
                    ui,
                    &format!("📅  {}", tr.events_count(total_events)),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
            });
        });
        ui.add_space(3.0);
        ui.add(
            Label::new(
                RichText::new(tr.calendars_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );

        ui.add_space(14.0);

        let packs = self.builtin_packs.clone();
        let mut activate_pack: Option<String> = None;
        let mut remove_pack: Option<String> = None;
        let mut start_url = false;
        let mut pick_file = false;
        let mut export_events = false;

        ScrollArea::vertical()
            .id_salt("calendars-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                widgets::section_label(ui, tr.section_import_calendar);
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::p().surface)
                    .corner_radius(theme::rounded(14))
                    .inner_margin(Margin::symmetric(16, 14))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        modal_label(ui, tr.import_url_label);
                        widgets::text_input(ui, &mut self.calendar_url, tr.import_url_hint);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let label = if self.calendar_fetching {
                                tr.import_fetching
                            } else {
                                tr.import_url_button
                            };
                            if widgets::button_sized(
                                ui,
                                &format!("🌐  {label}"),
                                ButtonKind::Primary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                                && !self.calendar_fetching
                            {
                                start_url = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("📂  {}", tr.import_file_button),
                                ButtonKind::Secondary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                            {
                                pick_file = true;
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("📤  {}", tr.export_events_button),
                                ButtonKind::Secondary,
                                36.0,
                                12.5,
                            )
                            .clicked()
                            {
                                export_events = true;
                            }
                        });
                        ui.add_space(6.0);
                        ui.add(
                            Label::new(
                                RichText::new(tr.calendar_import_hint)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                            )
                            .wrap(),
                        );
                    });

                ui.add_space(16.0);
                widgets::section_label(ui, tr.section_builtin_calendars);
                ui.add_space(4.0);

                for pack in &packs {
                    let active = calendar::pack_active(&self.store.calendar_events, pack.id);
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::symmetric(16, 14))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(pack.name)
                                            .font(theme::semibold(15.0))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(pack.description)
                                                .font(theme::regular(12.5))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(tr.events_count(pack.events.len()))
                                            .font(theme::regular(11.5))
                                            .color(theme::p().faint),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if active {
                                        if widgets::button_sized(
                                            ui,
                                            tr.builtin_remove,
                                            ButtonKind::DangerGhost,
                                            34.0,
                                            12.5,
                                        )
                                        .clicked()
                                        {
                                            remove_pack = Some(pack.id.to_string());
                                        }
                                        widgets::chip(
                                            ui,
                                            &format!("✓  {}", tr.builtin_active),
                                            theme::p().success_bright,
                                            theme::p().surface_2,
                                            Some(theme::alpha(theme::p().success, 120)),
                                        );
                                    } else if widgets::button_sized(
                                        ui,
                                        tr.builtin_activate,
                                        ButtonKind::Primary,
                                        34.0,
                                        12.5,
                                    )
                                    .clicked()
                                    {
                                        activate_pack = Some(pack.id.to_string());
                                    }
                                });
                            });
                        });
                    ui.add_space(10.0);
                }

                ui.add_space(12.0);
            });

        if let Some(pack_id) = activate_pack {
            self.activate_builtin(&pack_id);
        }
        if let Some(pack_id) = remove_pack {
            self.confirm_remove_pack = Some(pack_id);
        }
        if start_url {
            self.start_calendar_fetch(ctx);
        }
        if pick_file {
            self.begin_calendar_import_file();
        }
        if export_events {
            self.begin_calendar_export();
        }
    }

    fn events_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let total_events = self.store.calendar_events.len();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr.events_title)
                    .font(theme::bold(25.0))
                    .color(theme::p().text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.new_event),
                    ButtonKind::Primary,
                    38.0,
                    13.0,
                )
                .clicked()
                {
                    self.open_new_event_editor(today);
                }
                widgets::chip(
                    ui,
                    &format!("📌  {}", tr.events_count(total_events)),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
            });
        });
        ui.add_space(3.0);
        ui.add(
            Label::new(
                RichText::new(tr.events_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("📆  {}", tr.events_sort_label))
                    .font(theme::semibold(12.0))
                    .color(theme::p().muted),
            );
            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
            for (sort, label) in [
                (EventSort::Upcoming, tr.events_sort_upcoming),
                (EventSort::MonthAscending, tr.events_sort_month_asc),
            ] {
                if widgets::selectable_chip(ui, label, self.event_sort == sort).clicked() {
                    self.event_sort = sort;
                }
            }
        });
        ui.add_space(14.0);

        let mut edit_event: Option<Uuid> = None;
        let mut delete_event: Option<Uuid> = None;
        let mut create_event = false;

        ScrollArea::vertical()
            .id_salt("events-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                widgets::section_label(ui, tr.section_my_events);
                ui.add_space(4.0);

                if self.store.calendar_events.is_empty() {
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::same(18))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new(tr.no_events_yet)
                                    .font(theme::regular(13.0))
                                    .color(theme::p().muted),
                            );
                            ui.add_space(10.0);
                            if widgets::button_sized(
                                ui,
                                &format!("+  {}", tr.new_event),
                                ButtonKind::Primary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                create_event = true;
                            }
                        });
                } else {
                    let event_sort = self.event_sort;
                    let events: Vec<CalendarEvent> = self
                        .store
                        .sorted_events_by(today, event_sort)
                        .into_iter()
                        .cloned()
                        .collect();
                    for event in &events {
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if let Some(url) = &event.image {
                                        if let Some(texture) = self.texture_for_image(ctx, url) {
                                            draw_cover_image(ui, &texture, vec2(96.0, 60.0));
                                            ui.add_space(4.0);
                                        }
                                    }
                                    ui.vertical(|ui| {
                                        ui.add(
                                            Label::new(
                                                RichText::new(&event.title)
                                                    .font(theme::semibold(14.0))
                                                    .color(theme::p().text),
                                            )
                                            .wrap(),
                                        );
                                        let display_date = match event_sort {
                                            EventSort::Upcoming => event.next_occurrence(today),
                                            EventSort::MonthAscending => event
                                                .date_in_year(today.year())
                                                .or_else(|| event.next_occurrence(today)),
                                        };
                                        let date_text = display_date
                                            .map(|d| tr.format_date_short_with(d, date_format))
                                            .unwrap_or_else(|| tr.every_year.to_string());
                                        ui.label(
                                            RichText::new(format!(
                                                "{}  •  {}",
                                                date_text,
                                                tr.format_time_with(
                                                    event.hour,
                                                    event.minute,
                                                    time_format
                                                )
                                            ))
                                            .font(theme::regular(12.0))
                                            .color(theme::p().accent_hover),
                                        );
                                        if !event.description.is_empty() {
                                            ui.add(
                                                Label::new(
                                                    RichText::new(&event.description)
                                                        .font(theme::regular(12.0))
                                                        .color(theme::p().muted),
                                                )
                                                .wrap(),
                                            );
                                        }
                                        if let Some(source) =
                                            tr.event_source(event.source.as_deref())
                                        {
                                            ui.add_space(3.0);
                                            widgets::chip(
                                                ui,
                                                &source,
                                                theme::p().muted,
                                                theme::p().surface_2,
                                                Some(theme::p().border),
                                            );
                                        }
                                    });
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if widgets::button_sized(
                                            ui,
                                            tr.delete_confirm,
                                            ButtonKind::DangerGhost,
                                            30.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            delete_event = Some(event.id);
                                        }
                                        if widgets::button_sized(
                                            ui,
                                            tr.edit,
                                            ButtonKind::Secondary,
                                            30.0,
                                            12.0,
                                        )
                                        .clicked()
                                        {
                                            edit_event = Some(event.id);
                                        }
                                    });
                                });
                            });
                        ui.add_space(8.0);
                    }
                }
                ui.add_space(12.0);
            });

        if let Some(id) = edit_event {
            self.open_edit_event_editor(id);
        }
        if let Some(id) = delete_event {
            self.confirm_delete_event = Some(id);
        }
        if create_event {
            self.open_new_event_editor(today);
        }
    }

    fn history_view(&mut self, ui: &mut Ui, ctx: &Context) {
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let total = self.store.notifications_history.len();
        let mut clear_clicked = false;
        let mut open_link: Option<String> = None;
        let mut remove_id: Option<Uuid> = None;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(tr.history_title)
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if total == 0 {
                    widgets::button_disabled(ui, &format!("🗑  {}", tr.history_clear), 38.0, 13.0);
                } else if widgets::button_sized(
                    ui,
                    &format!("🗑  {}", tr.history_clear),
                    ButtonKind::DangerGhost,
                    38.0,
                    13.0,
                )
                .clicked()
                {
                    clear_clicked = true;
                }
                widgets::chip(
                    ui,
                    &format!("🕘  {}", tr.history_count(total)),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
            });
        });
        ui.add_space(3.0);
        ui.add(
            Label::new(
                RichText::new(tr.history_subtitle)
                    .font(theme::regular(13.5))
                    .color(theme::p().muted),
            )
            .wrap(),
        );
        ui.add_space(14.0);

        if clear_clicked {
            self.confirm_clear_history = true;
        }

        egui::Frame::new()
            .fill(theme::p().surface)
            .corner_radius(theme::rounded(12))
            .inner_margin(Margin::symmetric(14, 11))
            .stroke(Stroke::new(1.0, theme::p().border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    ui.label(
                        RichText::new(tr.history_filter_kind)
                            .font(theme::semibold(11.5))
                            .color(theme::p().muted),
                    );
                    for option in HistoryKindFilter::ALL {
                        if widgets::selectable_chip(
                            ui,
                            option.label(tr),
                            self.history_kind == option,
                        )
                        .clicked()
                        {
                            self.history_kind = option;
                        }
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                    ui.label(
                        RichText::new(tr.history_filter_date)
                            .font(theme::semibold(11.5))
                            .color(theme::p().muted),
                    );
                    for option in HistoryDateFilter::ALL {
                        if widgets::selectable_chip(
                            ui,
                            option.label(tr),
                            self.history_date == option,
                        )
                        .clicked()
                        {
                            self.history_date = option;
                        }
                    }
                });
            });
        ui.add_space(12.0);

        let now = Utc::now();
        let today = now.with_timezone(&Local).date_naive();
        let records: Vec<NotificationRecord> = {
            let kind_filter = self.history_kind;
            let date_filter = self.history_date;
            let mut list: Vec<NotificationRecord> = self
                .store
                .notifications_history
                .iter()
                .filter(|record| match kind_filter {
                    HistoryKindFilter::All => true,
                    HistoryKindFilter::Kind(kind) => record.kind == kind,
                })
                .filter(|record| {
                    let local = record.occurred_at.with_timezone(&Local);
                    match date_filter {
                        HistoryDateFilter::All => true,
                        HistoryDateFilter::Today => local.date_naive() == today,
                        HistoryDateFilter::Last7Days => {
                            record.occurred_at >= now - ChronoDuration::days(7)
                        }
                        HistoryDateFilter::Last30Days => {
                            record.occurred_at >= now - ChronoDuration::days(30)
                        }
                        HistoryDateFilter::ThisYear => local.year() == today.year(),
                    }
                })
                .cloned()
                .collect();
            list.sort_by(|a, b| b.occurred_at.cmp(&a.occurred_at));
            list
        };

        if total == 0 {
            egui::Frame::new()
                .fill(theme::p().surface)
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, theme::p().border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!("🕘  {}", tr.history_empty_title))
                            .font(theme::semibold(15.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(4.0);
                    ui.add(
                        Label::new(
                            RichText::new(tr.history_empty_body)
                                .font(theme::regular(13.0))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                });
        } else if records.is_empty() {
            egui::Frame::new()
                .fill(theme::p().surface)
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::same(20))
                .stroke(Stroke::new(1.0, theme::p().border))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(tr.history_no_match)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    );
                });
        } else {
            ScrollArea::vertical()
                .id_salt("history-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                    for record in &records {
                        let (glyph, fg, bg, stroke_color) = match record.kind {
                            NotificationKind::Reminder => (
                                "⏰",
                                theme::p().warning,
                                theme::alpha(theme::p().warning, 34),
                                theme::alpha(theme::p().warning, 90),
                            ),
                            NotificationKind::Calendar => (
                                "📅",
                                theme::p().accent_hover,
                                theme::accent_soft(),
                                theme::alpha(theme::p().accent, 80),
                            ),
                            NotificationKind::FreeGame => (
                                "🎁",
                                theme::p().success,
                                theme::alpha(theme::p().success, 34),
                                theme::alpha(theme::p().success, 90),
                            ),
                        };
                        let texture = match record.kind {
                            NotificationKind::FreeGame => {
                                if let Some(url) = record.image_url.as_deref() {
                                    if freegames::is_safe_http_url(url) {
                                        self.request_history_image(ctx, record.id, url);
                                        self.history_images
                                            .get(&history_image_key(record.id))
                                            .map(|(_, texture)| texture.clone())
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            }
                            NotificationKind::Calendar => record
                                .image_url
                                .as_deref()
                                .and_then(|url| self.texture_for_image(ctx, url)),
                            NotificationKind::Reminder => None,
                        };
                        egui::Frame::new()
                            .fill(theme::p().surface)
                            .corner_radius(theme::rounded(14))
                            .inner_margin(Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_top(|ui| {
                                    notification_thumb_ui(
                                        ui,
                                        texture.as_ref(),
                                        glyph,
                                        fg,
                                        bg,
                                        vec2(124.0, 86.0),
                                    );
                                    ui.add_space(12.0);
                                    ui.vertical(|ui| {
                                        ui.set_width(ui.available_width());
                                        let chip_label =
                                            if record.kind == NotificationKind::FreeGame {
                                                tr.notification_kind_label(record.kind).to_string()
                                            } else {
                                                format!(
                                                    "{glyph}  {}",
                                                    tr.notification_kind_label(record.kind)
                                                )
                                            };
                                        ui.horizontal(|ui| {
                                            widgets::category_chip(
                                                ui,
                                                &chip_label,
                                                fg,
                                                bg,
                                                Some(stroke_color),
                                            );
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    if widgets::button_sized(
                                                        ui,
                                                        &format!("🗑  {}", tr.history_remove),
                                                        ButtonKind::DangerGhost,
                                                        26.0,
                                                        11.5,
                                                    )
                                                    .clicked()
                                                    {
                                                        remove_id = Some(record.id);
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(6.0);
                                        ui.add(
                                            Label::new(
                                                RichText::new(&record.title)
                                                    .font(theme::semibold(14.5))
                                                    .color(theme::p().text),
                                            )
                                            .wrap(),
                                        );
                                        ui.add_space(2.0);
                                        ui.label(
                                            RichText::new(tr.format_local_full_with(
                                                record.occurred_at,
                                                date_format,
                                                time_format,
                                            ))
                                            .font(theme::regular(12.0))
                                            .color(theme::p().muted),
                                        );
                                        if !record.body.trim().is_empty() {
                                            ui.add_space(5.0);
                                            ui.add(
                                                Label::new(
                                                    RichText::new(&record.body)
                                                        .font(theme::regular(13.0))
                                                        .color(theme::p().text_soft),
                                                )
                                                .wrap(),
                                            );
                                        }
                                        if let Some(link) = record
                                            .link
                                            .as_deref()
                                            .map(str::trim)
                                            .filter(|link| !link.is_empty())
                                        {
                                            ui.add_space(6.0);
                                            let shown = display_link(link);
                                            if widgets::chip_link(
                                                ui,
                                                &format!("🔗  {shown}"),
                                                theme::p().cyan,
                                                theme::cyan_soft(),
                                                theme::alpha(theme::p().cyan, 54),
                                            )
                                            .on_hover_text(tr.open_link_hint)
                                            .clicked()
                                            {
                                                open_link = Some(link.to_string());
                                            }
                                        }
                                    });
                                });
                            });
                        ui.add_space(8.0);
                    }
                    ui.add_space(4.0);
                });
        }

        if let Some(id) = remove_id {
            self.store
                .notifications_history
                .retain(|record| record.id != id);
            self.prune_game_images();
            self.persist();
            let message = self.tr().history_removed_toast;
            self.toast(ToastKind::Info, message);
        }
        if let Some(link) = open_link {
            self.open_link(&link);
        }
    }

    fn free_games_view(&mut self, ui: &mut Ui, ctx: &Context) {
        if !self.free_games_fetching && self.free_games_last_attempt.is_none() {
            self.start_free_games_fetch(ctx, false);
        }
        self.queue_game_images(ctx);
        let textures: HashMap<String, TextureHandle> = self
            .game_images
            .iter()
            .map(|(id, (_, texture))| (id.clone(), texture.clone()))
            .collect();
        let tr = self.tr();
        let now = self.now;
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let fg_settings = self.store.settings.free_games.clone();
        let alerts_enabled = fg_settings.enabled;
        let filters_active =
            fg_settings.platform != PlatformFilter::All || !fg_settings.excluded_stores.is_empty();
        let active_count = self
            .free_games
            .iter()
            .filter(|game| game.is_active(now) && game.matches_settings(&fg_settings))
            .count();
        let mut new_alerts_enabled: Option<bool> = None;
        let mut refresh = false;
        let mut open_url: Option<String> = None;

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(tr.free_games_title)
                        .font(theme::bold(25.0))
                        .color(theme::p().text),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(tr.free_games_subtitle)
                        .font(theme::regular(13.5))
                        .color(theme::p().muted),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if self.free_games_fetching {
                    tr.free_games_refreshing
                } else {
                    tr.free_games_refresh
                };
                if widgets::button_sized(
                    ui,
                    &format!("🔄  {label}"),
                    ButtonKind::Secondary,
                    38.0,
                    13.0,
                )
                .clicked()
                    && !self.free_games_fetching
                {
                    refresh = true;
                }
                widgets::chip(
                    ui,
                    &format!("🎁  {}", tr.free_games_active_count(active_count)),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
                if filters_active {
                    widgets::chip(
                        ui,
                        &format!("⚙  {}", tr.free_games_filters_active),
                        theme::p().accent_hover,
                        theme::accent_soft(),
                        Some(theme::alpha(theme::p().accent, 70)),
                    );
                }
            });
        });

        ui.add_space(14.0);

        egui::Frame::new()
            .fill(theme::accent_soft())
            .corner_radius(theme::rounded(12))
            .inner_margin(Margin::symmetric(14, 11))
            .stroke(Stroke::new(1.0, theme::alpha(theme::p().accent, 80)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!("🌐  {}", tr.free_games_online_title))
                        .font(theme::semibold(13.0))
                        .color(theme::p().accent_hover),
                );
                ui.add_space(3.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.free_games_online_body)
                            .font(theme::regular(12.0))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
            });

        ui.add_space(12.0);

        setting_row(
            ui,
            tr.free_games_alerts_title,
            &tr.free_games_alerts_desc_for(fg_settings.check_interval_minutes),
            |ui| {
                let mut value = alerts_enabled;
                if widgets::toggle(ui, &mut value, tr.free_games_alerts_title).changed() {
                    new_alerts_enabled = Some(value);
                }
            },
        );

        ui.add_space(8.0);
        egui::Frame::new()
            .fill(theme::p().surface_2)
            .corner_radius(theme::rounded(12))
            .inner_margin(Margin::symmetric(14, 10))
            .stroke(Stroke::new(1.0, theme::p().border))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if self.free_games_fetching {
                        ui.label(
                            RichText::new(format!("🔄  {}", tr.free_games_loading))
                                .font(theme::medium(12.5))
                                .color(theme::p().accent_hover),
                        );
                    } else if let Some(checked) = self.free_games_last_checked {
                        ui.label(
                            RichText::new(format!(
                                "📌  {}",
                                tr.free_games_last_checked_line(&tr.format_local_full_with(
                                    checked,
                                    date_format,
                                    time_format
                                ))
                            ))
                            .font(theme::medium(12.5))
                            .color(theme::p().text_soft),
                        );
                    } else {
                        ui.label(
                            RichText::new(format!("📌  {}", tr.free_games_never_checked))
                                .font(theme::medium(12.5))
                                .color(theme::p().muted),
                        );
                    }
                    if self.free_games_error {
                        ui.label(
                            RichText::new(tr.free_games_fetch_failed)
                                .font(theme::medium(12.5))
                                .color(theme::p().danger_bright),
                        );
                    }
                });
                ui.add_space(4.0);
                ui.add(
                    Label::new(
                        RichText::new(
                            tr.free_games_auto_note_for(fg_settings.check_interval_minutes),
                        )
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.free_games_sources_note)
                            .font(theme::regular(12.0))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
            });

        ui.add_space(14.0);

        let games = self.free_games.clone();
        let loading = self.free_games_fetching && games.is_empty();
        ScrollArea::vertical()
            .id_salt("free-games-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 8.0).max(200.0));
                if loading {
                    ui.add_space(40.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("🔄")
                                .font(theme::bold(34.0))
                                .color(theme::p().faint),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(tr.free_games_loading)
                                .font(theme::semibold(16.0))
                                .color(theme::p().text),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr.free_games_load_hint)
                                .font(theme::regular(13.0))
                                .color(theme::p().muted),
                        );
                    });
                    return;
                }
                let active: Vec<&FreeGame> = games
                    .iter()
                    .filter(|game| game.is_active(now) && game.matches_settings(&fg_settings))
                    .collect();
                let upcoming: Vec<&FreeGame> = games
                    .iter()
                    .filter(|game| game.is_upcoming(now) && game.matches_settings(&fg_settings))
                    .collect();
                if active.is_empty() && upcoming.is_empty() {
                    let hidden_by_filters = games
                        .iter()
                        .any(|game| game.is_active(now) || game.is_upcoming(now));
                    let (empty_title, empty_body) = if hidden_by_filters {
                        (tr.free_games_no_match_title, tr.free_games_no_match_body)
                    } else {
                        (tr.free_games_empty_title, tr.free_games_empty_body)
                    };
                    egui::Frame::new()
                        .fill(theme::p().surface)
                        .corner_radius(theme::rounded(14))
                        .inner_margin(Margin::same(22))
                        .stroke(Stroke::new(1.0, theme::p().border))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("🎁")
                                        .font(theme::bold(36.0))
                                        .color(theme::p().faint),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(empty_title)
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().text),
                                );
                                ui.add_space(6.0);
                                ui.add(
                                    Label::new(
                                        RichText::new(empty_body)
                                            .font(theme::regular(13.0))
                                            .color(theme::p().muted),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                } else {
                    if !upcoming.is_empty() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr.free_games_upcoming_section)
                                    .font(theme::semibold(11.5))
                                    .color(theme::p().text_soft),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr.free_games_active_count(upcoming.len()))
                                    .font(theme::regular(11.5))
                                    .color(theme::p().faint),
                            );
                        });
                        ui.add_space(4.0);
                        for game in &upcoming {
                            let store_icon = self.brand_icons.store(&game.store);
                            if free_game_card_ui(
                                ui,
                                game,
                                tr,
                                true,
                                textures.get(&game.id),
                                store_icon,
                                date_format,
                                time_format,
                            ) {
                                open_url = Some(game.url.clone());
                            }
                            ui.add_space(10.0);
                        }
                    }
                    if !active.is_empty() {
                        if !upcoming.is_empty() {
                            ui.add_space(8.0);
                        }
                        ui.horizontal(|ui| {
                            widgets::section_label(ui, tr.free_games_active_section);
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(tr.free_games_active_count(active.len()))
                                    .font(theme::regular(11.5))
                                    .color(theme::p().faint),
                            );
                        });
                        ui.add_space(4.0);
                        for game in &active {
                            let store_icon = self.brand_icons.store(&game.store);
                            if free_game_card_ui(
                                ui,
                                game,
                                tr,
                                false,
                                textures.get(&game.id),
                                store_icon,
                                date_format,
                                time_format,
                            ) {
                                open_url = Some(game.url.clone());
                            }
                            ui.add_space(10.0);
                        }
                    }
                }
                ui.add_space(10.0);
            });

        if let Some(value) = new_alerts_enabled {
            self.apply_free_games_enabled(ctx, value);
        }
        if refresh {
            self.start_free_games_fetch(ctx, true);
        }
        if let Some(url) = open_url {
            self.open_link(&url);
        }
    }

    fn empty_state(&mut self, ui: &mut Ui, no_reminders: bool, query: &str) {
        let tr = self.tr();
        ui.add_space(46.0);
        ui.vertical_centered(|ui| {
            if no_reminders {
                if let Some(texture) = self.icon_texture.clone() {
                    widgets::app_mark_framed(
                        ui,
                        &texture,
                        86.0,
                        theme::p().surface_3,
                        Some(theme::p().border_strong),
                    );
                }
                ui.add_space(18.0);
                ui.label(
                    RichText::new(tr.hero_title)
                        .font(theme::bold(22.0))
                        .color(theme::p().text),
                );
                ui.add_space(8.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.hero_body)
                            .font(theme::regular(14.0))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(18.0);
                if widgets::button_sized(
                    ui,
                    &format!("+  {}", tr.hero_cta),
                    ButtonKind::Primary,
                    44.0,
                    14.0,
                )
                .clicked()
                {
                    self.open_new_editor();
                }
            } else if !query.is_empty() {
                ui.label(
                    RichText::new("🔍")
                        .font(theme::bold(38.0))
                        .color(theme::p().faint),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(tr.search_empty_title)
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.search_empty_body(self.search.trim()))
                        .font(theme::regular(13.5))
                        .color(theme::p().muted),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, tr.clear_search, ButtonKind::Secondary, 38.0, 13.5)
                    .clicked()
                {
                    self.search.clear();
                }
            } else {
                let (glyph, title, description) = match self.filter {
                    Filter::Due => ("🎉", tr.empty_due_title, tr.empty_due_body),
                    Filter::Active => ("⏸", tr.empty_active_title, tr.empty_active_body),
                    Filter::Paused => ("▶", tr.empty_paused_title, tr.empty_paused_body),
                    Filter::All => ("📋", tr.empty_all_title, tr.empty_all_body),
                };
                ui.label(
                    RichText::new(glyph)
                        .font(theme::bold(38.0))
                        .color(theme::p().faint),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(title)
                        .font(theme::bold(20.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(description)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, tr.view_all, ButtonKind::Secondary, 38.0, 13.5)
                    .clicked()
                {
                    self.filter = Filter::All;
                }
            }
        });
    }
}

// ---------------------------------------------------------------------------
// Cartão de lembrete
// ---------------------------------------------------------------------------

fn reminder_card_ui(
    ui: &mut Ui,
    reminder: &Reminder,
    now: DateTime<Utc>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<CardAction> {
    let completed = reminder.is_completed();
    let due = reminder.is_due(now);
    let paused = !reminder.active && !completed;
    let total = reminder.notifications_per_cycle();
    let palette = theme::p();

    let fill = if due {
        let strength = if palette.dark { 0.34 } else { 0.32 };
        theme::blend(palette.surface, palette.danger_solid, strength)
    } else {
        palette.surface
    };
    let stroke = if due {
        Stroke::new(
            2.0,
            if palette.dark {
                palette.danger_solid
            } else {
                palette.danger_pressed
            },
        )
    } else {
        Stroke::new(1.0, palette.border)
    };

    let mut action: Option<CardAction> = None;

    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(16))
        .inner_margin(Margin::same(18))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                // Selo com ícone do estado
                let (badge_glyph, badge_fg, badge_bg) = if completed {
                    ("✓", palette.success_fg, palette.success)
                } else if due {
                    ("⏰", theme::WHITE, palette.danger_solid)
                } else if paused {
                    ("⏸", theme::p().muted, theme::p().surface_2)
                } else {
                    ("🔔", theme::p().accent_hover, theme::accent_soft())
                };
                reminder_badge(ui, badge_glyph, badge_fg, badge_bg);
                ui.add_space(6.0);

                ui.vertical(|ui| {
                    // Linha do título + pill de status
                    let row_width = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.set_width(row_width);
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            let (pill_bg, pill_fg) = if completed {
                                (palette.success, palette.success_fg)
                            } else if due {
                                (palette.danger_solid, theme::WHITE)
                            } else if paused {
                                (theme::p().surface_2, theme::p().muted)
                            } else {
                                (theme::accent_soft(), theme::p().accent_hover)
                            };
                            widgets::pill(ui, &reminder.status_label(now, tr), pill_bg, pill_fg);
                            ui.add_space(4.0);
                            let title_width = ui.available_width().max(80.0);
                            ui.allocate_ui_with_layout(
                                vec2(title_width, 24.0),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.add(
                                        Label::new(
                                            RichText::new(&reminder.title)
                                                .font(theme::semibold(16.5))
                                                .color(if paused || completed {
                                                    theme::p().text_soft
                                                } else {
                                                    theme::p().text
                                                }),
                                        )
                                        .wrap(),
                                    );
                                },
                            );
                        });
                    });

                    if !reminder.notes.is_empty() {
                        ui.add_space(6.0);
                        ui.add(
                            Label::new(
                                RichText::new(&reminder.notes)
                                    .font(theme::regular(13.5))
                                    .color(if due {
                                        palette.text_soft
                                    } else {
                                        palette.muted
                                    }),
                            )
                            .wrap(),
                        );
                    }

                    // Chips informativos
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        widgets::chip(
                            ui,
                            &format!("🔁  {}", reminder.interval_phrase(tr)),
                            theme::p().accent_hover,
                            theme::accent_soft(),
                            None,
                        );
                        if reminder.one_time {
                            widgets::chip(
                                ui,
                                &format!("🎯  {}", tr.one_time_chip),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                None,
                            );
                        } else if let Some(repeat) = reminder.repeat_phrase(tr) {
                            widgets::chip(
                                ui,
                                &format!("⏱  {repeat}"),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                None,
                            );
                        }
                        if !reminder.link.is_empty() {
                            let shown = display_link(&reminder.link);
                            if widgets::chip_link(
                                ui,
                                &format!("🔗  {shown}"),
                                theme::p().cyan,
                                theme::cyan_soft(),
                                theme::alpha(theme::p().cyan, 54),
                            )
                            .on_hover_text(tr.open_link_hint)
                            .clicked()
                            {
                                action = Some(CardAction::OpenLink(reminder.link.clone()));
                            }
                        }
                    });

                    // Barra de progresso do ciclo
                    ui.add_space(12.0);
                    let bar_color = if completed {
                        palette.success
                    } else if due {
                        palette.danger_solid
                    } else if paused {
                        theme::p().faint
                    } else {
                        theme::p().accent
                    };
                    widgets::progress_bar(ui, reminder.progress(now), bar_color, 8.0);

                    // Próximo lembrete + contagem regressiva
                    ui.add_space(9.0);
                    if completed {
                        ui.label(
                            RichText::new(tr.status_completed)
                                .font(theme::medium(12.5))
                                .color(theme::p().muted),
                        );
                    } else {
                        let due_text = tr.next_reminder_label(&tr.format_local_full_with(
                            reminder.next_due(),
                            date_format,
                            time_format,
                        ));
                        let countdown = reminder.countdown_label(now, tr);
                        let countdown_color = if due {
                            if palette.dark {
                                palette.danger_bright
                            } else {
                                palette.danger_pressed
                            }
                        } else if paused {
                            theme::p().faint
                        } else {
                            theme::p().cyan
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(due_text).font(theme::medium(12.5)).color(
                                if due {
                                    palette.text_soft
                                } else {
                                    palette.muted
                                },
                            ));
                            ui.label(
                                RichText::new("•")
                                    .font(theme::regular(12.5))
                                    .color(theme::p().faint),
                            );
                            ui.label(
                                RichText::new(countdown)
                                    .font(theme::semibold(12.5))
                                    .color(countdown_color),
                            );
                        });
                    }

                    // Ações
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, "🗑", ButtonKind::DangerGhost, 36.0)
                                .on_hover_text(tr.delete_hint)
                                .clicked()
                            {
                                action = Some(CardAction::Delete(reminder.id));
                            }
                            if !completed {
                                let (pause_glyph, pause_tip) = if reminder.active {
                                    ("⏸", tr.pause_hint)
                                } else {
                                    ("▶", tr.resume_hint)
                                };
                                if widgets::icon_button(ui, pause_glyph, ButtonKind::Ghost, 36.0)
                                    .on_hover_text(pause_tip)
                                    .clicked()
                                {
                                    action = Some(CardAction::Toggle(reminder.id));
                                }
                            }
                            if widgets::button_sized(
                                ui,
                                &format!("✎  {}", tr.edit),
                                ButtonKind::Secondary,
                                36.0,
                                13.0,
                            )
                            .clicked()
                            {
                                action = Some(CardAction::Edit(reminder.id));
                            }
                            if !completed
                                && widgets::button_sized(
                                    ui,
                                    &format!("✔  {}", tr.checked),
                                    ButtonKind::Success,
                                    36.0,
                                    13.0,
                                )
                                .on_hover_text(tr.checked_hint)
                                .clicked()
                            {
                                action = Some(CardAction::Check(reminder.id));
                            }

                            if due && total > 1 {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(tr.alert_progress(
                                            reminder.notified.max(1).min(total),
                                            total,
                                        ))
                                        .font(theme::medium(12.0))
                                        .color(theme::p().warning),
                                    );
                                });
                            }
                        });
                    });
                });
            });
        });

    action
}

fn reminder_badge(ui: &mut Ui, glyph: &str, fg: Color32, bg: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, theme::rounded(13), bg);
    let galley = painter.layout_no_wrap(glyph.to_string(), theme::semibold(20.0), fg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

// ---------------------------------------------------------------------------
// Cartões da lista de notificações pendentes
// ---------------------------------------------------------------------------

fn multi_popup_card_shell(ui: &mut Ui, accent: Color32, add: impl FnOnce(&mut Ui)) {
    let palette = theme::p();
    let fill = theme::blend(
        palette.surface_2,
        accent,
        if palette.dark { 0.06 } else { 0.04 },
    );
    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, palette.border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

fn multi_event_card_ui(
    ui: &mut Ui,
    id: Uuid,
    event: &CalendarEvent,
    date: NaiveDate,
    texture: Option<&TextureHandle>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.accent, |ui| {
        ui.horizontal(|ui| {
            notification_thumb_ui(
                ui,
                texture,
                "📅",
                palette.accent_hover,
                theme::accent_soft(),
                vec2(76.0, 62.0),
            );
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        &format!("📅  {}", tr.notify_category_calendar),
                        palette.accent_hover,
                        theme::accent_soft(),
                        Some(theme::alpha(palette.accent, 80)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissEvent(id));
                        }
                    });
                });
                ui.add_space(3.0);
                ui.add(
                    Label::new(
                        RichText::new(&event.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!(
                        "{}  •  {}",
                        tr.format_date_long_with(date, date_format),
                        tr.format_time_with(event.hour, event.minute, time_format)
                    ))
                    .font(theme::regular(11.5))
                    .color(palette.accent_hover),
                );
                if !event.description.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        Label::new(
                            RichText::new(truncate_chars(&event.description, 150))
                                .font(theme::regular(12.0))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("📅  {}", tr.popup_open_calendar),
                            ButtonKind::Secondary,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::OpenEvent(id));
                        }
                    });
                });
            });
        });
    });
    action
}

fn multi_reminder_card_ui(
    ui: &mut Ui,
    item: &Fired,
    due: Option<DateTime<Utc>>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.warning, |ui| {
        ui.horizontal(|ui| {
            notification_thumb_ui(
                ui,
                None,
                "⏰",
                palette.warning,
                theme::alpha(palette.warning, 34),
                vec2(76.0, 62.0),
            );
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        &format!("⏰  {}", tr.notify_category_reminder),
                        palette.warning,
                        theme::alpha(palette.warning, 34),
                        Some(theme::alpha(palette.warning, 90)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissReminder {
                                id: item.id,
                                seq: item.seq,
                            });
                        }
                    });
                });
                ui.add_space(3.0);
                ui.add(
                    Label::new(
                        RichText::new(&item.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                if let Some(due) = due {
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(tr.format_local_full_with(due, date_format, time_format))
                            .font(theme::regular(11.5))
                            .color(palette.accent_hover),
                    );
                }
                if !item.body.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        Label::new(
                            RichText::new(truncate_chars(&item.body, 160))
                                .font(theme::regular(12.0))
                                .color(palette.text_soft),
                        )
                        .wrap(),
                    );
                }
                if !item.notes.is_empty() {
                    ui.add_space(2.0);
                    ui.add(
                        Label::new(
                            RichText::new(truncate_chars(&item.notes, 110))
                                .font(theme::regular(11.5))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                if !item.link.is_empty() {
                    ui.add_space(4.0);
                    let shown = display_link(&item.link);
                    if widgets::chip_link(
                        ui,
                        &format!("🔗  {shown}"),
                        palette.cyan,
                        theme::cyan_soft(),
                        theme::alpha(palette.cyan, 54),
                    )
                    .on_hover_text(tr.open_link_hint)
                    .clicked()
                    {
                        action = Some(PopupAction::OpenLink(item.link.clone()));
                    }
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("✅  {}", tr.toast_done),
                            ButtonKind::Success,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DoneReminder(item.id));
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("⏰  {}", tr.popup_reminder_open),
                            ButtonKind::Secondary,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::OpenReminder(item.id));
                        }
                    });
                });
            });
        });
    });
    action
}

fn multi_free_game_card_ui(
    ui: &mut Ui,
    game: &FreeGame,
    cover: Option<&TextureHandle>,
    store_icon: Option<&TextureHandle>,
    tr: &Tr,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> Option<PopupAction> {
    let palette = theme::p();
    let ends = game
        .end_at
        .map(|end| tr.format_local_full_with(end, date_format, time_format));
    let mut action: Option<PopupAction> = None;
    multi_popup_card_shell(ui, palette.success, |ui| {
        ui.horizontal(|ui| {
            free_game_cover_ui(ui, cover, vec2(76.0, 62.0), 8);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::category_chip(
                        ui,
                        tr.notify_category_free_game,
                        palette.success,
                        theme::success_soft(),
                        Some(theme::alpha(palette.success, 100)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.popup_remove,
                            ButtonKind::DangerGhost,
                            28.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::DismissGame(game.id.clone()));
                        }
                    });
                });
                ui.add_space(3.0);
                ui.add(
                    Label::new(
                        RichText::new(&game.title)
                            .font(theme::semibold(14.5))
                            .color(palette.text),
                    )
                    .wrap(),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                    widgets::chip_icon(
                        ui,
                        store_icon,
                        "🎮",
                        game.store,
                        palette.muted,
                        palette.surface_2,
                        Some(palette.border),
                    );
                    if game.key_giveaway {
                        widgets::chip(
                            ui,
                            &format!("🎯  {}", tr.free_games_kind_key),
                            theme::key_giveaway_fg(),
                            theme::key_giveaway_soft(),
                            Some(theme::key_giveaway_stroke()),
                        );
                    } else if game.kind == FreeGameKind::EarlyAccess {
                        widgets::chip(
                            ui,
                            &format!("✨  {}", tr.free_games_kind_early_access),
                            palette.accent_hover,
                            theme::accent_soft(),
                            Some(theme::alpha(palette.accent, 80)),
                        );
                    }
                    if let Some(worth) = &game.worth {
                        widgets::chip(
                            ui,
                            &format!("💰  {worth}"),
                            palette.muted,
                            palette.surface_2,
                            Some(palette.border),
                        );
                    }
                });
                if let Some(ends) = &ends {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!("📌  {} {ends}", tr.free_games_ends_label))
                            .font(theme::regular(11.5))
                            .color(palette.accent_hover),
                    );
                }
                if !game.description.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        Label::new(
                            RichText::new(truncate_chars(&game.description, 150))
                                .font(theme::regular(12.0))
                                .color(palette.muted),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            &format!("🔗  {}", tr.free_games_open_offer),
                            ButtonKind::Secondary,
                            30.0,
                            12.0,
                        )
                        .clicked()
                        {
                            action = Some(PopupAction::OpenGame(game.id.clone()));
                        }
                    });
                });
            });
        });
    });
    action
}

// ---------------------------------------------------------------------------
// Modais
// ---------------------------------------------------------------------------

fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::p().surface)
        .corner_radius(theme::rounded(18))
        .inner_margin(Margin::same(24))
        .stroke(Stroke::new(1.0, theme::p().border_strong))
        .shadow(Shadow {
            offset: [0, 14],
            blur: 44,
            spread: 2,
            color: theme::p().shadow,
        })
}

fn modal_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(12.5))
            .color(theme::p().text_soft),
    );
}

fn modal_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .font(theme::bold(20.0))
            .color(theme::p().text),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(subtitle)
            .font(theme::regular(13.0))
            .color(theme::p().muted),
    );
    ui.add_space(16.0);
}

impl RemindersApp {
    fn editor_modal(&mut self, ctx: &Context) {
        if self.file_dialog.is_some() {
            return;
        }
        let now = self.now;
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let mut close = false;
        let mut submit = false;

        {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let is_new = matches!(editor.target, EditorTarget::New);

            let response = egui::Modal::new(Id::unique("editor-modal"))
                .frame(modal_frame())
                .backdrop_color(theme::p().backdrop)
                .show(ctx, |ui| {
                    ui.set_width(540.0);
                    if is_new {
                        modal_title(ui, tr.editor_new_title, tr.editor_new_subtitle);
                    } else {
                        modal_title(ui, tr.editor_edit_title, tr.editor_edit_subtitle);
                    }

                    // O corpo rola quando o conteúdo não cabe na altura da janela.
                    let body_max_height = (ctx.content_rect().height() - 224.0).max(200.0);
                    ScrollArea::vertical()
                        .id_salt(("editor-scroll", editor.session))
                        .max_height(body_max_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                            modal_label(ui, tr.label_title);
                            let title_response =
                                widgets::text_input(ui, &mut editor.title, tr.title_hint);
                            if editor.focus_title {
                                title_response.request_focus();
                                editor.focus_title = false;
                            }
                            if title_response.lost_focus()
                                && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
                            {
                                submit = true;
                            }

                            ui.add_space(12.0);
                            modal_label(ui, tr.label_notes);
                            widgets::text_area(ui, &mut editor.notes, tr.notes_hint, 3);

                            ui.add_space(12.0);
                            modal_label(ui, tr.label_link);
                            widgets::text_input(ui, &mut editor.link, tr.link_hint);

                            ui.add_space(14.0);
                            modal_label(ui, tr.label_frequency);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(capitalize_first(tr.every_prefix))
                                        .font(theme::regular(13.5))
                                        .color(theme::p().text_soft),
                                );
                                widgets::number_input(
                                    ui,
                                    &mut editor.interval_value,
                                    58.0,
                                    1..=9999,
                                );
                                let mut unit = editor.interval_unit;
                                let mut options: Vec<(IntervalUnit, &'static str)> =
                                    IntervalUnit::ALL
                                        .iter()
                                        .map(|u| (*u, tr.interval_button(*u)))
                                        .collect();
                                if widgets::segmented(ui, &options, &mut unit) {
                                    editor.interval_unit = unit;
                                }
                                options.clear();
                            });

                            // Prévia do próximo aviso
                            ui.add_space(14.0);
                            let value = editor.interval_value.clamp(1, 9999);
                            let next = editor.interval_unit.add_to(now, value);
                            egui::Frame::new()
                                .fill(theme::accent_soft())
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 11))
                                .stroke(Stroke::new(1.0, theme::alpha(theme::p().accent, 70)))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("🔔")
                                                .font(theme::semibold(18.0))
                                                .color(theme::p().accent_hover),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(tr.next_reminder_label(
                                                    &tr.format_local_full_with(
                                                        next,
                                                        date_format,
                                                        time_format,
                                                    ),
                                                ))
                                                .font(theme::semibold(13.5))
                                                .color(theme::p().text),
                                            );
                                            ui.label(
                                                RichText::new(tr.next_preview_sub(
                                                    &tr.humanize_span(now, next),
                                                    value,
                                                    editor.interval_unit,
                                                ))
                                                .font(theme::regular(12.5))
                                                .color(theme::p().text_soft),
                                            );
                                        });
                                    });
                                });

                            // Aviso único
                            ui.add_space(14.0);
                            ui.horizontal(|ui| {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::toggle(
                                        ui,
                                        &mut editor.one_time,
                                        tr.one_time_toggle_title,
                                    )
                                    .changed()
                                        && editor.one_time
                                    {
                                        editor.repeat_enabled = false;
                                    }
                                    ui.add_space(4.0);
                                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                        ui.label(
                                            RichText::new(tr.one_time_toggle_title)
                                                .font(theme::semibold(13.5))
                                                .color(theme::p().text),
                                        );
                                        ui.label(
                                            RichText::new(tr.one_time_toggle_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        );
                                    });
                                });
                            });

                            if !editor.one_time {
                                // Repetição do aviso
                                ui.add_space(14.0);
                                ui.horizontal(|ui| {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        widgets::toggle(
                                            ui,
                                            &mut editor.repeat_enabled,
                                            tr.repeat_toggle_title,
                                        );
                                        ui.add_space(4.0);
                                        ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                            ui.label(
                                                RichText::new(tr.repeat_toggle_title)
                                                    .font(theme::semibold(13.5))
                                                    .color(theme::p().text),
                                            );
                                            ui.label(
                                                RichText::new(tr.repeat_toggle_desc)
                                                    .font(theme::regular(12.0))
                                                    .color(theme::p().muted),
                                            );
                                        });
                                    });
                                });

                                if editor.repeat_enabled {
                                    ui.add_space(10.0);
                                    egui::Frame::new()
                                        .fill(theme::p().surface_2)
                                        .corner_radius(theme::rounded(12))
                                        .inner_margin(Margin::symmetric(14, 12))
                                        .stroke(Stroke::new(1.0, theme::p().border))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(capitalize_first(
                                                        tr.every_prefix,
                                                    ))
                                                    .font(theme::regular(13.0))
                                                    .color(theme::p().text_soft),
                                                );
                                                widgets::number_input(
                                                    ui,
                                                    &mut editor.repeat_every_minutes,
                                                    58.0,
                                                    1..=43_200,
                                                );
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{}  ({})",
                                                        tr.minutes_word,
                                                        tr.humanize_minutes(
                                                            editor.repeat_every_minutes
                                                        )
                                                    ))
                                                    .font(theme::regular(13.0))
                                                    .color(theme::p().text_soft),
                                                );
                                            });
                                            ui.add_space(8.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(tr.repeat_more_label)
                                                        .font(theme::regular(13.0))
                                                        .color(theme::p().text_soft),
                                                );
                                                widgets::number_input(
                                                    ui,
                                                    &mut editor.repeat_extra,
                                                    50.0,
                                                    1..=100,
                                                );
                                                let extra = editor.repeat_extra.clamp(1, 100);
                                                ui.label(
                                                    RichText::new(tr.repeat_more_suffix(extra))
                                                        .font(theme::regular(13.0))
                                                        .color(theme::p().text_soft),
                                                );
                                            });
                                            ui.add_space(6.0);
                                            ui.label(
                                                RichText::new(tr.repeat_total(
                                                    1 + editor.repeat_extra.clamp(1, 100),
                                                    editor.repeat_extra.clamp(1, 100),
                                                    &tr.humanize_minutes(
                                                        editor.repeat_every_minutes,
                                                    ),
                                                ))
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                            );
                                        });
                                }
                            }

                            if let Some(error) = &editor.error {
                                ui.add_space(12.0);
                                egui::Frame::new()
                                    .fill(theme::danger_soft())
                                    .corner_radius(theme::rounded(10))
                                    .inner_margin(Margin::symmetric(12, 9))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(format!("⚠  {error}"))
                                                .font(theme::medium(13.0))
                                                .color(theme::p().danger_bright),
                                        );
                                    });
                            }
                        });

                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let save_label = if is_new { tr.save_new } else { tr.save_edit };
                            if widgets::button_sized(
                                ui,
                                save_label,
                                ButtonKind::Primary,
                                40.0,
                                14.0,
                            )
                            .clicked()
                            {
                                submit = true;
                            }
                            if widgets::button_sized(
                                ui,
                                tr.cancel,
                                ButtonKind::Secondary,
                                40.0,
                                13.5,
                            )
                            .clicked()
                            {
                                close = true;
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(tr.esc_cancel)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().faint),
                                );
                            });
                        });
                    });
                });

            if response.should_close() {
                close = true;
            }
        }

        if submit {
            self.submit_editor();
        } else if close {
            self.editor = None;
        }
    }

    fn confirm_delete_modal(&mut self, ctx: &Context) {
        let Some(id) = self.confirm_delete else {
            return;
        };
        let tr = self.tr();
        let title = self
            .store
            .reminders
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.title.clone())
            .unwrap_or_default();

        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-delete-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("🗑")
                        .font(theme::bold(30.0))
                        .color(theme::p().danger),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.delete_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.delete_body(&title))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.delete_confirm,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_delete = None;
            self.delete_reminder(id);
        } else if cancelled || response.should_close() {
            self.confirm_delete = None;
        }
    }

    fn pending_import_modal(&mut self, ctx: &Context) {
        let Some(pending) = self.pending_import.as_ref() else {
            return;
        };
        let file_name = pending
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| pending.path.display().to_string());
        let tr = self.tr();
        let scope = pending.scope;
        let incoming_reminders = pending.reminders.len();
        let incoming_events = pending.calendar_events.len();
        let current_reminders = if scope.includes_reminders() {
            self.store.reminders.len()
        } else {
            0
        };
        let current_events = if scope.includes_calendar() {
            self.store.calendar_events.len()
        } else {
            0
        };
        let new_reminders = pending
            .reminders
            .iter()
            .filter(|r| !self.store.reminders.iter().any(|c| c.id == r.id))
            .count();
        let new_events = pending
            .calendar_events
            .iter()
            .filter(|e| !self.store.calendar_events.iter().any(|c| c.id == e.id))
            .count();
        let new_count = new_reminders + new_events;
        let incoming_count = incoming_reminders + incoming_events;
        let duplicate_count = incoming_count.saturating_sub(new_count);

        let mut choice: Option<ImportChoice> = None;

        let response = egui::Modal::new(Id::unique("import-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(470.0);
                modal_title(ui, tr.import_title, tr.import_subtitle);

                egui::Frame::new()
                    .fill(theme::p().surface_2)
                    .corner_radius(theme::rounded(12))
                    .inner_margin(Margin::symmetric(14, 11))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📄  {file_name}"))
                                .font(theme::semibold(13.0))
                                .color(theme::p().text),
                        );
                        ui.label(
                            RichText::new(tr.import_counts(
                                &capitalize_first(&backup_scope_counts(
                                    &tr,
                                    scope,
                                    incoming_reminders,
                                    incoming_events,
                                )),
                                &backup_scope_counts(&tr, scope, current_reminders, current_events),
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                        );
                    });

                ui.add_space(14.0);
                if widgets::button_full(ui, &tr.merge_button(new_count), ButtonKind::Primary, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Merge);
                }
                let merge_note = if new_count == 0 {
                    tr.merge_note_none(incoming_count)
                } else if duplicate_count == 0 {
                    tr.merge_note_all_new.to_string()
                } else {
                    tr.merge_note_some(duplicate_count)
                };
                ui.label(
                    RichText::new(merge_note)
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(12.0);
                if widgets::button_full(ui, tr.replace_button, ButtonKind::Danger, 42.0).clicked() {
                    choice = Some(ImportChoice::Replace);
                }
                ui.label(
                    RichText::new(tr.replace_note(&backup_scope_counts(
                        &tr,
                        scope,
                        current_reminders,
                        current_events,
                    )))
                    .font(theme::regular(12.0))
                    .color(theme::p().muted),
                );

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 38.0, 13.5)
                            .clicked()
                        {
                            choice = Some(ImportChoice::Cancel);
                        }
                    });
                });
            });

        if choice.is_none() && response.should_close() {
            choice = Some(ImportChoice::Cancel);
        }

        match choice {
            Some(ImportChoice::Merge) => self.apply_import_merge(),
            Some(ImportChoice::Replace) => self.apply_import_replace(),
            Some(ImportChoice::Cancel) => self.pending_import = None,
            None => {}
        }
    }

    fn pending_event_import_modal(&mut self, ctx: &Context) {
        let Some(pending) = self.pending_event_import.as_ref() else {
            return;
        };
        let tr = self.tr();
        let incoming_count = pending.events.len();
        let current_count = self.store.calendar_events.len();
        let new_count = pending
            .events
            .iter()
            .filter(|e| !self.store.calendar_events.iter().any(|c| c.id == e.id))
            .count();
        let duplicate_count = incoming_count.saturating_sub(new_count);
        let calendar_name = pending
            .name
            .clone()
            .unwrap_or_else(|| tr.calendar_title.to_string());

        let mut choice: Option<ImportChoice> = None;

        let response = egui::Modal::new(Id::unique("calendar-import-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(470.0);
                modal_title(ui, tr.calendar_import_title, tr.calendar_import_subtitle);

                egui::Frame::new()
                    .fill(theme::p().surface_2)
                    .corner_radius(theme::rounded(12))
                    .inner_margin(Margin::symmetric(14, 11))
                    .stroke(Stroke::new(1.0, theme::p().border))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📅  {calendar_name}"))
                                .font(theme::semibold(13.0))
                                .color(theme::p().text),
                        );
                        ui.label(
                            RichText::new(tr.import_counts(
                                &capitalize_first(&tr.events_count(incoming_count)),
                                &tr.events_count(current_count),
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                        );
                    });

                ui.add_space(14.0);
                if widgets::button_full(ui, &tr.merge_button(new_count), ButtonKind::Primary, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Merge);
                }
                let merge_note = if new_count == 0 {
                    tr.calendar_merge_note_none(incoming_count)
                } else if duplicate_count == 0 {
                    tr.calendar_merge_note_all_new()
                } else {
                    tr.calendar_merge_note_some(duplicate_count)
                };
                ui.label(
                    RichText::new(merge_note)
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(12.0);
                if widgets::button_full(ui, tr.calendar_replace_button, ButtonKind::Danger, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Replace);
                }
                ui.label(
                    RichText::new(tr.calendar_replace_note(&tr.events_count(current_count)))
                        .font(theme::regular(12.0))
                        .color(theme::p().muted),
                );

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 38.0, 13.5)
                            .clicked()
                        {
                            choice = Some(ImportChoice::Cancel);
                        }
                    });
                });
            });

        if choice.is_none() && response.should_close() {
            choice = Some(ImportChoice::Cancel);
        }

        match choice {
            Some(ImportChoice::Merge) => {
                if let Some(pending) = self.pending_event_import.take() {
                    let (added, _) = storage::merge_calendar_events(
                        &mut self.store.calendar_events,
                        pending.events,
                    );
                    self.persist();
                    let source = pending
                        .name
                        .unwrap_or_else(|| self.tr().event_source_imported.to_string());
                    let tr = self.tr();
                    let message = tr.calendar_imported_toast(&tr.events_count(added), &source);
                    self.toast(ToastKind::Success, message);
                }
            }
            Some(ImportChoice::Replace) => {
                if let Some(pending) = self.pending_event_import.take() {
                    let count = pending.events.len();
                    self.store.calendar_events = pending.events;
                    self.persist();
                    let source = pending
                        .name
                        .unwrap_or_else(|| self.tr().event_source_imported.to_string());
                    let tr = self.tr();
                    let message = tr.calendar_imported_toast(&tr.events_count(count), &source);
                    self.toast(ToastKind::Success, message);
                }
            }
            Some(ImportChoice::Cancel) => self.pending_event_import = None,
            None => {}
        }
    }

    fn event_editor_modal(&mut self, ctx: &Context) {
        if self.file_dialog.is_some() {
            return;
        }
        let Some(mut editor) = self.event_editor.take() else {
            return;
        };
        let tr = self.tr();
        let is_new = matches!(editor.target, EditorTarget::New);
        let mut time_format = tr.resolve_time_format(self.store.settings.time_format);
        let mut time_format_changed = false;
        let mut close = false;
        let mut submit = false;
        let mut choose_image = false;
        let mut remove_image = false;
        let mut choose_sound = false;
        let mut remove_sound = false;
        let mut clear_easter = false;
        let image_texture = editor
            .image
            .as_ref()
            .and_then(|url| self.texture_for_image(ctx, url));

        let response = egui::Modal::new(Id::unique("event-editor-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(540.0);
                if is_new {
                    modal_title(ui, tr.event_editor_new_title, tr.event_editor_new_subtitle);
                } else {
                    modal_title(
                        ui,
                        tr.event_editor_edit_title,
                        tr.event_editor_edit_subtitle,
                    );
                }

                let body_max_height = (ctx.content_rect().height() - 224.0).max(200.0);
                ScrollArea::vertical()
                    .id_salt(("event-editor-scroll", editor.session))
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                        modal_label(ui, tr.label_title);
                        let title_response =
                            widgets::text_input(ui, &mut editor.title, tr.event_title_hint);
                        if editor.focus_title {
                            title_response.request_focus();
                            editor.focus_title = false;
                        }
                        if title_response.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift)
                        {
                            submit = true;
                        }

                        ui.add_space(12.0);
                        modal_label(ui, tr.label_event_description);
                        widgets::text_area(
                            ui,
                            &mut editor.description,
                            tr.event_description_hint,
                            3,
                        );

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_date);
                        ui.add_space(4.0);
                        if editor.easter_offset.is_some() {
                            egui::Frame::new()
                                .fill(theme::accent_soft())
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 11))
                                .stroke(Stroke::new(1.0, theme::alpha(theme::p().accent, 70)))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("🐣  {}", tr.event_movable_badge))
                                            .font(theme::semibold(13.0))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.event_movable_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().text_soft),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(6.0);
                                    if widgets::button_sized(
                                        ui,
                                        tr.event_use_fixed_date,
                                        ButtonKind::Secondary,
                                        30.0,
                                        12.0,
                                    )
                                    .clicked()
                                    {
                                        clear_easter = true;
                                    }
                                });
                        } else {
                            ui.scope(|ui| {
                                ui.spacing_mut().interact_size.y = 38.0;
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(tr.label_month)
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    egui::ComboBox::from_id_salt(("event-month", editor.session))
                                        .selected_text(
                                            RichText::new(tr.month_name_cap(editor.month))
                                                .color(theme::p().text),
                                        )
                                        .width(150.0)
                                        .show_ui(ui, |ui| {
                                            for month in 1..=12u32 {
                                                ui.selectable_value(
                                                    &mut editor.month,
                                                    month,
                                                    tr.month_name_cap(month),
                                                );
                                            }
                                        });
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(tr.label_day)
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    let max_day = days_in_month(2024, editor.month);
                                    if editor.day > max_day {
                                        editor.day = max_day;
                                    }
                                    egui::ComboBox::from_id_salt(("event-day", editor.session))
                                        .selected_text(
                                            RichText::new(editor.day.to_string())
                                                .color(theme::p().text),
                                        )
                                        .width(90.0)
                                        .show_ui(ui, |ui| {
                                            for day in 1..=max_day {
                                                ui.selectable_value(
                                                    &mut editor.day,
                                                    day,
                                                    day.to_string(),
                                                );
                                            }
                                        });
                                });
                            });
                        }

                        ui.add_space(10.0);
                        modal_label(ui, tr.label_time);
                        ui.add_space(4.0);
                        let twelve_hour = matches!(time_format, TimeFormat::TwelveHour);
                        ui.horizontal(|ui| {
                            if twelve_hour {
                                let mut hour12 = match editor.hour {
                                    0 => 12,
                                    1..=12 => editor.hour,
                                    hour => hour - 12,
                                };
                                let mut is_pm = editor.hour >= 12;
                                let hour_response =
                                    widgets::time_input(ui, &mut hour12, 50.0, 1..=12, false);
                                ui.label(
                                    RichText::new(":")
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().muted),
                                );
                                widgets::time_input(ui, &mut editor.minute, 50.0, 0..=59, true);
                                ui.add_space(4.0);
                                let mut period_changed = false;
                                if widgets::selectable_chip(ui, tr.time_am, !is_pm).clicked()
                                    && is_pm
                                {
                                    is_pm = false;
                                    period_changed = true;
                                }
                                if widgets::selectable_chip(ui, tr.time_pm, is_pm).clicked()
                                    && !is_pm
                                {
                                    is_pm = true;
                                    period_changed = true;
                                }
                                if hour_response.changed() || period_changed {
                                    editor.hour = if is_pm {
                                        if hour12 == 12 {
                                            12
                                        } else {
                                            hour12 + 12
                                        }
                                    } else if hour12 == 12 {
                                        0
                                    } else {
                                        hour12
                                    };
                                }
                            } else {
                                widgets::time_input(ui, &mut editor.hour, 50.0, 0..=23, true);
                                ui.label(
                                    RichText::new(":")
                                        .font(theme::semibold(16.0))
                                        .color(theme::p().muted),
                                );
                                widgets::time_input(ui, &mut editor.minute, 50.0, 0..=59, true);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::selectable_chip(
                                    ui,
                                    tr.time_format_24h_short,
                                    !twelve_hour,
                                )
                                .clicked()
                                    && twelve_hour
                                {
                                    time_format = TimeFormat::TwentyFourHour;
                                    time_format_changed = true;
                                }
                                if widgets::selectable_chip(
                                    ui,
                                    tr.time_format_12h_short,
                                    twelve_hour,
                                )
                                .clicked()
                                    && !twelve_hour
                                {
                                    time_format = TimeFormat::TwelveHour;
                                    time_format_changed = true;
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr.event_repeats_note)
                                .font(theme::regular(12.0))
                                .color(theme::p().muted),
                        );

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_sound);
                        ui.add_space(4.0);
                        let custom_sound_active = editor
                            .sound_custom
                            .as_deref()
                            .is_some_and(|path| !path.trim().is_empty());
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            if widgets::selectable_chip(
                                ui,
                                tr.event_sound_default,
                                editor.sound.is_none() && !custom_sound_active,
                            )
                            .clicked()
                            {
                                editor.sound = None;
                                editor.sound_custom = None;
                            }
                            for sound in NotificationSound::CALENDAR_CLIPS
                                .into_iter()
                                .chain(std::iter::once(NotificationSound::Silent))
                            {
                                let selected = !custom_sound_active && editor.sound == Some(sound);
                                if widgets::selectable_chip(ui, tr.sound_label(sound), selected)
                                    .clicked()
                                {
                                    editor.sound = Some(sound);
                                    editor.sound_custom = None;
                                    crate::notify::play_sound(sound, None);
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                            if widgets::button_sized(
                                ui,
                                &format!("🎵  {}", tr.sound_choose_file),
                                ButtonKind::Secondary,
                                32.0,
                                12.0,
                            )
                            .clicked()
                            {
                                choose_sound = true;
                            }
                            if custom_sound_active {
                                if let Some(name) =
                                    editor.sound_custom.as_deref().map(display_file_name)
                                {
                                    ui.label(
                                        RichText::new(format!("📁  {name}"))
                                            .font(theme::medium(12.0))
                                            .color(theme::p().text_soft),
                                    );
                                }
                                if widgets::button_sized(
                                    ui,
                                    &format!("🗑  {}", tr.sound_remove_custom),
                                    ButtonKind::DangerGhost,
                                    32.0,
                                    12.0,
                                )
                                .clicked()
                                {
                                    remove_sound = true;
                                }
                            } else {
                                ui.label(
                                    RichText::new(tr.sound_custom_file)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                );
                            }
                        });
                        ui.label(
                            RichText::new(tr.event_sound_hint)
                                .font(theme::regular(11.5))
                                .color(theme::p().faint),
                        );

                        ui.add_space(14.0);
                        modal_label(ui, tr.label_event_image);
                        ui.add_space(4.0);
                        if let Some(texture) = &image_texture {
                            let width = (ui.available_width() - 4.0).clamp(200.0, 420.0);
                            draw_cover_image(ui, texture, vec2(width, 170.0));
                            ui.add_space(6.0);
                        }
                        ui.horizontal(|ui| {
                            if widgets::button_sized(
                                ui,
                                &format!("🖼  {}", tr.event_image_choose),
                                ButtonKind::Secondary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                choose_image = true;
                            }
                            if editor.image.is_some()
                                && widgets::button_sized(
                                    ui,
                                    tr.event_image_remove,
                                    ButtonKind::DangerGhost,
                                    34.0,
                                    12.5,
                                )
                                .clicked()
                            {
                                remove_image = true;
                            }
                        });
                        ui.label(
                            RichText::new(tr.event_image_hint)
                                .font(theme::regular(11.5))
                                .color(theme::p().faint),
                        );

                        if let Some(error) = &editor.error {
                            ui.add_space(12.0);
                            egui::Frame::new()
                                .fill(theme::danger_soft())
                                .corner_radius(theme::rounded(10))
                                .inner_margin(Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("⚠  {error}"))
                                            .font(theme::medium(13.0))
                                            .color(theme::p().danger_bright),
                                    );
                                });
                        }
                    });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_label = if is_new {
                            tr.save_event_new
                        } else {
                            tr.save_edit
                        };
                        if widgets::button_sized(ui, save_label, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            submit = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            close = true;
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.label(
                                RichText::new(tr.esc_cancel)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().faint),
                            );
                        });
                    });
                });
            });

        if response.should_close() {
            close = true;
        }
        if time_format_changed {
            self.store.settings.time_format = time_format;
            self.persist();
        }
        if clear_easter {
            editor.easter_offset = None;
        }
        if remove_image {
            editor.image = None;
        }
        if remove_sound {
            editor.sound_custom = None;
            let sounds = self.store.settings.notification_sounds.clone();
            match editor.sound {
                Some(sound) => crate::notify::play_sound(sound, None),
                None => {
                    crate::notify::play_sound(sounds.calendar, sounds.calendar_custom.as_deref())
                }
            }
        }
        if submit {
            self.event_editor = Some(editor);
            self.submit_event_editor();
        } else if !close {
            self.event_editor = Some(editor);
            if choose_image {
                self.begin_event_image_pick();
            } else if choose_sound {
                self.begin_event_sound_pick();
            }
        }
    }

    fn confirm_delete_event_modal(&mut self, ctx: &Context) {
        let Some(id) = self.confirm_delete_event else {
            return;
        };
        let tr = self.tr();
        let title = self
            .store
            .calendar_events
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.title.clone())
            .unwrap_or_default();
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-delete-event-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("🗑")
                        .font(theme::bold(30.0))
                        .color(theme::p().danger),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.delete_event_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.delete_event_body(&title))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.delete_confirm,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_delete_event = None;
            self.delete_event(id);
        } else if cancelled || response.should_close() {
            self.confirm_delete_event = None;
        }
    }

    fn confirm_remove_pack_modal(&mut self, ctx: &Context) {
        let Some(pack_id) = self.confirm_remove_pack.clone() else {
            return;
        };
        let tr = self.tr();
        let pack_name = self
            .builtin_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| p.name.to_string())
            .unwrap_or_else(|| pack_id.clone());
        let count = self
            .store
            .calendar_events
            .iter()
            .filter(|e| e.source.as_deref() == Some(pack_id.as_str()))
            .count();
        let count_text = tr.events_count(count);
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-remove-pack-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(430.0);
                ui.label(
                    RichText::new("📅")
                        .font(theme::bold(28.0))
                        .color(theme::p().warning),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.remove_pack_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.remove_pack_body(&pack_name, &count_text))
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.builtin_remove,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_remove_pack = None;
            self.remove_builtin(&pack_id);
        } else if cancelled || response.should_close() {
            self.confirm_remove_pack = None;
        }
    }

    fn confirm_clear_history_modal(&mut self, ctx: &Context) {
        if !self.confirm_clear_history {
            return;
        }
        let tr = self.tr();
        let mut confirmed = false;
        let mut cancelled = false;

        let response = egui::Modal::new(Id::unique("confirm-clear-history-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("🕘")
                        .font(theme::bold(30.0))
                        .color(theme::p().warning),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr.history_clear_title)
                        .font(theme::bold(19.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(tr.history_clear_body)
                            .font(theme::regular(13.5))
                            .color(theme::p().muted),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            tr.history_clear,
                            ButtonKind::Danger,
                            40.0,
                            14.0,
                        )
                        .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, tr.cancel, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            cancelled = true;
                        }
                    });
                });
            });

        if confirmed {
            self.confirm_clear_history = false;
            self.store.notifications_history.clear();
            self.history_kind = HistoryKindFilter::All;
            self.history_date = HistoryDateFilter::All;
            self.persist();
            let message = self.tr().history_cleared_toast;
            self.toast(ToastKind::Info, message);
        } else if cancelled || response.should_close() {
            self.confirm_clear_history = false;
        }
    }

    fn event_popup_modal(&mut self, ctx: &Context) {
        if self.file_dialog.is_some()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.pending_popups() > 1
        {
            return;
        }
        let Some(id) = self.event_popups.front().copied() else {
            return;
        };
        let Some(event) = self
            .store
            .calendar_events
            .iter()
            .find(|e| e.id == id)
            .cloned()
        else {
            self.event_popups.pop_front();
            return;
        };
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();
        let date = event.date_in_year(today.year()).unwrap_or(today);
        let texture = event
            .image
            .as_ref()
            .and_then(|url| self.texture_for_image(ctx, url));
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut open_calendar = false;

        egui::Modal::new(Id::unique("event-popup-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(480.0);
                let hero_width = ui.available_width();
                if let Some(texture) = &texture {
                    draw_cover_image(ui, texture, vec2(hero_width, 220.0));
                } else {
                    notification_thumb_ui(
                        ui,
                        None,
                        "📅",
                        theme::p().accent_hover,
                        theme::accent_soft(),
                        vec2(hero_width, 140.0),
                    );
                }
                ui.add_space(12.0);
                widgets::category_chip(
                    ui,
                    &format!("📅  {}", tr.notify_category_calendar),
                    theme::p().accent_hover,
                    theme::accent_soft(),
                    Some(theme::alpha(theme::p().accent, 80)),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&event.title)
                        .font(theme::bold(21.0))
                        .color(theme::p().text),
                );
                ui.add_space(3.0);
                ui.label(
                    RichText::new(format!(
                        "{}  •  {}",
                        tr.format_date_long_with(date, date_format),
                        tr.format_time_with(event.hour, event.minute, time_format)
                    ))
                    .font(theme::regular(12.5))
                    .color(theme::p().accent_hover),
                );
                if !event.description.is_empty() {
                    ui.add_space(8.0);
                    ui.add(
                        Label::new(
                            RichText::new(&event.description)
                                .font(theme::regular(14.0))
                                .color(theme::p().text_soft),
                        )
                        .wrap(),
                    );
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            close = true;
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("📅  {}", tr.popup_open_calendar),
                            ButtonKind::Secondary,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            open_calendar = true;
                        }
                    });
                });
            });

        if open_calendar {
            self.event_popups.pop_front();
            self.view = View::Calendar;
            self.selected_date = date;
            self.calendar_year = date.year();
            self.calendar_month = date.month();
            self.show_window(ctx);
        } else if close {
            self.event_popups.pop_front();
        }
    }

    fn reminder_popup_modal(&mut self, ctx: &Context) {
        if self.file_dialog.is_some()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() > 1
            || !self.event_popups.is_empty()
        {
            return;
        }
        let Some(item) = self.reminder_popups.front().cloned() else {
            return;
        };
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let due = self
            .store
            .reminders
            .iter()
            .find(|reminder| reminder.id == item.id)
            .map(|reminder| reminder.next_due());
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut done = false;
        let mut open_reminder = false;
        let mut open_link: Option<String> = None;

        egui::Modal::new(Id::unique("reminder-popup-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(480.0);
                notification_thumb_ui(
                    ui,
                    None,
                    "⏰",
                    theme::p().warning,
                    theme::alpha(theme::p().warning, 34),
                    vec2(ui.available_width(), 140.0),
                );
                ui.add_space(12.0);
                widgets::category_chip(
                    ui,
                    &format!("⏰  {}", tr.notify_category_reminder),
                    theme::p().warning,
                    theme::alpha(theme::p().warning, 34),
                    Some(theme::alpha(theme::p().warning, 90)),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&item.title)
                        .font(theme::bold(21.0))
                        .color(theme::p().text),
                );
                if let Some(due) = due {
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(tr.format_local_full_with(due, date_format, time_format))
                            .font(theme::regular(12.5))
                            .color(theme::p().accent_hover),
                    );
                }
                ui.add_space(8.0);
                ui.add(
                    Label::new(
                        RichText::new(&item.body)
                            .font(theme::regular(14.0))
                            .color(theme::p().text_soft),
                    )
                    .wrap(),
                );
                if !item.notes.is_empty() {
                    ui.add_space(8.0);
                    ui.add(
                        Label::new(
                            RichText::new(&item.notes)
                                .font(theme::regular(13.5))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                }
                if !item.link.is_empty() {
                    ui.add_space(8.0);
                    let shown = display_link(&item.link);
                    if widgets::chip_link(
                        ui,
                        &format!("🔗  {shown}"),
                        theme::p().cyan,
                        theme::cyan_soft(),
                        theme::alpha(theme::p().cyan, 54),
                    )
                    .on_hover_text(tr.open_link_hint)
                    .clicked()
                    {
                        open_link = Some(item.link.clone());
                    }
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            close = true;
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("✅  {}", tr.toast_done),
                            ButtonKind::Success,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            done = true;
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("⏰  {}", tr.popup_reminder_open),
                            ButtonKind::Secondary,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            open_reminder = true;
                        }
                    });
                });
            });

        if done {
            self.reminder_popups.pop_front();
            self.check_reminder(item.id);
        } else if open_reminder {
            self.reminder_popups.pop_front();
            self.view = View::Reminders;
            self.open_edit_editor(item.id);
            self.show_window(ctx);
        } else if let Some(link) = open_link {
            self.open_link(&link);
        } else if close {
            self.reminder_popups.pop_front();
        }
    }

    fn free_game_popup_modal(&mut self, ctx: &Context) {
        if self.file_dialog.is_some()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() > 1
            || !self.event_popups.is_empty()
            || !self.reminder_popups.is_empty()
        {
            return;
        }
        let Some(game) = self.free_games_popups.front().cloned() else {
            return;
        };
        if let Some(url) = game.image_url.as_deref() {
            self.request_game_image(ctx, &game.id, url);
        }
        let cover = self
            .game_images
            .get(&game.id)
            .map(|(_, texture)| texture.clone());
        let store_icon = self.brand_icons.store(&game.store).cloned();
        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let ends = game
            .end_at
            .map(|end| tr.format_local_full_with(end, date_format, time_format));
        let more = self.pending_popups().saturating_sub(1);
        let mut close = false;
        let mut open_offer = false;

        egui::Modal::new(Id::unique("free-game-popup-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(480.0);
                free_game_cover_ui(
                    ui,
                    cover.as_ref(),
                    Vec2::new(ui.available_width(), GAME_POPUP_IMAGE_H),
                    12,
                );
                ui.add_space(14.0);
                widgets::category_chip(
                    ui,
                    tr.notify_category_free_game,
                    theme::p().success,
                    theme::success_soft(),
                    Some(theme::alpha(theme::p().success, 100)),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(&game.title)
                        .font(theme::bold(21.0))
                        .color(theme::p().text),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    widgets::chip_icon(
                        ui,
                        store_icon.as_ref(),
                        "🎮",
                        &game.store,
                        theme::p().muted,
                        theme::p().surface_2,
                        Some(theme::p().border),
                    );
                    if game.key_giveaway {
                        widgets::chip(
                            ui,
                            &format!("🎯  {}", tr.free_games_kind_key),
                            theme::key_giveaway_fg(),
                            theme::key_giveaway_soft(),
                            Some(theme::key_giveaway_stroke()),
                        );
                    } else if game.kind == FreeGameKind::EarlyAccess {
                        widgets::chip(
                            ui,
                            &format!("✨  {}", tr.free_games_kind_early_access),
                            theme::p().accent_hover,
                            theme::accent_soft(),
                            Some(theme::alpha(theme::p().accent, 80)),
                        );
                    }
                    if let Some(worth) = &game.worth {
                        widgets::chip(
                            ui,
                            &format!("💰  {worth}"),
                            theme::p().muted,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                    }
                });
                if let Some(ends) = &ends {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("📌  {} {ends}", tr.free_games_ends_label))
                            .font(theme::regular(12.5))
                            .color(theme::p().accent_hover),
                    );
                }
                if !game.description.is_empty() {
                    ui.add_space(8.0);
                    ui.add(
                        Label::new(
                            RichText::new(&game.description)
                                .font(theme::regular(14.0))
                                .color(theme::p().text_soft),
                        )
                        .wrap(),
                    );
                }
                if more > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tr.popup_more_waiting(more))
                            .font(theme::regular(12.5))
                            .color(theme::p().muted),
                    );
                }
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .clicked()
                        {
                            close = true;
                        }
                        if widgets::button_sized(
                            ui,
                            &format!("🔗  {}", tr.free_games_open_offer),
                            ButtonKind::Secondary,
                            40.0,
                            13.5,
                        )
                        .clicked()
                        {
                            open_offer = true;
                        }
                    });
                });
            });

        if open_offer {
            self.free_games_popups.pop_front();
            self.open_link(&game.url);
        } else if close {
            self.free_games_popups.pop_front();
        }
    }

    fn multi_popup_modal(&mut self, ctx: &Context) {
        let existing_events: HashSet<Uuid> = self
            .store
            .calendar_events
            .iter()
            .map(|event| event.id)
            .collect();
        self.event_popups.retain(|id| existing_events.contains(id));
        let existing_reminders: HashSet<Uuid> = self
            .store
            .reminders
            .iter()
            .map(|reminder| reminder.id)
            .collect();
        self.reminder_popups
            .retain(|item| existing_reminders.contains(&item.id));

        if self.file_dialog.is_some()
            || self.editor.is_some()
            || self.event_editor.is_some()
            || self.settings_open
            || self.pending_popups() <= 1
        {
            return;
        }

        let tr = self.tr();
        let date_format = self.store.settings.date_format;
        let time_format = self.store.settings.time_format;
        let today = Local::now().date_naive();

        let events: Vec<(Uuid, CalendarEvent, NaiveDate)> = self
            .event_popups
            .iter()
            .filter_map(|id| {
                self.store
                    .calendar_events
                    .iter()
                    .find(|event| event.id == *id)
                    .cloned()
                    .map(|event| {
                        let date = event.date_in_year(today.year()).unwrap_or(today);
                        (*id, event, date)
                    })
            })
            .collect();
        let event_textures: Vec<Option<TextureHandle>> = events
            .iter()
            .map(|(_, event, _)| {
                event
                    .image
                    .as_ref()
                    .and_then(|url| self.texture_for_image(ctx, url))
            })
            .collect();

        let reminders: Vec<(Fired, Option<DateTime<Utc>>)> = self
            .reminder_popups
            .iter()
            .cloned()
            .map(|item| {
                let due = self
                    .store
                    .reminders
                    .iter()
                    .find(|reminder| reminder.id == item.id)
                    .map(|reminder| reminder.next_due());
                (item, due)
            })
            .collect();

        let games: Vec<FreeGame> = self.free_games_popups.iter().cloned().collect();
        for game in &games {
            if let Some(url) = game.image_url.as_deref() {
                self.request_game_image(ctx, &game.id, url);
            }
        }
        let game_covers: Vec<Option<TextureHandle>> = games
            .iter()
            .map(|game| {
                self.game_images
                    .get(&game.id)
                    .map(|(_, texture)| texture.clone())
            })
            .collect();
        let game_icons: Vec<Option<TextureHandle>> = games
            .iter()
            .map(|game| self.brand_icons.store(game.store).cloned())
            .collect();

        let total = self.pending_popups();
        let scroll_height = (ctx.content_rect().height() - 300.0).clamp(240.0, 390.0);
        let mut actions: Vec<PopupAction> = Vec::new();

        egui::Modal::new(Id::unique("multi-popup-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(500.0);
                ui.horizontal(|ui| {
                    let palette = theme::p();
                    let (badge_rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
                    ui.painter()
                        .rect_filled(badge_rect, theme::rounded(12), theme::accent_soft());
                    ui.painter().text(
                        badge_rect.center(),
                        Align2::CENTER_CENTER,
                        "🔔",
                        theme::semibold(18.0),
                        palette.accent_hover,
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tr.popup_notifications_title)
                                .font(theme::bold(20.0))
                                .color(palette.text),
                        );
                        ui.label(
                            RichText::new(tr.popup_notifications_count(total))
                                .font(theme::regular(12.5))
                                .color(palette.muted),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                ScrollArea::vertical()
                    .id_salt("multi-popup-scroll")
                    .max_height(scroll_height)
                    .min_scrolled_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 10.0).max(160.0));
                        let mut first = true;
                        for ((id, event, date), texture) in events.iter().zip(event_textures.iter())
                        {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) = multi_event_card_ui(
                                ui,
                                *id,
                                event,
                                *date,
                                texture.as_ref(),
                                tr,
                                date_format,
                                time_format,
                            ) {
                                actions.push(action);
                            }
                        }
                        for (item, due) in &reminders {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) =
                                multi_reminder_card_ui(ui, item, *due, tr, date_format, time_format)
                            {
                                actions.push(action);
                            }
                        }
                        for ((game, cover), icon) in
                            games.iter().zip(game_covers.iter()).zip(game_icons.iter())
                        {
                            if !first {
                                ui.add_space(8.0);
                            }
                            first = false;
                            if let Some(action) = multi_free_game_card_ui(
                                ui,
                                game,
                                cover.as_ref(),
                                icon.as_ref(),
                                tr,
                                date_format,
                                time_format,
                            ) {
                                actions.push(action);
                            }
                        }
                    });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Primary, 40.0, 14.0)
                            .on_hover_text(tr.popup_close_all)
                            .clicked()
                        {
                            actions.push(PopupAction::CloseAll);
                        }
                    });
                });
            });

        for action in actions {
            match action {
                PopupAction::CloseAll => {
                    self.event_popups.clear();
                    self.reminder_popups.clear();
                    self.free_games_popups.clear();
                }
                PopupAction::DismissEvent(id) => {
                    self.event_popups.retain(|queued| *queued != id);
                }
                PopupAction::OpenEvent(id) => {
                    self.event_popups.retain(|queued| *queued != id);
                    if let Some(event) = self
                        .store
                        .calendar_events
                        .iter()
                        .find(|event| event.id == id)
                    {
                        let date = event.date_in_year(today.year()).unwrap_or(today);
                        self.view = View::Calendar;
                        self.selected_date = date;
                        self.calendar_year = date.year();
                        self.calendar_month = date.month();
                        self.show_window(ctx);
                    }
                }
                PopupAction::DismissReminder { id, seq } => {
                    self.reminder_popups
                        .retain(|queued| !(queued.id == id && queued.seq == seq));
                }
                PopupAction::DoneReminder(id) => {
                    self.reminder_popups.retain(|queued| queued.id != id);
                    self.check_reminder(id);
                }
                PopupAction::OpenReminder(id) => {
                    self.reminder_popups.retain(|queued| queued.id != id);
                    self.view = View::Reminders;
                    self.open_edit_editor(id);
                    self.show_window(ctx);
                }
                PopupAction::DismissGame(id) => {
                    self.free_games_popups.retain(|queued| queued.id != id);
                }
                PopupAction::OpenGame(id) => {
                    let url = self
                        .free_games_popups
                        .iter()
                        .find(|queued| queued.id == id)
                        .map(|queued| queued.url.clone());
                    self.free_games_popups.retain(|queued| queued.id != id);
                    if let Some(url) = url {
                        self.open_link(&url);
                    }
                }
                PopupAction::OpenLink(link) => self.open_link(&link),
            }
        }
    }

    fn settings_modal(&mut self, ctx: &Context) {
        if !self.settings_open || self.file_dialog.is_some() {
            return;
        }

        let tr = self.tr();
        let mut close = false;
        let mut new_autostart: Option<bool> = None;
        let mut new_close_to_tray: Option<bool> = None;
        let mut new_theme: Option<ThemeMode> = None;
        let mut theme_mode = self.store.settings.theme;
        let mut new_language: Option<Language> = None;
        let mut language = self.store.settings.language;
        let mut date_format = self.store.settings.date_format;
        let mut new_date_format: Option<DateFormat> = None;
        let mut time_format = self.store.settings.time_format;
        let mut new_time_format: Option<TimeFormat> = None;
        let mut settings_tab = self.settings_tab;
        let mut new_free_games: Option<bool> = None;
        let free_games_enabled = self.store.settings.free_games.enabled;
        let mut check_interval = self.store.settings.free_games.check_interval_minutes;
        let mut platform_filter = self.store.settings.free_games.platform;
        let mut excluded_stores = self.store.settings.free_games.excluded_stores.clone();
        let mut remote = self.store.settings.remote.clone();
        let mut notification_sounds = self.store.settings.notification_sounds.clone();
        let mut notification_delivery = self.store.settings.notification_delivery;
        let mut new_notification_delivery: Option<NotificationDelivery> = None;
        let show_window_on_notify = self.store.settings.show_window_on_notify;
        let mut new_show_window_on_notify: Option<bool> = None;
        let mut pick_sound: Option<NotificationKind> = None;
        let mut remote_help = self.remote_help;
        let mut test_channel: Option<Channel> = None;
        let mut do_export: Option<storage::BackupScope> = None;
        let mut do_import: Option<storage::BackupScope> = None;
        let mut open_repo = false;

        let tray_available = self.tray.is_some();
        let autostart_enabled = self.autostart_enabled;
        let close_to_tray = self.store.settings.close_to_tray && tray_available;
        let data_path = self.data_path.clone();
        let remote_testing = self.remote_testing;
        let remote_status = self.remote_status.clone();
        let telegram_icon = self.channel_icons.telegram.clone();
        let discord_icon = self.channel_icons.discord.clone();
        let whatsapp_icon = self.channel_icons.whatsapp.clone();
        let signal_icon = self.channel_icons.signal.clone();
        let github_icon = self.brand_icons.github().cloned();

        let response = egui::Modal::new(Id::unique("settings-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(560.0);
                modal_title(ui, tr.settings_title, tr.settings_subtitle);

                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    let tabs = [
                        (SettingsTab::All, tr.settings_tab_all),
                        (SettingsTab::App, tr.settings_tab_app),
                        (SettingsTab::Calendar, tr.settings_tab_calendar),
                        (SettingsTab::Reminders, tr.settings_tab_reminders),
                        (SettingsTab::FreeGames, tr.settings_tab_free_games),
                    ];
                    for (tab, label) in tabs {
                        if widgets::selectable_chip(ui, label, settings_tab == tab).clicked() {
                            settings_tab = tab;
                        }
                    }
                });
                ui.add_space(12.0);
                let show_all = settings_tab == SettingsTab::All;
                let show_app = show_all || settings_tab == SettingsTab::App;
                let show_calendar = show_all || settings_tab == SettingsTab::Calendar;
                let show_reminders = show_all || settings_tab == SettingsTab::Reminders;
                let show_free_games = show_all || settings_tab == SettingsTab::FreeGames;

                let body_max_height = (ctx.content_rect().height() - 280.0).clamp(240.0, 430.0);
                ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                        if show_app {
                            widgets::section_label(ui, tr.section_startup);
                            ui.add_space(4.0);

                            setting_row(ui, tr.autostart_title, tr.autostart_desc, |ui| {
                                let mut value = autostart_enabled;
                                if widgets::toggle(ui, &mut value, tr.autostart_title).changed() {
                                    new_autostart = Some(value);
                                }
                            });

                            ui.add_space(8.0);
                            let close_desc = if tray_available {
                                tr.close_to_tray_desc
                            } else {
                                tr.close_to_tray_desc_no_tray
                            };
                            setting_row(ui, tr.close_to_tray_title, close_desc, |ui| {
                                let mut value = close_to_tray;
                                let response =
                                    widgets::toggle(ui, &mut value, tr.close_to_tray_title);
                                if response.changed() && tray_available {
                                    new_close_to_tray = Some(value);
                                }
                                if !tray_available {
                                    response.on_hover_text(tr.tray_unavailable_tip);
                                }
                            });

                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_notification_delivery);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.notification_delivery_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.notification_delivery_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let delivery_options: Vec<(
                                        NotificationDelivery,
                                        &'static str,
                                    )> = NotificationDelivery::ALL
                                        .iter()
                                        .map(|value| {
                                            let label = match value {
                                                NotificationDelivery::Both => {
                                                    tr.notification_delivery_both
                                                }
                                                NotificationDelivery::System => {
                                                    tr.notification_delivery_system
                                                }
                                                NotificationDelivery::App => {
                                                    tr.notification_delivery_app
                                                }
                                            };
                                            (*value, label)
                                        })
                                        .collect();
                                    if widgets::segmented(
                                        ui,
                                        &delivery_options,
                                        &mut notification_delivery,
                                    ) {
                                        new_notification_delivery = Some(notification_delivery);
                                    }
                                });

                            ui.add_space(8.0);
                            let open_enabled = notification_delivery.includes_app();
                            let open_desc = if open_enabled {
                                tr.notification_open_desc
                            } else {
                                tr.notification_open_unavailable
                            };
                            setting_row(ui, tr.notification_open_title, open_desc, |ui| {
                                let mut value =
                                    show_window_on_notify && notification_delivery.includes_app();
                                let response = widgets::toggle_enabled(
                                    ui,
                                    &mut value,
                                    open_enabled,
                                    tr.notification_open_title,
                                );
                                if response.changed() && open_enabled {
                                    new_show_window_on_notify = Some(value);
                                }
                                if !open_enabled {
                                    response.on_hover_text(tr.notification_open_unavailable);
                                }
                            });
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_appearance);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.theme_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.theme_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let options: Vec<(ThemeMode, &'static str)> = ThemeMode::ALL
                                        .iter()
                                        .map(|mode| {
                                            let label = match mode {
                                                ThemeMode::Dark => tr.theme_dark,
                                                ThemeMode::Light => tr.theme_light,
                                            };
                                            (*mode, label)
                                        })
                                        .collect();
                                    if widgets::segmented(ui, &options, &mut theme_mode) {
                                        new_theme = Some(theme_mode);
                                    }
                                });

                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_language);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.language_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.language_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let options: Vec<(Language, &'static str)> = Language::ALL
                                        .iter()
                                        .map(|language| {
                                            let label = match language {
                                                Language::En => tr.language_en,
                                                Language::PtBr => tr.language_pt,
                                                Language::Es => tr.language_es,
                                            };
                                            (*language, label)
                                        })
                                        .collect();
                                    if widgets::segmented(ui, &options, &mut language) {
                                        new_language = Some(language);
                                    }
                                });
                        }

                        if show_calendar {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_calendar_settings);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.date_format_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.date_format_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let date_options: Vec<(DateFormat, &'static str)> =
                                        DateFormat::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    DateFormat::Auto => tr.date_format_auto,
                                                    DateFormat::Mdy => tr.date_format_mdy,
                                                    DateFormat::Dmy => tr.date_format_dmy,
                                                    DateFormat::Ymd => tr.date_format_ymd,
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    if widgets::segmented(ui, &date_options, &mut date_format) {
                                        new_date_format = Some(date_format);
                                    }
                                    ui.add_space(14.0);
                                    ui.label(
                                        RichText::new(tr.time_format_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.time_format_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let time_options: Vec<(TimeFormat, &'static str)> =
                                        TimeFormat::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    TimeFormat::Auto => tr.time_format_auto,
                                                    TimeFormat::TwelveHour => tr.time_format_12h,
                                                    TimeFormat::TwentyFourHour => {
                                                        tr.time_format_24h
                                                    }
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    if widgets::segmented(ui, &time_options, &mut time_format) {
                                        new_time_format = Some(time_format);
                                    }
                                    if let Some(sample) = NaiveDate::from_ymd_opt(2026, 12, 17)
                                        .and_then(|date| date.and_hms_opt(14, 30, 0))
                                    {
                                        ui.add_space(12.0);
                                        egui::Frame::new()
                                            .fill(theme::p().input)
                                            .corner_radius(theme::rounded(10))
                                            .inner_margin(Margin::symmetric(12, 9))
                                            .stroke(Stroke::new(1.0, theme::p().border))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.label(
                                                    RichText::new(tr.date_format_preview)
                                                        .font(theme::regular(11.0))
                                                        .color(theme::p().faint),
                                                );
                                                ui.label(
                                                    RichText::new(tr.format_naive_full_with(
                                                        sample,
                                                        date_format,
                                                        time_format,
                                                    ))
                                                    .font(theme::semibold(13.5))
                                                    .color(theme::p().text),
                                                );
                                            });
                                    }
                                });
                        }

                        if show_free_games {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_free_games);
                            ui.add_space(4.0);
                            setting_row(
                                ui,
                                tr.free_games_alerts_title,
                                &tr.free_games_alerts_desc_for(check_interval),
                                |ui| {
                                    let mut value = free_games_enabled;
                                    if widgets::toggle(ui, &mut value, tr.free_games_alerts_title)
                                        .changed()
                                    {
                                        new_free_games = Some(value);
                                    }
                                },
                            );
                            ui.add_space(6.0);
                            ui.add(
                                Label::new(
                                    RichText::new(tr.free_games_auto_note_for(check_interval))
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_check_interval_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.free_games_check_interval_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        widgets::number_input(
                                            ui,
                                            &mut check_interval,
                                            56.0,
                                            freegames::MIN_POLL_MINUTES
                                                ..=freegames::MAX_POLL_MINUTES,
                                        );
                                        ui.label(
                                            RichText::new(tr.free_games_interval_unit)
                                                .font(theme::medium(12.5))
                                                .color(theme::p().muted),
                                        );
                                    });
                                });

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_platform_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.free_games_platform_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    let platform_options: Vec<(PlatformFilter, &'static str)> =
                                        PlatformFilter::ALL
                                            .iter()
                                            .map(|value| {
                                                let label = match value {
                                                    PlatformFilter::All => tr.platform_all,
                                                    PlatformFilter::Pc => tr.platform_pc,
                                                    PlatformFilter::Console => tr.platform_console,
                                                    PlatformFilter::Mobile => tr.platform_mobile,
                                                };
                                                (*value, label)
                                            })
                                            .collect();
                                    widgets::segmented(ui, &platform_options, &mut platform_filter);
                                });

                            ui.add_space(10.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.free_games_stores_title)
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.free_games_stores_desc)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for store in freegames::KNOWN_STORES {
                                            let included =
                                                !excluded_stores.iter().any(|excluded| {
                                                    excluded.eq_ignore_ascii_case(store)
                                                });
                                            if widgets::selectable_chip(ui, store, included)
                                                .clicked()
                                            {
                                                if included {
                                                    excluded_stores.push(store.to_string());
                                                } else {
                                                    excluded_stores.retain(|excluded| {
                                                        !excluded.eq_ignore_ascii_case(store)
                                                    });
                                                }
                                            }
                                        }
                                    });
                                });
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_sounds);
                            ui.add_space(4.0);
                            ui.add(
                                Label::new(
                                    RichText::new(tr.sounds_desc)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    let rows: Vec<_> = NotificationKind::ALL
                                        .into_iter()
                                        .map(|kind| {
                                            let label = match kind {
                                                NotificationKind::Reminder => {
                                                    tr.sound_reminder_title
                                                }
                                                NotificationKind::Calendar => {
                                                    tr.sound_calendar_title
                                                }
                                                NotificationKind::FreeGame => {
                                                    tr.sound_free_game_title
                                                }
                                            };
                                            (kind, label)
                                        })
                                        .collect();
                                    for (index, (kind, label)) in rows.into_iter().enumerate() {
                                        if index > 0 {
                                            ui.add_space(10.0);
                                            ui.separator();
                                            ui.add_space(10.0);
                                        }
                                        ui.label(
                                            RichText::new(label)
                                                .font(theme::semibold(13.0))
                                                .color(theme::p().text),
                                        );
                                        ui.add_space(6.0);
                                        let custom_active =
                                            notification_sounds.has_custom_file(kind);
                                        let current_sound = notification_sounds.sound(kind);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                            for sound in NotificationSound::clips(kind)
                                                .iter()
                                                .copied()
                                                .chain(std::iter::once(NotificationSound::Silent))
                                            {
                                                let selected =
                                                    !custom_active && current_sound == sound;
                                                if widgets::selectable_chip(
                                                    ui,
                                                    tr.sound_label(sound),
                                                    selected,
                                                )
                                                .clicked()
                                                {
                                                    let (value, custom) =
                                                        notification_sounds.slot_mut(kind);
                                                    *value = sound;
                                                    *custom = None;
                                                    crate::notify::play_sound(sound, None);
                                                }
                                            }
                                        });
                                        ui.add_space(6.0);
                                        let custom_label = notification_sounds
                                            .custom_path(kind)
                                            .map(display_file_name);
                                        ui.horizontal_wrapped(|ui| {
                                            ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                                            if widgets::button_sized(
                                                ui,
                                                &format!("🎵  {}", tr.sound_choose_file),
                                                ButtonKind::Secondary,
                                                30.0,
                                                12.0,
                                            )
                                            .clicked()
                                            {
                                                pick_sound = Some(kind);
                                            }
                                            if custom_active {
                                                if let Some(name) = custom_label {
                                                    ui.label(
                                                        RichText::new(format!("📁  {name}"))
                                                            .font(theme::medium(12.0))
                                                            .color(theme::p().text_soft),
                                                    );
                                                }
                                                if widgets::button_sized(
                                                    ui,
                                                    &format!("🗑  {}", tr.sound_remove_custom),
                                                    ButtonKind::DangerGhost,
                                                    30.0,
                                                    12.0,
                                                )
                                                .clicked()
                                                {
                                                    let (value, custom) =
                                                        notification_sounds.slot_mut(kind);
                                                    *custom = None;
                                                    let sound = *value;
                                                    crate::notify::play_sound(sound, None);
                                                }
                                            } else {
                                                ui.label(
                                                    RichText::new(tr.sound_custom_file)
                                                        .font(theme::regular(12.0))
                                                        .color(theme::p().muted),
                                                );
                                            }
                                        });
                                    }
                                    ui.add_space(10.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.sound_file_hint)
                                                .font(theme::regular(11.5))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });
                        }

                        if show_reminders {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_notifications);
                            ui.add_space(4.0);
                            ui.add(
                                Label::new(
                                    RichText::new(tr.notifications_intro)
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );
                            ui.add_space(8.0);

                            let telegram_testing = remote_testing[Channel::Telegram.index()];
                            let telegram_clicked = remote_card(
                                ui,
                                tr,
                                telegram_icon.as_ref(),
                                tr.telegram_title,
                                tr.telegram_desc,
                                &mut remote.telegram.enabled,
                                telegram_testing,
                                remote_status[Channel::Telegram.index()].as_ref(),
                                &mut remote_help[Channel::Telegram.index()],
                                |ui| {
                                    modal_label(ui, tr.telegram_token_label);
                                    widgets::secret_input(
                                        ui,
                                        &mut remote.telegram.bot_token,
                                        tr.telegram_token_hint,
                                    );
                                    ui.add_space(8.0);
                                    modal_label(ui, tr.telegram_chat_label);
                                    widgets::text_input(
                                        ui,
                                        &mut remote.telegram.chat_id,
                                        tr.telegram_chat_hint,
                                    );
                                },
                                |ui| telegram_tutorial(ui, tr),
                            );
                            if telegram_clicked {
                                test_channel = Some(Channel::Telegram);
                            }

                            ui.add_space(10.0);

                            let discord_testing = remote_testing[Channel::Discord.index()];
                            let discord_clicked = remote_card(
                                ui,
                                tr,
                                discord_icon.as_ref(),
                                tr.discord_title,
                                tr.discord_desc,
                                &mut remote.discord.enabled,
                                discord_testing,
                                remote_status[Channel::Discord.index()].as_ref(),
                                &mut remote_help[Channel::Discord.index()],
                                |ui| {
                                    modal_label(ui, tr.discord_webhook_label);
                                    widgets::secret_input(
                                        ui,
                                        &mut remote.discord.webhook_url,
                                        tr.discord_webhook_hint,
                                    );
                                },
                                |ui| discord_tutorial(ui, tr),
                            );
                            if discord_clicked {
                                test_channel = Some(Channel::Discord);
                            }

                            ui.add_space(14.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(format!("ℹ  {}", tr.unsupported_title))
                                            .font(theme::semibold(13.5))
                                            .color(theme::p().text),
                                    );
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.unsupported_intro)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });
                            ui.add_space(8.0);
                            unsupported_card(
                                ui,
                                tr.whatsapp_unsupported_title,
                                tr.whatsapp_unsupported_body,
                                whatsapp_icon.as_ref(),
                            );
                            ui.add_space(8.0);
                            unsupported_card(
                                ui,
                                tr.signal_unsupported_title,
                                tr.signal_unsupported_body,
                                signal_icon.as_ref(),
                            );
                            ui.add_space(8.0);
                            ui.add(
                                Label::new(
                                    RichText::new(format!("💡  {}", tr.unsupported_use_instead))
                                        .font(theme::regular(12.0))
                                        .color(theme::p().muted),
                                )
                                .wrap(),
                            );

                            ui.add_space(8.0);
                            ui.add(
                                Label::new(
                                    RichText::new(format!("🔒  {}", tr.credentials_note))
                                        .font(theme::regular(11.5))
                                        .color(theme::p().faint),
                                )
                                .wrap(),
                            );
                        }

                        if show_app {
                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_data);
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(theme::p().surface_2)
                                .corner_radius(theme::rounded(12))
                                .inner_margin(Margin::symmetric(14, 12))
                                .stroke(Stroke::new(1.0, theme::p().border))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new(tr.data_location)
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    ui.add_space(3.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(data_path.display().to_string())
                                                .font(theme::medium(12.0))
                                                .color(theme::p().text_soft),
                                        )
                                        .wrap(),
                                    );
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        let export_response = widgets::button_compact(
                                            ui,
                                            &format!("📤  {}", tr.export_backup),
                                            ButtonKind::Secondary,
                                            36.0,
                                            13.0,
                                        );
                                        if let Some(scope) = backup_scope_menu(
                                            ui,
                                            &export_response,
                                            tr,
                                            egui::RectAlign::BOTTOM_START,
                                            6.0,
                                            250.0,
                                        ) {
                                            do_export = Some(scope);
                                        } else if export_response.clicked() {
                                            do_export = Some(storage::BackupScope::Everything);
                                        }
                                        let import_response = widgets::button_compact(
                                            ui,
                                            &format!("📥  {}", tr.import_backup),
                                            ButtonKind::Secondary,
                                            36.0,
                                            13.0,
                                        );
                                        if let Some(scope) = backup_scope_menu(
                                            ui,
                                            &import_response,
                                            tr,
                                            egui::RectAlign::BOTTOM_START,
                                            6.0,
                                            250.0,
                                        ) {
                                            do_import = Some(scope);
                                        } else if import_response.clicked() {
                                            do_import = Some(storage::BackupScope::Everything);
                                        }
                                    });
                                    ui.add_space(4.0);
                                    ui.add(
                                        Label::new(
                                            RichText::new(tr.backup_hint)
                                                .font(theme::regular(12.0))
                                                .color(theme::p().muted),
                                        )
                                        .wrap(),
                                    );
                                });

                            ui.add_space(18.0);
                            widgets::section_label(ui, tr.section_about);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Memori")
                                            .font(theme::semibold(15.0))
                                            .color(theme::p().text),
                                    );
                                    ui.label(
                                        RichText::new(tr.about_version(storage::APP_VERSION))
                                            .font(theme::regular(12.5))
                                            .color(theme::p().muted),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(tr.about_tagline)
                                            .font(theme::regular(12.5))
                                            .color(theme::p().text_soft),
                                    );
                                    ui.add_space(8.0);
                                    if widgets::button_icon_sized(
                                        ui,
                                        github_icon.as_ref(),
                                        tr.github_button,
                                        ButtonKind::Secondary,
                                        34.0,
                                        12.5,
                                    )
                                    .on_hover_text(tr.open_repo_hint)
                                    .clicked()
                                    {
                                        open_repo = true;
                                    }
                                });
                            });
                        }
                    });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, tr.close, ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            close = true;
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.label(
                                RichText::new(tr.autosave_note)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().faint),
                            );
                        });
                    });
                });
            });

        if response.should_close() {
            close = true;
        }

        if close {
            self.settings_open = false;
        }
        self.settings_tab = settings_tab;
        if let Some(format) = new_date_format {
            if self.store.settings.date_format != format {
                self.store.settings.date_format = format;
                self.persist();
            }
        }
        if let Some(format) = new_time_format {
            if self.store.settings.time_format != format {
                self.store.settings.time_format = format;
                self.persist();
            }
        }
        if let Some(value) = new_autostart {
            self.apply_autostart(value);
        }
        if let Some(value) = new_close_to_tray {
            self.apply_close_to_tray(value);
        }
        if let Some(mode) = new_theme {
            self.apply_theme(ctx, mode);
        }
        if let Some(language) = new_language {
            self.apply_language(ctx, language);
        }
        if let Some(enabled) = new_free_games {
            self.apply_free_games_enabled(ctx, enabled);
        }
        let free_games_changed = {
            let fg = &mut self.store.settings.free_games;
            let changed = fg.check_interval_minutes != check_interval
                || fg.platform != platform_filter
                || fg.excluded_stores != excluded_stores;
            if changed {
                fg.check_interval_minutes = check_interval;
                fg.platform = platform_filter;
                fg.excluded_stores = excluded_stores;
                freegames::sanitize_settings(fg);
            }
            changed
        };
        if free_games_changed {
            self.persist();
        }
        if notification_sounds != self.store.settings.notification_sounds {
            self.store.settings.notification_sounds = notification_sounds;
            self.persist();
        }
        if let Some(delivery) = new_notification_delivery {
            if self.store.settings.notification_delivery != delivery {
                self.store.settings.notification_delivery = delivery;
                if !delivery.includes_app() {
                    self.store.settings.show_window_on_notify = false;
                    self.clear_pending_popups();
                }
                self.persist();
            }
        }
        if let Some(value) = new_show_window_on_notify {
            let can_open = self.store.settings.notification_delivery.includes_app();
            let next = value && can_open;
            if self.store.settings.show_window_on_notify != next {
                self.store.settings.show_window_on_notify = next;
                self.persist();
            }
        }
        if let Some(kind) = pick_sound {
            self.begin_sound_pick(kind);
        }
        self.remote_help = remote_help;
        if remote != self.store.settings.remote {
            let old = &self.store.settings.remote;
            if remote.telegram.bot_token != old.telegram.bot_token
                || remote.telegram.chat_id != old.telegram.chat_id
            {
                self.remote_status[Channel::Telegram.index()] = None;
            }
            if remote.discord.webhook_url != old.discord.webhook_url {
                self.remote_status[Channel::Discord.index()] = None;
            }
            self.store.settings.remote = remote;
            self.persist();
        }
        if let Some(channel) = test_channel {
            let remote = &self.store.settings.remote;
            let filled = match channel {
                Channel::Telegram => {
                    !remote.telegram.bot_token.trim().is_empty()
                        && !remote.telegram.chat_id.trim().is_empty()
                }
                Channel::Discord => !remote.discord.webhook_url.trim().is_empty(),
            };
            if filled {
                self.spawn_remote_test(ctx, channel);
            } else {
                let message = self.tr().test_missing_fields;
                self.toast(ToastKind::Error, message);
            }
        }
        if let Some(scope) = do_export {
            self.settings_open = false;
            self.begin_export(scope);
        }
        if let Some(scope) = do_import {
            self.settings_open = false;
            self.begin_import(scope);
        }
        if open_repo {
            let _ = open::that("https://github.com/Kapie77/Reminders-Check");
        }
    }

    fn file_dialog_ui(&mut self, ctx: &Context) {
        let (picked, finished) = {
            let Some(dialog) = self.file_dialog.as_mut() else {
                return;
            };
            dialog.update(ctx);
            let picked = dialog.take_picked();
            // `Cancelled` e `Closed` também encerram o diálogo: sem isto o app
            // ficaria preso com `file_dialog = Some(..)` e os modais não abririam.
            let finished = !matches!(dialog.state(), DialogState::Open);
            (picked, finished)
        };

        if finished {
            let mode = self.dialog_mode.take();
            self.file_dialog = None;
            if let Some(path) = picked {
                match mode {
                    Some(DialogMode::Export(scope)) => self.finish_export(&path, scope),
                    Some(DialogMode::Import(scope)) => self.finish_import(&path, scope),
                    Some(DialogMode::ExportCalendar) => self.finish_calendar_export(&path),
                    Some(DialogMode::ImportCalendar) => self.finish_calendar_import_file(&path),
                    Some(DialogMode::EventImage) => self.finish_event_image(&path),
                    Some(DialogMode::EventSound) => self.finish_event_sound(&path),
                    Some(DialogMode::SoundFile(kind)) => self.finish_sound_pick(kind, &path),
                    None => {}
                }
            }
        }
    }

    fn toasts_ui(&mut self, ctx: &Context) {
        if self.toasts.is_empty() {
            return;
        }
        egui::Area::new(Id::unique("toasts-area"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0))
            .order(Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_max_width(440.0);
                for toast in &self.toasts {
                    let color = toast.kind.color();
                    let glyph = toast.kind.glyph();
                    egui::Frame::new()
                        .fill(theme::p().surface_2)
                        .corner_radius(theme::rounded(12))
                        .inner_margin(Margin::symmetric(14, 12))
                        .stroke(Stroke::new(1.0, theme::alpha(color, 130)))
                        .shadow(Shadow {
                            offset: [0, 8],
                            blur: 26,
                            spread: 0,
                            color: theme::p().toast_shadow,
                        })
                        .show(ui, |ui| {
                            ui.set_width(396.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                // Ícone desenhado manualmente para ficar sempre à esquerda,
                                // alinhado com a primeira linha do texto.
                                let (icon_rect, _) =
                                    ui.allocate_exact_size(Vec2::new(18.0, 20.0), Sense::hover());
                                let painter = ui.painter().clone();
                                let galley = painter.layout_no_wrap(
                                    glyph.to_string(),
                                    theme::semibold(15.0),
                                    color,
                                );
                                painter.galley(
                                    pos2(
                                        icon_rect.center().x - galley.size().x / 2.0,
                                        icon_rect.center().y - galley.size().y / 2.0,
                                    ),
                                    galley,
                                    color,
                                );
                                let text_width = ui.available_width().max(100.0);
                                ui.allocate_ui_with_layout(
                                    vec2(text_width, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.add(
                                            Label::new(
                                                RichText::new(&toast.message)
                                                    .font(theme::medium(13.0))
                                                    .color(theme::p().text),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                            });
                        });
                    ui.add_space(8.0);
                }
            });
    }
}

fn picker_year_label(ui: &mut Ui, year: i32, transition: Option<(i32, i32, f32)>) {
    let width = ui.available_width().max(60.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let painter = ui.painter().clone();
    let font = theme::semibold(15.0);
    let fg = theme::p().text;
    if let Some((old_year, direction, eased)) = transition {
        let clip = painter.with_clip_rect(rect.shrink2(vec2(0.0, 1.0)));
        let dir = direction as f32;
        let slide = 12.0 * (1.0 - eased);
        let old_color = theme::alpha(fg, ((1.0 - eased).clamp(0.0, 1.0) * 190.0) as u8);
        let new_color = theme::alpha(fg, (eased.clamp(0.0, 1.0) * 255.0) as u8);
        let old_galley = painter.layout_no_wrap(old_year.to_string(), font.clone(), old_color);
        let new_galley = painter.layout_no_wrap(year.to_string(), font, new_color);
        let base_y = rect.center().y - new_galley.size().y / 2.0;
        clip.galley(
            pos2(
                rect.center().x - new_galley.size().x / 2.0,
                base_y + dir * slide,
            ),
            new_galley,
            new_color,
        );
        clip.galley(
            pos2(
                rect.center().x - old_galley.size().x / 2.0,
                base_y - dir * slide,
            ),
            old_galley,
            old_color,
        );
    } else {
        let galley = painter.layout_no_wrap(year.to_string(), font, fg);
        painter.galley(
            pos2(
                rect.center().x - galley.size().x / 2.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            fg,
        );
    }
}

fn month_year_button(
    ui: &mut Ui,
    month: &str,
    year: i32,
    transition: Option<(i32, i32, f32)>,
) -> egui::Response {
    let height: f32 = 34.0;
    let font = theme::medium(14.0);
    let fg = theme::p().text;
    let month_galley = ui
        .painter()
        .layout_no_wrap(month.to_string(), font.clone(), fg);
    let year_galley = ui
        .painter()
        .layout_no_wrap(year.to_string(), font.clone(), fg);
    let space_w = ui
        .painter()
        .layout_no_wrap(" ".to_string(), font.clone(), fg)
        .size()
        .x;
    let month_w = month_galley.size().x;
    let year_w = year_galley.size().x;
    let content_w = month_w + space_w + year_w;
    let pad_x = (height * 0.44).max(12.0);
    let width = content_w + pad_x * 2.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());

    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();
    let mut bg = theme::blend(theme::p().surface_2, theme::p().surface_3, hover_t);
    if pressed {
        bg = theme::p().secondary_pressed;
    }
    let radius = theme::rounded((height * 0.3).clamp(6.0, 13.0) as u8);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme::p().border),
        egui::StrokeKind::Inside,
    );
    let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
    painter.line_segment(
        [
            pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
            pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
        ],
        Stroke::new(1.0, highlight),
    );

    let start_x = rect.center().x - content_w / 2.0;
    painter.galley(
        pos2(start_x, rect.center().y - month_galley.size().y / 2.0),
        month_galley,
        fg,
    );
    let year_left = start_x + month_w + space_w;
    if let Some((old_year, direction, eased)) = transition {
        let year_clip = Rect::from_min_max(
            pos2(year_left, rect.top() + 2.0),
            pos2(year_left + year_w, rect.bottom() - 2.0),
        );
        let clipped = painter.with_clip_rect(year_clip);
        let dir = direction as f32;
        let slide = 14.0 * (1.0 - eased);
        let old_color = theme::alpha(fg, ((1.0 - eased).clamp(0.0, 1.0) * 190.0) as u8);
        let new_color = theme::alpha(fg, (eased.clamp(0.0, 1.0) * 255.0) as u8);
        let old_galley = painter.layout_no_wrap(old_year.to_string(), font.clone(), old_color);
        let new_galley = painter.layout_no_wrap(year.to_string(), font.clone(), new_color);
        let base_y = rect.center().y - new_galley.size().y / 2.0;
        clipped.galley(pos2(year_left, base_y + dir * slide), new_galley, new_color);
        clipped.galley(pos2(year_left, base_y - dir * slide), old_galley, old_color);
    } else {
        painter.galley(
            pos2(year_left, rect.center().y - year_galley.size().y / 2.0),
            year_galley,
            fg,
        );
    }

    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let owned = format!("{month} {year}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, owned.clone()));
    response
}

fn history_image_key(id: Uuid) -> String {
    format!("history-{id}")
}

fn window_icon_data(pending: usize) -> Option<Arc<egui::IconData>> {
    let (rgba, width, height) = tray::render_icon_rgba(ICON_PNG, 64, pending)?;
    Some(Arc::new(egui::IconData {
        rgba,
        width,
        height,
    }))
}

fn free_game_kind_label(tr: &Tr, game: &FreeGame) -> &'static str {
    if game.key_giveaway {
        tr.free_games_kind_key
    } else {
        match game.kind {
            FreeGameKind::Game => tr.free_games_kind_game,
            FreeGameKind::EarlyAccess => tr.free_games_kind_early_access,
        }
    }
}

fn free_game_card_ui(
    ui: &mut Ui,
    game: &FreeGame,
    tr: &Tr,
    upcoming: bool,
    cover: Option<&TextureHandle>,
    store_icon: Option<&TextureHandle>,
    date_format: DateFormat,
    time_format: TimeFormat,
) -> bool {
    let mut open_clicked = false;
    let fill = if upcoming {
        theme::p().chip_selected_bg
    } else {
        theme::p().surface
    };
    let stroke = if upcoming {
        Stroke::new(1.5, theme::p().border_strong)
    } else {
        Stroke::new(1.0, theme::p().border)
    };
    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(14))
        .inner_margin(Margin::symmetric(16, 14))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                free_game_cover_ui(
                    ui,
                    cover,
                    Vec2::new(GAME_CARD_IMAGE_W, GAME_CARD_IMAGE_H),
                    10,
                );
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        widgets::chip_icon(
                            ui,
                            store_icon,
                            "🎮",
                            &game.store,
                            theme::p().muted,
                            theme::p().surface_2,
                            Some(theme::p().border),
                        );
                        widgets::chip(
                            ui,
                            tr.free_games_free_label,
                            theme::WHITE,
                            theme::free_tag_bg(),
                            None,
                        );
                        let kind_label = free_game_kind_label(tr, game);
                        if game.key_giveaway {
                            widgets::chip(
                                ui,
                                &format!("🎯  {kind_label}"),
                                theme::key_giveaway_fg(),
                                theme::key_giveaway_soft(),
                                Some(theme::key_giveaway_stroke()),
                            );
                        } else if game.kind == FreeGameKind::EarlyAccess {
                            widgets::chip(
                                ui,
                                &format!("✨  {kind_label}"),
                                theme::p().accent_hover,
                                theme::accent_soft(),
                                Some(theme::alpha(theme::p().accent, 80)),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if upcoming {
                                widgets::button_disabled(
                                    ui,
                                    &format!("⏳  {}", tr.free_games_coming_soon),
                                    34.0,
                                    12.5,
                                );
                            } else if widgets::button_sized(
                                ui,
                                &format!("🔗  {}", tr.free_games_open_offer),
                                ButtonKind::Primary,
                                34.0,
                                12.5,
                            )
                            .clicked()
                            {
                                open_clicked = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    ui.add(
                        Label::new(
                            RichText::new(&game.title)
                                .font(theme::semibold(16.0))
                                .color(theme::p().text),
                        )
                        .wrap(),
                    );
                    if !game.description.is_empty() {
                        ui.add_space(2.0);
                        ui.add(
                            Label::new(
                                RichText::new(truncate_chars(&game.description, 220))
                                    .font(theme::regular(12.5))
                                    .color(theme::p().muted),
                            )
                            .wrap(),
                        );
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if let Some(worth) = &game.worth {
                            widgets::chip(
                                ui,
                                &format!("💰  {worth}"),
                                theme::p().muted,
                                theme::p().surface_2,
                                Some(theme::p().border),
                            );
                        }
                        if let Some(start) = game.starts_at.filter(|_| upcoming) {
                            widgets::chip(
                                ui,
                                &format!(
                                    "📌  {} {}",
                                    tr.free_games_starts_label,
                                    tr.format_local_full_with(start, date_format, time_format)
                                ),
                                theme::p().text_soft,
                                theme::p().surface_2,
                                Some(theme::p().border),
                            );
                        }
                        if let Some(end) = game.end_at {
                            widgets::chip(
                                ui,
                                &format!(
                                    "📌  {} {}",
                                    tr.free_games_ends_label,
                                    tr.format_local_full_with(end, date_format, time_format)
                                ),
                                theme::p().text_soft,
                                theme::p().surface_2,
                                Some(theme::p().border),
                            );
                        } else if !upcoming {
                            widgets::chip(
                                ui,
                                &format!("📌  {}", tr.free_games_no_end),
                                theme::p().muted,
                                theme::p().surface_2,
                                Some(theme::p().border),
                            );
                        }
                    });
                });
            });
        });
    open_clicked
}

fn setting_row(ui: &mut Ui, title: &str, description: &str, toggle: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle(ui);
                    ui.add_space(6.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.label(
                            RichText::new(title)
                                .font(theme::semibold(13.5))
                                .color(theme::p().text),
                        );
                        ui.add(
                            Label::new(
                                RichText::new(description)
                                    .font(theme::regular(12.0))
                                    .color(theme::p().muted),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
}

/// Caixa de instruções dentro de um cartão de notificação remota.
fn tutorial_box(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui);
        });
}

fn tutorial_heading(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(12.5))
            .color(theme::p().text),
    );
}

fn tutorial_step(ui: &mut Ui, number: usize, text: &str) {
    ui.add(
        Label::new(
            RichText::new(format!("{number}.  {text}"))
                .font(theme::regular(12.0))
                .color(theme::p().text_soft),
        )
        .wrap(),
    );
}

fn tutorial_code(ui: &mut Ui, code: &str) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(6))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(
                Label::new(
                    RichText::new(code)
                        .font(theme::code(11.5))
                        .color(theme::p().cyan),
                )
                .wrap(),
            );
        });
}

fn chat_id_formats_table(ui: &mut Ui, tr: &Tr) {
    egui::Grid::new("chat-id-formats")
        .num_columns(3)
        .spacing(vec2(16.0, 6.0))
        .show(ui, |ui| {
            for header in [tr.chat_id_type, tr.chat_id_format, tr.chat_id_example] {
                ui.label(
                    RichText::new(header)
                        .font(theme::semibold(11.5))
                        .color(theme::p().muted),
                );
            }
            ui.end_row();
            let rows = [
                (tr.chat_id_private, tr.chat_id_private_format, "123456789"),
                (tr.chat_id_group, tr.chat_id_group_format, "-987654321"),
                (
                    tr.chat_id_supergroup,
                    tr.chat_id_supergroup_format,
                    "-1001234567890",
                ),
            ];
            for (kind, format, example) in rows {
                ui.label(
                    RichText::new(kind)
                        .font(theme::regular(11.5))
                        .color(theme::p().text_soft),
                );
                ui.label(
                    RichText::new(format)
                        .font(theme::regular(11.5))
                        .color(theme::p().text_soft),
                );
                ui.label(
                    RichText::new(example)
                        .font(theme::code(11.5))
                        .color(theme::p().cyan),
                );
                ui.end_row();
            }
        });
}

fn telegram_tutorial(ui: &mut Ui, tr: &Tr) {
    tutorial_box(ui, |ui| {
        tutorial_heading(ui, tr.telegram_help_create_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.telegram_help_step_1);
        tutorial_step(ui, 2, tr.telegram_help_step_2);
        tutorial_step(ui, 3, tr.telegram_help_step_3);
        tutorial_step(ui, 4, tr.telegram_help_step_4);

        ui.add_space(10.0);
        tutorial_heading(ui, tr.telegram_help_chat_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.telegram_help_chat_step_1);
        tutorial_step(ui, 2, tr.telegram_help_chat_step_2);
        ui.add_space(4.0);
        tutorial_code(ui, tr.telegram_get_updates_url);
        ui.add_space(4.0);
        tutorial_step(ui, 3, tr.telegram_help_chat_step_3);

        ui.add_space(10.0);
        tutorial_heading(ui, tr.telegram_chat_formats_title);
        ui.add_space(2.0);
        chat_id_formats_table(ui, tr);
    });
}

fn discord_tutorial(ui: &mut Ui, tr: &Tr) {
    tutorial_box(ui, |ui| {
        tutorial_heading(ui, tr.discord_help_title);
        ui.add_space(2.0);
        tutorial_step(ui, 1, tr.discord_help_step_1);
        tutorial_step(ui, 2, tr.discord_help_step_2);
        tutorial_step(ui, 3, tr.discord_help_step_3);
    });
}

/// Cartão de configuração de um canal remoto (Telegram ou Discord).
/// Devolve `true` quando o botão de enviar teste foi clicado.
#[allow(clippy::too_many_arguments)]
fn remote_card(
    ui: &mut Ui,
    tr: &Tr,
    icon: Option<&TextureHandle>,
    title: &str,
    description: &str,
    enabled: &mut bool,
    testing: bool,
    status: Option<&Result<(), String>>,
    tutorial_open: &mut bool,
    fields: impl FnOnce(&mut Ui),
    tutorial: impl FnOnce(&mut Ui),
) -> bool {
    let mut clicked = false;
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(texture) = icon {
                    draw_icon(ui, texture, 38.0);
                    ui.add_space(2.0);
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(theme::semibold(13.5))
                            .color(theme::p().text),
                    );
                    ui.add(
                        Label::new(
                            RichText::new(description)
                                .font(theme::regular(12.0))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::toggle(ui, enabled, title).on_hover_text(tr.enabled_label);
                });
            });
            ui.add_space(8.0);
            fields(ui);
            ui.add_space(8.0);
            let help_label = if *tutorial_open {
                tr.tutorial_hide
            } else {
                tr.tutorial_show
            };
            if widgets::button_sized(ui, help_label, ButtonKind::Ghost, 30.0, 12.0).clicked() {
                *tutorial_open = !*tutorial_open;
            }
            if *tutorial_open {
                ui.add_space(2.0);
                tutorial(ui);
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let label = if testing { tr.sending } else { tr.send_test };
                if widgets::button_sized(ui, label, ButtonKind::Secondary, 34.0, 12.5).clicked()
                    && !testing
                {
                    clicked = true;
                }
                if !testing {
                    if let Some(result) = status {
                        let (text, color) = match result {
                            Ok(()) => (tr.status_ok.to_string(), theme::p().success),
                            Err(err) => (tr.status_failed(err), theme::p().danger),
                        };
                        ui.add(
                            Label::new(RichText::new(text).font(theme::regular(12.0)).color(color))
                                .wrap(),
                        );
                    }
                }
            });
        });
    clicked
}

// ---------------------------------------------------------------------------
// Funções auxiliares
// ---------------------------------------------------------------------------

/// Cartão informativo de um canal sem suporte (WhatsApp, Signal).
fn unsupported_card(ui: &mut Ui, title: &str, body: &str, icon: Option<&TextureHandle>) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(texture) = icon {
                    draw_icon(ui, texture, 34.0);
                    ui.add_space(2.0);
                }
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title)
                            .font(theme::semibold(13.0))
                            .color(theme::p().text),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        Label::new(
                            RichText::new(body)
                                .font(theme::regular(12.0))
                                .color(theme::p().muted),
                        )
                        .wrap(),
                    );
                });
            });
        });
}

/// Desenha um ícone quadrado (com cantos arredondados) a partir de uma textura.
fn draw_icon(ui: &mut Ui, texture: &TextureHandle, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().image(
        texture.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    response
}

/// Miniatura de um registro de notificação (capa do jogo, imagem do evento ou
/// um cartão ilustrado com o ícone da categoria).
fn notification_thumb_ui(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    glyph: &str,
    fg: Color32,
    bg: Color32,
    size: Vec2,
) -> egui::Response {
    if let Some(texture) = texture {
        let tex_size = texture.resolution_vec2();
        let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
            let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
            let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
            let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
            let half_w = uv_w * 0.5;
            let half_h = uv_h * 0.5;
            Rect::from_min_max(
                pos2(0.5 - half_w, 0.5 - half_h),
                pos2(0.5 + half_w, 0.5 + half_h),
            )
        } else {
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
        };
        let response = ui.add(
            egui::Image::from_texture((texture.id(), size))
                .fit_to_exact_size(size)
                .maintain_aspect_ratio(false)
                .uv(uv)
                .corner_radius(theme::rounded(10))
                .bg_fill(theme::p().surface_2),
        );
        ui.painter().rect_stroke(
            response.rect,
            theme::rounded(10),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response
    } else {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, theme::rounded(10), bg);
        let ring = (size.y * 0.30).min(34.0);
        painter.circle_stroke(rect.center(), ring, Stroke::new(1.0, theme::alpha(fg, 60)));
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            glyph,
            theme::bold((size.y * 0.38).max(18.0)),
            fg,
        );
        painter.rect_stroke(
            rect,
            theme::rounded(10),
            Stroke::new(1.0, theme::alpha(fg, 80)),
            egui::StrokeKind::Inside,
        );
        response
    }
}

/// Desenha uma capa de jogo com corte "cover" e cantos arredondados.
/// Sem textura, mostra um espaço reservado com o ícone de controle.
fn free_game_cover_ui(
    ui: &mut Ui,
    texture: Option<&TextureHandle>,
    size: Vec2,
    radius: u8,
) -> egui::Response {
    if let Some(texture) = texture {
        let tex_size = texture.resolution_vec2();
        let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
            let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
            let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
            let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
            let half_w = uv_w * 0.5;
            let half_h = uv_h * 0.5;
            Rect::from_min_max(
                pos2(0.5 - half_w, 0.5 - half_h),
                pos2(0.5 + half_w, 0.5 + half_h),
            )
        } else {
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
        };
        let response = ui.add(
            egui::Image::from_texture((texture.id(), size))
                .fit_to_exact_size(size)
                .maintain_aspect_ratio(false)
                .uv(uv)
                .corner_radius(theme::rounded(radius))
                .bg_fill(theme::p().surface_2),
        );
        ui.painter().rect_stroke(
            response.rect,
            theme::rounded(radius),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response
    } else {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, theme::rounded(radius), theme::p().surface_2);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "🎮",
            theme::bold((size.y * 0.30).max(16.0)),
            theme::p().faint,
        );
        painter.rect_stroke(
            rect,
            theme::rounded(radius),
            Stroke::new(1.0, theme::p().border),
            egui::StrokeKind::Inside,
        );
        response
    }
}

/// Desenha uma imagem preenchendo o retângulo (corte proporcional "cover").
fn draw_cover_image(ui: &mut Ui, texture: &TextureHandle, size: Vec2) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let tex_size = texture.resolution_vec2();
    let uv = if tex_size.x > 0.0 && tex_size.y > 0.0 {
        let scale = (size.x / tex_size.x).max(size.y / tex_size.y);
        let uv_w = (size.x / (tex_size.x * scale)).min(1.0);
        let uv_h = (size.y / (tex_size.y * scale)).min(1.0);
        let half_w = uv_w * 0.5;
        let half_h = uv_h * 0.5;
        Rect::from_min_max(
            pos2(0.5 - half_w, 0.5 - half_h),
            pos2(0.5 + half_w, 0.5 + half_h),
        )
    } else {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
    };
    let painter = ui.painter().clone();
    painter.image(texture.id(), rect, uv, Color32::WHITE);
    painter.rect_stroke(
        rect,
        theme::rounded(10),
        Stroke::new(1.0, theme::p().border),
        egui::StrokeKind::Inside,
    );
    response
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        text.to_string()
    } else if max_chars <= 1 {
        "…".to_string()
    } else {
        let mut out: String = text.chars().take(max_chars - 1).collect();
        out.push('…');
        out
    }
}

fn load_texture_from_bytes(ctx: &Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
}

fn load_icon_texture(ctx: &Context) -> Option<TextureHandle> {
    load_texture_from_bytes(ctx, "memori-logo", LOGO_PNG)
}

fn normalize_link(raw: &str, tr: &Tr) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return Err(tr.error_link_spaces.to_string());
    }
    let lower = trimmed.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("https://{trimmed}"))
    }
}

fn link_url(link: &str) -> String {
    let trimmed = link.trim();
    let lower = trimmed.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    }
}

fn display_file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
        .unwrap_or_else(|| path.to_string())
}

fn display_link(link: &str) -> String {
    let mut text = link.trim();
    for prefix in ["https://", "http://", "mailto:"] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest;
            break;
        }
    }
    let text = text.trim_end_matches('/');
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut result: String = first.to_uppercase().collect();
            result.push_str(chars.as_str());
            if result.chars().count() > 42 {
                let cut: String = result.chars().take(39).collect();
                format!("{cut}...")
            } else {
                result
            }
        }
        None => String::new(),
    }
}

fn matches_search(reminder: &Reminder, query: &str) -> bool {
    reminder.title.to_lowercase().contains(query)
        || reminder.notes.to_lowercase().contains(query)
        || reminder.link.to_lowercase().contains(query)
}

fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut result: String = first.to_uppercase().collect();
            result.push_str(chars.as_str());
            result
        }
        None => String::new(),
    }
}

fn file_dialog_labels(tr: &Tr) -> FileDialogLabels {
    FileDialogLabels {
        title_select_directory: tr.fd_title_select_directory.to_string(),
        title_select_file: tr.fd_title_select_file.to_string(),
        title_select_multiple: tr.fd_title_select_multiple.to_string(),
        title_save_file: tr.fd_title_save_file.to_string(),
        cancel: tr.fd_cancel.to_string(),
        overwrite: tr.fd_overwrite.to_string(),
        reload: tr.fd_reload.to_string(),
        working_directory: tr.fd_working_directory.to_string(),
        select_all: tr.fd_select_all.to_string(),
        show_hidden: tr.fd_show_hidden.to_string(),
        show_system_files: tr.fd_show_system_files.to_string(),
        heading_pinned: tr.fd_heading_pinned.to_string(),
        heading_places: tr.fd_heading_places.to_string(),
        heading_devices: tr.fd_heading_devices.to_string(),
        heading_removable_devices: tr.fd_heading_removable_devices.to_string(),
        home_dir: tr.fd_home_dir.to_string(),
        desktop_dir: tr.fd_desktop_dir.to_string(),
        documents_dir: tr.fd_documents_dir.to_string(),
        downloads_dir: tr.fd_downloads_dir.to_string(),
        audio_dir: tr.fd_audio_dir.to_string(),
        pictures_dir: tr.fd_pictures_dir.to_string(),
        videos_dir: tr.fd_videos_dir.to_string(),
        pin_folder: tr.fd_pin_folder.to_string(),
        unpin_folder: tr.fd_unpin_folder.to_string(),
        rename_pinned_folder: tr.fd_rename_pinned_folder.to_string(),
        selected_directory: tr.fd_selected_directory.to_string(),
        selected_file: tr.fd_selected_file.to_string(),
        selected_items: tr.fd_selected_items.to_string(),
        file_name: tr.fd_file_name.to_string(),
        file_filter_all_files: tr.fd_file_filter_all_files.to_string(),
        save_extension_any: tr.fd_save_extension_any.to_string(),
        open_button: tr.fd_open_button.to_string(),
        save_button: tr.fd_save_button.to_string(),
        cancel_button: tr.fd_cancel_button.to_string(),
        overwrite_file_modal_text: tr.fd_overwrite_file_modal_text.to_string(),
        err_empty_folder_name: tr.fd_err_empty_folder_name.to_string(),
        err_empty_file_name: tr.fd_err_empty_file_name.to_string(),
        err_directory_exists: tr.fd_err_directory_exists.to_string(),
        err_file_exists: tr.fd_err_file_exists.to_string(),
    }
}
