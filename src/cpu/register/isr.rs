use aarch32_cpu::register::{SysReg, SysRegRead};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Isr {
    #[bit(8, r)]
    a: bool,
    #[bit(7, r)]
    i: bool,
    #[bit(6, r)]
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

impl core::fmt::Debug for Isr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "A={}, I={}, F={}",
            self.a() as u8,
            self.i() as u8,
            self.f() as u8
        )
    }
}
