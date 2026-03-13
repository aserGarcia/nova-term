use nova_term::app::App;
use nova_term::ui::ui;
use ratatui::DefaultTerminal;
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::prelude::CrosstermBackend;

use std::{env, error::Error, fs, io};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mut app = App::new();
    app.set_current_dir();
    app.set_dir_files();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let mut backend = CrosstermBackend::new(stdout);
    let mut terminal = DefaultTerminal::new(backend)?;
    run_app(&app, &mut terminal)?;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}

fn run_app(app: &App, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}
