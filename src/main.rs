use ratatui::{DefaultTerminal, Frame, widgets::List};

use std::{env, error::Error, fs};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    let items = ["Ex1", "Ex2", "Ex3"];

    let list = List::new(items);

    frame.render_widget(list, frame.area())
}
