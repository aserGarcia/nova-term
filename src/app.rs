use std::{
    env,
    ffi::OsString,
    fs::DirEntry,
    path::{Path, PathBuf},
};

pub struct App {
    pub current_dir: PathBuf,
    pub dir_files: Vec<DirEntry>,
}

impl App {
    pub fn new() -> App {
        App {
            current_dir: PathBuf::from(""),
            dir_files: Vec::new(),
        }
    }

    pub fn set_current_dir(&mut self) {
        if let Ok(dir) = env::current_dir() {
            self.current_dir = dir;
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
        self.current_dir.file_name().unwrap().to_str().unwrap()
    }

    pub fn get_dir_files(&self) -> Vec<String> {
        self.dir_files
            .iter()
            .map(|s| {
                let binding = s.file_name();
                let name = match binding.to_str() {
                    Some(n) => n,
                    None => "FileName-Error",
                };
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
                    Err(_) => String::from("U"),
                };

                type_label.push_str(name);
                type_label
            })
            .collect::<Vec<String>>()
    }
}
