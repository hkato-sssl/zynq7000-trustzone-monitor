use aarch32_cpu::register::{SysReg, SysRegRead};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Isr {
    #[bit(8, rw)]
    a: bool,
    #[bit(7, rw)]
    i: bool,
    #[bit(6, rw)]
    f: bool,
}

impl SysReg for Isr {
    const CP: u32 = 15;
    const CRN: u32 = 12;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 0;
}

impl SysRegRead for Isr {}

impl Isr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }
}
