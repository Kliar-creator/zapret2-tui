mod app;
mod backend;
mod i18n;
mod settings;
mod ui;

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};
use ratatui::DefaultTerminal;

use app::App;

const USAGE: &str = "\
zapret2-tui — терминальный интерфейс для zapret2 (nfqws2)

ИСПОЛЬЗОВАНИЕ:
    sudo zapret2-tui          # полный доступ (сервис, config, установка)
    zapret2-tui               # просмотр без root

ПЕРЕМЕННЫЕ ОКРУЖЕНИЯ:
    ZAPRET2_DIR=/opt/zapret2  каталог установки zapret2
    EDITOR / VISUAL           редактор для config и hostlist

КЛАВИШИ:
    Tab / 1-6   разделы,  ?  помощь,  q  выход

Файлы конфигурации: /opt/zapret2/config (резервные копии *.zapret2-tui.*.bak)
";

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("zapret2-tui {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let mut terminal = ratatui::init();
    let mut app = App::new();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    loop {
        while let Ok(msg) = app.rx.try_recv() {
            app.handle_msg(msg);
        }

        app.tick();

        terminal.draw(|frame| ui::draw(frame, app))?;

        if event::poll(Duration::from_millis(120))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    app.on_key(key);
                }
            }
        }

        if let Some(spec) = app.suspend.take() {
            ratatui::restore();
            let result = app.run_interactive(&spec);
            *terminal = ratatui::init();
            app.after_interactive(&spec, result);
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}
