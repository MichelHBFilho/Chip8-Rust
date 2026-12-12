mod cpu;
mod graphics;

use cpu::cpu::CPU;
use graphics::run;

fn main() {
    run();

    /*
    print!("\x1B[2J\x1B[?25l\x1B[?7l");

    let mut cpu = CPU::new();

    cpu.run("assets/snake.ch8".to_string());

    print!("\x1B[?25h\x1B[?7h");*/
}