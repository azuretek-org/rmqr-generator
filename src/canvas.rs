use crate::rmqr::*;
use bitvec::prelude::*;
use std::fmt::{self, Display};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    pub data: BitVec<u8, Lsb0>,
    pub height: usize,
    pub width: usize,
}

impl Display for Canvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.render())
    }
}

impl Canvas {
    pub fn new(version: &Rmqr) -> Self {
        Canvas {
            data: bitvec![u8, Lsb0; 0; version.height() * version.width()],
            height: version.height(),
            width: version.width(),
        }
    }

    pub fn set(&mut self, row: usize, col: usize, value: bool) {
        if row >= self.height || col >= self.width {
            panic!("Index out of bounds: row {}, col {}", row, col);
        }
        let index = row * self.width + col;
        self.data.set(index, value);
    }

    pub fn render(&self) -> String {
        let mut result = String::new();
        for row in 0..self.height {
            for col in 0..self.width {
                let index = row * self.width + col;
                let c = if self.data[index] { "██" } else { "  " };
                result.push_str(c);
            }
            result.push('\n');
        }
        result
    }
}
