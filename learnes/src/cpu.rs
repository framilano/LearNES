use crate::memory;

/**
Emulate CPU instructions
**/
pub fn emulate_cpu(
    ram: &[u8; 0x800],
    rom: &[u8; 0x8000],
    program_counter: &mut u16,
    a: &mut u8,
    x: &mut u8,
    y: &mut u8
) -> bool {
    let opcode = memory::read(*program_counter, ram, rom);
    *program_counter += 1;

    let mut cycles = 0; //Determines how many CPU cycles this instruction took to be read
    match opcode {
        0x02 => {   //HLT
            cycles = 1;
            return true
        },
        0xa9 => {   //LDA Immediate
            *a = memory::read(*program_counter, ram, rom);
            *program_counter += 1;
            cycles = 2;
        },
        0xa0 => {   //LDY Immediate
            *y = memory::read(*program_counter, ram, rom);
            *program_counter += 1;
            cycles = 2;
        },
        0xa2 => {   //LDX Immediate
            *x = memory::read(*program_counter, ram, rom);
            *program_counter += 1;
            cycles = 2;
        },
        _ => {
            println!("Unknown opcode");
        }
    }

    false
}