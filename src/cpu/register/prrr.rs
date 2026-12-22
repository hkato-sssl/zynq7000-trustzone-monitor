use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::{bitenum, bitfield};

#[derive(Debug)]
#[bitenum(u2, exhaustive = true)]
pub enum PrimaryTexMapping {
    StronglyOrdered = 0b00,
    Device = 0b01,
    NormalMemory = 0b10,
    Reserved = 0b11,
}

#[bitfield(u32, default = 0, debug)]
pub struct Prrr {
    #[bit(24, rw, stride = 1)]
    nos: [bool; 8],
    #[bit(18, rw, stride = 1)]
    ns: [bool; 2],
    #[bit(16, rw, stride = 1)]
    ds: [bool; 2],
    #[bits(0..=1, rw, stride = 2)]
    tr: [PrimaryTexMapping; 8],
}

impl SysReg for Prrr {
    const CP: u32 = 15;
    const CRN: u32 = 10;
    const OP1: u32 = 0;
    const CRM: u32 = 2;
    const OP2: u32 = 0;
}

impl SysRegRead for Prrr {}

impl SysRegWrite for Prrr {}

impl Prrr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}
