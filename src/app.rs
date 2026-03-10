pub enum CurrentScreen {
    Main,
}

pub struct App {
    dir_files: Vec<&'static str>,
}

impl App {
    pub fn new() -> App {
        App {
            dir_files: Vec::new(),
        }
    }
}
