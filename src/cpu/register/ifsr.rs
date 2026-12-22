use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};
use bitbybit::{bitenum, bitfield};

#[derive(Debug)]
#[bitenum(u5, exhaustive = false)]
pub enum IfsrFs {
    TranslationTableWalkSynchronousExternalAbort1st = 0b01100,
    TranslationTableWalkSynchronousExternalAbort2nd = 0b01110,
    TranslationTableWalkSynchronousParityError1st = 0b11100,
    TranslationTableWalkSynchronousParityError2nd = 0b11110,
    TranslationFaultSection = 0b00101,
    TranslationFaultPage = 0b00111,
    AccessFlagFaultSection = 0b00011,
    AccessFlagFaultPage = 0b00110,
    DomainFaultSection = 0b01001,
    DomainFaultPage = 0b01011,
    PermissionFaultSection = 0b01101,
    PermissionFaultPage = 0b01111,
    DebugEvent = 0b00010,
    SynchronousExternalAbort = 0b01000,
    MemoryAccessSynchronousParityError = 0b11001,
}

#[bitfield(u32, default = 0)]
pub struct Ifsr {
    #[bit(12, rw)]
    ext: bool,
    #[bits([0..=3, 10], rw)]
    fs: Option<IfsrFs>,
}

impl SysReg for Ifsr {
    const CP: u32 = 15;
    const CRN: u32 = 5;
    const OP1: u32 = 0;
    const CRM: u32 = 0;
    const OP2: u32 = 1;
}

impl SysRegRead for Ifsr {}

impl SysRegWrite for Ifsr {}

impl Ifsr {
    pub fn read() -> Self {
        Self::new_with_raw_value(<Self as SysRegRead>::read_raw())
    }

    pub unsafe fn write(d: Self) {
        unsafe {
            <Self as SysRegWrite>::write_raw(d.raw_value());
        }
    }
}

impl core::fmt::Debug for Ifsr {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.fs() {
            Ok(fs) => write!(f, "ExT={}, FS={:?}", self.ext(), fs),
            Err(value) => write!(f, "ExT={}, FS=Unknown({:#07b})", self.ext(), value),
        }
    }
}
