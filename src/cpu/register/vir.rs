use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Vir {
    #[bit(8, rw)]
    va: bool,
    #[bit(7, rw)]
    vi: bool,
    #[bit(6, rw)]
    vf: bool,
}

impl SysReg for Vir {
    const CP: u32 = 15;
    const CRN: u32 = 12;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 1;
}

impl SysRegRead for Vir {}

impl SysRegWrite for Vir {}

impl Vir {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}
