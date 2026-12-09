use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0x00C50078)]
pub struct Sctlr {
    #[bit(30, rw)]
    te: bool,
    #[bit(29, rw)]
    afe: bool,
    #[bit(28, rw)]
    tre: bool,
    #[bit(27, rw)]
    nmfi: bool,
    #[bit(25, rw)]
    ee: bool,
    #[bit(24, rw)]
    ve: bool,
    #[bit(22, r)]
    u: bool,
    #[bit(21, rw)]
    fi: bool,
    #[bit(17, rw)]
    ha: bool,
    #[bit(14, rw)]
    rr: bool,
    #[bit(13, rw)]
    v: bool,
    #[bit(12, rw)]
    i: bool,
    #[bit(11, rw)]
    z: bool,
    #[bit(10, rw)]
    sw: bool,
    #[bit(7, r)]
    b: bool,
    #[bit(2, rw)]
    c: bool,
    #[bit(1, rw)]
    a: bool,
    #[bit(0, rw)]
    m: bool,
}

impl SysReg for Sctlr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 0;
}

impl SysRegRead for Sctlr {}

impl SysRegWrite for Sctlr {}

impl Sctlr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Sctlr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "TE={}, AFE={}, TRE={}, NMFI={}, EE={}, VE={}, U={}, FI={}, HA={}, RR={}, V={}, I={}, Z={}, SW={}, B={}, C={}, A={}, M={}",
            self.te() as u8,
            self.afe() as u8,
            self.tre() as u8,
            self.nmfi() as u8,
            self.ee() as u8,
            self.ve() as u8,
            self.u() as u8,
            self.fi() as u8,
            self.ha() as u8,
            self.rr() as u8,
            self.v() as u8,
            self.i() as u8,
            self.z() as u8,
            self.sw() as u8,
            self.b() as u8,
            self.c() as u8,
            self.a() as u8,
            self.m() as u8
        )
    }
}
