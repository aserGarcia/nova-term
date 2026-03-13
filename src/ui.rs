use crate::app::App;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::Style;
use ratatui::text::Text;
use ratatui::widgets::{Block, Borders, List, Paragraph};

pub fn ui(frame: &mut Frame, app: &App) {
    let list = List::new(app.dir_files.clone());

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(20),     // Sidebar
            Constraint::Percentage(50), // Code area
            Constraint::Percentage(50), // Analysis area
        ])
        .split(frame.area());

    frame.render_widget(list, chunks[0]);
}
