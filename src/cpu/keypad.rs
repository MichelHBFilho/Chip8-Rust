pub struct Keypad {
    keys: [bool; 16]
}

impl Keypad {
    pub fn new() -> Self {
        Self {
            keys: [false; 16]
        }
    }

    pub fn is_pressed(&self, key: u8) -> bool {
        self.keys[key as usize]
    }

    pub fn press(&mut self, key: u8) {
        self.keys[key as usize] = true;
    }

    pub fn release(&mut self, key: u8) {
        self.keys[key as usize] = false;
    }

    pub fn first_pressed(&self) -> Option<u8> {
        self.keys.iter()
            .position(|&pressed| pressed)
            .map(|index| index as u8)
    }
}