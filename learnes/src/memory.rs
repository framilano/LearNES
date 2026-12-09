use crate::model;


/// Read from a specified address in RAM or ROM
pub fn read(
    address: u16,
    memory: &mut model::Memory
) -> u8  {
    let mut actual_address = address;

    //-------------- RAM --------------
    if actual_address < 0x800 { return memory.ram[actual_address as usize] }

    //NES instructions could still try to address in RAM up to 1FFF, so we apply RAM MIRRORING
    //to read only the 11 LSB (I have no idea why 1FFF is "max" value for RAM reading in this scenario)
    if actual_address >= 0x800 && actual_address <= 0x1FFF {
        actual_address &= 0x07FF;     //bitwise operation saving only 11 LSB
        return memory.ram[actual_address as usize]
    }

    //-------------- ROM --------------
    if actual_address >= 0x8000 {     //Instruction is asking for address >= 0x8000, we must be in ROM space
        actual_address &= 0xFFF;      //Removing 12 LSB to start from 0 while reading from ROM
        return memory.rom[actual_address as usize]
    }

    1
}

/// Write a value at the specific address in RAM
pub fn write(
    value: u8,
    address: u16,
    ram: &mut [u8; 0x800],
) {
    let mut actual_address = address;

    //Same as read, if the address exceeds NES CPU RAM of 2048 KB, we only use its 11 LSB
    if actual_address >= 0x800 {
        actual_address &= 0x07FF;     //bitwise operation saving only 11 LSB
        ram[actual_address as usize] = value;
    } else {
        ram[actual_address as usize] = value;
    }
}