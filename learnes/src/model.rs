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

pub struct StatusFlags {
    pub flag_carry: bool,
    pub flag_zero: bool,
    pub flag_interrupt_disable: bool,
    pub flag_decimal: bool,
    pub flag_overflow: bool,
    pub flag_negative: bool
}