use std::{env, fs, path::Path};

pub struct App {
    pub current_dir: String,
    pub dir_files: Vec<String>,
}

impl App {
    pub fn new() -> App {
        App {
            current_dir: String::new(),
            dir_files: Vec::new(),
        }
    }

    pub fn set_current_dir(&mut self) {
        if let Ok(dir) = env::current_dir() {
            self.current_dir = dir.to_str().unwrap().to_string();
        }
    }

    pub fn set_dir_files(&mut self) {
        let path = Path::new(self.current_dir.as_str());
        match fs::read_dir(path) {
            Ok(entries) => {
                self.dir_files = entries
                    .into_iter()
                    .map(|r| {
                        if let Ok(entry) = r {
                            return entry.file_name().into_string().unwrap();
                        }
                        return String::new();
                    })
                    .collect();
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }
}
