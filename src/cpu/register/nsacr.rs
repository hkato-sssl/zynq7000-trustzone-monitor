use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Nsacr {
    #[bit(18, rw)]
    ns_smp: bool,
    #[bit(17, rw)]
    tl: bool,
    #[bit(16, rw)]
    ple: bool,
    #[bit(15, rw)]
    nsasedis: bool,
    #[bit(14, rw)]
    nsd32dis: bool,
    #[bit(11, rw)]
    cp11: bool,
    #[bit(10, rw)]
    cp10: bool,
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

impl core::fmt::Debug for Nsacr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "NS_SMP={}, TL={}, PLE={}, NSASEDIS={}, NSD32DIS={}, CP11={}, CP10={}",
            self.ns_smp() as u8,
            self.tl() as u8,
            self.ple() as u8,
            self.nsasedis() as u8,
            self.nsd32dis() as u8,
            self.cp11() as u8,
            self.cp10() as u8
        )
    }
}
