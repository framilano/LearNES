/**
Read function, used for reading from RAM and ROM
**/
pub fn read(
    address: u16,
    ram: &[u8; 0x800],
    rom: &[u8; 0x8000]
) -> u8  {
    let mut actual_address = address;

    //-------------- RAM --------------
    if actual_address < 0x800 { return ram[actual_address as usize] }

    //NES instructions could still try to address in RAM up to 1FFF, so we apply RAM MIRRORING
    //to read only the 11 LSB (I have no idea why 1FFF is "max" value for RAM reading in this scenario and why only 11 bits actually count)
    if actual_address >= 0x800 && actual_address <= 0x1FFF {
        actual_address &= 0x07FF;     //bitwise operation saving only 11 LSB
        return ram[actual_address as usize]
    }


    //-------------- ROM --------------
    if actual_address >= 0x8000 {     //Instruction is asking for address >= 0x8000, we must be in ROM space
        actual_address &= 0xFFF;      //Removing 12 LSB to start from 0 while reading from ROM
        return rom[actual_address as usize]
    }

    1
}