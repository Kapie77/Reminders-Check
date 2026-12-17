// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Reminders Check - interface, lógica de execução e integração com o sistema.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::{DateTime, Datelike, Local, Utc, Weekday};
use eframe::Frame;
use egui::{
    pos2, vec2, Align, Align2, Color32, Context, CornerRadius, Id, Key, Label, Layout, Margin,
    Order, RichText, ScrollArea, Sense, Shadow, Stroke, TextureHandle, Ui, Vec2, ViewportCommand,
};
use egui_file_dialog::{FileDialog, FileDialogLabels};
use uuid::Uuid;

use crate::autostart;
use crate::model::{
    format_local_full, humanize_minutes, humanize_span, Filter, IntervalUnit, Reminder, Store,
};
use crate::notify::{ActionCallback, Notifier, NotifyAction};
use crate::storage;
use crate::theme;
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
            ToastKind::Success => theme::SUCCESS,
            ToastKind::Info => theme::ACCENT_HOVER,
            ToastKind::Warning => theme::WARNING,
            ToastKind::Error => theme::DANGER,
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
        theme::setup(ctx);

        let data_path = storage::data_file();
        let outcome = storage::load(&data_path);

        // Garante o diretório de dados e grava o ícone usado pelas notificações do Windows.
        let ico_path = storage::asset_file("icon.ico");
        if let Some(parent) = ico_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&ico_path, ICON_ICO);

        let notifier = Notifier::new(Some(ico_path));
        let tray = tray::setup(ctx, ICON_PNG);
        let autostart_enabled = autostart::is_enabled();

        let (action_tx, action_rx) = channel::<NotifyAction>();
        if let Some(action) = initial_action {
            let _ = action_tx.send(action);
        }
        // Escuta comandos de ativação (instância única / botões das notificações).
        crate::instance::start_listener(action_tx.clone(), ctx.clone());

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
            store: outcome.store,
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
            allow_close: false,
            start_hidden: start_minimized,
            icon_texture,
        };

        if let Some(warning) = outcome.warning {
            app.toast(ToastKind::Error, warning);
        }

        // Se o app foi aberto minimizado mas não há bandeja, mostra a janela normalmente.
        if app.start_hidden && app.tray.is_none() {
            app.start_hidden = false;
        }

        app
    }

    // ----- utilidades internas ------------------------------------------------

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
            self.toast(
                ToastKind::Error,
                format!("Não foi possível salvar os dados: {err}"),
            );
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
        self.toast(
            ToastKind::Success,
            format!(
                "“{title}” conferido! Próximo lembrete em {}.",
                format_local_full(next_due)
            ),
        );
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
        if active {
            if due_now {
                self.toast(
                    ToastKind::Info,
                    format!("“{title}” retomado — ele já está vencido."),
                );
            } else {
                self.toast(
                    ToastKind::Info,
                    format!(
                        "“{title}” retomado. Próximo lembrete em {}.",
                        format_local_full(next_due)
                    ),
                );
            }
        } else {
            self.toast(
                ToastKind::Info,
                format!("“{title}” pausado. Os avisos ficam suspensos até você retomar."),
            );
        }
    }

    fn delete_reminder(&mut self, id: Uuid) {
        let Some(position) = self.store.reminders.iter().position(|r| r.id == id) else {
            return;
        };
        let removed = self.store.reminders.remove(position);
        self.persist();
        self.toast(
            ToastKind::Info,
            format!("Lembrete “{}” excluído.", removed.title),
        );
    }

    fn open_link(&mut self, link: &str) {
        let url = link_url(link);
        if let Err(err) = open::that(&url) {
            self.toast(
                ToastKind::Error,
                format!("Não foi possível abrir o link: {err}"),
            );
        }
    }

    // ----- lógica periódica ---------------------------------------------------

    fn process_due(&mut self, ctx: &Context, now: DateTime<Utc>) {
        struct Fired {
            id: Uuid,
            title: String,
            body: String,
            seq: u32,
            total: u32,
        }

        let mut fired: Vec<Fired> = Vec::new();
        for reminder in &mut self.store.reminders {
            if let Some(seq) = reminder.take_due_notification(now) {
                let total = reminder.notifications_per_cycle();
                let due = reminder.next_due();
                let body = if total > 1 {
                    format!(
                        "Venceu em {} (aviso {} de {}).\nMarque como conferido quando resolver.",
                        format_local_full(due),
                        seq,
                        total
                    )
                } else {
                    format!(
                        "Venceu em {}.\nMarque como conferido quando resolver.",
                        format_local_full(due)
                    )
                };
                fired.push(Fired {
                    id: reminder.id,
                    title: reminder.title.clone(),
                    body,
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
                .notify(item.id, &item.title, &item.body, callback)
            {
                self.toast(
                    ToastKind::Error,
                    format!("Não foi possível mostrar a notificação do sistema: {err}"),
                );
            }

            if item.total > 1 {
                self.toast(
                    ToastKind::Warning,
                    format!(
                        "“{}” venceu! Aviso {} de {} — clique em Conferido quando resolver.",
                        item.title, item.seq, item.total
                    ),
                );
            } else {
                self.toast(
                    ToastKind::Warning,
                    format!(
                        "“{}” venceu! Clique em Conferido quando resolver.",
                        item.title
                    ),
                );
            }
        }
    }

    fn expire_toasts(&mut self) {
        self.toasts
            .retain(|toast| toast.created.elapsed() < toast.kind.lifetime());
    }

    // ----- backups ------------------------------------------------------------

    fn begin_export(&mut self) {
        if self.store.reminders.is_empty() {
            self.toast(
                ToastKind::Info,
                "Você ainda não tem lembretes para exportar.",
            );
            return;
        }
        let name = format!(
            "reminders-check-backup-{}.json",
            Local::now().format("%Y-%m-%d")
        );
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .title("Exportar backup")
            .default_file_name(&name)
            .add_file_filter_extensions("Backup do Reminders Check", vec!["json"])
            .default_file_filter("Backup do Reminders Check")
            .add_save_extension("Arquivo JSON", "json")
            .default_save_extension("Arquivo JSON")
            .labels(portuguese_labels());
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Export);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.save_file();
        }
    }

    fn begin_import(&mut self) {
        let dialog = FileDialog::new()
            .id(Id::unique("reminders-file-dialog"))
            .title("Importar backup")
            .add_file_filter_extensions("Backup do Reminders Check", vec!["json"])
            .default_file_filter("Backup do Reminders Check")
            .labels(portuguese_labels());
        self.file_dialog = Some(dialog);
        self.dialog_mode = Some(DialogMode::Import);
        if let Some(dialog) = self.file_dialog.as_mut() {
            dialog.pick_file();
        }
    }

    fn finish_export(&mut self, path: &Path) {
        match storage::export_backup(&self.store, path) {
            Ok(count) => self.toast(
                ToastKind::Success,
                format!(
                    "Backup exportado com {} em {}.",
                    plural_lembretes(count),
                    path.display()
                ),
            ),
            Err(err) => self.toast(
                ToastKind::Error,
                format!("Não foi possível exportar o backup: {err}"),
            ),
        }
    }

    fn finish_import(&mut self, path: &Path) {
        match storage::import_backup(path) {
            Ok(reminders) => {
                if reminders.is_empty() {
                    self.toast(ToastKind::Info, "O arquivo não contém lembretes.");
                } else {
                    self.pending_import = Some(PendingImport {
                        path: path.to_path_buf(),
                        reminders,
                    });
                }
            }
            Err(err) => self.toast(
                ToastKind::Error,
                format!("Não foi possível importar o backup: {err}"),
            ),
        }
    }

    fn apply_import_merge(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let (added, skipped) =
            storage::merge_reminders(&mut self.store.reminders, pending.reminders);
        self.persist();
        let message = if skipped > 0 {
            format!(
                "Backup importado: {}, {} já existiam.",
                plural_lembretes(added),
                plural_lembretes(skipped)
            )
        } else {
            format!("Backup importado: {}.", plural_lembretes(added))
        };
        self.toast(ToastKind::Success, message);
    }

    fn apply_import_replace(&mut self) {
        let Some(pending) = self.pending_import.take() else {
            return;
        };
        let count = pending.reminders.len();
        self.store.reminders = pending.reminders;
        self.persist();
        self.toast(
            ToastKind::Success,
            format!(
                "Backup restaurado: {} agora fazem parte da sua lista.",
                plural_lembretes(count)
            ),
        );
    }

    // ----- editor -------------------------------------------------------------

    fn submit_editor(&mut self) {
        let now = self.now;

        let prepared = {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let title = editor.title.trim().to_string();
            if title.is_empty() {
                editor.error = Some("Dê um nome ao lembrete.".to_string());
                return;
            }
            let link = match normalize_link(&editor.link) {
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
                toast_message = Some(format!(
                    "Lembrete “{title}” criado. Próximo aviso em {}.",
                    format_local_full(next_due)
                ));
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
                    toast_message = Some(format!("Lembrete “{title}” atualizado."));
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
                if enabled {
                    self.toast(
                        ToastKind::Success,
                        "O Reminders Check vai iniciar junto com o computador, minimizado na bandeja.",
                    );
                } else {
                    self.toast(ToastKind::Info, "Inicialização automática desativada.");
                }
            }
            Err(err) => {
                self.autostart_enabled = autostart::is_enabled();
                self.toast(
                    ToastKind::Error,
                    format!("Não foi possível alterar a inicialização automática: {err}"),
                );
            }
        }
    }

    fn apply_close_to_tray(&mut self, enabled: bool) {
        self.store.settings.close_to_tray = enabled;
        self.persist();
        if enabled {
            self.toast(
                ToastKind::Info,
                "Ao fechar a janela, o app continuará rodando na bandeja.",
            );
        } else {
            self.toast(
                ToastKind::Info,
                "Ao fechar a janela, o Reminders Check será encerrado.",
            );
        }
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

        // Fechar a janela: esconde na bandeja ou encerra de verdade.
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.allow_close && self.store.settings.close_to_tray && self.tray.is_some() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                if !self.store.settings.tray_hint_shown {
                    self.store.settings.tray_hint_shown = true;
                    let _ = self.notifier.notify_message(
                        "O Reminders Check continua rodando",
                        "Os lembretes seguem ativos em segundo plano. Para abrir de novo, clique no ícone da bandeja. Para encerrar, use “Sair” no menu da bandeja.",
                    );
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
                    .fill(theme::SIDEBAR)
                    .inner_margin(Margin::symmetric(18, 20)),
            )
            .show(ui, |ui| self.sidebar(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(Margin {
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
                        .color(theme::TEXT),
                );
                ui.label(
                    RichText::new("Lembretes recorrentes")
                        .font(theme::regular(12.0))
                        .color(theme::MUTED),
                );
            });
        });

        ui.add_space(18.0);

        if widgets::button_full(ui, "+  Novo lembrete", ButtonKind::Primary, 44.0).clicked() {
            self.open_new_editor();
        }

        ui.add_space(16.0);
        widgets::section_label(ui, "LEMBRETES");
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
            if widgets::nav_item(ui, glyph, filter.label(), Some(count), selected, danger).clicked()
            {
                self.filter = filter;
            }
        }

        ui.add_space(12.0);

        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text(
                    RichText::new("🔍  Buscar lembretes...")
                        .font(theme::regular(13.5))
                        .color(theme::FAINT),
                )
                .font(theme::regular(13.5))
                .text_color(theme::TEXT)
                .desired_width(f32::INFINITY)
                .frame(widgets::input_frame()),
        );

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.add_space(2.0);
            ui.label(
                RichText::new(format!("v{}  •  Licença GPL-3.0", storage::APP_VERSION))
                    .font(theme::regular(11.5))
                    .color(theme::FAINT),
            );
            ui.add_space(6.0);
            if widgets::side_button(ui, "⚙", "Configurações", false).clicked() {
                self.settings_open = true;
            }
            if widgets::side_button(ui, "📥", "Importar backup", false).clicked() {
                self.begin_import();
            }
            if widgets::side_button(ui, "📤", "Exportar backup", false).clicked() {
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
        let due_count = self.store.due_count(now);
        let total = self.store.reminders.len();

        // Cabeçalho
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(self.filter.title())
                        .font(theme::bold(25.0))
                        .color(theme::TEXT),
                );
                let subtitle = match self.filter {
                    Filter::All => {
                        if total == 0 {
                            "Comece criando seu primeiro lembrete recorrente.".to_string()
                        } else if due_count > 0 {
                            let due_text = if due_count == 1 {
                                "1 lembrete precisa da sua atenção".to_string()
                            } else {
                                format!("{due_count} lembretes precisam da sua atenção")
                            };
                            format!("{} no total  •  {due_text}", plural_lembretes(total))
                        } else {
                            format!("{}  •  tudo em dia por enquanto", plural_lembretes(total))
                        }
                    }
                    Filter::Due => {
                        if due_count == 0 {
                            "Nenhum lembrete vencido. Tudo em dia!".to_string()
                        } else {
                            format!("{} aguardando conferência", plural_lembretes(due_count))
                        }
                    }
                    Filter::Active => {
                        let count = self.store.active_count();
                        if count == 1 {
                            "1 ativo, ordenado por proximidade do vencimento".to_string()
                        } else {
                            format!("{count} ativos, ordenados por proximidade do vencimento")
                        }
                    }
                    Filter::Paused => {
                        let count = self.store.paused_count();
                        if count == 1 {
                            "1 pausado — sem avisos até ser retomado".to_string()
                        } else {
                            format!("{count} pausados — sem avisos até serem retomados")
                        }
                    }
                };
                ui.add_space(2.0);
                ui.label(
                    RichText::new(subtitle)
                        .font(theme::regular(13.5))
                        .color(theme::MUTED),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::chip(
                    ui,
                    &format!("📅  {}", today_label()),
                    theme::MUTED,
                    theme::SURFACE,
                    Some(theme::BORDER),
                );
            });
        });

        ui.add_space(16.0);

        // Banner de lembretes vencidos
        if due_count > 0 && self.filter != Filter::Due {
            let frame = egui::Frame::new()
                .fill(theme::danger_soft())
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(16, 12))
                .stroke(Stroke::new(1.0, theme::alpha(theme::DANGER, 90)));
            frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("⏰")
                            .font(theme::semibold(17.0))
                            .color(theme::DANGER_BRIGHT),
                    );
                    let text = if due_count == 1 {
                        "1 lembrete precisa da sua atenção".to_string()
                    } else {
                        format!("{due_count} lembretes precisam da sua atenção")
                    };
                    ui.label(
                        RichText::new(text)
                            .font(theme::semibold(14.0))
                            .color(theme::DANGER_BRIGHT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(
                            ui,
                            "Ver vencidos",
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
                    if let Some(chosen) = reminder_card_ui(ui, reminder, now) {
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
        ui.add_space(46.0);
        ui.vertical_centered(|ui| {
            if no_reminders {
                if let Some(texture) = self.icon_texture.clone() {
                    widgets::app_mark(ui, &texture, 86.0);
                }
                ui.add_space(18.0);
                ui.label(
                    RichText::new("Cuide do que importa, sem precisar lembrar")
                        .font(theme::bold(22.0))
                        .color(theme::TEXT),
                );
                ui.add_space(8.0);
                ui.add(
                    Label::new(
                        RichText::new(
                            "Crie lembretes recorrentes para tarefas que precisam ser feitas de tempos em tempos — como entrar na sua conta de e-mail a cada 6 meses.Quando o prazo chegar, o Reminders Check avisa. Depois de fazer, clique em Conferido e a contagem recomeça.",
                        )
                        .font(theme::regular(14.0))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(18.0);
                if widgets::button_sized(
                    ui,
                    "+  Criar meu primeiro lembrete",
                    ButtonKind::Primary,
                    44.0,
                    14.0,
                )
                .clicked()
                {
                    self.open_new_editor();
                }
            } else if !query.is_empty() {
                ui.label(RichText::new("🔍").font(theme::bold(38.0)).color(theme::FAINT));
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Nada encontrado")
                        .font(theme::bold(20.0))
                        .color(theme::TEXT),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Nenhum lembrete corresponde à busca “{}”.",
                        self.search.trim()
                    ))
                    .font(theme::regular(13.5))
                    .color(theme::MUTED),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, "Limpar busca", ButtonKind::Secondary, 38.0, 13.5)
                    .clicked()
                {
                    self.search.clear();
                }
            } else {
                let (glyph, title, description) = match self.filter {
                    Filter::Due => (
                        "🎉",
                        "Tudo em dia!",
                        "Nenhum lembrete vencido por aqui. Quando algum prazo chegar, ele aparece nesta lista e você recebe uma notificação.",
                    ),
                    Filter::Active => (
                        "⏸",
                        "Nenhum lembrete ativo",
                        "Retome um lembrete pausado ou crie um novo para voltar a receber avisos.",
                    ),
                    Filter::Paused => (
                        "▶",
                        "Nenhum lembrete pausado",
                        "Todos os seus lembretes estão ativos. Use o botão de pausar em um deles se quiser suspender os avisos temporariamente.",
                    ),
                    Filter::All => (
                        "📋",
                        "Nada por aqui",
                        "Crie um novo lembrete para começar.",
                    ),
                };
                ui.label(RichText::new(glyph).font(theme::bold(38.0)).color(theme::FAINT));
                ui.add_space(10.0);
                ui.label(
                    RichText::new(title)
                        .font(theme::bold(20.0))
                        .color(theme::TEXT),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(description)
                            .font(theme::regular(13.5))
                            .color(theme::MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(14.0);
                if widgets::button_sized(ui, "Ver todos os lembretes", ButtonKind::Secondary, 38.0, 13.5)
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

fn reminder_card_ui(ui: &mut Ui, reminder: &Reminder, now: DateTime<Utc>) -> Option<CardAction> {
    let due = reminder.is_due(now);
    let paused = !reminder.active;
    let total = reminder.notifications_per_cycle();

    let fill = if due {
        theme::blend(theme::SURFACE, theme::DANGER, 0.06)
    } else {
        theme::SURFACE
    };
    let stroke = if due {
        Stroke::new(1.0, theme::alpha(theme::DANGER, 95))
    } else {
        Stroke::new(1.0, theme::BORDER)
    };

    let mut action: Option<CardAction> = None;

    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(18))
        .stroke(stroke)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Selo com ícone do estado
                let (badge_glyph, badge_fg, badge_bg) = if due {
                    ("⏰", theme::DANGER_BRIGHT, theme::danger_soft())
                } else if paused {
                    ("⏸", theme::MUTED, theme::SURFACE_2)
                } else {
                    ("🔔", theme::ACCENT_HOVER, theme::accent_soft())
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
                                (theme::alpha(theme::DANGER, 46), theme::DANGER_BRIGHT)
                            } else if paused {
                                (theme::SURFACE_2, theme::MUTED)
                            } else {
                                (theme::accent_soft(), theme::ACCENT_HOVER)
                            };
                            widgets::pill(ui, &reminder.status_label(now), pill_bg, pill_fg);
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
                                                    theme::TEXT_SOFT
                                                } else {
                                                    theme::TEXT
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
                                    .color(theme::MUTED),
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
                            &format!("🔁  {}", reminder.interval_phrase()),
                            theme::ACCENT_HOVER,
                            theme::accent_soft(),
                            None,
                        );
                        if let Some(repeat) = reminder.repeat_phrase() {
                            widgets::chip(
                                ui,
                                &format!("⏱  {repeat}"),
                                theme::CYAN,
                                theme::cyan_soft(),
                                None,
                            );
                        }
                        if !reminder.link.is_empty() {
                            let shown = display_link(&reminder.link);
                            if widgets::chip_link(
                                ui,
                                &format!("🔗  {shown}"),
                                theme::CYAN,
                                theme::cyan_soft(),
                                theme::alpha(theme::CYAN, 54),
                            )
                            .on_hover_text("Abrir link no navegador")
                            .clicked()
                            {
                                action = Some(CardAction::OpenLink(reminder.link.clone()));
                            }
                        }
                    });

                    // Barra de progresso do ciclo
                    ui.add_space(12.0);
                    let bar_color = if due {
                        theme::DANGER
                    } else if paused {
                        theme::FAINT
                    } else {
                        theme::ACCENT
                    };
                    widgets::progress_bar(ui, reminder.progress(now), bar_color, 8.0);

                    // Próximo lembrete + contagem regressiva
                    ui.add_space(9.0);
                    let due_text = format!(
                        "Próximo lembrete: {}",
                        format_local_full(reminder.next_due())
                    );
                    let countdown = reminder.countdown_label(now);
                    let countdown_color = if due {
                        theme::DANGER_BRIGHT
                    } else if paused {
                        theme::FAINT
                    } else {
                        theme::CYAN
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(due_text)
                                .font(theme::medium(12.5))
                                .color(theme::MUTED),
                        );
                        ui.label(
                            RichText::new("•")
                                .font(theme::regular(12.5))
                                .color(theme::FAINT),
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
                                .on_hover_text("Excluir lembrete")
                                .clicked()
                            {
                                action = Some(CardAction::Delete(reminder.id));
                            }
                            let (pause_glyph, pause_tip) = if reminder.active {
                                ("⏸", "Pausar lembrete")
                            } else {
                                ("▶", "Retomar lembrete")
                            };
                            if widgets::icon_button(ui, pause_glyph, ButtonKind::Ghost, 36.0)
                                .on_hover_text(pause_tip)
                                .clicked()
                            {
                                action = Some(CardAction::Toggle(reminder.id));
                            }
                            if widgets::button_sized(
                                ui,
                                "✎  Editar",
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
                                "✔  Conferido",
                                ButtonKind::Success,
                                36.0,
                                13.0,
                            )
                            .on_hover_text("Já fiz isso — reiniciar a contagem a partir de agora")
                            .clicked()
                            {
                                action = Some(CardAction::Check(reminder.id));
                            }

                            if due && total > 1 {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "Aviso {} de {} neste ciclo",
                                            reminder.notified.max(1).min(total),
                                            total
                                        ))
                                        .font(theme::medium(12.0))
                                        .color(theme::WARNING),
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
    painter.rect_filled(rect, CornerRadius::same(13), bg);
    let galley = painter.layout_no_wrap(glyph.to_string(), theme::semibold(20.0), fg);
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
}

// ---------------------------------------------------------------------------
// Modais
// ---------------------------------------------------------------------------

fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::SURFACE)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(24))
        .stroke(Stroke::new(1.0, theme::BORDER_STRONG))
        .shadow(Shadow {
            offset: [0, 14],
            blur: 44,
            spread: 2,
            color: Color32::from_black_alpha(150),
        })
}

fn modal_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(12.5))
            .color(theme::TEXT_SOFT),
    );
}

fn modal_title(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(
        RichText::new(title)
            .font(theme::bold(20.0))
            .color(theme::TEXT),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(subtitle)
            .font(theme::regular(13.0))
            .color(theme::MUTED),
    );
    ui.add_space(16.0);
}

impl RemindersApp {
    fn editor_modal(&mut self, ctx: &Context) {
        let now = self.now;
        let mut close = false;
        let mut submit = false;

        {
            let Some(editor) = self.editor.as_mut() else {
                return;
            };
            let is_new = matches!(editor.target, EditorTarget::New);

            let response = egui::Modal::new(Id::unique("editor-modal"))
                .frame(modal_frame())
                .backdrop_color(Color32::from_black_alpha(170))
                .show(ctx, |ui| {
                    ui.set_width(540.0);
                    if is_new {
                        modal_title(
                            ui,
                            "Novo lembrete",
                            "Dê um nome, escolha a frequência e o app cuida de avisar você.",
                        );
                    } else {
                        modal_title(
                            ui,
                            "Editar lembrete",
                            "Ajuste os dados ou a frequência. O ciclo atual é mantido.",
                        );
                    }

                    // O corpo rola quando o conteúdo não cabe na altura da janela.
                    let body_max_height = (ctx.content_rect().height() - 224.0).max(200.0);
                    ScrollArea::vertical()
                        .id_salt(("editor-scroll", editor.session))
                        .max_height(body_max_height)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                    ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                    modal_label(ui, "Título");
                    let title_response = widgets::text_input(
                        ui,
                        &mut editor.title,
                        "Ex.: Entrar na conta de e-mail",
                    );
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
                    modal_label(ui, "Notas (opcional)");
                    widgets::text_area(
                        ui,
                        &mut editor.notes,
                        "Alguma observação para lembrar depois...",
                        3,
                    );

                    ui.add_space(12.0);
                    modal_label(ui, "Link (opcional)");
                    widgets::text_input(
                        ui,
                        &mut editor.link,
                        "https://... (abre no navegador com um clique)",
                    );

                    ui.add_space(14.0);
                    modal_label(ui, "Frequência");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("A cada")
                                .font(theme::regular(13.5))
                                .color(theme::TEXT_SOFT),
                        );
                        widgets::number_input(ui, &mut editor.interval_value, 58.0, 1..=9999);
                        let mut unit = editor.interval_unit;
                        let mut options: Vec<(IntervalUnit, &'static str)> = IntervalUnit::ALL
                            .iter()
                            .map(|u| (*u, u.button_label()))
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
                    let unit_label = if value == 1 {
                        editor.interval_unit.singular()
                    } else {
                        editor.interval_unit.plural()
                    };
                    egui::Frame::new()
                        .fill(theme::accent_soft())
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 11))
                        .stroke(Stroke::new(1.0, theme::alpha(theme::ACCENT, 70)))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("🔔")
                                        .font(theme::semibold(18.0))
                                        .color(theme::ACCENT_HOVER),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "Próximo lembrete: {}",
                                            format_local_full(next)
                                        ))
                                        .font(theme::semibold(13.5))
                                        .color(theme::TEXT),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "em {}  •  a cada {value} {unit_label}",
                                            humanize_span(now, next)
                                        ))
                                        .font(theme::regular(12.5))
                                        .color(theme::TEXT_SOFT),
                                    );
                                });
                            });
                        });

                    // Repetição do aviso
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            widgets::toggle(ui, &mut editor.repeat_enabled);
                            ui.add_space(4.0);
                            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                                ui.label(
                                    RichText::new("Repetir o aviso até eu conferir")
                                        .font(theme::semibold(13.5))
                                        .color(theme::TEXT),
                                );
                                ui.label(
                                    RichText::new(
                                        "Se você ainda não tiver marcado como conferido, o app avisa de novo.",
                                    )
                                    .font(theme::regular(12.0))
                                    .color(theme::MUTED),
                                );
                            });
                        });
                    });

                    if editor.repeat_enabled {
                        ui.add_space(10.0);
                        egui::Frame::new()
                            .fill(theme::SURFACE_2)
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(14, 12))
                            .stroke(Stroke::new(1.0, theme::BORDER))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("A cada")
                                            .font(theme::regular(13.0))
                                            .color(theme::TEXT_SOFT),
                                    );
                                    widgets::number_input(
                                        ui,
                                        &mut editor.repeat_every_minutes,
                                        58.0,
                                        1..=43_200,
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "minutos  ({})",
                                            humanize_minutes(editor.repeat_every_minutes)
                                        ))
                                        .font(theme::regular(13.0))
                                        .color(theme::TEXT_SOFT),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("Repetir mais")
                                            .font(theme::regular(13.0))
                                            .color(theme::TEXT_SOFT),
                                    );
                                    widgets::number_input(ui, &mut editor.repeat_extra, 50.0, 1..=100);
                                    let extra = editor.repeat_extra.clamp(1, 100);
                                    let vezes = if extra == 1 {
                                        "vez".to_string()
                                    } else {
                                        format!("{extra} vezes")
                                    };
                                    ui.label(
                                        RichText::new(format!("{vezes}, além do primeiro aviso"))
                                            .font(theme::regular(13.0))
                                            .color(theme::TEXT_SOFT),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Total: até {} por ciclo — o primeiro ao vencer e mais {} a cada {}.",
                                        {
                                            let total = 1 + editor.repeat_extra.clamp(1, 100);
                                            if total == 1 {
                                                "1 aviso".to_string()
                                            } else {
                                                format!("{total} avisos")
                                            }
                                        },
                                        {
                                            let extra = editor.repeat_extra.clamp(1, 100);
                                            if extra == 1 {
                                                "1 vez".to_string()
                                            } else {
                                                format!("{extra} vezes")
                                            }
                                        },
                                        humanize_minutes(editor.repeat_every_minutes)
                                    ))
                                    .font(theme::regular(12.0))
                                    .color(theme::MUTED),
                                );
                            });
                    }

                    if let Some(error) = &editor.error {
                        ui.add_space(12.0);
                        egui::Frame::new()
                            .fill(theme::danger_soft())
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(12, 9))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("⚠  {error}"))
                                        .font(theme::medium(13.0))
                                        .color(theme::DANGER_BRIGHT),
                                );
                            });
                    }
                        });

                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let save_label = if is_new {
                                "Salvar lembrete"
                            } else {
                                "Salvar alterações"
                            };
                            if widgets::button_sized(ui, save_label, ButtonKind::Primary, 40.0, 14.0)
                                .clicked()
                            {
                                submit = true;
                            }
                            if widgets::button_sized(ui, "Cancelar", ButtonKind::Secondary, 40.0, 13.5)
                                .clicked()
                            {
                                close = true;
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.label(
                                    RichText::new("Esc para cancelar")
                                        .font(theme::regular(12.0))
                                        .color(theme::FAINT),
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
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(
                    RichText::new("🗑")
                        .font(theme::bold(30.0))
                        .color(theme::DANGER),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Excluir lembrete?")
                        .font(theme::bold(19.0))
                        .color(theme::TEXT),
                );
                ui.add_space(6.0);
                ui.add(
                    Label::new(
                        RichText::new(format!(
                            "“{title}” será removido da sua lista. Essa ação não pode ser desfeita."
                        ))
                        .font(theme::regular(13.5))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );
                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, "Excluir", ButtonKind::Danger, 40.0, 14.0)
                            .clicked()
                        {
                            confirmed = true;
                        }
                        if widgets::button_sized(ui, "Cancelar", ButtonKind::Secondary, 40.0, 13.5)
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
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(470.0);
                modal_title(
                    ui,
                    "Importar backup",
                    "Escolha como os lembretes do arquivo devem entrar na sua lista.",
                );

                egui::Frame::new()
                    .fill(theme::SURFACE_2)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(14, 11))
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("📄  {file_name}"))
                                .font(theme::semibold(13.0))
                                .color(theme::TEXT),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{} encontrados no arquivo  •  {} na sua lista atual",
                                capitalize_first(&plural_lembretes(incoming_count)),
                                plural_lembretes(current_count)
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::MUTED),
                        );
                    });

                ui.add_space(14.0);
                if widgets::button_full(
                    ui,
                    &if new_count == 0 {
                        "Mesclar com os atuais  (nenhum novo)".to_string()
                    } else {
                        format!("Mesclar com os atuais  (+{new_count})")
                    },
                    ButtonKind::Primary,
                    42.0,
                )
                .clicked()
                {
                    choice = Some(ImportChoice::Merge);
                }
                let merge_note = if new_count == 0 {
                    format!(
                        "Nenhum lembrete novo: todos os {incoming_count} do arquivo já estão na sua lista (pelo identificador)."
                    )
                } else if duplicate_count == 0 {
                    "Adiciona apenas os lembretes que ainda não existem na sua lista (pelo identificador)."
                        .to_string()
                } else {
                    format!(
                        "Adiciona os lembretes novos (pelo identificador). Já presentes na sua lista: {duplicate_count}."
                    )
                };
                ui.label(
                    RichText::new(merge_note)
                        .font(theme::regular(12.0))
                        .color(theme::MUTED),
                );

                ui.add_space(12.0);
                if widgets::button_full(ui, "Substituir todos os lembretes", ButtonKind::Danger, 42.0)
                    .clicked()
                {
                    choice = Some(ImportChoice::Replace);
                }
                ui.label(
                    RichText::new(format!(
                        "Apaga {} da sua lista e usa apenas o conteúdo do backup.",
                        plural_lembretes(current_count)
                    ))
                    .font(theme::regular(12.0))
                    .color(theme::MUTED),
                );

                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, "Cancelar", ButtonKind::Secondary, 38.0, 13.5)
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

        let mut close = false;
        let mut new_autostart: Option<bool> = None;
        let mut new_close_to_tray: Option<bool> = None;
        let mut do_export = false;
        let mut do_import = false;
        let mut open_repo = false;

        let tray_available = self.tray.is_some();
        let autostart_enabled = self.autostart_enabled;
        let close_to_tray = self.store.settings.close_to_tray && tray_available;
        let data_path = self.data_path.clone();

        let response = egui::Modal::new(Id::unique("settings-modal"))
            .frame(modal_frame())
            .backdrop_color(Color32::from_black_alpha(170))
            .show(ctx, |ui| {
                ui.set_width(560.0);
                modal_title(
                    ui,
                    "Configurações",
                    "Ajuste como o Reminders Check inicia, roda em segundo plano e guarda seus dados.",
                );

                let body_max_height = (ctx.content_rect().height() - 190.0).max(220.0);
                ScrollArea::vertical()
                    .id_salt("settings-scroll")
                    .max_height(body_max_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - 14.0).max(120.0));
                widgets::section_label(ui, "INICIALIZAÇÃO E SEGUNDO PLANO");
                ui.add_space(4.0);

                setting_row(
                    ui,
                    "Iniciar com o computador",
                    "Abre o Reminders Check minimizado na bandeja ao ligar o computador.",
                    |ui| {
                        let mut value = autostart_enabled;
                        if widgets::toggle(ui, &mut value).changed() {
                            new_autostart = Some(value);
                        }
                    },
                );

                ui.add_space(8.0);
                setting_row(
                    ui,
                    "Continuar em segundo plano ao fechar",
                    if tray_available {
                        "Ao fechar a janela, o app segue ativo na bandeja para avisar dos lembretes. Para encerrar, use “Sair” no menu da bandeja."
                    } else {
                        "A bandeja do sistema não está disponível neste ambiente, então o app precisará ser encerrado ao fechar a janela."
                    },
                    |ui| {
                        let mut value = close_to_tray;
                        let response = widgets::toggle(ui, &mut value);
                        if response.changed() && tray_available {
                            new_close_to_tray = Some(value);
                        }
                        if !tray_available {
                            response.on_hover_text("Bandeja do sistema indisponível");
                        }
                    },
                );

                ui.add_space(18.0);
                widgets::section_label(ui, "SEUS DADOS");
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(theme::SURFACE_2)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(14, 12))
                    .stroke(Stroke::new(1.0, theme::BORDER))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Os lembretes ficam salvos neste computador em:")
                                .font(theme::regular(12.5))
                                .color(theme::MUTED),
                        );
                        ui.add_space(3.0);
                        ui.add(
                            Label::new(
                                RichText::new(data_path.display().to_string())
                                    .font(theme::medium(12.0))
                                    .color(theme::TEXT_SOFT),
                            )
                            .wrap(),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if widgets::button_sized(
                                ui,
                                "📤  Exportar backup",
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
                                "📥  Importar backup",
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
                                RichText::new(
                                    "Use o backup para levar seus lembretes para outro computador ou recuperá-los depois de formatar o PC.",
                                )
                                .font(theme::regular(12.0))
                                .color(theme::MUTED),
                            )
                            .wrap(),
                        );
                    });

                ui.add_space(18.0);
                widgets::section_label(ui, "SOBRE");
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Reminders Check")
                                .font(theme::semibold(15.0))
                                .color(theme::TEXT),
                        );
                        ui.label(
                            RichText::new(format!(
                                "Versão {}  •  Licenciado sob GNU GPL v3.0",
                                storage::APP_VERSION
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::MUTED),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Lembretes recorrentes que se renovam a cada conferência. Código aberto e gratuito.",
                            )
                            .font(theme::regular(12.5))
                            .color(theme::TEXT_SOFT),
                        );
                        ui.add_space(8.0);
                        if widgets::button_sized(
                            ui,
                            "🌐  github.com/Kapie77/Reminders-Check",
                            ButtonKind::Secondary,
                            34.0,
                            12.5,
                        )
                        .on_hover_text("Abrir a página do projeto no navegador")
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
                        if widgets::button_sized(ui, "Fechar", ButtonKind::Secondary, 40.0, 13.5)
                            .clicked()
                        {
                            close = true;
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.label(
                                RichText::new("As alterações são salvas automaticamente.")
                                    .font(theme::regular(12.0))
                                    .color(theme::FAINT),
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
                        .fill(theme::SURFACE_2)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 12))
                        .stroke(Stroke::new(1.0, theme::alpha(color, 130)))
                        .shadow(Shadow {
                            offset: [0, 8],
                            blur: 26,
                            spread: 0,
                            color: Color32::from_black_alpha(120),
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
                                                    .color(theme::TEXT),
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
        .fill(theme::SURFACE_2)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(14, 12))
        .stroke(Stroke::new(1.0, theme::BORDER))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    toggle(ui);
                    ui.add_space(6.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        ui.label(
                            RichText::new(title)
                                .font(theme::semibold(13.5))
                                .color(theme::TEXT),
                        );
                        ui.add(
                            Label::new(
                                RichText::new(description)
                                    .font(theme::regular(12.0))
                                    .color(theme::MUTED),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
}

// ---------------------------------------------------------------------------
// Funções auxiliares
// ---------------------------------------------------------------------------

impl Filter {
    fn title(self) -> &'static str {
        match self {
            Filter::All => "Todos os lembretes",
            Filter::Due => "Vencidos",
            Filter::Active => "Ativos",
            Filter::Paused => "Pausados",
        }
    }
}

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

fn normalize_link(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if trimmed.chars().any(|c| c.is_whitespace()) {
        return Err("O link não pode conter espaços.".to_string());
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

fn plural_lembretes(count: usize) -> String {
    if count == 1 {
        "1 lembrete".to_string()
    } else {
        format!("{count} lembretes")
    }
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

fn today_label() -> String {
    let today = Local::now().date_naive();
    let weekday = match today.weekday() {
        Weekday::Mon => "segunda-feira",
        Weekday::Tue => "terça-feira",
        Weekday::Wed => "quarta-feira",
        Weekday::Thu => "quinta-feira",
        Weekday::Fri => "sexta-feira",
        Weekday::Sat => "sábado",
        Weekday::Sun => "domingo",
    };
    let month = match today.month() {
        1 => "janeiro",
        2 => "fevereiro",
        3 => "março",
        4 => "abril",
        5 => "maio",
        6 => "junho",
        7 => "julho",
        8 => "agosto",
        9 => "setembro",
        10 => "outubro",
        11 => "novembro",
        _ => "dezembro",
    };
    format!("{weekday}, {} de {month}", today.day())
}

fn portuguese_labels() -> FileDialogLabels {
    FileDialogLabels {
        title_select_directory: "Selecionar pasta".to_string(),
        title_select_file: "Abrir backup".to_string(),
        title_select_multiple: "Selecionar arquivos".to_string(),
        title_save_file: "Salvar backup".to_string(),
        cancel: "Cancelar".to_string(),
        overwrite: "Substituir".to_string(),
        reload: "Atualizar".to_string(),
        working_directory: "Ir para a pasta de trabalho".to_string(),
        select_all: "Selecionar tudo".to_string(),
        show_hidden: "Mostrar ocultos".to_string(),
        show_system_files: "Mostrar arquivos do sistema".to_string(),
        heading_pinned: "Fixados".to_string(),
        heading_places: "Locais".to_string(),
        heading_devices: "Unidades".to_string(),
        heading_removable_devices: "Dispositivos removíveis".to_string(),
        home_dir: "Início".to_string(),
        desktop_dir: "Área de Trabalho".to_string(),
        documents_dir: "Documentos".to_string(),
        downloads_dir: "Downloads".to_string(),
        audio_dir: "Músicas".to_string(),
        pictures_dir: "Imagens".to_string(),
        videos_dir: "Vídeos".to_string(),
        pin_folder: "Fixar".to_string(),
        unpin_folder: "Desafixar".to_string(),
        rename_pinned_folder: "Renomear".to_string(),
        selected_directory: "Pasta selecionada:".to_string(),
        selected_file: "Arquivo selecionado:".to_string(),
        selected_items: "Itens selecionados:".to_string(),
        file_name: "Nome do arquivo:".to_string(),
        file_filter_all_files: "Todos os arquivos".to_string(),
        save_extension_any: "Qualquer".to_string(),
        open_button: "Abrir".to_string(),
        save_button: "Salvar".to_string(),
        cancel_button: "Cancelar".to_string(),
        overwrite_file_modal_text: "já existe. Deseja substituí-lo?".to_string(),
        err_empty_folder_name: "O nome da pasta não pode ficar vazio".to_string(),
        err_empty_file_name: "O nome do arquivo não pode ficar vazio".to_string(),
        err_directory_exists: "Já existe uma pasta com esse nome".to_string(),
        err_file_exists: "Já existe um arquivo com esse nome".to_string(),
        ..Default::default()
    }
}
