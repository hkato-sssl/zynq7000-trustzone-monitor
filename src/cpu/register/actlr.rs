use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Actlr {
    #[bit(9, rw)]
    parity: bool,
    #[bit(8, rw)]
    alloc_one_way: bool,
    #[bit(7, rw)]
    excl: bool,
    #[bit(6, rw)]
    smp: bool,
    #[bit(3, rw)]
    write_zeros: bool,
    #[bit(2, rw)]
    l1_prefetch: bool,
    #[bit(1, rw)]
    l2_prefetch: bool,
    #[bit(0, rw)]
    fw: bool,
}

impl SysReg for Actlr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 1;
}

impl SysRegRead for Actlr {}

impl SysRegWrite for Actlr {}

impl Actlr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Actlr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "Parity={}, Alloc_one_way={}, EXCL={}, SMP={}, Write_zeros={}, L1_Prefetch={}, L2_Prefetch={}, FW={}",
            self.parity() as u8,
            self.alloc_one_way() as u8,
            self.excl() as u8,
            self.smp() as u8,
            self.write_zeros() as u8,
            self.l1_prefetch() as u8,
            self.l2_prefetch() as u8,
            self.fw() as u8
        )
    }
}
