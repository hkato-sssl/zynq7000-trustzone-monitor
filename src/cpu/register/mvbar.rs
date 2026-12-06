use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};

#[derive(Debug, Copy, Clone)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Mvbar(usize);

impl SysReg for Mvbar {
    const CP: u32 = 15;
    const CRN: u32 = 12;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 1;
}

impl SysRegRead for Mvbar {}

impl SysRegWrite for Mvbar {}

impl Mvbar {
    pub fn new(v: usize) -> Self {
        Self(v)
    }

    pub fn read() -> Self {
        Self(<Self as SysRegRead>::read_raw() as usize)
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.0 as u32);
        }
    }
}
