use std::thread;

use crate::cpu::{cpu::{ExecutionState::{Decode, Execute, Fetch}, Instruction::Clear}, display::Display, read_program::read_program};
use crate::cpu::cpu::Instruction::*;
use crate::cpu::keypad::Keypad;
use rand::Rng;
use std::time::{Duration, Instant};
use crossterm::event::{poll, read, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

const FONT_START: u16 = 0x50;
const INSTRUCTIONS_PER_FRAME: u32 = 12;
const KEY_HOLD: Duration = Duration::from_millis(150);

const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, 0x20, 0x60, 0x20, 0x20, 0x70,
    0xF0, 0x10, 0xF0, 0x80, 0xF0, 0xF0, 0x10, 0xF0, 0x10, 0xF0,
    0x90, 0x90, 0xF0, 0x10, 0x10, 0xF0, 0x80, 0xF0, 0x10, 0xF0,
    0xF0, 0x80, 0xF0, 0x90, 0xF0, 0xF0, 0x10, 0x20, 0x40, 0x40,
    0xF0, 0x90, 0xF0, 0x90, 0xF0, 0xF0, 0x90, 0xF0, 0x10, 0xF0,
    0xF0, 0x90, 0xF0, 0x90, 0x90, 0xE0, 0x90, 0xE0, 0x90, 0xE0,
    0xF0, 0x80, 0x80, 0x80, 0xF0, 0xE0, 0x90, 0x90, 0x90, 0xE0,
    0xF0, 0x80, 0xF0, 0x80, 0xF0, 0xF0, 0x80, 0xF0, 0x80, 0x80,
];

fn map_key(c: char) -> Option<u8> {
    Some(match c.to_ascii_lowercase() {
        '1' => 0x1, '2' => 0x2, '3' => 0x3, '4' => 0xC,
        'q' => 0x4, 'w' => 0x5, 'e' => 0x6, 'r' => 0xD,
        'a' => 0x7, 's' => 0x8, 'd' => 0x9, 'f' => 0xE,
        'z' => 0xA, 'x' => 0x0, 'c' => 0xB, 'v' => 0xF,
        _ => return None,
    })
}

enum ExecutionState {
    Fetch,
    Decode,
    Execute(Instruction)
}

#[derive(Clone, Copy)]
enum Instruction {
    NOOP,
    Clear,                       // 00E0
    Return,                      // 00EE
    Jump(u16),                   // 1NNN
    Call(u16),                   // 2NNN
    SkipNEQ(u8, u8),             // 3XNN
    SkipEQ(u8, u8),              // 4XNN
    SkipNEQReg(u8, u8),          // 5XY0
    LoadN(u8, u8),               // 6XNN
    AddAssign(u8, u8),           // 7XNN
    Mov(u8, u8),                 // 8XY0
    BitOr(u8, u8),               // 8XY1
    BitAnd(u8, u8),              // 8XY2
    BitXor(u8, u8),              // 8XY3
    AddReg(u8, u8),              // 8XY4
    SubReg(u8, u8),              // 8XY5
    ShiftRight(u8,()),              // 8XY6
    SubRegInv(u8, u8),           // 8XY7
    ShiftLeft(u8,()),               // 8XYE
    SkipEQReg(u8, u8),           // 9XY0
    AssignI(u16),                // ANNN
    Branch(u16),                 // BNNN
    Random(u8, u8),              // CXNN
    Display(u8, u8, u8),         // DXYN
    SkipKeyPressed(u8),          // EX9E
    SkipKeyNotPressed(u8),       // EXA1
    GetDelay(u8),                // FX07
    WaitKey(u8),                 // FX0A
    AssignDelay(u8),             // FX15
    AssignBuzzer(u8),            // FX18
    AddAssignI(u8),              // FX1E
    AssignHexI(u8),              // FX29
    DecodeBCD(u8),               // FX33
    Save(u8),                    // FX55
    Load(u8),                    // FX65
    SaveFlags(u8),               // FX75
    LoadFlags(u8),               // FX85
}

pub struct CPU {
    instruction_register: u16,
    index_register: u16,
    program_counter: u16,
    delay_timer: u8,
    sound_timer: u8,
    registers: [u8; 16],
    ram: [u8; 4096],
    stack: Vec<u16>,
    state: ExecutionState,
    display: Display,
    keypad: Keypad,
    flags: [u8; 16]
}

impl CPU {
    pub fn new() -> CPU {
        Self {
            instruction_register: 0x0,
            index_register: 0x0,
            program_counter: 0x200,
            delay_timer: 0x0,
            sound_timer: 0x0,
            registers: [0x0; 16],
            ram: [0x0; 4096],
            stack: Vec::new(),
            state: Fetch,
            display: Display::new(),
            keypad: Keypad::new(),
            flags: [0; 16]
        }
    }

    fn fetch(&mut self) -> u16 {
        let pc = self.program_counter as usize;

        if pc >= 0x1000 {
            return 0x0000;
        }

        let instruction = u16::from_be_bytes([
            self.ram[pc],
            self.ram[pc + 1],
        ]);

        self.program_counter += 2;

        instruction
    }

    fn decode(&self) -> Instruction {
        let instruction = self.instruction_register;

        'decode_match: { match instruction & 0xF000 {
            0x0000 => {
                match instruction {
                    0x00E0 => {
                        return Clear;
                    },
                    0x00EE => {
                        return Return;
                    },
                    _ => ()
                }
            },
            0x1000 => {
                let addr = instruction & 0x0FFF;
                return Jump(addr);
            },
            0x2000 => {
                let addr = instruction & 0x0FFF;
                return Call(addr);
            },
            0x3000 => {
                let reg = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;
                return SkipEQ(reg, value);
            },
            0x4000 => {
                let reg = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;
                return SkipNEQ(reg, value);
            },
            0x5000 => {
                if instruction & 0x000F != 0x0000 {
                    break 'decode_match;
                }
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let regy = ((instruction & 0x00F0) >> 4) as u8;
                return SkipEQReg(regx, regy);
            },
            0x6000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;
                return LoadN(regx, value);
            },
            0x7000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;
                return AddAssign(regx, value);
            },
            0x8000 => {
                let diff = instruction & 0x000F;
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let regy = ((instruction & 0x00F0) >> 4) as u8;
                match diff {
                    0 => {
                        return Mov(regx, regy);
                    },
                    1 => {
                        return BitOr(regx, regy);
                    },
                    2 => {
                        return BitAnd(regx, regy);
                    },
                    3 => {
                        return BitXor(regx,regy);
                    },
                    4 => {
                        return AddReg(regx, regy);
                    },
                    5 => {
                        return SubReg(regx, regy);
                    },
                    6 => {
                        return ShiftRight(regx,());
                    },
                    7 => {
                        return SubRegInv(regx, regy);
                    },
                    0xE => {
                        return ShiftLeft(regx, ());
                    }
                    _ => ()
                }
            },
            0x9000 => {
                if instruction & 0x000F != 0x0000 {
                    break 'decode_match;
                }
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let regy = ((instruction & 0x00F0) >> 4) as u8;
                return SkipNEQReg(regx, regy);
            },
            0xA000 => {
                let value = instruction & 0x0FFF;
                return AssignI(value);
            },
            0xB000 => {
                let offset = instruction & 0x0FFF;
                return Branch(offset);
            },
            0xC000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x0FF) as u8;
                return Random(regx, value);
            },
            0xD000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                let regy = ((instruction & 0x00F0) >> 4) as u8;
                let height = (instruction & 0x000F) as u8;
                return Display(regx, regy, height);
            },
            0xE000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                match (instruction & 0x00FF) as u8 {
                    0x9E => {
                        return SkipKeyPressed(regx);
                    },
                    0xA1 => {
                        return SkipKeyNotPressed(regx);
                    },
                    _ => ()
                }
            },
            0xF000 => {
                let regx = ((instruction & 0x0F00) >> 8) as u8;
                match (instruction & 0x00FF) as u8 {
                    0x07 => {
                        return GetDelay(regx);
                    },
                    0x0A => {
                        return WaitKey(regx);
                    },
                    0x15 => {
                        return AssignDelay(regx);
                    },
                    0x18 => {
                        return AssignBuzzer(regx);
                    },
                    0x1E => {
                        return AddAssignI(regx);
                    },
                    0x29 => {
                        return AssignHexI(regx);
                    },
                    0x33 => {
                        return DecodeBCD(regx);
                    },
                    0x55 => {
                        return Save(regx);
                    },
                    0x65 => {
                        return Load(regx);
                    },
                    0x75 => {
                        return SaveFlags(regx);
                    },
                    0x85 => {
                        return LoadFlags(regx);
                    },
                    _ => ()
                }
            }
            _ => ()
        }}

        NOOP
    }

    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::NOOP => {}

            Instruction::Clear => {
                self.display.clear();
            }
            Instruction::Return => {
                if self.stack.len() == 0 {
                    panic!("Stack Underflow");
                }
                self.program_counter = self.stack.pop().unwrap();
            }
            Instruction::Jump(addr) => {
                self.program_counter = addr;
            }
            Instruction::Call(addr) => {
                self.stack.push(self.program_counter);
                self.program_counter = addr;
            }

            Instruction::SkipNEQ(x, nn) => {
                let reg_value = self.registers[x as usize];
                if reg_value != nn {
                    self.program_counter += 2; // Skips next instruction
                }
            }
            Instruction::SkipEQ(x, nn) => {
                let reg_value = self.registers[x as usize];
                if reg_value == nn {
                    self.program_counter += 2; // Skips next instruction
                }
            }
            Instruction::SkipNEQReg(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];
                if regx_value != regy_value {
                    self.program_counter += 2;
                }
            }

            Instruction::LoadN(x, nn) => {
                self.registers[x as usize] = nn;
            }
            Instruction::AddAssign(x, nn) => {
                let overflow = self.registers[x as usize].checked_add(nn).is_none();
                self.registers[x as usize] = self.registers[x as usize].wrapping_add(nn);
                self.registers[0xF] = overflow as u8;
            }

            Instruction::Mov(x, y) => {
                let regy_value = self.registers[y as usize];
                self.registers[x as usize] = regy_value;
            }
            Instruction::BitOr(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];
                self.registers[x as usize] = regx_value | regy_value;
            }
            Instruction::BitAnd(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];
                self.registers[x as usize] = regx_value & regy_value;
            }
            Instruction::BitXor(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];
                self.registers[x as usize] = regx_value ^ regy_value;
            }
            Instruction::AddReg(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];

                let overflow = regx_value.checked_add(regy_value).is_none();
                let result = regx_value.wrapping_add(regy_value);

                self.registers[x as usize] = result;
                self.registers[0xF] = overflow as u8;
            }
            Instruction::SubReg(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];

                let overflow = regx_value.checked_sub(regy_value).is_some();
                let result = regx_value.wrapping_sub(regy_value);

                self.registers[x as usize] = result;
                self.registers[0xF] = overflow as u8;
            }
            Instruction::ShiftRight(x, _) => {
                let vx = self.registers[x as usize];

                self.registers[0xF] = vx & 1;
                self.registers[x as usize] = vx >> 1;
            }
            Instruction::SubRegInv(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];

                let overflow = regy_value.checked_sub(regx_value).is_some();
                let result = regy_value.wrapping_sub(regx_value);

                self.registers[x as usize] = result;
                self.registers[0xF] = overflow as u8;
            }
            Instruction::ShiftLeft(x, _) => {
                let vx = self.registers[x as usize];

                self.registers[0xF] = (vx >> 7) & 1;
                self.registers[x as usize] = vx << 1;
            }

            Instruction::SkipEQReg(x, y) => {
                let regx_value = self.registers[x as usize];
                let regy_value = self.registers[y as usize];
                if regx_value == regy_value {
                    self.program_counter += 2;
                }
            }

            Instruction::AssignI(addr) => {
                self.index_register = addr;
            }
            Instruction::Branch(addr) => {
                self.program_counter = self.registers[0x0] as u16 + addr;
            }

            Instruction::Random(x, nn) => {
                self.registers[x as usize] = (rand::thread_rng().gen_range(0..=255)) & nn;
            }
            Instruction::Display(x, y, n) => {
                let x_pos = self.registers[x as usize] as u16;
                let y_pos = self.registers[y as usize] as u16;
                let height = n as u16;

                self.registers[0xF] = 0;

                for row in 0..height {
                    let sprite = self.ram[(self.index_register + row as u16) as usize];
                    for col in 0..8 {
                        let sprite_pixel = (sprite & (0x80 >> col)) != 0;

                        if sprite_pixel {
                            let px = ((x_pos + col) % 64) as u8;
                            let py = ((y_pos + row) % 32) as u8;

                            if self.display.toggle_pixel(px, py) {
                                self.registers[0xF] = 1;
                            }
                        }
                    }
                }
            }

            Instruction::SkipKeyPressed(x) => {
                let key = self.registers[x as usize];
                if self.keypad.is_pressed(key) {
                    self.program_counter += 2;
                }
            }
            Instruction::SkipKeyNotPressed(x) => {
                let key = self.registers[x as usize];
                if !self.keypad.is_pressed(key) {
                    self.program_counter += 2;
                }
            }

            Instruction::GetDelay(x) => {
                self.registers[x as usize] = self.delay_timer;
            }
            Instruction::WaitKey(x) => {
                if let Some(key) = self.keypad.first_pressed() {
                    self.registers[x as usize] = key;
                } else {
                    self.program_counter -= 2;
                }
            }
            Instruction::AssignDelay(x) => {
                self.delay_timer = self.registers[x as usize];
            }
            Instruction::AssignBuzzer(x) => {}
            Instruction::AddAssignI(x) => {
                self.index_register += self.registers[x as usize] as u16;
            }
            Instruction::AssignHexI(x) => {
                self.index_register = FONT_START + (self.registers[x as usize] & 0xF) as u16 * 5;
            }
            Instruction::DecodeBCD(x) => {
                let value = self.registers[x as usize];
                let i = self.index_register as usize;
                self.ram[i] = value / 100;
                self.ram[i + 1] = value / 10 % 10;
                self.ram[i + 2] = value % 10;
            }
            Instruction::Save(x) => {
                let index = self.index_register as usize;
                self.index_register += x as u16 + 1;
                for i in (0..=x).map(|x| x as usize) {
                    self.ram[i + index] = self.registers[i];
                }
            }
            Instruction::Load(x) => {
                let index = self.index_register as usize;
                self.index_register += x as u16 + 1;
                for i in (0..=x).map(|x| x as usize) {
                    self.registers[i] = self.ram[i + index];
                }
            },
            Instruction::SaveFlags(x) => {
                let n = x as usize + 1;
                self.flags[..n].copy_from_slice(&self.registers[..n]);
            },
            Instruction::LoadFlags(x) => {  
                let n = x as usize + 1;
                self.registers[..n].copy_from_slice(&self.flags[..n]);
            }
        }
    }

    fn step(&mut self) {
        loop {
            match self.state {
                Fetch => {
                    self.instruction_register = self.fetch();
                    self.state = Decode;
                },
                Decode => self.state = Execute(self.decode()),
                Execute(instruction) => {
                    self.execute(instruction);
                    self.state = Fetch;
                    return;
                }
            }
        }
    }

    pub fn run(&mut self, program: String) {
        self.ram = read_program(program);

        let font = FONT_START as usize;
        self.ram[font..font + FONT.len()].copy_from_slice(&FONT);

        let frame = Duration::from_secs_f64(1.0 / 60.00); // 60 fps
        let mut released_at = [None::<Instant>; 16];

        enable_raw_mode().expect("could not enable raw mode");

        'game: loop {
            let start = Instant::now();

            while poll(Duration::ZERO).unwrap_or(false) {
                if let Ok(Event::Key(event)) = read() {
                    if event.kind == KeyEventKind::Release {
                        continue;
                    }
                    match event.code {
                        KeyCode::Esc => break 'game,
                        KeyCode::Char('c') if event.modifiers.contains(KeyModifiers::CONTROL) => break 'game,
                        KeyCode::Char(c) => {
                            if let Some(key) = map_key(c) {
                                self.keypad.press(key);
                                released_at[key as usize] = Some(Instant::now() + KEY_HOLD);
                            }
                        },
                        _ => ()
                    }
                }
            }

            for key in 0..16 {
                if released_at[key].is_some_and(|t| Instant::now() >= t) {
                    self.keypad.release(key as u8);
                    released_at[key] = None;
                }
            }

            for _ in 0..INSTRUCTIONS_PER_FRAME {
                self.step();
            }

            self.sound_timer = self.sound_timer.saturating_sub(1);
            self.delay_timer = self.delay_timer.saturating_sub(1);
            self.display.print();

            thread::sleep(frame.saturating_sub(start.elapsed()));
        }

        disable_raw_mode().ok();
    }
}