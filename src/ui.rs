//! Rendering.

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState,
    Tabs, Wrap,
};
use ratatui::Frame;

use crate::app::{App, Level, Mode, Tab};
use crate::backend::service;
use crate::i18n::tr;
use crate::settings;

const ACCENT: Color = Color::Rgb(97, 175, 239);
const ACCENT2: Color = Color::Rgb(198, 120, 221);
const GOOD: Color = Color::Rgb(152, 195, 121);
const WARN: Color = Color::Rgb(229, 192, 123);
const BAD: Color = Color::Rgb(224, 108, 117);
const TEXT: Color = Color::Rgb(220, 223, 228);
const DIM: Color = Color::Rgb(128, 138, 152);
const HILITE: Color = Color::Rgb(45, 62, 86);

fn dim() -> Style {
    Style::new().fg(DIM)
}

fn panel(title: &str) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::Rgb(58, 66, 78)))
        .title(Span::styled(
            title.to_string(),
            Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .padding(ratatui::widgets::Padding::horizontal(1))
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < 68 || area.height < 16 {
        frame.render_widget(
            Paragraph::new(tr(
                "Окно слишком маленькое.\nНужно минимум 68×16.",
                "The window is too small.\nAt least 68×16 is required.",
            ))
            .alignment(Alignment::Center)
            .style(Style::new().fg(WARN)),
            area,
        );
        return;
    }

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(2),
    ])
    .split(area);

    draw_header(frame, rows[0], app);
    draw_tabs(frame, rows[1], app);

    match app.tab {
        Tab::Status => draw_status(frame, rows[2], app),
        Tab::Strategy => draw_strategy(frame, rows[2], app),
        Tab::Hostlists => draw_hostlists(frame, rows[2], app),
        Tab::Logs => draw_logs(frame, rows[2], app),
        Tab::Tests => draw_tests(frame, rows[2], app),
        Tab::Settings => draw_settings(frame, rows[2], app),
        Tab::Help => draw_help(frame, rows[2], app),
    }

    draw_footer(frame, rows[3], app);
    draw_modal(frame, area, app);
}

fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::horizontal([Constraint::Min(24), Constraint::Length(52)]).split(area);

    let left = Line::from(vec![
        Span::styled(
            " zapret2 ",
            Style::new()
                .bg(ACCENT)
                .fg(Color::Rgb(16, 20, 26))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " tui ",
            Style::new()
                .bg(ACCENT2)
                .fg(Color::Rgb(16, 20, 26))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("  nfqws2 control · v{}", app.info.version), dim()),
    ]);
    frame.render_widget(Paragraph::new(left), cols[0]);

    let (state_text, state_color) = if app.service.active {
        ("RUNNING", GOOD)
    } else if matches!(app.service.state.as_str(), "failed" | "crashed") {
        ("FAILED", BAD)
    } else if app.service.state == "unknown" {
        ("UNKNOWN", DIM)
    } else {
        ("STOPPED", WARN)
    };
    let mut right = vec![
        Span::styled("● ", Style::new().fg(state_color)),
        Span::styled(
            state_text,
            Style::new().fg(state_color).add_modifier(Modifier::BOLD),
        ),
    ];
    if !app.service.uptime.is_empty() {
        right.push(Span::styled(format!(" {} ", app.service.uptime), dim()));
    }
    right.push(Span::styled(" │ ", dim()));
    if app.ctx.is_root {
        right.push(Span::styled("root", Style::new().fg(GOOD)));
    } else {
        right.push(Span::styled("user", Style::new().fg(WARN)));
    }
    if !app.info.installed {
        right.push(Span::styled(" │ ", dim()));
        right.push(Span::styled(
            tr("не установлен", "not installed"),
            Style::new().fg(BAD),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(right)).alignment(Alignment::Right),
        cols[1],
    );
}

fn draw_tabs(frame: &mut Frame, area: Rect, app: &App) {
    let titles: Vec<&str> = Tab::ALL.iter().map(|t| t.title()).collect();
    let tabs = Tabs::new(titles)
        .select(app.tab.index())
        .divider(Span::styled(" · ", dim()))
        .style(dim())
        .highlight_style(
            Style::new()
                .fg(Color::Rgb(16, 20, 26))
                .bg(ACCENT)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_widget(tabs, area);
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let hints = match app.tab {
        Tab::Status => tr(
            "↑↓ выбор · Enter действие · r обновить · l логи · Tab раздел · q выход",
            "↑↓ select · Enter action · r refresh · l logs · Tab section · q quit",
        ),
        Tab::Strategy => tr(
            "↑↓ пресет · Enter применить · e конфиг · t вкл/выкл nfqws2 · f FWTYPE · b blockcheck",
            "↑↓ preset · Enter apply · e config · t nfqws2 on/off · f FWTYPE · b blockcheck",
        ),
        Tab::Hostlists => tr(
            "↑↓ файл · Enter редактор · a добавить домен · r обновить",
            "↑↓ file · Enter editor · a add domain · r refresh",
        ),
        Tab::Logs => tr(
            "↑↓/PgUp прокрутка · End/f follow · r обновить · c очистить",
            "↑↓/PgUp scroll · End/f follow · r refresh · c clear",
        ),
        Tab::Tests => tr(
            "↑↓ выбор · Enter проверить · a проверить всё",
            "↑↓ select · Enter test · a test all",
        ),
        Tab::Settings => tr(
            "↑↓ параметр · ←→/Enter изменить · 1-7 разделы · q выход",
            "↑↓ setting · ←→/Enter change · 1-7 sections · q quit",
        ),
        Tab::Help => tr(
            "↑↓/PgUp — прокрутка · Tab / 1-7 — разделы · q — выход",
            "↑↓/PgUp — scroll · Tab / 1-7 — sections · q — quit",
        ),
    };

    let mut lines = vec![Line::from(Span::styled(format!(" {hints}"), dim()))];

    let task_line = if app.task.running {
        let frame_idx = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
            / 120) as usize
            % 10;
        let spinner = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"][frame_idx];
        Some(Line::from(vec![
            Span::styled(format!(" {spinner} "), Style::new().fg(ACCENT)),
            Span::styled(app.task.title.clone(), Style::new().fg(TEXT)),
        ]))
    } else {
        None
    };

    let toast_line = app.toast.as_ref().map(|t| {
        let (icon, color) = match t.level {
            Level::Info => ("ℹ", ACCENT),
            Level::Ok => ("✔", GOOD),
            Level::Warn => ("!", WARN),
            Level::Err => ("✖", BAD),
        };
        Line::from(vec![
            Span::styled(format!(" {icon} "), Style::new().fg(color).bold()),
            Span::styled(truncate(&t.text, 160), Style::new().fg(color)),
        ])
    });

    if let Some(line) = task_line.or(toast_line.clone()) {
        lines.push(line);
    } else {
        lines.push(Line::from(Span::styled("", dim())));
    }
    let _ = toast_line;

    frame.render_widget(Paragraph::new(Text::from(lines)), area);
}

// ---------------------------------------------------------------------------
// Status
// ---------------------------------------------------------------------------

fn draw_status(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::vertical([Constraint::Min(8), Constraint::Length(9)]).split(area);
    let cols =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(rows[0]);
    draw_info(frame, cols[0], app);
    draw_actions(frame, cols[1], app);
    draw_task(frame, rows[1], app);
}

fn draw_info(frame: &mut Frame, area: Rect, app: &App) {
    let mut lines: Vec<Line> = Vec::new();

    if app.info.installed {
        let commit = if app.info.commit.is_empty() {
            String::new()
        } else {
            format!(" @ {}", app.info.commit)
        };
        lines.push(Line::from(vec![
            Span::styled("✔ ", Style::new().fg(GOOD)),
            Span::styled(
                format!(
                    "{}{}{commit}",
                    tr("Установлен: ", "Installed: "),
                    app.ctx.root.display()
                ),
                Style::new().fg(TEXT),
            ),
        ]));
    } else if app.info.bin || app.info.config {
        lines.push(Line::from(vec![
            Span::styled("! ", Style::new().fg(WARN)),
            Span::styled(
                format!(
                    "{} {} (bin: {}, config: {})",
                    tr("Неполная установка в", "Incomplete installation in"),
                    app.ctx.root.display(),
                    yes_no(app.info.bin),
                    yes_no(app.info.config)
                ),
                Style::new().fg(WARN),
            ),
        ]));
    } else {
        lines.push(Line::from(vec![
            Span::styled("✖ ", Style::new().fg(BAD)),
            Span::styled(
                format!(
                    "{} ({})",
                    tr("Не установлен", "Not installed"),
                    app.ctx.root.display()
                ),
                Style::new().fg(BAD),
            ),
        ]));
    }

    let (dot, color) = if app.service.active {
        ("●", GOOD)
    } else if matches!(app.service.state.as_str(), "failed" | "crashed") {
        ("●", BAD)
    } else {
        ("○", DIM)
    };
    let mut service = vec![
        Span::styled(tr("Сервис:         ", "Service:        "), dim()),
        Span::styled(dot, Style::new().fg(color)),
        Span::styled(
            format!(" {}", app.service.state),
            Style::new().fg(color).add_modifier(Modifier::BOLD),
        ),
    ];
    if !app.service.uptime.is_empty() {
        service.push(Span::styled(
            format!(" · {} {}", tr("uptime", "uptime"), app.service.uptime),
            dim(),
        ));
    }
    lines.push(Line::from(service));

    lines.push(Line::from(vec![
        Span::styled(tr("Автозапуск:     ", "Autostart:      "), dim()),
        if app.service.enabled {
            Span::styled(tr("✔ включён", "✔ enabled"), Style::new().fg(GOOD))
        } else {
            Span::styled(tr("✖ выключен", "✖ disabled"), Style::new().fg(WARN))
        },
        Span::styled(tr("   init: ", "   init: "), dim()),
        Span::styled(service::manager().name(), Style::new().fg(TEXT)),
    ]));

    let pids = if app.service.pids.is_empty() {
        "—".to_string()
    } else {
        app.service
            .pids
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    };
    lines.push(Line::from(vec![
        Span::styled(tr("nfqws2 PID:     ", "nfqws2 PID:     "), dim()),
        Span::styled(pids, Style::new().fg(TEXT)),
    ]));

    lines.push(Line::from(vec![
        Span::styled("FWTYPE:         ", dim()),
        Span::styled(app.cfg.fwtype.clone(), Style::new().fg(TEXT)),
        Span::styled("   MODE_FILTER: ", dim()),
        Span::styled(app.cfg.mode_filter.clone(), Style::new().fg(TEXT)),
    ]));

    lines.push(Line::from(vec![
        Span::styled("NFQWS2_ENABLE:  ", dim()),
        if app.cfg.enabled {
            Span::styled(tr("1 (включён)", "1 (enabled)"), Style::new().fg(GOOD))
        } else {
            Span::styled(tr("0 (выключен)", "0 (disabled)"), Style::new().fg(WARN))
        },
        Span::styled(tr("   правил: ", "   rules: "), dim()),
        Span::styled(app.cfg.opt_rules.to_string(), Style::new().fg(TEXT)),
    ]));

    lines.push(Line::from(vec![
        Span::styled(tr("Конфиг:         ", "Config:         "), dim()),
        Span::styled(
            app.ctx.config_path().display().to_string(),
            Style::new().fg(TEXT),
        ),
    ]));

    if !app.ctx.is_root {
        lines.push(Line::from(Span::styled(
            tr(
                "! TUI без root: для изменений нужен sudo (см. «Помощь»)",
                "! TUI without root: sudo is required for changes (see Help)",
            ),
            Style::new().fg(WARN),
        )));
    }
    if let Some(err) = &app.config_error {
        lines.push(Line::from(Span::styled(
            format!("✖ {err}"),
            Style::new().fg(BAD),
        )));
    }

    let paragraph = Paragraph::new(Text::from(lines))
        .block(panel(tr(" Состояние ", " State ")))
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

fn draw_actions(frame: &mut Frame, area: Rect, app: &App) {
    let actions = app.status_actions();
    let items: Vec<ListItem> = actions
        .iter()
        .map(|a| {
            let enabled = app.info.installed || a.kind == crate::app::ActionKind::Install;
            let color = if enabled { TEXT } else { DIM };
            ListItem::new(vec![
                Line::from(Span::styled(a.label.clone(), Style::new().fg(color))),
                Line::from(Span::styled(format!("   {}", a.desc), dim())),
            ])
        })
        .collect();

    let list = List::new(items)
        .block(panel(tr(" Действия ", " Actions ")))
        .highlight_style(
            Style::new()
                .bg(HILITE)
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    let mut state = ListState::default()
        .with_selected(Some(app.status_idx.min(actions.len().saturating_sub(1))));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_task(frame: &mut Frame, area: Rect, app: &App) {
    let height = area.height.saturating_sub(2) as usize;
    let lines: Vec<Line> = if app.task.running {
        if app.task.lines.is_empty() {
            vec![Line::from(Span::styled(tr("Запуск…", "Starting…"), dim()))]
        } else {
            app.task
                .lines
                .iter()
                .rev()
                .take(height)
                .rev()
                .map(|l| Line::from(Span::styled(l.clone(), dim())))
                .collect()
        }
    } else if app.task.lines.is_empty() {
        vec![Line::from(Span::styled(
            tr(
                "Задач нет. Прогресс установки/обновления появится здесь.",
                "No tasks yet. Install/update progress will appear here.",
            ),
            dim(),
        ))]
    } else {
        // Show the tail of the last finished task.
        let mut v: Vec<Line> = app
            .task
            .lines
            .iter()
            .rev()
            .take(height)
            .rev()
            .map(|l| Line::from(Span::styled(l.clone(), dim())))
            .collect();
        if v.is_empty() {
            v.push(Line::from(Span::styled(tr("Готово.", "Done."), dim())));
        }
        v
    };

    let title = if app.task.title.is_empty() {
        tr(" Вывод задачи ", " Task output ").to_string()
    } else {
        format!(
            "{}: {} ",
            tr(" Вывод задачи", " Task output"),
            app.task.title
        )
    };
    let mut block = panel(&title);
    if app.task.running {
        block = block.title_bottom(
            Line::from(Span::styled(
                tr(" выполняется… ", " running… "),
                Style::new().fg(WARN),
            ))
            .right_aligned(),
        );
    }
    frame.render_widget(Paragraph::new(Text::from(lines)).block(block), area);
}

// ---------------------------------------------------------------------------
// Strategy
// ---------------------------------------------------------------------------

fn draw_strategy(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(area);

    let params = Line::from(vec![
        Span::styled("FWTYPE ", dim()),
        Span::styled(app.cfg.fwtype.clone(), Style::new().fg(TEXT)),
        Span::styled("   NFQWS2_ENABLE ", dim()),
        Span::styled(
            if app.cfg.enabled { "1" } else { "0" },
            Style::new().fg(if app.cfg.enabled { GOOD } else { WARN }),
        ),
        Span::styled("   MODE_FILTER ", dim()),
        Span::styled(app.cfg.mode_filter.clone(), Style::new().fg(TEXT)),
        Span::styled(
            tr(
                "   e — редактор, t — вкл/выкл, f — FWTYPE",
                "   e — editor, t — on/off, f — FWTYPE",
            ),
            dim(),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(params).block(panel(tr(" Параметры ", " Parameters "))),
        rows[0],
    );

    let cols =
        Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)]).split(rows[1]);

    // Presets list
    let items: Vec<ListItem> = app
        .presets
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let applied = app
                .cfg
                .opt
                .lines()
                .filter(|l| !l.trim().is_empty())
                .collect::<Vec<_>>()
                .join("\n")
                == crate::backend::presets::opt(i, &app.ctx.root);
            let marker = if applied {
                Span::styled("● ", Style::new().fg(GOOD))
            } else {
                Span::styled("· ", dim())
            };
            let tag = match p.hostlist {
                Some(_) => " [hostlist]",
                None => "",
            };
            ListItem::new(vec![
                Line::from(vec![
                    marker,
                    Span::styled(p.display_name(), Style::new().fg(TEXT)),
                    Span::styled(tag, dim()),
                ]),
                Line::from(Span::styled(
                    format!("   {}", truncate(p.display_desc(), 46)),
                    dim(),
                )),
            ])
        })
        .collect();
    let list = List::new(items)
        .block(panel(tr(" Пресеты ", " Presets ")))
        .highlight_style(
            Style::new()
                .bg(HILITE)
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    let mut state = ListState::default().with_selected(Some(app.preset_idx));
    frame.render_stateful_widget(list, cols[0], &mut state);

    let right = Layout::vertical([Constraint::Min(6), Constraint::Length(7)]).split(cols[1]);

    let opt_text = if let Some(err) = &app.config_error {
        Text::from(Line::from(Span::styled(err.clone(), Style::new().fg(BAD))))
    } else {
        Text::from(app.cfg.opt.clone())
    };
    let opt_title = format!(
        " {} · {} {} ",
        tr("Текущая стратегия", "Current strategy"),
        app.cfg.opt_rules,
        tr("правил", "rules")
    );
    frame.render_widget(
        Paragraph::new(opt_text)
            .block(panel(&opt_title))
            .scroll((app.strategy_scroll, 0)),
        right[0],
    );

    if let Some(p) = app.presets.get(app.preset_idx) {
        let mut text = vec![
            Line::from(Span::styled(
                p.display_name(),
                Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                p.display_desc().to_string(),
                Style::new().fg(TEXT),
            )),
        ];
        if let Some(h) = p.hostlist {
            text.push(Line::from(vec![
                Span::styled("hostlist: ", dim()),
                Span::styled(h, Style::new().fg(TEXT)),
            ]));
        }
        text.push(Line::from(Span::styled(
            tr(
                "Enter — применить (с резервной копией и перезапуском)",
                "Enter — apply (backup + restart)",
            ),
            dim(),
        )));
        frame.render_widget(
            Paragraph::new(Text::from(text))
                .block(panel(tr(" Описание пресета ", " Preset details ")))
                .wrap(Wrap { trim: false }),
            right[1],
        );
    }
}

// ---------------------------------------------------------------------------
// Hostlists
// ---------------------------------------------------------------------------

fn draw_hostlists(frame: &mut Frame, area: Rect, app: &App) {
    let cols =
        Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)]).split(area);

    let items: Vec<ListItem> = if app.hosts.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            tr("Нет файлов в ipset/", "No files in ipset/"),
            dim(),
        )))]
    } else {
        app.hosts
            .iter()
            .map(|h| {
                ListItem::new(vec![
                    Line::from(Span::styled(h.name.clone(), Style::new().fg(TEXT))),
                    Line::from(Span::styled(
                        format!("   {} {}", h.domains, tr("доменов", "domains")),
                        dim(),
                    )),
                ])
            })
            .collect()
    };
    let list = List::new(items)
        .block(panel(tr(" Файлы ipset/*.txt ", " ipset/*.txt files ")))
        .highlight_style(
            Style::new()
                .bg(HILITE)
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    let mut state = ListState::default()
        .with_selected(Some(app.host_idx.min(app.hosts.len().saturating_sub(1))));
    frame.render_stateful_widget(list, cols[0], &mut state);

    let (title, body) = if let Some(err) = &app.host_error {
        (
            tr(" Ошибка ", " Error ").to_string(),
            Text::from(Line::from(Span::styled(err.clone(), Style::new().fg(BAD)))),
        )
    } else if let Some(h) = app.hosts.get(app.host_idx) {
        let title = format!(" {} · {} {} ", h.name, h.domains, tr("доменов", "domains"));
        if app.host_preview.is_empty() {
            (
                title,
                Text::from(Line::from(Span::styled(
                    tr(
                        "Файл пуст. Нажмите «a», чтобы добавить домен, или Enter для редактирования.",
                        "The file is empty. Press \"a\" to add a domain or Enter to edit.",
                    ),
                    dim(),
                ))),
            )
        } else {
            let lines: Vec<Line> = app
                .host_preview
                .iter()
                .take(1000)
                .map(|d| Line::from(Span::styled(d.clone(), Style::new().fg(TEXT))))
                .collect();
            (title, Text::from(lines))
        }
    } else {
        (
            tr(" Предпросмотр ", " Preview ").to_string(),
            Text::from(Line::from(Span::styled(
                tr("Выберите файл слева.", "Select a file on the left."),
                dim(),
            ))),
        )
    };

    let mut block = panel(&title);
    if let Some(h) = app.hosts.get(app.host_idx) {
        block = block.title_bottom(
            Line::from(Span::styled(format!(" {} ", h.path.display()), dim())).right_aligned(),
        );
    }
    frame.render_widget(Paragraph::new(body).block(block), cols[1]);
}

// ---------------------------------------------------------------------------
// Logs
// ---------------------------------------------------------------------------

fn draw_logs(frame: &mut Frame, area: Rect, app: &App) {
    let visible = area.height.saturating_sub(2) as usize;
    let mgr = service::manager();
    let body: Text = if let Some(err) = &app.log_error {
        Text::from(vec![
            Line::from(Span::styled(
                tr("Не удалось прочитать журнал:", "Could not read the logs:"),
                Style::new().fg(BAD),
            )),
            Line::from(Span::styled(err.clone(), Style::new().fg(BAD))),
            Line::from(Span::styled(
                format!(
                    "{} {} ({}, {})",
                    tr("Подсказка:", "Hint:"),
                    mgr.logs_hint(),
                    tr("нужен доступ на чтение", "read access required"),
                    tr("запустите через sudo", "run via sudo"),
                ),
                dim(),
            )),
        ])
    } else if app.logs.is_empty() {
        Text::from(vec![
            Line::from(Span::styled(tr("Журнал пуст.", "The log is empty."), dim())),
            Line::from(Span::styled(
                tr(
                    "Если сервис не запущен, запустите его на вкладке «Обзор».",
                    "If the service is not running, start it on the Overview tab.",
                ),
                dim(),
            )),
            Line::from(Span::styled(
                format!(
                    "{}: {}",
                    tr("Источник логов", "Log source"),
                    mgr.logs_hint()
                ),
                dim(),
            )),
        ])
    } else {
        let start = if app.follow {
            app.logs.len().saturating_sub(visible)
        } else {
            app.logs
                .len()
                .saturating_sub(visible.saturating_add(app.log_offset))
        };
        Text::from(
            app.logs[start..]
                .iter()
                .map(|l| {
                    let color = if l.contains(" error") || l.contains("fail") || l.contains("ERROR")
                    {
                        BAD
                    } else if l.contains("warn") || l.contains("WARN") {
                        WARN
                    } else {
                        TEXT
                    };
                    Line::from(Span::styled(l.clone(), Style::new().fg(color)))
                })
                .collect::<Vec<_>>(),
        )
    };

    let title = if app.follow {
        format!(" {} · follow ", mgr.logs_hint())
    } else {
        format!(" {} · {} ", mgr.logs_hint(), tr("прокрутка", "paused"))
    };
    let mut block = panel(&title);
    block = block.title_bottom(
        Line::from(Span::styled(
            format!(
                " {}: {} · {} ",
                tr("строк", "lines"),
                app.logs.len(),
                if app.follow {
                    "follow"
                } else {
                    tr("пауза", "paused")
                }
            ),
            dim(),
        ))
        .right_aligned(),
    );
    frame.render_widget(Paragraph::new(body).block(block), area);
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

fn draw_tests(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(area);

    let done = app.test_results.iter().filter(|r| r.is_some()).count();
    let ok = app
        .test_results
        .iter()
        .filter(|r| r.as_ref().map(|p| p.ok).unwrap_or(false))
        .count();
    let failed = done.saturating_sub(ok);
    let summary = Line::from(vec![
        Span::styled(tr(" Проверено: ", " Checked: "), dim()),
        Span::styled(
            format!("{done}/{}", app.tests.len()),
            Style::new().fg(TEXT).bold(),
        ),
        Span::styled("   OK: ", dim()),
        Span::styled(ok.to_string(), Style::new().fg(GOOD).bold()),
        Span::styled(tr("   ошибок: ", "   errors: "), dim()),
        Span::styled(failed.to_string(), Style::new().fg(BAD).bold()),
        if app.probes_running > 0 {
            Span::styled(
                format!(
                    "{} {}",
                    tr("   выполняется:", "   running:"),
                    app.probes_running
                ),
                Style::new().fg(WARN),
            )
        } else {
            Span::styled("", dim())
        },
    ]);
    frame.render_widget(Paragraph::new(summary), rows[0]);

    let header = Row::new(vec![
        Cell::from(tr("Сайт", "Site")),
        Cell::from("URL"),
        Cell::from("HTTP"),
        Cell::from(tr("Время", "Time")),
        Cell::from(tr("Итог", "Result")),
    ])
    .style(Style::new().fg(ACCENT).add_modifier(Modifier::BOLD));

    let table_rows: Vec<Row> = app
        .tests
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let result = app.test_results.get(i).and_then(|r| r.as_ref());
            let (code, time, verdict) = match result {
                None => (
                    Span::styled("—", dim()),
                    Span::styled("—", dim()),
                    Span::styled("—", dim()),
                ),
                Some(r) => (
                    Span::styled(r.code.clone(), Style::new().fg(TEXT)),
                    Span::styled(
                        format!("{} {}", r.time_ms, tr("мс", "ms")),
                        Style::new().fg(TEXT),
                    ),
                    if r.ok {
                        Span::styled("✔ OK", Style::new().fg(GOOD).bold())
                    } else {
                        Span::styled("✖ FAIL", Style::new().fg(BAD).bold())
                    },
                ),
            };
            Row::new(vec![
                Cell::from(Span::styled(
                    format!("{} ", t.name),
                    Style::new().fg(TEXT).bold(),
                )),
                Cell::from(Span::styled(t.url.to_string(), dim())),
                Cell::from(code),
                Cell::from(time),
                Cell::from(verdict),
            ])
        })
        .collect();

    let table = Table::new(
        table_rows,
        [
            Constraint::Length(12),
            Constraint::Min(24),
            Constraint::Length(7),
            Constraint::Length(10),
            Constraint::Length(9),
        ],
    )
    .header(header)
    .block(panel(tr(" Проверка доступности ", " Availability check ")))
    .row_highlight_style(Style::new().bg(HILITE).fg(ACCENT))
    .highlight_symbol("▸ ");
    let mut state = TableState::default().with_selected(Some(app.test_idx));
    frame.render_stateful_widget(table, rows[1], &mut state);

    let note = app.tests.get(app.test_idx).map(|t| t.note).unwrap_or("");
    let selected_error = app
        .test_results
        .get(app.test_idx)
        .and_then(|r| r.as_ref())
        .and_then(|r| r.error.clone());
    let line = if let Some(err) = selected_error {
        Line::from(Span::styled(
            format!(" {note}: {err}"),
            Style::new().fg(BAD),
        ))
    } else {
        Line::from(Span::styled(
            format!(
                " {note} · {}",
                tr(
                    "Enter — проверить выбранный, a — все",
                    "Enter — test selected, a — test all"
                )
            ),
            dim(),
        ))
    };
    frame.render_widget(Paragraph::new(line), rows[2]);
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

fn draw_settings(frame: &mut Frame, area: Rect, app: &App) {
    let cols =
        Layout::horizontal([Constraint::Percentage(54), Constraint::Percentage(46)]).split(area);

    let on_off = |v: bool| {
        if v {
            tr("включено", "on")
        } else {
            tr("выключено", "off")
        }
    };
    let rows: Vec<(&'static str, String, &'static str)> = vec![
        (
            tr("Язык интерфейса", "Interface language"),
            app.settings.lang.label().to_string(),
            tr("Русский / English", "Russian / English"),
        ),
        (
            tr("Подтверждения", "Confirmations"),
            on_off(app.settings.confirm).to_string(),
            tr(
                "Спрашивать перед остановкой, установкой и сменой стратегии",
                "Ask before stopping, installing or changing the strategy",
            ),
        ),
        (
            tr("Проверка стратегии", "Strategy validation"),
            on_off(app.settings.dry_run).to_string(),
            tr(
                "Запускать nfqws2 --dry-run перед записью NFQWS2_OPT",
                "Run nfqws2 --dry-run before writing NFQWS2_OPT",
            ),
        ),
        (
            tr("Перезапуск после изменений", "Restart after changes"),
            on_off(app.settings.restart_after_apply).to_string(),
            tr(
                "Перезапускать сервис после применения пресета или FWTYPE",
                "Restart the service after applying a preset or FWTYPE",
            ),
        ),
        (
            tr("Редактор", "Editor"),
            app.settings.editor.label().to_string(),
            tr(
                "Чем открывать config и hostlist-файлы",
                "Which editor opens config and hostlist files",
            ),
        ),
        (
            tr("Обновление логов", "Log refresh"),
            app.settings.log_interval_label(),
            tr(
                "Как часто перечитывать логи (0 — только вручную)",
                "How often to re-read logs (0 — manual only)",
            ),
        ),
        (
            tr("DNS-провайдер", "DNS provider"),
            app.settings.dns.label().to_string(),
            app.settings.dns.hint(),
        ),
        (
            tr("Проверить DNS", "Check DNS"),
            if app.dns_probing {
                tr("проверка…", "checking…").to_string()
            } else {
                tr("Enter", "Enter").to_string()
            },
            tr(
                "Разрешение www.youtube.com через системный DNS, Quad9, Cloudflare и Google",
                "Resolve www.youtube.com via system DNS, Quad9, Cloudflare and Google",
            ),
        ),
        (
            tr("Применить DNS", "Apply DNS"),
            tr("Enter", "Enter").to_string(),
            tr(
                "Задать DNS в NetworkManager для активного соединения (нужен root)",
                "Set DNS in NetworkManager for the active connection (root required)",
            ),
        ),
        (
            tr("Сбросить настройки", "Reset settings"),
            tr("Enter", "Enter").to_string(),
            tr(
                "Вернуть значения по умолчанию",
                "Restore the default values",
            ),
        ),
    ];

    let items: Vec<ListItem> = rows
        .iter()
        .map(|(label, value, _)| {
            let mut spans = vec![Span::styled(format!("{label:<28}"), Style::new().fg(TEXT))];
            if !value.is_empty() {
                spans.push(Span::styled(
                    format!(" {value}"),
                    Style::new().fg(ACCENT).bold(),
                ));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items)
        .block(panel(tr(" Настройки ", " Settings ")))
        .highlight_style(
            Style::new()
                .bg(HILITE)
                .fg(ACCENT)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▸ ");
    let mut state = ListState::default()
        .with_selected(Some(app.settings_idx.min(rows.len().saturating_sub(1))));
    frame.render_stateful_widget(list, cols[0], &mut state);

    let mut info: Vec<Line> = Vec::new();
    let desc = rows.get(app.settings_idx).map(|(_, _, d)| *d).unwrap_or("");
    info.push(Line::from(Span::styled(desc, Style::new().fg(TEXT))));
    info.push(Line::from(""));

    let servers = match app.settings.dns.servers() {
        Some(s) => s.join(", "),
        None => tr("из DHCP/NetworkManager", "from DHCP/NetworkManager").to_string(),
    };
    info.push(Line::from(vec![
        Span::styled(tr("DNS: ", "DNS: "), dim()),
        Span::styled(app.settings.dns.label(), Style::new().fg(ACCENT).bold()),
        Span::styled(format!("  {servers}"), dim()),
    ]));

    info.push(Line::from(Span::styled(
        tr(" Результаты проверки DNS ", " DNS check results "),
        Style::new().fg(ACCENT2).bold(),
    )));
    if app.dns_probing {
        info.push(Line::from(Span::styled(
            tr("  выполняется…", "  running…"),
            Style::new().fg(WARN),
        )));
    } else if let Some(results) = &app.dns_results {
        for (label, result) in results {
            let (icon, color, text) = match result {
                Ok(0) => ("✖", BAD, tr("нет ответа", "no answer").to_string()),
                Ok(n) => ("✔", GOOD, format!("{n} {}", tr("ответов", "answers"))),
                Err(e) => ("✖", BAD, e.clone()),
            };
            info.push(Line::from(vec![
                Span::styled(format!("  {icon} "), Style::new().fg(color)),
                Span::styled(format!("{label:<24}"), Style::new().fg(TEXT)),
                Span::styled(text, Style::new().fg(color)),
            ]));
        }
    } else {
        info.push(Line::from(Span::styled(
            tr(
                "  Нажмите Enter на «Проверить DNS», чтобы увидеть, кто подменяет ответы.",
                "  Press Enter on \"Check DNS\" to see which resolver spoofs answers.",
            ),
            dim(),
        )));
    }

    info.push(Line::from(""));
    info.push(Line::from(Span::styled(
        tr(" О программе ", " About "),
        Style::new().fg(ACCENT2).bold(),
    )));
    info.push(Line::from(format!("  zapret2-tui {}", app.info.version)));
    info.push(Line::from(format!(
        "  {}: {}",
        tr("Настройки", "Settings"),
        settings::Settings::path()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "—".into())
    )));
    info.push(Line::from(format!(
        "  {}: {}",
        tr("Каталог zapret2", "zapret2 root"),
        app.ctx.root.display()
    )));

    frame.render_widget(
        Paragraph::new(Text::from(info))
            .block(panel(tr(" DNS и справка ", " DNS and help ")))
            .wrap(Wrap { trim: false }),
        cols[1],
    );
}

// ---------------------------------------------------------------------------
// Help
// ---------------------------------------------------------------------------

fn draw_help(frame: &mut Frame, area: Rect, app: &App) {
    let text = vec![
        Line::from(Span::styled(
            tr(
                "zapret2-tui — терминальный интерфейс для zapret2 / nfqws2",
                "zapret2-tui — terminal UI for zapret2 / nfqws2",
            ),
            Style::new().fg(ACCENT).bold(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Общее", "General"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  Tab / Shift+Tab  — следующий/предыдущий раздел",
            "  Tab / Shift+Tab  — next/previous section",
        )),
        Line::from(tr(
            "  1…7             — перейти к разделу",
            "  1…7             — go to section",
        )),
        Line::from(tr("  q, Ctrl+C        — выход", "  q, Ctrl+C        — quit")),
        Line::from(tr("  ?                — эта справка", "  ?                — this help")),
        Line::from(""),
        Line::from(Span::styled(
            tr("Обзор", "Overview"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓, Enter       — выбрать и выполнить действие (старт/стоп/restart, установка)",
            "  ↑/↓, Enter       — select and run an action (start/stop/restart, install)",
        )),
        Line::from(tr(
            "  r                — обновить состояние, l — перейти к логам",
            "  r                — refresh state, l — go to logs",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Стратегия", "Strategy"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓, Enter       — выбрать и применить пресет (config сохраняется в .bak)",
            "  ↑/↓, Enter       — select and apply a preset (config is backed up)",
        )),
        Line::from(tr(
            "  e                — открыть config в $EDITOR (TUI приостановится)",
            "  e                — open config in $EDITOR (TUI pauses)",
        )),
        Line::from(tr(
            "  t                — переключить NFQWS2_ENABLE",
            "  t                — toggle NFQWS2_ENABLE",
        )),
        Line::from(tr(
            "  f                — переключить FWTYPE (nftables/iptables)",
            "  f                — toggle FWTYPE (nftables/iptables)",
        )),
        Line::from(tr(
            "  b                — blockcheck2.sh (при необходимости поставит bind)",
            "  b                — blockcheck2.sh (installs bind if needed)",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Хостлисты", "Hostlists"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓, Enter       — выбрать файл и открыть в редакторе",
            "  ↑/↓, Enter       — select a file and open it in the editor",
        )),
        Line::from(tr(
            "  a                — добавить домен в выбранный файл",
            "  a                — add a domain to the selected file",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Логи", "Logs"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓, PgUp/PgDn   — прокрутка, End/f — вернуться к live-режиму",
            "  ↑/↓, PgUp/PgDn   — scroll, End/f — return to live mode",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Тесты", "Tests"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓, Enter       — проверить выбранный сайт, a — все цели",
            "  ↑/↓, Enter       — test the selected site, a — all targets",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Настройки", "Settings"),
            Style::new().fg(ACCENT2).bold(),
        )),
        Line::from(tr(
            "  ↑/↓              — выбрать параметр, ←/→ или Enter — изменить",
            "  ↑/↓              — select a setting, ←/→ or Enter — change",
        )),
        Line::from(tr(
            "  Язык            — русский / English (сохраняется в ~/.config/zapret2-tui)",
            "  Language        — Russian / English (saved in ~/.config/zapret2-tui)",
        )),
        Line::from(tr(
            "  Проверить DNS   — покажет, какой резолвер подменяет ответы",
            "  Check DNS       — shows which resolver spoofs answers",
        )),
        Line::from(tr(
            "  Применить DNS   — задать DNS через NetworkManager (нужен root)",
            "  Apply DNS       — set DNS via NetworkManager (root required)",
        )),
        Line::from(""),
        Line::from(Span::styled(
            tr("Важно", "Important"),
            Style::new().fg(WARN).bold(),
        )),
        Line::from(tr(
            "  • Для управления сервисом, записи config, установки и редактирования нужен root:",
            "  • Root is required for the service, config writes, install and editing:",
        )),
        Line::from(Span::styled(
            "      sudo \"$(command -v zapret2-tui)\"   # ~/.local/bin",
            Style::new().fg(TEXT).bold(),
        )),
        Line::from(Span::styled(
            "      sudo zapret2-tui                   # /usr/local/bin",
            Style::new().fg(TEXT).bold(),
        )),
        Line::from(tr(
            "  • Стратегии DPI зависят от провайдера. Если пресет не помогает — запустите blockcheck2.sh",
            "  • DPI strategies depend on the ISP. If a preset fails, run blockcheck2.sh",
        )),
        Line::from(tr(
            "    (клавиша b) или отредактируйте NFQWS2_OPT вручную.",
            "    (key b) or edit NFQWS2_OPT manually.",
        )),
        Line::from(tr(
            "  • Если видео/сайты не открываются, проверьте DNS на вкладке «Настройки».",
            "  • If videos/sites fail, check DNS on the Settings tab.",
        )),
        Line::from(tr(
            "  • Поддерживаются systemd, OpenRC и runit; менеджер определяется автоматически.",
            "  • systemd, OpenRC and runit are supported; the manager is detected automatically.",
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(tr("  Каталог: ", "  Root: "), dim()),
            Span::styled(app.ctx.root.display().to_string(), Style::new().fg(TEXT)),
            Span::styled(
                tr(
                    "   (можно изменить через ZAPRET2_DIR)",
                    "   (override with ZAPRET2_DIR)",
                ),
                dim(),
            ),
        ]),
        Line::from(vec![
            Span::styled(tr("  Версия zapret2-tui: ", "  zapret2-tui version: "), dim()),
            Span::styled(app.info.version.clone(), Style::new().fg(TEXT)),
            Span::styled("   zapret2: ", dim()),
            Span::styled(
                if app.info.commit.is_empty() {
                    "—".into()
                } else {
                    app.info.commit.clone()
                },
                Style::new().fg(TEXT),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(Text::from(text))
            .block(panel(tr(" Помощь ", " Help ")))
            .wrap(Wrap { trim: false })
            .scroll((app.help_scroll, 0)),
        area,
    );
}

// ---------------------------------------------------------------------------
// Modals
// ---------------------------------------------------------------------------

fn draw_modal(frame: &mut Frame, area: Rect, app: &App) {
    match &app.mode {
        Mode::Normal => {}
        Mode::Confirm { message, .. } => {
            // Grow the dialog for multi-line messages instead of clipping the
            // Enter/Esc hint.
            let width = ((area.width as u32 * 72 / 100) as u16)
                .clamp(40, 100)
                .min(area.width);
            let inner = width.saturating_sub(4).max(1) as usize;
            let mut lines = 1; // leading blank line
            for line in message.lines() {
                let n = line.chars().count().max(1);
                lines += n.div_ceil(inner);
            }
            lines += 2; // trailing blank + hint
            let height = (lines as u16 + 2).clamp(7, area.height);
            let rect = centered(area, 72, height);
            frame.render_widget(Clear, rect);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::new().fg(WARN))
                .title(Span::styled(
                    tr(" Подтверждение ", " Confirmation "),
                    Style::new().fg(WARN).add_modifier(Modifier::BOLD),
                ))
                .padding(ratatui::widgets::Padding::new(1, 1, 0, 0));
            let mut text = vec![Line::from("")];
            for line in message.lines() {
                text.push(Line::from(Span::styled(
                    line.to_string(),
                    Style::new().fg(TEXT),
                )));
            }
            text.push(Line::from(""));
            text.push(Line::from(vec![
                Span::styled("Enter/y", Style::new().fg(GOOD).bold()),
                Span::styled(tr(" — да     ", " — yes    "), dim()),
                Span::styled("Esc/n", Style::new().fg(BAD).bold()),
                Span::styled(tr(" — отмена", " — cancel"), dim()),
            ]));
            frame.render_widget(
                Paragraph::new(Text::from(text))
                    .block(block)
                    .alignment(Alignment::Center)
                    .wrap(Wrap { trim: true }),
                rect,
            );
        }
        Mode::Prompt { prompt, value, .. } => {
            let rect = centered(area, 70, 3);
            frame.render_widget(Clear, rect);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::new().fg(ACCENT))
                .title(Span::styled(
                    tr(" Ввод ", " Input "),
                    Style::new().fg(ACCENT).add_modifier(Modifier::BOLD),
                ))
                .padding(ratatui::widgets::Padding::horizontal(1));
            let inner = block.inner(rect);
            let line = Line::from(vec![
                Span::styled(format!("{prompt} "), dim()),
                Span::styled(value.clone(), Style::new().fg(TEXT).bold()),
            ]);
            frame.render_widget(Paragraph::new(line).block(block), rect);
            let x = inner
                .x
                .saturating_add(prompt.chars().count() as u16)
                .saturating_add(1)
                .saturating_add(value.chars().count() as u16)
                .min(inner.x.saturating_add(inner.width).saturating_sub(1));
            frame.set_cursor_position((x, inner.y));
        }
    }
}

fn centered(area: Rect, pct_x: u16, height: u16) -> Rect {
    let width = ((area.width as u32 * pct_x as u32 / 100) as u16)
        .clamp(40, 100)
        .min(area.width);
    let height = height.min(area.height);
    let x = area.x + (area.width.saturating_sub(width)) / 2;
    let y = area.y + (area.height.saturating_sub(height)) / 2;
    Rect::new(x, y, width, height)
}

// ---------------------------------------------------------------------------
// Utils
// ---------------------------------------------------------------------------

fn yes_no(v: bool) -> &'static str {
    if v {
        tr("есть", "yes")
    } else {
        tr("нет", "no")
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(1)).collect();
        format!("{t}…")
    }
}
