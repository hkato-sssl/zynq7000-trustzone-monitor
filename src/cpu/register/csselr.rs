use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use arbitrary_int::u3;
use bitbybit::{bitenum, bitfield};

#[derive(Debug)]
#[bitenum(u1, exhaustive = true)]
pub enum CacheType {
    DataOrUnifiedCache = 0b0,
    InstructionCache = 0b1,
}

#[bitfield(u32, default = 0)]
pub struct Csselr {
    #[bits(1..=3, rw)]
    level: u3,
    #[bit(0, rw)]
    ind: CacheType,
}

impl SysReg for Csselr {
    const CP: u32 = 15;
    const CRN: u32 = 0;
    const OP1: u32 = 2;
    const CRM: u32 = 0;
    const OP2: u32 = 0;
}

impl SysRegRead for Csselr {}

impl SysRegWrite for Csselr {}

impl Csselr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Csselr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Level={}, InD={:?}", self.level(), self.ind())
    }
}
