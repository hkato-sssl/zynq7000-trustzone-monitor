use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Nsacr {
    #[bit(19, rw)]
    rfr: bool,
    #[bit(15, rw)]
    nsasedis: bool,
    #[bit(14, rw)]
    nsd32dis: bool,
    #[bit(0, rw, stride = 1)]
    cp: [bool; 14],
}

impl SysReg for Nsacr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 2;
}

impl SysRegRead for Nsacr {}

impl SysRegWrite for Nsacr {}

impl Nsacr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}
