use std::fs;

pub fn read_program(path: String) -> [u8; 4096] {
    let bytes = fs::read(path).unwrap_or_else(|e| {
        panic!("ERRO NA LEITURA DO PROGRAMA: {e}");
    });

    const PROGRAM_START: usize = 0x200;

    assert!(
        bytes.len() <= 4096 - PROGRAM_START,
        "PROGRAMA MUITO GRANDE"
    );

    let mut program = [0u8; 4096];

    program[PROGRAM_START..PROGRAM_START + bytes.len()]
        .copy_from_slice(&bytes);

    program
}