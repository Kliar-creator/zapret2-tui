//! Application state and input handling.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::backend::{self, config, presets, probe, service, Ctx, HostFile};
use crate::i18n::{self, tr};
use crate::settings::Settings;

// ---------------------------------------------------------------------------
// Tabs
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Status,
    Strategy,
    Hostlists,
    Logs,
    Tests,
    Settings,
    Help,
}

impl Tab {
    pub const ALL: [Tab; 7] = [
        Tab::Status,
        Tab::Strategy,
        Tab::Hostlists,
        Tab::Logs,
        Tab::Tests,
        Tab::Settings,
        Tab::Help,
    ];

    pub fn index(self) -> usize {
        match self {
            Tab::Status => 0,
            Tab::Strategy => 1,
            Tab::Hostlists => 2,
            Tab::Logs => 3,
            Tab::Tests => 4,
            Tab::Settings => 5,
            Tab::Help => 6,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Tab::Status => tr("1 Обзор", "1 Overview"),
            Tab::Strategy => tr("2 Стратегия", "2 Strategy"),
            Tab::Hostlists => tr("3 Хостлисты", "3 Hostlists"),
            Tab::Logs => tr("4 Логи", "4 Logs"),
            Tab::Tests => tr("5 Тесты", "5 Tests"),
            Tab::Settings => tr("6 Настройки", "6 Settings"),
            Tab::Help => tr("7 Помощь", "7 Help"),
        }
    }

    pub fn next(self) -> Tab {
        Tab::ALL[(self.index() + 1) % Tab::ALL.len()]
    }

    pub fn prev(self) -> Tab {
        Tab::ALL[(self.index() + Tab::ALL.len() - 1) % Tab::ALL.len()]
    }
}

// ---------------------------------------------------------------------------
// Messages from background threads
// ---------------------------------------------------------------------------

pub enum Msg {
    TaskLine(String),
    TaskDone(Result<String, String>),
    Probe(usize, probe::ProbeResult),
    DnsProbe(Vec<(String, Result<usize, String>)>),
}

// ---------------------------------------------------------------------------
// Small state types
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Ok,
    Warn,
    Err,
}

pub struct Toast {
    pub text: String,
    pub level: Level,
    pub at: Instant,
}

#[derive(Default)]
pub struct Info {
    pub installed: bool,
    pub bin: bool,
    pub config: bool,
    pub commit: String,
    pub version: String,
}

#[derive(Default)]
pub struct TaskState {
    pub running: bool,
    pub title: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionKind {
    Start,
    Stop,
    Restart,
    Enable,
    Disable,
    Install,
    EditConfig,
    Blockcheck,
}

pub struct StatusAction {
    pub kind: ActionKind,
    pub label: String,
    pub desc: String,
}

#[derive(Clone)]
pub struct Interactive {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub need_root: bool,
    pub label: String,
}

#[derive(Clone)]
pub enum ConfirmAction {
    Service(ActionKind),
    Install(bool), // true = update
    ApplyPreset(usize),
    ToggleFwtype,
    Blockcheck,
    ApplyDns,
    ResetSettings,
}

#[derive(Clone, Copy)]
pub enum PromptAction {
    AddDomain,
}

pub enum Mode {
    Normal,
    Confirm {
        message: String,
        action: ConfirmAction,
    },
    Prompt {
        prompt: String,
        value: String,
        action: PromptAction,
    },
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

pub struct App {
    pub ctx: Ctx,
    pub tab: Tab,

    pub info: Info,
    pub cfg: config::ParsedConfig,
    pub cfg_raw: Option<String>,
    pub config_error: Option<String>,
    pub service: service::ServiceStatus,

    pub presets: Vec<presets::Preset>,
    pub preset_idx: usize,
    pub strategy_scroll: u16,
    pub help_scroll: u16,

    pub settings: Settings,
    pub settings_idx: usize,
    pub dns_results: Option<Vec<(String, Result<usize, String>)>>,
    pub dns_probing: bool,

    pub hosts: Vec<HostFile>,
    pub host_idx: usize,
    pub host_preview: Vec<String>,
    pub host_error: Option<String>,

    pub tests: Vec<probe::Target>,
    pub test_results: Vec<Option<probe::ProbeResult>>,
    pub test_idx: usize,
    pub probes_running: usize,

    pub logs: Vec<String>,
    pub log_error: Option<String>,
    pub follow: bool,
    pub log_offset: usize,
    last_logs_at: Option<Instant>,

    pub status_idx: usize,
    pub task: TaskState,

    pub mode: Mode,
    pub toast: Option<Toast>,
    pub suspend: Option<Interactive>,
    pub should_quit: bool,

    pub tx: Sender<Msg>,
    pub rx: Receiver<Msg>,
    last_service_at: Instant,
}

impl App {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let ctx = Ctx::new();
        let settings = Settings::load();
        let tests = probe::targets();
        let test_results = vec![None; tests.len()];
        let mut app = App {
            ctx,
            tab: Tab::Status,
            info: Info::default(),
            cfg: config::ParsedConfig::default(),
            cfg_raw: None,
            config_error: None,
            service: service::ServiceStatus::default(),
            presets: presets::all(),
            preset_idx: 0,
            strategy_scroll: 0,
            help_scroll: 0,
            settings,
            settings_idx: 0,
            dns_results: None,
            dns_probing: false,
            hosts: Vec::new(),
            host_idx: 0,
            host_preview: Vec::new(),
            host_error: None,
            tests,
            test_results,
            test_idx: 0,
            probes_running: 0,
            logs: Vec::new(),
            log_error: None,
            follow: true,
            log_offset: 0,
            last_logs_at: None,
            status_idx: 0,
            task: TaskState::default(),
            mode: Mode::Normal,
            toast: None,
            suspend: None,
            should_quit: false,
            tx,
            rx,
            last_service_at: Instant::now(),
        };
        app.refresh_all();
        if !app.ctx.installed() {
            app.set_toast(
                Level::Warn,
                tr(
                    "zapret2 не найден — установите его на вкладке «Обзор»",
                    "zapret2 not found — install it on the Overview tab",
                ),
            );
        } else if !app.ctx.is_root {
            app.set_toast(
                Level::Warn,
                tr(
                    "TUI запущен без root: изменения конфига и сервис потребуют sudo",
                    "TUI is running without root: config changes and the service need sudo",
                ),
            );
        }
        app
    }

    // -- refresh ------------------------------------------------------------

    pub fn refresh_all(&mut self) {
        self.refresh_info();
        self.refresh_config();
        self.service = service::status();
        self.refresh_hosts();
        self.last_service_at = Instant::now();
    }

    fn refresh_info(&mut self) {
        self.info = Info {
            installed: self.ctx.installed(),
            bin: self.ctx.bin_exists(),
            config: self.ctx.config_path().is_file(),
            commit: backend::repo_commit(&self.ctx).unwrap_or_default(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        };
    }

    fn refresh_config(&mut self) {
        match config::read(&self.ctx) {
            Ok((raw, parsed)) => {
                self.cfg = parsed;
                self.cfg_raw = Some(raw);
                self.config_error = None;
            }
            Err(e) => {
                self.cfg = config::ParsedConfig::default();
                self.cfg_raw = None;
                self.config_error = Some(e);
            }
        }
    }

    pub fn refresh_hosts(&mut self) {
        let prev = self.hosts.get(self.host_idx).map(|h| h.name.clone());
        self.hosts = backend::hostlists(&self.ctx);
        if let Some(prev) = prev {
            if let Some(pos) = self.hosts.iter().position(|h| h.name == prev) {
                self.host_idx = pos;
            }
        }
        if self.host_idx >= self.hosts.len() {
            self.host_idx = self.hosts.len().saturating_sub(1);
        }
        self.refresh_preview();
    }

    fn refresh_preview(&mut self) {
        self.host_error = None;
        self.host_preview = match self.hosts.get(self.host_idx) {
            Some(h) => match backend::read_hostlist(&h.path) {
                Ok(v) => v,
                Err(e) => {
                    self.host_error = Some(e);
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
    }

    pub fn status_actions(&self) -> Vec<StatusAction> {
        let mgr = service::manager();
        let mut v = vec![
            StatusAction {
                kind: ActionKind::Start,
                label: tr("▶  Запустить сервис", "▶  Start service").into(),
                desc: mgr.command_hint("start"),
            },
            StatusAction {
                kind: ActionKind::Stop,
                label: tr("■  Остановить сервис", "■  Stop service").into(),
                desc: mgr.command_hint("stop"),
            },
            StatusAction {
                kind: ActionKind::Restart,
                label: tr("⟳  Перезапустить", "⟳  Restart").into(),
                desc: format!(
                    "{}: {}",
                    tr("Применить конфиг", "Apply config"),
                    mgr.command_hint("restart")
                ),
            },
            if self.service.enabled {
                StatusAction {
                    kind: ActionKind::Disable,
                    label: tr("⏻  Выключить автозапуск", "⏻  Disable autostart").into(),
                    desc: mgr.command_hint("disable"),
                }
            } else {
                StatusAction {
                    kind: ActionKind::Enable,
                    label: tr("⏻  Включить автозапуск", "⏻  Enable autostart").into(),
                    desc: mgr.command_hint("enable"),
                }
            },
        ];
        v.push(StatusAction {
            kind: ActionKind::Install,
            label: if self.info.installed {
                tr("⬇  Обновить zapret2", "⬇  Update zapret2").into()
            } else {
                tr("⬇  Установить zapret2", "⬇  Install zapret2").into()
            },
            desc: if self.info.installed {
                tr(
                    "git pull + пересборка + перезапуск",
                    "git pull + rebuild + restart",
                )
            } else {
                tr(
                    "git clone, сборка, install_easy.sh (нужен root)",
                    "git clone, build, install_easy.sh (root required)",
                )
            }
            .to_string(),
        });
        v.push(StatusAction {
            kind: ActionKind::EditConfig,
            label: tr("✎  Редактировать config", "✎  Edit config").into(),
            desc: tr(
                "Открыть config в $EDITOR (TUI приостановится)",
                "Open config in $EDITOR (TUI will pause)",
            )
            .to_string(),
        });
        v.push(StatusAction {
            kind: ActionKind::Blockcheck,
            label: tr("⚙  Подбор стратегии", "⚙  Find a strategy").into(),
            desc: tr(
                "Интерактивный blockcheck2.sh в отдельном терминале",
                "Interactive blockcheck2.sh in the terminal",
            )
            .to_string(),
        });
        v
    }

    // -- toast --------------------------------------------------------------

    pub fn set_toast(&mut self, level: Level, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            level,
            at: Instant::now(),
        });
    }

    // -- event loop ---------------------------------------------------------

    pub fn tick(&mut self) {
        if let Some(t) = &self.toast {
            if t.at.elapsed() > Duration::from_secs(8) {
                self.toast = None;
            }
        }

        if self.tab == Tab::Logs {
            let due = self
                .settings
                .log_interval()
                .map(|interval| {
                    self.last_logs_at
                        .map(|t| t.elapsed() > interval)
                        .unwrap_or(true)
                })
                .unwrap_or(false);
            if due {
                self.fetch_logs();
            }
        }

        if self.last_service_at.elapsed() > Duration::from_secs(4) {
            self.service = service::status();
            self.last_service_at = Instant::now();
        }
    }

    pub fn fetch_logs(&mut self) {
        self.last_logs_at = Some(Instant::now());
        match service::logs(500) {
            Ok(lines) => {
                self.logs = lines;
                self.log_error = None;
            }
            Err(e) => {
                self.log_error = Some(e);
            }
        }
    }

    pub fn handle_msg(&mut self, msg: Msg) {
        match msg {
            Msg::TaskLine(line) => {
                self.task.lines.push(strip_ansi(&line));
                if self.task.lines.len() > 800 {
                    self.task.lines.drain(0..300);
                }
            }
            Msg::TaskDone(result) => {
                self.task.running = false;
                match result {
                    Ok(text) => self.set_toast(Level::Ok, text),
                    Err(e) => self.set_toast(Level::Err, e),
                }
                self.refresh_all();
                self.last_logs_at = None;
            }
            Msg::Probe(idx, result) => {
                self.probes_running = self.probes_running.saturating_sub(1);
                if let Some(slot) = self.test_results.get_mut(idx) {
                    *slot = Some(result);
                }
            }
            Msg::DnsProbe(results) => {
                self.dns_probing = false;
                self.dns_results = Some(results);
            }
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        let shortcut = latin_shortcut(key.code);
        if key.modifiers.contains(KeyModifiers::CONTROL) && shortcut == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        // Modal input takes priority.
        match &mut self.mode {
            Mode::Confirm { action, .. } => {
                let action = action.clone();
                match shortcut {
                    KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                        self.mode = Mode::Normal;
                        self.run_confirm(action);
                    }
                    KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                        self.mode = Mode::Normal;
                    }
                    _ => {}
                }
                return;
            }
            Mode::Prompt { value, action, .. } => {
                let action = *action;
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Enter => {
                        let value = value.clone();
                        self.mode = Mode::Normal;
                        self.submit_prompt(action, value);
                    }
                    KeyCode::Backspace => {
                        value.pop();
                    }
                    KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                        value.push(c);
                    }
                    _ => {}
                }
                return;
            }
            Mode::Normal => {}
        }

        let key = KeyEvent::new(shortcut, key.modifiers);
        match key.code {
            KeyCode::Char('q') => {
                if self.task.running {
                    self.set_toast(
                        Level::Warn,
                        tr(
                            "Дождитесь окончания задачи или нажмите Ctrl+C для принудительного выхода",
                            "Wait for the task to finish or press Ctrl+C to force quit",
                        ),
                    );
                } else {
                    self.should_quit = true;
                }
                return;
            }
            KeyCode::Char('?') => {
                self.tab = Tab::Help;
                return;
            }
            KeyCode::Tab => {
                self.tab = self.tab.next();
                self.on_tab_enter();
                return;
            }
            KeyCode::BackTab => {
                self.tab = self.tab.prev();
                self.on_tab_enter();
                return;
            }
            KeyCode::Char(c @ '1'..='7') => {
                self.tab = Tab::ALL[(c as u8 - b'1') as usize];
                self.on_tab_enter();
                return;
            }
            _ => {}
        }

        match self.tab {
            Tab::Status => self.keys_status(key),
            Tab::Strategy => self.keys_strategy(key),
            Tab::Hostlists => self.keys_hosts(key),
            Tab::Logs => self.keys_logs(key),
            Tab::Tests => self.keys_tests(key),
            Tab::Settings => self.keys_settings(key),
            Tab::Help => self.keys_help(key),
        }
    }

    fn on_tab_enter(&mut self) {
        if self.tab == Tab::Logs {
            self.last_logs_at = None;
            self.follow = true;
            self.log_offset = 0;
        }
        if self.tab == Tab::Hostlists {
            self.refresh_hosts();
        }
        if self.tab == Tab::Strategy {
            self.refresh_config();
        }
    }

    // -- per-tab keys -------------------------------------------------------

    fn keys_status(&mut self, key: KeyEvent) {
        let actions = self.status_actions();
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.status_idx = (self.status_idx + 1) % actions.len();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.status_idx = (self.status_idx + actions.len() - 1) % actions.len();
            }
            KeyCode::Enter => {
                if let Some(a) = actions.get(self.status_idx) {
                    self.trigger_action(a.kind);
                }
            }
            KeyCode::Char('r') => {
                self.refresh_all();
                self.set_toast(Level::Ok, "Состояние обновлено");
            }
            KeyCode::Char('l') => {
                self.tab = Tab::Logs;
                self.on_tab_enter();
            }
            _ => {}
        }
        let actions = self.status_actions();
        if self.status_idx >= actions.len() {
            self.status_idx = actions.len().saturating_sub(1);
        }
    }

    fn keys_strategy(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.preset_idx = (self.preset_idx + 1) % self.presets.len();
                self.strategy_scroll = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.preset_idx = (self.preset_idx + self.presets.len() - 1) % self.presets.len();
                self.strategy_scroll = 0;
            }
            KeyCode::Enter => {
                let idx = self.preset_idx;
                let name = self.presets[idx].display_name();
                let message = if i18n::is_en() {
                    format!(
                        "Apply strategy \"{name}\"?\nThe current config will be backed up and the service restarted."
                    )
                } else {
                    format!(
                        "Применить стратегию «{name}»?\nТекущий config будет сохранён в резервную копию, сервис перезапущен."
                    )
                };
                self.ask(message, ConfirmAction::ApplyPreset(idx));
            }
            KeyCode::PageDown => {
                self.strategy_scroll = self.strategy_scroll.saturating_add(5);
            }
            KeyCode::PageUp => {
                self.strategy_scroll = self.strategy_scroll.saturating_sub(5);
            }
            KeyCode::Char('e') => self.open_editor(),
            KeyCode::Char('t') => self.toggle_enabled(),
            KeyCode::Char('f') => {
                self.ask(
                    tr(
                        "Переключить FWTYPE (nftables ↔ iptables) и перезапустить сервис?",
                        "Switch FWTYPE (nftables ↔ iptables) and restart the service?",
                    )
                    .into(),
                    ConfirmAction::ToggleFwtype,
                );
            }
            KeyCode::Char('b') => self.open_blockcheck(),
            KeyCode::Char('r') => {
                self.refresh_config();
                self.set_toast(Level::Ok, "Конфиг перечитан");
            }
            _ => {}
        }
    }

    fn keys_hosts(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.hosts.is_empty() {
                    self.host_idx = (self.host_idx + 1) % self.hosts.len();
                    self.refresh_preview();
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.hosts.is_empty() {
                    self.host_idx = (self.host_idx + self.hosts.len() - 1) % self.hosts.len();
                    self.refresh_preview();
                }
            }
            KeyCode::Enter => self.open_host_editor(),
            KeyCode::Char('a') => {
                if self.hosts.get(self.host_idx).is_some() {
                    self.mode = Mode::Prompt {
                        prompt: "Домен для добавления в hostlist:".into(),
                        value: String::new(),
                        action: PromptAction::AddDomain,
                    };
                } else {
                    self.set_toast(Level::Warn, "Нет доступных hostlist-файлов");
                }
            }
            KeyCode::Char('r') => {
                self.refresh_hosts();
                self.set_toast(Level::Ok, "Списки обновлены");
            }
            _ => {}
        }
    }

    fn keys_logs(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.follow = false;
                self.log_offset = self.log_offset.saturating_add(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.log_offset = self.log_offset.saturating_sub(1);
            }
            KeyCode::PageUp => {
                self.follow = false;
                self.log_offset = self.log_offset.saturating_add(20);
            }
            KeyCode::PageDown => {
                self.log_offset = self.log_offset.saturating_sub(20);
            }
            KeyCode::End | KeyCode::Char('G') => {
                self.follow = true;
                self.log_offset = 0;
            }
            KeyCode::Char('f') => {
                self.follow = !self.follow;
                if self.follow {
                    self.log_offset = 0;
                }
            }
            KeyCode::Char('r') => {
                self.fetch_logs();
                self.set_toast(Level::Ok, "Логи обновлены");
            }
            KeyCode::Char('c') => {
                self.logs.clear();
                self.set_toast(Level::Info, "Экран логов очищен (журнал не удалён)");
            }
            _ => {}
        }
    }

    fn keys_settings(&mut self, key: KeyEvent) {
        const ROWS: usize = 10;
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.settings_idx = (self.settings_idx + 1) % ROWS;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.settings_idx = (self.settings_idx + ROWS - 1) % ROWS;
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') | KeyCode::Enter => {
                self.change_setting(true);
            }
            KeyCode::Left | KeyCode::Char('h') => self.change_setting(false),
            _ => {}
        }
    }

    fn change_setting(&mut self, forward: bool) {
        let old_lang = self.settings.lang;
        match self.settings_idx {
            0 => {
                self.settings.lang = if forward {
                    self.settings.lang.next()
                } else {
                    match self.settings.lang {
                        i18n::Lang::Ru => i18n::Lang::En,
                        i18n::Lang::En => i18n::Lang::Ru,
                    }
                };
                i18n::set_lang(self.settings.lang);
            }
            1 => self.settings.confirm = !self.settings.confirm,
            2 => self.settings.dry_run = !self.settings.dry_run,
            3 => self.settings.restart_after_apply = !self.settings.restart_after_apply,
            4 => {
                self.settings.editor = if forward {
                    self.settings.editor.next()
                } else {
                    self.settings.editor.prev()
                }
            }
            5 => {
                self.settings.log_refresh_ms = self.settings.next_log_interval();
            }
            6 => {
                self.settings.dns = if forward {
                    self.settings.dns.next()
                } else {
                    self.settings.dns.prev()
                }
            }
            7 => self.run_dns_probe(),
            8 => {
                self.ask(
                    tr(
                        "Применить выбранный DNS через NetworkManager?\nСоединение будет перезапущено.",
                        "Apply the selected DNS via NetworkManager?\nThe connection will be restarted.",
                    )
                    .to_string(),
                    ConfirmAction::ApplyDns,
                );
            }
            9 => {
                self.ask(
                    tr(
                        "Сбросить все настройки zapret2-tui?",
                        "Reset all zapret2-tui settings?",
                    )
                    .to_string(),
                    ConfirmAction::ResetSettings,
                );
            }
            _ => {}
        }
        if let Err(e) = self.settings.save() {
            self.set_toast(Level::Err, e);
        } else if self.settings.lang != old_lang {
            self.set_toast(
                Level::Ok,
                tr("Язык интерфейса изменён", "Interface language changed"),
            );
        }
    }

    fn run_dns_probe(&mut self) {
        if self.dns_probing {
            return;
        }
        self.dns_probing = true;
        self.dns_results = None;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let results = backend::net::probe_providers("www.youtube.com");
            let _ = tx.send(Msg::DnsProbe(results));
        });
        self.set_toast(
            Level::Info,
            tr("Проверка DNS-серверов…", "Checking DNS servers…"),
        );
    }

    fn apply_dns(&mut self) {
        let mode = self.settings.dns;
        match backend::net::apply_dns_command(mode) {
            Ok(command) => {
                self.suspend = Some(Interactive {
                    program: "sh".into(),
                    args: vec!["-c".into(), command],
                    cwd: None,
                    need_root: !self.ctx.is_root,
                    label: tr("Применение DNS", "Applying DNS").into(),
                });
            }
            Err(e) => self.set_toast(Level::Err, e),
        }
    }

    fn reset_settings(&mut self) {
        self.settings = Settings::default();
        i18n::set_lang(self.settings.lang);
        match self.settings.save() {
            Ok(()) => self.set_toast(Level::Ok, tr("Настройки сброшены", "Settings reset")),
            Err(e) => self.set_toast(Level::Err, e),
        }
    }

    fn keys_help(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                self.help_scroll = self.help_scroll.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.help_scroll = self.help_scroll.saturating_sub(1);
            }
            KeyCode::PageDown => {
                self.help_scroll = self.help_scroll.saturating_add(10);
            }
            KeyCode::PageUp => {
                self.help_scroll = self.help_scroll.saturating_sub(10);
            }
            KeyCode::Home => self.help_scroll = 0,
            _ => {}
        }
    }

    fn keys_tests(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Down | KeyCode::Char('j') => {
                if !self.tests.is_empty() {
                    self.test_idx = (self.test_idx + 1) % self.tests.len();
                }
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if !self.tests.is_empty() {
                    self.test_idx = (self.test_idx + self.tests.len() - 1) % self.tests.len();
                }
            }
            KeyCode::Enter => self.run_test(self.test_idx),
            KeyCode::Char('a') => self.run_all_tests(),
            _ => {}
        }
    }

    // -- actions ------------------------------------------------------------

    fn trigger_action(&mut self, kind: ActionKind) {
        match kind {
            ActionKind::Start => self.run_service(ActionKind::Start),
            ActionKind::Enable => self.run_service(ActionKind::Enable),
            ActionKind::Stop | ActionKind::Restart | ActionKind::Disable => {
                let message = match kind {
                    ActionKind::Stop => {
                        tr("Остановить сервис zapret2?", "Stop the zapret2 service?")
                    }
                    ActionKind::Restart => tr(
                        "Перезапустить сервис zapret2?",
                        "Restart the zapret2 service?",
                    ),
                    ActionKind::Disable => tr(
                        "Выключить автозапуск zapret2 при загрузке?",
                        "Disable zapret2 autostart on boot?",
                    ),
                    _ => unreachable!(),
                };
                self.ask(message.into(), ConfirmAction::Service(kind));
            }
            ActionKind::Install => {
                let update = self.info.installed;
                let message = if update {
                    tr(
                        "Обновить zapret2 из git и пересобрать? Сервис будет перезапущен.",
                        "Update zapret2 from git and rebuild? The service will be restarted.",
                    )
                } else {
                    tr(
                        "Установить zapret2 в /opt/zapret2?\nПотребуется root и пакет libnetfilter_queue.",
                        "Install zapret2 into /opt/zapret2?\nRoot and libnetfilter_queue are required.",
                    )
                };
                self.ask(message.into(), ConfirmAction::Install(update));
            }
            ActionKind::EditConfig => self.open_editor(),
            ActionKind::Blockcheck => self.open_blockcheck(),
        }
    }

    fn run_confirm(&mut self, action: ConfirmAction) {
        match action {
            ConfirmAction::Service(kind) => self.run_service(kind),
            ConfirmAction::Install(update) => self.spawn_install(update),
            ConfirmAction::ApplyPreset(idx) => self.apply_preset(idx),
            ConfirmAction::ToggleFwtype => self.toggle_fwtype(),
            ConfirmAction::Blockcheck => self.launch_blockcheck(),
            ConfirmAction::ApplyDns => self.apply_dns(),
            ConfirmAction::ResetSettings => self.reset_settings(),
        }
    }

    /// Show a confirmation window unless the user disabled confirmations.
    fn ask(&mut self, message: String, action: ConfirmAction) {
        if self.settings.confirm {
            self.mode = Mode::Confirm { message, action };
        } else {
            self.run_confirm(action);
        }
    }

    fn run_service(&mut self, kind: ActionKind) {
        let result = match kind {
            ActionKind::Start => service::start(&self.ctx),
            ActionKind::Stop => service::stop(&self.ctx),
            ActionKind::Restart => service::restart(&self.ctx),
            ActionKind::Enable => service::enable(&self.ctx),
            ActionKind::Disable => service::disable(&self.ctx),
            _ => return,
        };
        match result {
            Ok(msg) => self.set_toast(Level::Ok, msg),
            Err(e) => self.set_toast(Level::Err, e),
        }
        self.service = service::status();
        self.last_service_at = Instant::now();
        self.last_logs_at = None;
    }

    fn spawn_install(&mut self, update: bool) {
        if self.task.running {
            self.set_toast(
                Level::Warn,
                tr(
                    "Другая задача уже выполняется",
                    "Another task is already running",
                ),
            );
            return;
        }
        self.task = TaskState {
            running: true,
            title: if update {
                tr("Обновление zapret2", "Updating zapret2").into()
            } else {
                tr("Установка zapret2", "Installing zapret2").into()
            },
            lines: Vec::new(),
        };
        self.tab = Tab::Status;
        self.set_toast(
            Level::Info,
            tr(
                "Задача запущена, прогресс — внизу вкладки «Обзор»",
                "Task started; progress is at the bottom of the Overview tab",
            ),
        );

        let ctx = self.ctx.clone();
        let tx_line = self.tx.clone();
        let tx_done = self.tx.clone();
        thread::spawn(move || {
            let mut send = |line: String| {
                let _ = tx_line.send(Msg::TaskLine(line));
            };
            let result = backend::install_or_update(&ctx, update, &mut send);
            let _ = tx_done.send(Msg::TaskDone(result));
        });
    }

    fn apply_preset(&mut self, idx: usize) {
        if self.task.running {
            self.set_toast(
                Level::Warn,
                tr(
                    "Дождитесь окончания текущей задачи",
                    "Wait for the current task to finish",
                ),
            );
            return;
        }
        let Some(raw) = self.cfg_raw.clone() else {
            self.set_toast(
                Level::Err,
                self.config_error
                    .clone()
                    .unwrap_or_else(|| tr("config не прочитан", "could not read config").into()),
            );
            return;
        };
        if let Err(e) = presets::ensure_hostlists(&self.ctx, idx) {
            self.set_toast(Level::Err, e);
            return;
        }
        let opt = presets::opt(idx, &self.ctx.root);
        if self.settings.dry_run {
            if let Err(e) = config::validate(&self.ctx, &opt) {
                self.set_toast(
                    Level::Err,
                    format!(
                        "{}: {e}",
                        tr("Стратегия не прошла dry-run", "Strategy failed dry-run")
                    ),
                );
                return;
            }
        }
        let new_raw = config::set_opt(&raw, &opt);
        let new_raw = config::set_var(&new_raw, "NFQWS2_ENABLE", "1");
        // Presets carry their own `--hostlist` / `<HOSTLIST>` filters. The
        // `ipset` filter would limit nftables/iptables redirects to the
        // zapret-ip sets (which are empty for user lists), so traffic would
        // never reach nfqws2. `none` lets every candidate port through to the
        // profile filters in NFQWS2_OPT.
        let new_raw = config::set_var(&new_raw, "MODE_FILTER", "none");
        match config::save(&self.ctx, &raw, &new_raw) {
            Ok(backup) => {
                self.refresh_config();
                self.refresh_info();
                let name = self.presets[idx].display_name();
                let mut msg = if i18n::is_en() {
                    format!("Strategy \"{name}\" applied")
                } else {
                    format!("Стратегия «{name}» применена")
                };
                if backup.is_some() {
                    msg.push_str(tr(
                        ", резервная копия config сохранена",
                        ", config backup saved",
                    ));
                }
                if self.settings.restart_after_apply {
                    let was_active = self.service.active;
                    let result = if was_active {
                        service::restart(&self.ctx)
                    } else {
                        service::start(&self.ctx)
                    };
                    match result {
                        Ok(_) => msg.push_str(if was_active {
                            tr(", сервис перезапущен", ", service restarted")
                        } else {
                            tr(", сервис запущен", ", service started")
                        }),
                        Err(e) => {
                            self.set_toast(
                                Level::Err,
                                format!(
                                    "{}: {e}",
                                    if i18n::is_en() {
                                        format!(
                                            "{msg}, but {} failed",
                                            if was_active { "restart" } else { "start" }
                                        )
                                    } else {
                                        format!(
                                            "{msg}, но {} не удался",
                                            if was_active {
                                                "перезапуск"
                                            } else {
                                                "запуск"
                                            }
                                        )
                                    }
                                ),
                            );
                            return;
                        }
                    }
                } else if !self.service.active {
                    msg.push_str(tr(
                        ". Сервис не запущен — нажмите «Запустить»",
                        ". Service is not running — press \"Start service\"",
                    ));
                } else {
                    msg.push_str(tr(
                        ". Перезапуск отключён в настройках",
                        ". Restart is disabled in settings",
                    ));
                }
                self.set_toast(Level::Ok, msg);
                self.service = service::status();
                self.last_logs_at = None;
            }
            Err(e) => self.set_toast(Level::Err, e),
        }
    }

    fn toggle_enabled(&mut self) {
        let Some(raw) = self.cfg_raw.clone() else {
            self.set_toast(
                Level::Err,
                tr("config не прочитан", "could not read config"),
            );
            return;
        };
        let new_val = if self.cfg.enabled { "0" } else { "1" };
        let new_raw = config::set_var(&raw, "NFQWS2_ENABLE", new_val);
        match config::save(&self.ctx, &raw, &new_raw) {
            Ok(_) => {
                self.refresh_config();
                let tail = if new_val == "1" {
                    tr(
                        "Не забудьте перезапустить сервис (r для чтения, затем «Перезапустить»).",
                        "Don't forget to restart the service (r to re-read, then \"Restart\").",
                    )
                } else {
                    tr(
                        "nfqws2 отключён в конфиге.",
                        "nfqws2 is disabled in the config.",
                    )
                };
                self.set_toast(Level::Ok, format!("NFQWS2_ENABLE={new_val}. {tail}"));
            }
            Err(e) => self.set_toast(Level::Err, e),
        }
    }

    fn toggle_fwtype(&mut self) {
        let Some(raw) = self.cfg_raw.clone() else {
            self.set_toast(
                Level::Err,
                tr("config не прочитан", "could not read config"),
            );
            return;
        };
        let new_val = if self.cfg.fwtype == "nftables" {
            "iptables"
        } else {
            "nftables"
        };
        let new_raw = config::set_var(&raw, "FWTYPE", new_val);
        match config::save(&self.ctx, &raw, &new_raw) {
            Ok(_) => {
                self.refresh_config();
                let restart = if self.service.active && self.settings.restart_after_apply {
                    match service::restart(&self.ctx) {
                        Ok(_) => tr(", сервис перезапущен", ", service restarted").to_string(),
                        Err(e) => format!(
                            "{}: {e}",
                            tr(", но перезапуск не удался", ", but restart failed")
                        ),
                    }
                } else {
                    String::new()
                };
                self.set_toast(Level::Ok, format!("FWTYPE={new_val}{restart}"));
                self.service = service::status();
                self.last_logs_at = None;
            }
            Err(e) => self.set_toast(Level::Err, e),
        }
    }

    fn open_editor(&mut self) {
        if self.cfg_raw.is_none() {
            self.set_toast(
                Level::Err,
                self.config_error
                    .clone()
                    .unwrap_or_else(|| tr("config не найден", "config not found").into()),
            );
            return;
        }
        let ed = backend::editor_with(self.settings.editor.command());
        let mut parts = ed.split_whitespace();
        let program = parts.next().unwrap_or("nano").to_string();
        let mut args: Vec<String> = parts.map(str::to_string).collect();
        args.push(self.ctx.config_path().display().to_string());
        self.suspend = Some(Interactive {
            program,
            args,
            cwd: None,
            need_root: !self.ctx.is_root,
            label: tr("Редактор конфига", "Config editor").into(),
        });
    }

    fn open_host_editor(&mut self) {
        let Some(host) = self.hosts.get(self.host_idx) else {
            self.set_toast(Level::Warn, tr("Нет hostlist-файлов", "No hostlist files"));
            return;
        };
        let ed = backend::editor_with(self.settings.editor.command());
        let mut parts = ed.split_whitespace();
        let program = parts.next().unwrap_or("nano").to_string();
        let mut args: Vec<String> = parts.map(str::to_string).collect();
        args.push(host.path.display().to_string());
        self.suspend = Some(Interactive {
            program,
            args,
            cwd: None,
            need_root: !self.ctx.is_root,
            label: format!("{} {}", tr("Редактор", "Editor"), host.name),
        });
    }

    fn open_blockcheck(&mut self) {
        let script = self.ctx.root.join("blockcheck2.sh");
        if !script.is_file() {
            self.set_toast(
                Level::Err,
                tr(
                    "blockcheck2.sh не найден — сначала установите zapret2",
                    "blockcheck2.sh not found — install zapret2 first",
                ),
            );
            return;
        }
        let message = if backend::lookup_tool().is_some() {
            tr(
                "Запустить blockcheck2.sh?\nTUI приостановится, скрипт интерактивный и может занять несколько минут.",
                "Run blockcheck2.sh?\nThe TUI will pause; the script is interactive and may take several minutes.",
            )
            .to_string()
        } else if backend::lookup_install_command().is_some() {
            tr(
                "Запустить blockcheck2.sh?\n\n\
                 Скрипту нужен nslookup или host, но их нет в системе.\n\
                 Сначала будет установлен пакет bind (может потребоваться пароль sudo), затем начнётся подбор.\n\n\
                 TUI приостановится, подбор может занять несколько минут.",
                "Run blockcheck2.sh?\n\n\
                 The script needs nslookup or host, which are missing.\n\
                 The bind package will be installed first (sudo password may be required), then the search starts.\n\n\
                 The TUI will pause; the search may take several minutes.",
            )
            .to_string()
        } else {
            self.set_toast(
                Level::Err,
                tr(
                    "Для blockcheck2.sh нужен nslookup или host. Установите пакет bind (dnsutils) вручную",
                    "blockcheck2.sh needs nslookup or host. Install bind/dnsutils manually",
                ),
            );
            return;
        };
        self.ask(message, ConfirmAction::Blockcheck);
    }

    fn launch_blockcheck(&mut self) {
        let script = self.ctx.root.join("blockcheck2.sh");
        if backend::lookup_tool().is_none() {
            let Some(install) = backend::lookup_install_command() else {
                self.set_toast(
                    Level::Err,
                    tr(
                        "Не удалось определить пакетный менеджер — установите bind вручную",
                        "Could not detect the package manager — install bind manually",
                    ),
                );
                return;
            };
            // Run the package install and the check in one detached shell so
            // sudo can prompt on the restored terminal.
            self.suspend = Some(Interactive {
                program: "sh".into(),
                args: vec![
                    "-c".into(),
                    format!("set -e; {install}; exec ./blockcheck2.sh"),
                ],
                cwd: Some(self.ctx.root.clone()),
                need_root: !self.ctx.is_root,
                label: "blockcheck2.sh".into(),
            });
            return;
        }
        self.suspend = Some(Interactive {
            program: script.display().to_string(),
            args: Vec::new(),
            cwd: Some(self.ctx.root.clone()),
            need_root: !self.ctx.is_root,
            label: "blockcheck2.sh".into(),
        });
    }

    fn submit_prompt(&mut self, action: PromptAction, value: String) {
        match action {
            PromptAction::AddDomain => {
                let Some(host) = self.hosts.get(self.host_idx) else {
                    self.set_toast(Level::Warn, tr("Нет hostlist-файлов", "No hostlist files"));
                    return;
                };
                let path = host.path.clone();
                let name = host.name.clone();
                match backend::append_domain(&self.ctx, &path, &value) {
                    Ok(count) => {
                        let msg = if i18n::is_en() {
                            format!("Added to {name}: {value} (total {count})")
                        } else {
                            format!("Добавлено в {name}: {value} (всего {count})")
                        };
                        self.set_toast(Level::Ok, msg);
                        self.refresh_hosts();
                    }
                    Err(e) => self.set_toast(Level::Err, e),
                }
            }
        }
    }

    // -- tests --------------------------------------------------------------

    fn run_test(&mut self, idx: usize) {
        let Some(target) = self.tests.get(idx) else {
            return;
        };
        if let Some(slot) = self.test_results.get_mut(idx) {
            *slot = None;
        }
        self.probes_running += 1;
        let tx = self.tx.clone();
        let url = target.url.to_string();
        thread::spawn(move || {
            let result = probe::probe(&url);
            let _ = tx.send(Msg::Probe(idx, result));
        });
        self.set_toast(Level::Info, format!("Проверка {}…", target.name));
    }

    fn run_all_tests(&mut self) {
        for slot in self.test_results.iter_mut() {
            *slot = None;
        }
        self.probes_running = self.tests.len();
        for (idx, target) in self.tests.iter().enumerate() {
            let tx = self.tx.clone();
            let url = target.url.to_string();
            thread::spawn(move || {
                let result = probe::probe(&url);
                let _ = tx.send(Msg::Probe(idx, result));
            });
        }
        self.set_toast(Level::Info, "Проверка всех целей запущена…");
    }

    // -- interactive (terminal suspended) -----------------------------------

    pub fn run_interactive(&self, spec: &Interactive) -> Result<i32, String> {
        self.ctx.run_interactive(
            &spec.program,
            &spec.args,
            spec.cwd.as_deref(),
            spec.need_root,
        )
    }

    pub fn after_interactive(&mut self, spec: &Interactive, result: Result<i32, String>) {
        match result {
            Ok(0) => self.set_toast(Level::Ok, format!("{}: готово", spec.label)),
            Ok(code) => self.set_toast(Level::Warn, format!("{}: код {code}", spec.label)),
            Err(e) => self.set_toast(Level::Err, e),
        }
        self.refresh_all();
        self.last_logs_at = None;
    }
}

/// Map Cyrillic characters of the standard Russian (ЙЦУКЕН) layout to the
/// Latin key on the same physical key, preserving case. This lets every
/// keyboard shortcut work regardless of the active layout.
fn latin_shortcut(code: KeyCode) -> KeyCode {
    let KeyCode::Char(ch) = code else {
        return code;
    };
    let lower = ch.to_lowercase().next().unwrap_or(ch);
    let latin = match lower {
        'й' => 'q',
        'ц' => 'w',
        'у' => 'e',
        'к' => 'r',
        'е' => 't',
        'н' => 'y',
        'г' => 'u',
        'ш' => 'i',
        'щ' => 'o',
        'з' => 'p',
        'х' => '[',
        'ъ' => ']',
        'ф' => 'a',
        'ы' => 's',
        'в' => 'd',
        'а' => 'f',
        'п' => 'g',
        'р' => 'h',
        'о' => 'j',
        'л' => 'k',
        'д' => 'l',
        'ж' => ';',
        'э' => '\'',
        'я' => 'z',
        'ч' => 'x',
        'с' => 'c',
        'м' => 'v',
        'и' => 'b',
        'т' => 'n',
        'ь' => 'm',
        'б' => ',',
        'ю' => '.',
        'ё' => '`',
        _ => return code,
    };
    KeyCode::Char(if ch.is_uppercase() {
        latin.to_ascii_uppercase()
    } else {
        latin
    })
}

/// Remove ANSI escapes and control characters from captured command output.
fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if ('\x40'..='\x7e').contains(&n) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    for n in chars.by_ref() {
                        if n == '\x07' {
                            break;
                        }
                    }
                }
                _ => {
                    chars.next();
                }
            }
        } else if c == '\t' || !c.is_control() {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::latin_shortcut;
    use crossterm::event::KeyCode;

    #[test]
    fn russian_layout_maps_shortcut_letters() {
        let pairs = [
            ('й', 'q'),
            ('у', 'e'),
            ('к', 'r'),
            ('н', 'y'),
            ('ф', 'a'),
            ('п', 'g'),
            ('р', 'h'),
            ('о', 'j'),
            ('л', 'k'),
            ('д', 'l'),
            ('я', 'z'),
            ('ч', 'x'),
            ('с', 'c'),
            ('м', 'v'),
            ('и', 'b'),
            ('т', 'n'),
            ('ь', 'm'),
        ];
        for (ru, en) in pairs {
            assert_eq!(
                latin_shortcut(KeyCode::Char(ru)),
                KeyCode::Char(en),
                "{ru} should map to {en}"
            );
            assert_eq!(
                latin_shortcut(KeyCode::Char(ru.to_uppercase().next().unwrap())),
                KeyCode::Char(en.to_ascii_uppercase()),
                "uppercase {ru} should map to uppercase {en}"
            );
        }
    }

    #[test]
    fn latin_and_special_keys_are_unchanged() {
        for code in [
            KeyCode::Char('q'),
            KeyCode::Char('G'),
            KeyCode::Char('?'),
            KeyCode::Char('7'),
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::Esc,
            KeyCode::Down,
        ] {
            assert_eq!(latin_shortcut(code), code);
        }
    }
}
