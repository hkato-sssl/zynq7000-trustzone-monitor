use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::{bitenum, bitfield};

#[derive(Debug)]
#[bitenum(u2, exhaustive = true)]
pub enum AccessRight {
    AccessDenined = 0b00,
    PriviledgedAccessOnly = 0b01,
    Reserved = 0b10,
    FullAccess = 0b11,
}

#[bitfield(u32, default = 0)]
pub struct Cpacr {
    #[bit(31, rw)]
    asedis: bool,
    #[bit(30, rw)]
    d32dis: bool,
    #[bits(0..=1, rw, stride = 2)]
    cp: [AccessRight; 14],
}

impl SysReg for Cpacr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 2;
}

impl SysRegRead for Cpacr {}

impl SysRegWrite for Cpacr {}

impl Cpacr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Cpacr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ASEDIS={}, D32DIS={}, CP11={:?}, CP10={:?}",
            self.asedis() as u8,
            self.d32dis() as u8,
            self.cp(11),
            self.cp(10)
        )
    }
}
