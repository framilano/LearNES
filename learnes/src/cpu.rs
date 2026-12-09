use crate::memory;
use crate::model;

/// Emulate CPU instruction specified at PC pointed address
pub fn emulate_cpu(
    memory: &mut model::Memory,
    cpu_registers: &mut model::CpuRegisters,
    status_flags: &mut model::StatusFlags
) -> bool {
    let opcode = memory::read(cpu_registers.pc, memory);

    cpu_registers.pc += 1;

    let mut cycles = 0; //Determines how many CPU cycles this instruction took to be read
    match opcode {
        0x02 => {   //HLT
            cycles = 1;
            return true
        },

        // READING FROM MEMORY (ROM or RAM)

        0xa9 =>     //LDA Immediate (1 operand, load a value directly into A)
        {
            cpu_registers.a = memory::read(cpu_registers.pc, memory);
            status_flags.flag_zero = cpu_registers.a == 0;
            status_flags.flag_negative = cpu_registers.a > 127;     //Signed 8 bit, if value is greater than 127 then higher bit is 1, number is negative
            cpu_registers.pc += 1;
            cycles = 2;
        },
        0xa0 =>     //LDY Immediate (1 operand, load a value directly into Y)
        {
            cpu_registers.y = memory::read(cpu_registers.pc, memory);
            status_flags.flag_zero = cpu_registers.y == 0;
            status_flags.flag_negative = cpu_registers.y > 127;
            cpu_registers.pc += 1;
            cycles = 2;
        },
        0xa2 =>     //LDX Immediate (1 operand, load a value directly into X)
        {
            cpu_registers.x = memory::read(cpu_registers.pc, memory);
            status_flags.flag_zero = cpu_registers.x == 0;
            status_flags.flag_negative = cpu_registers.x > 127;
            cpu_registers.pc += 1;
            cycles = 2;
        },
        0xa5 =>     //LDA Zero Page (1 operand, load value from memory address specified as operand directly into A)
        {
            let operand_address = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.a = memory::read(operand_address, memory);
            status_flags.flag_zero = cpu_registers.a == 0;
            status_flags.flag_negative = cpu_registers.a > 127;
            cpu_registers.pc += 1;
            cycles = 3;
        },
        0xad =>     //LDA Absolute (2 operands, load value from memory address built with high and low bytes specified as operands directly into A)
        {
            let operand_address_low = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let operand_address_high = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let target_address = (operand_address_high << 8) | operand_address_low;
            cpu_registers.a = memory::read(target_address, memory);
            status_flags.flag_zero = cpu_registers.a == 0;
            status_flags.flag_negative = cpu_registers.a > 127;
            cycles = 4;
        }

        // WRITING INTO RAM

        0x85 =>     //STA Zero Page  (1 operand, stores A at the address specified in the operand)
        {
            let operand_address = memory::read(cpu_registers.pc, memory);
            cpu_registers.pc += 1;
            memory::write(cpu_registers.a, operand_address as u16, &mut memory.ram);
            cycles = 3;
        },
        0x8d =>     //STA Absolute (2 operands, stores A at the address built with high and low bytes specified as operands)
        {
            let operand_address_low = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let operand_address_high = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let target_address = (operand_address_high << 8) | operand_address_low;
            memory::write(cpu_registers.a, target_address, &mut memory.ram);
            cycles = 4; // 1 opcode read, 2 memory read and 1 memory write
        }
        0x86 =>     //STX Zero Page  (1 operand, stores X at the address specified in the operand)
        {
            let operand_address = memory::read(cpu_registers.pc, memory);
            cpu_registers.pc += 1;
            memory::write(cpu_registers.x, operand_address as u16, &mut memory.ram);
            cycles = 3;
        },
        0x8e =>     //STX Absolute (2 operands, stores X at the address built with high and low bytes specified as operands)
        {
            let operand_address_low = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let operand_address_high = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let target_address = (operand_address_high << 8) | operand_address_low;
            memory::write(cpu_registers.x, target_address, &mut memory.ram);
            cycles = 4; // 1 opcode read, 2 memory read and 1 memory write
        }
        0x84 =>     //STY Zero Page  (1 operand, stores Y at the address specified in the operand)
        {
            let operand_address = memory::read(cpu_registers.pc, memory);
            cpu_registers.pc += 1;
            memory::write(cpu_registers.y, operand_address as u16, &mut memory.ram);
            cycles = 3;
        },
        0x8c =>     //STY Absolute (2 operands, stores Y at the address built with high and low bytes specified as operands)
        {
            let operand_address_low = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let operand_address_high = memory::read(cpu_registers.pc, memory) as u16;
            cpu_registers.pc += 1;
            let target_address = (operand_address_high << 8) | operand_address_low;
            memory::write(cpu_registers.y, target_address, &mut memory.ram);
            cycles = 4; // 1 opcode read, 2 memory read and 1 memory write
        }
        _ => {
            println!("Unknown opcode");
        }
    }

    false
}