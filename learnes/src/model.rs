pub struct CpuRegisters {
    pub pc: u16,
    pub a: u8,
    pub x: u8,
    pub y: u8,
}

pub struct Memory {
    pub ram: [u8; 0x800],
    pub rom: [u8; 0x8000]
}