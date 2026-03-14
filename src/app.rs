use std::{env, fs::DirEntry, path::PathBuf};

pub struct App {
    pub current_dir: PathBuf,
    pub dir_files: Vec<DirEntry>,
}

impl App {
    pub fn new() -> App {
        let mut app = App {
            current_dir: PathBuf::from(""),
            dir_files: Vec::new(),
        };
        app.set_current_dir();
        app.set_dir_files();
        app
    }

    pub fn set_current_dir(&mut self) {
        match env::current_dir() {
            Ok(dir) => self.current_dir = dir,
            Err(e) => println!("Error: {}", e),
        }
    }

    pub fn set_dir_files(&mut self) {
        match self.current_dir.read_dir() {
            Ok(entries) => {
                self.dir_files = entries.into_iter().filter_map(|r| r.ok()).collect();
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }

    pub fn get_dir_name(&self) -> &str {
        self.current_dir
            .file_name()
            .unwrap()
            .to_str()
            .unwrap_or("DirName Error")
    }

    pub fn get_dir_files(&self) -> Vec<String> {
        self.dir_files
            .iter()
            .map(|s| {
                let binding = s.file_name();
                let name = binding.to_str().unwrap_or_else(|| "FineName Error");
                let mut type_label = match s.file_type() {
                    Ok(filetype) => {
                        if filetype.is_dir() {
                            String::from("🗀 ")
                        } else if filetype.is_file() {
                            String::from("🗎 ")
                        } else {
                            String::from("- ")
                        }
                    }
                    Err(_) => String::from("Unk"),
                };

                type_label.push_str(name);
                type_label
            })
            .collect::<Vec<String>>()
    }
}
