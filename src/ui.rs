use crate::app::App;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, List, Paragraph};

pub fn ui(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(30),     // Sidebar [0]
            Constraint::Percentage(50), // Code area [1]
            Constraint::Percentage(50), // Analysis area [2]
        ])
        .split(frame.area());

    let dir_name = app.get_dir_name();
    let block = Block::bordered().title_top(dir_name);
    //let dir_items = Paragraph::new(list, Style::default()).block(block);
    let list = List::new(app.get_dir_files()).block(block);

    // Sidebar
    frame.render_widget(list, chunks[0]);
}
