mod cpu;
mod memory;

use std::{env, fs};

/**
    Load file into ROM
**/
fn reset(
    rom: &mut [u8; 0x8000],
    program_counter: &mut u16,
    nes_file_path: &String
) {
    let mut headered_rom: Vec<u8> = fs::read(nes_file_path).expect("Failed to read NES ROM file");

    //Copying file bytes into ROM, excluding space from 0x0 to 0x10 (it's just the file header)
    headered_rom.copy_within(0x10.., 0);
    rom.copy_from_slice(headered_rom[0..0x8000].iter().as_slice());

    //Now that rom is loaded into our ROM array, we read 0xFFFC and 0xFFFD, these two together tell us the position where to point the PC
    let pch = rom[rom.len() - 3] as u16;
    let pcl = rom[rom.len() - 4] as u16;

    *program_counter = (pch << 8) | pcl;   //We shift high 8 bits and bitwise OR with low, so we obtain the actual address we need to start from
    print!("ROM loaded and PC set");
}

/**
    Run the loaded program in ROM from the PC instruction
**/
fn run(
    ram: &[u8; 0x800],
    rom: &[u8; 0x8000],
    program_counter: &mut u16,
    a: &mut u8,
    x: &mut u8,
    y: &mut u8,
) {
    let mut cpu_halted = false;
    while !cpu_halted {
        cpu_halted = cpu::emulate_cpu(ram, rom, program_counter, a, x, y)
    }

    println!("CPU halted");
}

fn main() {

    // Parsing ROM file from ARGS
    let args: Vec<String> = env::args().collect();

    // Declaring LearNES fundamental vars

    let mut program_counter: u16 = 0;
    let mut a: u8 = 0;
    let mut x: u8 = 0;
    let mut y: u8 = 0;

    let mut ram: [u8; 0x800] = [0; 0x800];      // RAM space from $000 to $7FF
    let mut rom: [u8; 0x8000] = [0; 0x8000];    // ROM space from $8000 to $FFFF

    // Resetting ROM and setting Program Counter
    reset(&mut rom, &mut program_counter, &args[1]);

    // Now we can read ROM instructions
    run(&ram, &rom, &mut program_counter, &mut a, &mut x , &mut y);
}
