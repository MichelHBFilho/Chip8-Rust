use std::io::{self, Write};

pub struct Display {
    pixels: [bool; 64 * 32] // Flat matrix
}

impl Display {
    pub fn new() -> Self {
        Self {
            pixels: [false; 64 * 32]
        }
    }

    // return 1 if the pixel is already on
    pub fn on_pixel(&mut self, x: u8, y: u8) -> bool {
        let position = (y as usize * 64 + x as usize);
        let result = self.pixels[position];
        self.pixels[position] = true;
        result
    }

    pub fn off_pixel(&mut self, x: u8, y: u8) {
        let position = (y as usize * 64 + x as usize);
        self.pixels[position] = false;
    }

    // return what was in the pixel
    pub fn toggle_pixel(&mut self, x: u8, y: u8) -> bool {
        let position = (y as usize * 64 + x as usize);
        let result = self.pixels[position];
        self.pixels[position] = !result;
        result
    }

    pub fn clear(&mut self) {
        self.pixels.fill(false);
    }

    pub fn print(&self) {
        let stdout = io::stdout();
        let mut out = stdout.lock();

        // Move cursor to top-left (don't clear the screen)
        write!(out, "\x1B[H").unwrap();

        for row in self.pixels.chunks_exact(64) {
            for &pixel in row {
                write!(out, "{}", if pixel { "█" } else { " " }).unwrap();
            }
            writeln!(out).unwrap();
        }

        out.flush().unwrap();
    }
}