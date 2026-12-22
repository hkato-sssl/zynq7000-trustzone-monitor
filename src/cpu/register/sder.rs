use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Sder {
    #[bit(1, rw)]
    suniden: bool,
    #[bit(0, rw)]
    suiden: bool,
}

impl SysReg for Sder {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 1;
}

impl SysRegRead for Sder {}

impl SysRegWrite for Sder {}

impl Sder {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Sder {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "SUNIDEN={}, SUIDEN={}",
            self.suniden() as u8,
            self.suiden() as u8
        )
    }
}
