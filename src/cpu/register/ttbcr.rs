use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use arbitrary_int::u3;
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Ttbcr {
    #[bit(5, rw)]
    pd1: bool,
    #[bit(4, rw)]
    pd0: bool,
    #[bits(0..=2, rw)]
    n: u3,
}

impl SysReg for Ttbcr {
    const CP: u32 = 15;
    const CRN: u32 = 2;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 2;
}

impl SysRegRead for Ttbcr {}

impl SysRegWrite for Ttbcr {}

impl Ttbcr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}
