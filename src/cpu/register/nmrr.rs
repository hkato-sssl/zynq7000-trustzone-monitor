use crate::cpu::register::CachePolicy;
use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Nmrr {
    #[bits(16..=17, rw, stride = 2)]
    or: [CachePolicy; 8],
    #[bits(0..=1, rw, stride = 2)]
    ir: [CachePolicy; 8],
}

impl SysReg for Nmrr {
    const CP: u32 = 15;
    const CRN: u32 = 10;
    const OP1: u32 = 0;
    const CRM: u32 = 2;
    const OP2: u32 = 1;
}

impl SysRegRead for Nmrr {}

impl SysRegWrite for Nmrr {}

impl Nmrr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}
