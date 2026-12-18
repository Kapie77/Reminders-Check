// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - interface, lógica de execução e integração com o sistema.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Local, Utc};
use eframe::Frame;
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, Id, Key, Label, Layout, Margin, Order, RichText,
    ScrollArea, Sense, Shadow, Stroke, TextureHandle, Ui, Vec2, ViewportCommand,
};
use egui_file_dialog::{FileDialog, FileDialogLabels};
use uuid::Uuid;

use crate::autostart;
use crate::i18n::{Language, Tr};
use crate::model::{Filter, IntervalUnit, Reminder, Store};
use crate::notify::{ActionCallback, Notifier, NotifyAction};
use crate::remote::{self, Channel};
use crate::storage;
use crate::theme::{self, ThemeMode};
use crate::tray::{self, TrayCommand, TrayHandle};
use crate::widgets::{self, ButtonKind};
use crate::ICON_PNG;

const ICON_ICO: &[u8] = include_bytes!("../assets/icon.ico");

// ---------------------------------------------------------------------------
// Tipos auxiliares da interface
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DialogMode {
    Export,
    Import,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorTarget {
    New,
    Existing(Uuid),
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
    reminders: Vec<Reminder>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Success,
    Info,
    Warning,
    Error,
}

impl ToastKind {
    fn color(self) -> Color32 {
        match self {
            ToastKind::Success => theme::p().success,
            ToastKind::Info => theme::p().accent_hover,
            ToastKind::Warning => theme::p().warning,
            ToastKind::Error => theme::p().danger,
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            ToastKind::Success => "✔",
            ToastKind::Info => "ℹ",
            ToastKind::Warning => "⏰",
            ToastKind::Error => "⚠",
        }
    }

    fn lifetime(self) -> Duration {
        match self {
            ToastKind::Success => Duration::from_millis(4500),
            ToastKind::Info => Duration::from_millis(5000),
            ToastKind::Warning => Duration::from_millis(9000),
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

struct Fired {
    id: Uuid,
    title: String,
    body: String,
    notes: String,
    link: String,
    seq: u32,
    total: u32,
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

pub struct RemindersApp {
    store: Store,
    data_path: PathBuf,
    filter: Filter,
    search: String,
    editor: Option<EditorState>,
    confirm_delete: Option<Uuid>,
    pending_import: Option<PendingImport>,
    settings_open: bool,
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
}

impl RemindersApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        start_minimized: bool,
        initial_action: Option<NotifyAction>,
    ) -> Self {
        let ctx = &cc.egui_ctx;

        let data_path = storage::data_file();
        let storage::LoadOutcome { store, warning } = storage::load(&data_path);
        theme::setup(ctx, store.settings.theme);

        // Garante o diretório de dados e grava o ícone usado pelas notificações do Windows.
        let ico_path = storage::asset_file("icon.ico");
        if let Some(parent) = ico_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&ico_path, ICON_ICO);

        // Iniciar com o sistema é o padrão: a cada execução, sincroniza o caminho
        // do executável no registro/atalho de inicialização automática.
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
        let icon_texture = load_icon_texture(ctx);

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
            filter: Filter::All,
            search: String::new(),
            editor: None,
            confirm_delete: None,
            pending_import: None,
            settings_open: false,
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

    fn show_window(&mut self, ctx: &Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn open_new_editor(&mut self) {
        self.editor = Some(EditorState::new(self.now));
    }

    fn open_edit_editor(&mut self, id: Uuid) {
        if let Some(reminder) = self.store.reminders.iter().find(|r| r.id == id) {
            self.editor = Some(EditorState::from_reminder(reminder));
        }
    }

    fn check_reminder(&mut self, id: Uuid) {
        let now = self.now;
        let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) else {
            return;
        };
        reminder.check(now);
        let title = reminder.title.clone();
        let next_due = reminder.next_due();
        self.persist();
        let tr = self.tr();
        let message = tr.checked_toast(&title, &tr.format_local_full(next_due));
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
        if active {
            let message = if due_now {
                tr.resumed_due(&title)
            } else {
                tr.resumed(&title, &tr.format_local_full(next_due))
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
        let mut fired: Vec<Fired> = Vec::new();
        for reminder in &mut self.store.reminders {
            if let Some(seq) = reminder.take_due_notification(now) {
                let total = reminder.notifications_per_cycle();
                let due = reminder.next_due();
                let due_text = tr.format_local_full(due);
                let body = tr.due_body(&due_text, seq, total);
                fired.push(Fired {
                    id: reminder.id,
                    title: reminder.title.clone(),
                    body,
                    notes: reminder.notes.clone(),
                    link: reminder.link.clone(),
                    seq,
                    total,
                });
            }
        }

        if fired.is_empty() {
            return;
        }
        self.persist();

        for item in fired {
            let tx = self.action_tx.clone();
            let repaint_ctx = ctx.clone();
            let callback: ActionCallback = Arc::new(move |action| {
                let _ = tx.send(action);
                repaint_ctx.request_repaint();
            });

            if let Err(err) = self
                .notifier
                .notify(item.id, &item.title, &item.body, callback, tr)
            {
                let message = tr.notify_failed(&err);
                self.toast(ToastKind::Error, message);
            }

            let message = if item.total > 1 {
                tr.due_toast_multi(&item.title, item.seq, item.total)
            } else {
                tr.due_toast_single(&item.title)
            };
            self.toast(ToastKind::Warning, message);

            self.dispatch_remote(ctx, &item);
        }
    }

    fn expire_toasts(&mut self) {
        self.toasts
            .retain(|toast| toast.created.elapsed() < toast.kind.lifetime());
    }

    // ----- backups ------------------------------------------------------------

    fn begin_export(&mut self) {
        let tr = self.tr();
        if self.store.reminders.is_empty() {
            self.toast(ToastKind::Info, tr.nothing_to_export);
            return;
        }
        let name = format!(
            "reminders-check-backup-{}.json",
            Local::now().format("%Y-%m-%d")
        );
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .title(tr.export_dialog_title)
            .default_file_name(&name)
            .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
            .default_file_filter(tr.backup_filter_name)
            .add_save_extension(tr.json_file_type, "json")
            .default_save_extension(tr.json_file_type)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Export);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.save_file();
        }
    }

    fn begin_import(&mut self) {
        let tr = self.tr();
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .title(tr.import_dialog_title)
            .add_file_filter_extensions(tr.backup_filter_name, vec!["json"])
            .default_file_filter(tr.backup_filter_name)
            .labels(file_dialog_labels(tr));
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Import);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn finish_export(&mut self, path: &Path) {
        let tr = self.tr();
        match storage::export_backup(&self.store, path) {
            Ok(count) => {
                let message =
                    tr.export_done(&tr.reminders_count(count), &path.display().to_string());
                self.toast(ToastKind::Success, message);
            }
            Err(err) => {
                let message = tr.export_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn finish_import(&mut self, path: &Path) {
        let tr = self.tr();
        match storage::import_backup(path, tr) {
            Ok(reminders) => {
                if reminders.is_empty() {
                    self.toast(ToastKind::Info, tr.import_empty_file);
                } else {
                    self.pending_import = Some(PendingImport {
                        path: path.to_path_buf(),
                        reminders,
                    });
                }
            }
            Err(err) => {
                let message = tr.import_failed(&err);
                self.toast(ToastKind::Error, message);
            }
        }
    }

    fn apply_import_merge(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let (added, skipped) =
            storage::merge_reminders(&mut self.store.reminders, pending.reminders);
        self.persist();
        let tr = self.tr();
        let added_text = tr.reminders_count(added);
        let skipped_text = (skipped > 0).then(|| tr.reminders_count(skipped));
        let message = tr.import_merged(&added_text, skipped_text.as_deref());
        self.toast(ToastKind::Success, message);
    }

    fn apply_import_replace(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let count = pending.reminders.len();
        self.store.reminders = pending.reminders;
        self.persist();
        let tr = self.tr();
        let message = tr.import_replaced(&tr.reminders_count(count));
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
            let (repeat_every, repeat_max) = if editor.repeat_enabled {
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
                repeat_every,
                repeat_max,
            )
        };

        let (target, title, notes, link, interval_value, interval_unit, repeat_every, repeat_max) =
            prepared;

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
                );
                let next_due = reminder.next_due();
                self.store.reminders.push(reminder);
                toast_message = Some(tr.created_toast(&title, &tr.format_local_full(next_due)));
            }
            EditorTarget::Existing(id) => {
                if let Some(reminder) = self.store.reminders.iter_mut().find(|r| r.id == id) {
                    let schedule_changed = reminder.interval_value != interval_value
                        || reminder.interval_unit != interval_unit
                        || reminder.repeat_every_minutes != repeat_every
                        || reminder.repeat_max != repeat_max;
                    reminder.title = title.clone();
                    reminder.notes = notes;
                    reminder.link = link;
                    reminder.interval_value = interval_value;
                    reminder.interval_unit = interval_unit;
                    reminder.repeat_every_minutes = repeat_every;
                    reminder.repeat_max = repeat_max;
                    if schedule_changed {
                        reminder.notified = 0;
                        reminder.next_notification_at = None;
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

        // Fechar a janela: esconde na bandeja ou encerra de verdade.
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.allow_close && self.store.settings.close_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                if !self.store.settings.tray_hint_shown {
                    self.store.settings.tray_hint_shown = true;
                    let tr = self.tr();
                    let _ = self
                        .notifier
                        .notify_message(tr.tray_hint_title, tr.tray_hint_body);
                    self.persist();
                }
            } else if self.allow_close || !self.store.settings.close_to_tray {
                // Encerrando de verdade: garante que nada se perca.
                let _ = storage::save(&self.data_path, &self.store);
            }
        }

        self.process_due(ctx, self.now);
        self.expire_toasts();
        ctx.request_repaint_after(Duration::from_secs(5));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        self.now = Utc::now();
        let ctx = ui.ctx().clone();

        egui::Panel::left("sidebar-panel")
            .exact_size(286.0)
            .resizable(false)
            .show_separator_line(false)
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
        self.confirm_delete_modal(&ctx);
        self.pending_import_modal(&ctx);
        self.settings_modal(&ctx);
        self.file_dialog_ui(&ctx);
        self.toasts_ui(&ctx);

        self.expire_toasts();
    }
}

// ---------------------------------------------------------------------------
// Barra lateral
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn sidebar(&mut self, ui: &mut Ui) {
        let tr = self.tr();
        // Marca do app
        ui.horizontal(|ui| {
            if let Some(texture) = self.icon_texture.clone() {
                widgets::app_mark(ui, &texture, 42.0);
            }
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Reminders Check")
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

        ui.add_space(18.0);

        if widgets::button_full(
            ui,
            &format!("+  {}", tr.new_reminder),
            ButtonKind::Primary,
            44.0,
        )
        .clicked()
        {
            self.open_new_editor();
        }

        ui.add_space(16.0);
        widgets::section_label(ui, tr.section_reminders);
        ui.add_space(2.0);

        let now = self.now;
        let due_count = self.store.due_count(now);
        let entries = [
            (Filter::All, "📋", self.store.reminders.len()),
            (Filter::Due, "⏰", due_count),
            (Filter::Active, "✔", self.store.active_count()),
            (Filter::Paused, "⏸", self.store.paused_count()),
        ];
        for (filter, glyph, count) in entries {
            let danger = filter == Filter::Due && due_count > 0;
            let selected = self.filter == filter;
            if widgets::nav_item(ui, glyph, filter.label(tr), Some(count), selected, danger)
                .clicked()
            {
                self.filter = filter;
            }
        }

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

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!(
                    "v{}  •  {}",
                    storage::APP_VERSION,
                    tr.license_short
                ))
                .font(theme::regular(11.5))
                .color(theme::p().faint),
            );
            ui.add_space(6.0);
            if widgets::side_button(ui, "⚙", tr.settings, false).clicked() {
                self.settings_open = true;
            }
            if widgets::side_button(ui, "📥", tr.import_backup, false).clicked() {
                self.begin_import();
            }
            if widgets::side_button(ui, "📤", tr.export_backup, false).clicked() {
                self.begin_export();
            }
            ui.add_space(4.0);
            ui.separator();
        });
    }
}

// ---------------------------------------------------------------------------
// Área principal
// ---------------------------------------------------------------------------

impl RemindersApp {
    fn main_area(&mut self, ui: &mut Ui) {
        let now = self.now;
        let tr = self.tr();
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
                    &format!("📅  {}", tr.today_label()),
                    theme::p().muted,
                    theme::p().surface,
                    Some(theme::p().border),
                );
            });
        });

        ui.add_space(16.0);

        // Banner de lembretes vencidos
        if due_count > 0 && self.filter != Filter::Due {
            let frame = egui::Frame::new()
                .fill(theme::danger_soft())
                .corner_radius(theme::rounded(14))
                .inner_margin(Margin::symmetric(16, 12))
                .stroke(Stroke::new(1.0, theme::alpha(theme::p().danger, 90)));
            frame.show(ui, |ui| {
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
                    if let Some(chosen) = reminder_card_ui(ui, reminder, now, tr) {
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

    fn empty_state(&mut self, ui: &mut Ui, no_reminders: bool, query: &str) {
        let tr = self.tr();
        ui.add_space(46.0);
        ui.vertical_centered(|ui| {
            if no_reminders {
                if let Some(texture) = self.icon_texture.clone() {
                    widgets::app_mark(ui, &texture, 86.0);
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
) -> Option<CardAction> {
    let due = reminder.is_due(now);
    let paused = !reminder.active;
    let total = reminder.notifications_per_cycle();

    let fill = if due {
        theme::blend(theme::p().surface, theme::p().danger, 0.06)
    } else {
        theme::p().surface
    };
    let stroke = if due {
        Stroke::new(1.0, theme::alpha(theme::p().danger, 95))
    } else {
        Stroke::new(1.0, theme::p().border)
    };

    let mut action: Option<CardAction> = None;

    egui::Frame::new()
        .fill(fill)
        .corner_radius(theme::rounded(16))
        .inner_margin(Margin::same(18))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Selo com ícone do estado
                let (badge_glyph, badge_fg, badge_bg) = if due {
                    ("⏰", theme::p().danger_bright, theme::danger_soft())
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
                            let (pill_bg, pill_fg) = if due {
                                (
                                    theme::alpha(theme::p().danger, 46),
                                    theme::p().danger_bright,
                                )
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
                                                .color(if paused {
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
                                    .color(theme::p().muted),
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
                        if let Some(repeat) = reminder.repeat_phrase(tr) {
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
                    let bar_color = if due {
                        theme::p().danger
                    } else if paused {
                        theme::p().faint
                    } else {
                        theme::p().accent
                    };
                    widgets::progress_bar(ui, reminder.progress(now), bar_color, 8.0);

                    // Próximo lembrete + contagem regressiva
                    ui.add_space(9.0);
                    let due_text =
                        tr.next_reminder_label(&tr.format_local_full(reminder.next_due()));
                    let countdown = reminder.countdown_label(now, tr);
                    let countdown_color = if due {
                        theme::p().danger_bright
                    } else if paused {
                        theme::p().faint
                    } else {
                        theme::p().cyan
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(due_text)
                                .font(theme::medium(12.5))
                                .color(theme::p().muted),
                        );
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
                            if widgets::button_sized(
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
        let now = self.now;
        let tr = self.tr();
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
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("🔔")
                                                .font(theme::semibold(18.0))
                                                .color(theme::p().accent_hover),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(tr.next_reminder_label(
                                                    &tr.format_local_full(next),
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
                                                RichText::new(capitalize_first(tr.every_prefix))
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
                                                &tr.humanize_minutes(editor.repeat_every_minutes),
                                            ))
                                            .font(theme::regular(12.0))
                                            .color(theme::p().muted),
                                        );
                                    });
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
        let incoming_count = pending.reminders.len();
        let current_count = self.store.reminders.len();
        let new_count = pending
            .reminders
            .iter()
            .filter(|r| !self.store.reminders.iter().any(|c| c.id == r.id))
            .count();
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
                                &capitalize_first(&tr.reminders_count(incoming_count)),
                                &tr.reminders_count(current_count),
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
                    RichText::new(tr.replace_note(&tr.reminders_count(current_count)))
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

    fn settings_modal(&mut self, ctx: &Context) {
        if !self.settings_open {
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
        let mut remote = self.store.settings.remote.clone();
        let mut remote_help = self.remote_help;
        let mut test_channel: Option<Channel> = None;
        let mut do_export = false;
        let mut do_import = false;
        let mut open_repo = false;

        let tray_available = self.tray.is_some();
        let autostart_enabled = self.autostart_enabled;
        let close_to_tray = self.store.settings.close_to_tray && tray_available;
        let data_path = self.data_path.clone();
        let remote_testing = self.remote_testing;
        let remote_status = self.remote_status.clone();

        let response = egui::Modal::new(Id::unique("settings-modal"))
            .frame(modal_frame())
            .backdrop_color(theme::p().backdrop)
            .show(ctx, |ui| {
                ui.set_width(560.0);
                modal_title(ui, tr.settings_title, tr.settings_subtitle);

                let body_max_height = (ctx.content_rect().height() - 190.0).max(220.0);
                ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() - 14.0).max(120.0));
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
                            let response = widgets::toggle(ui, &mut value, tr.close_to_tray_title);
                            if response.changed() && tray_available {
                                new_close_to_tray = Some(value);
                            }
                            if !tray_available {
                                response.on_hover_text(tr.tray_unavailable_tip);
                            }
                        });

                        ui.add_space(18.0);
                        widgets::section_label(ui, tr.section_appearance);
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(theme::p().surface_2)
                            .corner_radius(theme::rounded(12))
                            .inner_margin(Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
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

                        ui.add_space(8.0);
                        ui.add(
                            Label::new(
                                RichText::new(format!("🔒  {}", tr.credentials_note))
                                    .font(theme::regular(11.5))
                                    .color(theme::p().faint),
                            )
                            .wrap(),
                        );

                        ui.add_space(18.0);
                        widgets::section_label(ui, tr.section_data);
                        ui.add_space(4.0);
                        egui::Frame::new()
                            .fill(theme::p().surface_2)
                            .corner_radius(theme::rounded(12))
                            .inner_margin(Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.0, theme::p().border))
                            .show(ui, |ui| {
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
                                    if widgets::button_sized(
                                        ui,
                                        &format!("📤  {}", tr.export_backup),
                                        ButtonKind::Secondary,
                                        36.0,
                                        13.0,
                                    )
                                    .clicked()
                                    {
                                        do_export = true;
                                    }
                                    if widgets::button_sized(
                                        ui,
                                        &format!("📥  {}", tr.import_backup),
                                        ButtonKind::Secondary,
                                        36.0,
                                        13.0,
                                    )
                                    .clicked()
                                    {
                                        do_import = true;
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
                                    RichText::new("Reminders Check")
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
                                if widgets::button_sized(
                                    ui,
                                    "🌐  github.com/Kapie77/Reminders-Check",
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
        if do_export {
            self.settings_open = false;
            self.begin_export();
        }
        if do_import {
            self.settings_open = false;
            self.begin_import();
        }
        if open_repo {
            let _ = open::that("https://github.com/Kapie77/Reminders-Check");
        }
    }

    fn file_dialog_ui(&mut self, ctx: &Context) {
        let picked = {
            let Some(dialog) = self.file_dialog.as_mut() else {
                return;
            };
            dialog.update(ctx);
            dialog.take_picked()
        };

        if let Some(path) = picked {
            let mode = self.dialog_mode.take();
            self.file_dialog = None;
            match mode {
                Some(DialogMode::Export) => self.finish_export(&path),
                Some(DialogMode::Import) => self.finish_import(&path),
                None => {}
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

fn setting_row(ui: &mut Ui, title: &str, description: &str, toggle: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(theme::p().surface_2)
        .corner_radius(theme::rounded(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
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
        .show(ui, add_contents);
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
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    widgets::toggle(ui, enabled, title).on_hover_text(tr.enabled_label);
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

fn load_icon_texture(ctx: &Context) -> Option<TextureHandle> {
    let decoded = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Some(ctx.load_texture(
        "reminders-check-icon",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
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
