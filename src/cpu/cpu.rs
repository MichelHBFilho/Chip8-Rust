use crate::cpu::{cpu::{ExecutionState::{Decode, Execute, Fetch}, Instruction::Clear}, display::Display, read_program::read_program};
use crate::cpu::cpu::Instruction::*;
enum ExecutionState {
    Fetch,
    Decode,
    Execute(Instruction)
}

pub const OP_CLEAR: u16 = 0x00E0;
pub const OP_RETURN: u16 = 0x00EE;

pub const OP_JUMP: u16 = 0x1000;       // 1NNN
pub const OP_CALL: u16 = 0x2000;       // 2NNN
pub const OP_SKIP_NEQ: u16 = 0x3000;   // 3XNN
pub const OP_SKIP_EQ: u16 = 0x4000;    // 4XNN
pub const OP_SKIP_NEQ_REG: u16 = 0x5000; // 5XY0
pub const OP_LOAD_N: u16 = 0x6000;     // 6XNN
pub const OP_ADD_ASSIGN: u16 = 0x7000; // 7XNN

pub const OP_MOV: u16 = 0x8000;        // 8XY0
pub const OP_BIT_OR: u16 = 0x8001;     // 8XY1
pub const OP_BIT_AND: u16 = 0x8002;    // 8XY2
pub const OP_BIT_XOR: u16 = 0x8003;    // 8XY3
pub const OP_ADD_REG: u16 = 0x8004;    // 8XY4
pub const OP_SUB_REG: u16 = 0x8005;    // 8XY5
pub const OP_SHIFT_RIGHT: u16 = 0x8006; // 8XY6
pub const OP_SUB_REG_INV: u16 = 0x8007; // 8XY7
pub const OP_SHIFT_LEFT: u16 = 0x800E; // 8XYE

pub const OP_SKIP_EQ_REG: u16 = 0x9000; // 9XY0
pub const OP_ASSIGN_I: u16 = 0xA000;    // ANNN
pub const OP_BRANCH: u16 = 0xB000;      // BNNN
pub const OP_RANDOM: u16 = 0xC000;      // CXNN
pub const OP_DISPLAY: u16 = 0xD000;     // DXYN

pub const OP_SKIP_KEY_PRESSED: u16 = 0xE09E;     // EX9E
pub const OP_SKIP_KEY_NOT_PRESSED: u16 = 0xE0A1; // EXA1

pub const OP_GET_DELAY: u16 = 0xF007;    // FX07
pub const OP_WAIT_KEY: u16 = 0xF00A;     // FX0A
pub const OP_ASSIGN_DELAY: u16 = 0xF015; // FX15
pub const OP_ASSIGN_BUZZER: u16 = 0xF018; // FX18
pub const OP_ADD_ASSIGN_I: u16 = 0xF01E; // FX1E
pub const OP_ASSIGN_HEX_I: u16 = 0xF029; // FX29
pub const OP_DECODE_BCD: u16 = 0xF033;   // FX33
pub const OP_SAVE: u16 = 0xF055;         // FX55
pub const OP_LOAD: u16 = 0xF065;         // FX65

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
    ShiftRight(u8,u8),              // 8XY6
    SubRegInv(u8, u8),           // 8XY7
    ShiftLeft(u8,u8),               // 8XYE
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
    display: Display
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
            display: Display::new()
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
                    OP_CLEAR => {
                        return Clear;
                    },
                    OP_RETURN => {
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
                return SkipNEQ(reg, value);
            },
            0x4000 => {
                let reg = ((instruction & 0x0F00) >> 8) as u8;
                let value = (instruction & 0x00FF) as u8;
                return SkipEQ(reg, value);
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
                        return ShiftRight(regx,regy);
                    },
                    7 => {
                        return SubRegInv(regx, regy);
                    },
                    0xE => {
                        return ShiftLeft(regx, regy);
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
            Instruction::Return => {}
            Instruction::Jump(addr) => {
                self.program_counter = addr;
            }
            Instruction::Call(addr) => {}

            Instruction::SkipNEQ(x, nn) => {}
            Instruction::SkipEQ(x, nn) => {}
            Instruction::SkipNEQReg(x, y) => {}

            Instruction::LoadN(x, nn) => {
                self.registers[x as usize] = nn;
            }
            Instruction::AddAssign(x, nn) => {
                self.registers[x as usize] += nn;
            }

            Instruction::Mov(x, y) => {}
            Instruction::BitOr(x, y) => {}
            Instruction::BitAnd(x, y) => {}
            Instruction::BitXor(x, y) => {}
            Instruction::AddReg(x, y) => {}
            Instruction::SubReg(x, y) => {}
            Instruction::ShiftRight(x, y) => {}
            Instruction::SubRegInv(x, y) => {}
            Instruction::ShiftLeft(x, y) => {}

            Instruction::SkipEQReg(x, y) => {}

            Instruction::AssignI(addr) => {
                self.index_register = addr;
            }
            Instruction::Branch(addr) => {}

            Instruction::Random(x, nn) => {}
            Instruction::Display(x, y, n) => {
                let x_pos = self.registers[x as usize];
                let y_pos = self.registers[y as usize];
                let height = n;

                self.registers[0xF] = 0;

                for row in 0..height {
                    let sprite = self.ram[(self.index_register + row as u16) as usize];
                    for col in 0..8 {
                        let sprite_pixel = (sprite & (0x80 >> col)) != 0;

                        if sprite_pixel {
                            let px = (x_pos + col) % 64;
                            let py = (y_pos + row) % 32;

                            self.registers[0xF] = self.display.toggle_pixel(px, py) as u8;
                        }
                    }
                }
            }

            Instruction::SkipKeyPressed(x) => {}
            Instruction::SkipKeyNotPressed(x) => {}

            Instruction::GetDelay(x) => {}
            Instruction::WaitKey(x) => {}
            Instruction::AssignDelay(x) => {}
            Instruction::AssignBuzzer(x) => {}
            Instruction::AddAssignI(x) => {}
            Instruction::AssignHexI(x) => {}
            Instruction::DecodeBCD(x) => {}
            Instruction::Save(x) => {}
            Instruction::Load(x) => {}
        }
    }

    pub fn run(&mut self, program: String) {
        self.ram = read_program(program);

        loop {
            match self.state {
                Fetch => {
                    self.instruction_register = self.fetch();
                    self.state = Decode;
                },
                Decode => {
                    self.state = Execute(self.decode());
                },
                Execute(instruction) => {
                    self.execute(instruction);
                    self.state = Fetch;
                    self.display.print();
                }
            }
        }
    }
}