use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::bitfield;

#[bitfield(u32, default = 0)]
pub struct Scr {
    #[bit(6, rw)]
    net: bool,
    #[bit(5, rw)]
    aw: bool,
    #[bit(4, rw)]
    fw: bool,
    #[bit(3, rw)]
    ea: bool,
    #[bit(2, rw)]
    fiq: bool,
    #[bit(1, rw)]
    irq: bool,
    #[bit(0, rw)]
    ns: bool,
}

impl SysReg for Scr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 0;
}

impl SysRegRead for Scr {}

impl SysRegWrite for Scr {}

impl Scr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }

    pub unsafe fn modify<F>(f: F)
    where
        F: FnOnce(Self) -> Self,
    {
        unsafe {
            Self::write(f(Self::read()));
        }
    }

    pub unsafe fn write_ns(fg: bool) {
        aarch32_cpu::asm::dsb();
        aarch32_cpu::asm::isb();
        unsafe {
            Self::modify(|reg| reg.with_ns(fg));
        }
        aarch32_cpu::asm::isb();
    }
}
