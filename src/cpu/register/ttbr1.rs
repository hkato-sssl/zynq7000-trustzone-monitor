use crate::cpu::register::CachePolicy;
use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use arbitrary_int::u18;
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Ttbr1 {
    #[bits(14..=31, rw)]
    addr: u18,
    #[bit(6, rw)]
    irgn0: bool,
    #[bit(5, rw)]
    nos: bool,
    #[bits(3..=4, rw)]
    rgn: CachePolicy,
    #[bit(1, rw)]
    s: bool,
    #[bit(0, rw)]
    irgn1: bool,
}

impl SysReg for Ttbr1 {
    const CP: u32 = 15;
    const CRN: u32 = 2;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 1;
}

impl SysRegRead for Ttbr1 {}

impl SysRegWrite for Ttbr1 {}

impl Ttbr1 {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }

    pub fn get_address(&self) -> usize {
        (self.raw_value() & 0xFFFF_C000) as usize
    }

    pub fn set_address(&mut self, addr: usize) {
        let addr = u18::from_u32((addr >> 14) as u32);
        self.set_addr(addr);
    }

    pub fn with_address(&self, addr: usize) -> Self {
        let addr = u18::from_u32((addr >> 14) as u32);
        self.with_addr(addr)
    }

    pub fn with_irgn(&self, d: CachePolicy) -> Self {
        let b1 = (d as u8 & 0b10) != 0;
        let b0 = (d as u8 & 0b01) != 0;
        self.with_irgn1(b1).with_irgn0(b0)
    }

    pub fn set_irgn(&mut self, d: CachePolicy) {
        let b1 = (d as u8 & 0b10) != 0;
        let b0 = (d as u8 & 0b01) != 0;
        self.set_irgn1(b1);
        self.set_irgn0(b0);
    }
}
