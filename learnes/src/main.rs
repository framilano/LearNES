mod cpu;
mod memory;
mod model;

use std::{env, fs};

/// Loads the specified NES file first byte addresso into PC
fn reset(
    rom: &mut [u8; 0x8000],
    program_counter: &mut u16,
    flag_interrupt_disable: &mut bool,
    nes_file_path: &String
) {
    let mut headered_rom: Vec<u8> = fs::read(nes_file_path).expect("Failed to read NES ROM file");

    //Copying file bytes into ROM, excluding space from 0x0 to 0x10 (it's just the file header)
    headered_rom.copy_within(0x10.., 0);
    rom.copy_from_slice(headered_rom[0..0x8000].iter().as_slice());

    //Now that rom is loaded into our ROM array, we read 0xFFFC and 0xFFFD, these two together tell us the position where to point the PC
    let pch = rom[rom.len() - 3] as u16;
    let pcl = rom[rom.len() - 4] as u16;

    *program_counter = (pch << 8) | pcl;    //We shift high 8 bits and bitwise OR with low, so we obtain the actual address we need to start from
    *flag_interrupt_disable = true;         //Recommended by the guide, no idea why
    println!("ROM loaded and PC set");
}

/// Run every single ROM instructions until CPU is halted
fn run(
    memory: &mut model::Memory,
    cpu_registers: &mut model::CpuRegisters,
    status_flags: &mut model::StatusFlags
) {
    let mut cpu_halted = false;
    while !cpu_halted {
        cpu_halted = cpu::emulate_cpu(memory, cpu_registers, status_flags)
    }

    println!("CPU halted");
}

fn main() {

    // Parsing ROM file from ARGS
    let args: Vec<String> = env::args().collect();

    // Declaring LearNES CPU registers

    let mut cpu_registers = model::CpuRegisters {
        pc: 0,
        a: 0,
        x: 0,
        y: 0
    };

    // Declaring LearNES memory structures

    let mut memory = model::Memory {
        ram: [0; 0x800],    // RAM space from $000 to $7FF
        rom: [0; 0x8000]    // ROM space from $8000 to $FFFF
    };

    // Declaring LearNES status flags

    let mut status_flags = model::StatusFlags {
        flag_carry: false,
        flag_zero: false,
        flag_interrupt_disable: false,
        flag_decimal: false,
        flag_overflow: false,
        flag_negative: false
    };

    // Resetting ROM and setting Program Counter
    reset(&mut memory.rom, &mut cpu_registers.pc, &mut status_flags.flag_interrupt_disable, &args[1]);

    // Now we can read ROM instructions
    run(&mut memory, &mut cpu_registers, &mut status_flags);
}
