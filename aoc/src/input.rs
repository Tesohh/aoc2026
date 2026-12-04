use std::{env, fs, path::Path};

use crate::grid::Grid;

#[derive(Debug, Clone)]
pub struct Input {
    file: String,
}

impl Input {
    pub fn from_path(path: impl AsRef<Path>) -> Self {
        Input {
            file: fs::read_to_string(path).unwrap().trim_end().to_string(),
        }
    }

    pub fn from_args() -> Self {
        let path = env::args()
            .nth(1)
            .expect("provide a file name in the first argument");
        Self::from_path(&path)
    }

    pub fn from_string(s: &str) -> Self {
        Input {
            file: s.to_string(),
        }
    }

    pub fn parts(&self, sep: &str) -> impl Iterator<Item = Input> {
        self.file.split(sep).map(|f| Input {
            file: f.to_string(),
        })
    }

    pub fn lines(&self) -> impl Iterator<Item = String> {
        self.file.lines().map(str::to_string)
    }

    pub fn splits(&self, sep: &str) -> impl Iterator<Item = String> {
        self.file.split(sep).map(str::to_string)
    }

    pub fn raw(self) -> String {
        self.file
    }

    pub fn char_grid(&self) -> Grid<char> {
        self.lines().map(|s| s.chars().collect()).collect()
    }

    /// '.' => -1
    /// digits => i64
    /// otherwise => 0
    pub fn i64_grid(&self) -> Grid<i64> {
        self.char_grid()
            .into_iter()
            .map(|vec_char| {
                vec_char
                    .into_iter()
                    .map(|c| {
                        if c == '.' {
                            -1
                        } else {
                            c.to_digit(10).unwrap_or(0) as i64
                        }
                    })
                    .collect()
            })
            .collect()
    }
}
