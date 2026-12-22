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

impl core::fmt::Debug for Scr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "NET={}, AW={}, FW={}, EA={}, FIQ={}, IRQ={}, NS={}",
            self.net() as u8,
            self.aw() as u8,
            self.fw() as u8,
            self.ea() as u8,
            self.fiq() as u8,
            self.irq() as u8,
            self.ns() as u8
        )
    }
}
