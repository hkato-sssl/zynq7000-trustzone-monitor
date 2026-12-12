mod asm;
pub mod exception;
pub mod init;
pub mod register;
pub mod slcr;

pub use init::init;
pub use register::DmacRstCtrl;
pub use register::PortSecurityState;
pub use register::Security2Sdio0;
pub use register::Security3Sdio1;
pub use register::Security4Qspi;
pub use register::Security6ApbSlaves;
pub use register::Security7Smc;
pub use register::SecurityApb;
pub use register::SecurityFsswS0;
pub use register::SecurityFsswS1;
pub use register::SecurityState;
pub use register::TzDdrRam;
pub use register::TzDmaIrqNs;
pub use register::TzDmaNs;
pub use register::TzDmaPeriphNs;
pub use register::TzFpgaAfi;
pub use register::TzFpgaM;
pub use register::TzGem;
pub use register::TzOcm;
pub use register::TzOcmRam0;
pub use register::TzOcmRam1;
pub use register::TzSdio;
pub use register::TzUsb;

use crate::cpu::register::Actlr;
use crate::cpu::register::Nmrr;
use crate::cpu::register::Prrr;
use crate::cpu::register::Scr;
use crate::cpu::register::Sctlr;
use crate::cpu::register::Ttbcr;
use crate::cpu::register::Ttbr0;
use crate::cpu::register::Ttbr1;
use crate::mmu::ATTR_NS_RAM;
use crate::mmu::remap;
use aarch32_cpu::register::Adfsr;
use aarch32_cpu::register::Aifsr;
use aarch32_cpu::register::Contextidr;
use aarch32_cpu::register::Csselr;
use aarch32_cpu::register::Dacr;
use aarch32_cpu::register::Dfar;
use aarch32_cpu::register::Dfsr;
use aarch32_cpu::register::Fcseidr;
use aarch32_cpu::register::Ifar;
use aarch32_cpu::register::Ifsr;
use aarch32_cpu::register::Par;
use aarch32_cpu::register::Tpidrprw;
use aarch32_cpu::register::Tpidruro;
use aarch32_cpu::register::Tpidrurw;
use aarch32_cpu::register::Vbar;

#[repr(C)]
pub struct NsRegisters {
    pub core: NsCoreRegisters,
    pub banked: NsBankedRegisters,
    pub system: NsSystemRegisters,
}

impl NsRegisters {
    pub const fn new() -> Self {
        Self {
            core: NsCoreRegisters::new(),
            banked: NsBankedRegisters::new(),
            system: NsSystemRegisters::new(),
        }
    }
}

#[repr(C)]
pub struct NsCoreRegisters {
    pub regs: [u32; 13],
    pub usr_sp: u32,
    pub usr_lr: u32,
    pub pc: u32,
    pub spsr: u32,
}

impl NsCoreRegisters {
    pub const fn new() -> Self {
        Self {
            regs: [0; 13],
            usr_sp: 0,
            usr_lr: 0,
            pc: 0,
            spsr: 0,
        }
    }
}

#[repr(C)]
pub struct NsBankedRegisters {
    pub fiq_regs: [u32; 5],
    pub fiq_sp: u32,
    pub fiq_lr: u32,
    pub fiq_spsr: u32,
    pub irq_sp: u32,
    pub irq_lr: u32,
    pub irq_spsr: u32,
    pub svc_sp: u32,
    pub svc_lr: u32,
    pub svc_spsr: u32,
    pub abt_sp: u32,
    pub abt_lr: u32,
    pub abt_spsr: u32,
    pub und_sp: u32,
    pub und_lr: u32,
    pub und_spsr: u32,
}

impl NsBankedRegisters {
    pub const fn new() -> Self {
        Self {
            fiq_regs: [0; 5],
            fiq_sp: 0,
            fiq_lr: 0,
            fiq_spsr: 0,
            irq_sp: 0,
            irq_lr: 0,
            irq_spsr: 0,
            svc_sp: 0,
            svc_lr: 0,
            svc_spsr: 0,
            abt_sp: 0,
            abt_lr: 0,
            abt_spsr: 0,
            und_sp: 0,
            und_lr: 0,
            und_spsr: 0,
        }
    }
}

#[repr(C)]
pub struct NsSystemRegisters {
    pub csselr: Csselr,
    pub sctlr: Sctlr,
    pub actlr: Actlr,
    pub ttbr0: Ttbr0,
    pub ttbr1: Ttbr1,
    pub ttbcr: Ttbcr,
    pub dacr: Dacr,
    pub dfsr: Dfsr,
    pub ifsr: Ifsr,
    pub adfsr: Adfsr,
    pub aifsr: Aifsr,
    pub dfar: Dfar,
    pub ifar: Ifar,
    pub par: Par,
    pub prrr: Prrr,
    pub nmrr: Nmrr,
    pub vbar: Vbar,
    pub fcseidr: Fcseidr,
    pub contextidr: Contextidr,
    pub tpidrurw: Tpidrurw,
    pub tpidruro: Tpidruro,
    pub tpidrprw: Tpidrprw,
}

impl NsSystemRegisters {
    pub const fn new() -> Self {
        Self {
            csselr: Csselr::new_with_raw_value(0),
            sctlr: Sctlr::new_with_raw_value(0),
            actlr: Actlr::new_with_raw_value(0),
            ttbr0: Ttbr0::new_with_raw_value(0),
            ttbr1: Ttbr1::new_with_raw_value(0),
            ttbcr: Ttbcr::new_with_raw_value(0),
            dacr: Dacr::new_with_raw_value(0),
            dfsr: Dfsr::new_with_raw_value(0),
            ifsr: Ifsr::new_with_raw_value(0),
            adfsr: Adfsr(0),
            aifsr: Aifsr(0),
            dfar: Dfar(0),
            ifar: Ifar(0),
            par: Par(0),
            prrr: Prrr::new_with_raw_value(0),
            nmrr: Nmrr::new_with_raw_value(0),
            vbar: Vbar(0),
            fcseidr: Fcseidr(0),
            contextidr: Contextidr(0),
            tpidrurw: Tpidrurw(0),
            tpidruro: Tpidruro(0),
            tpidrprw: Tpidrprw(0),
        }
    }

    pub fn read() -> Self {
        let d = Scr::read();
        if !d.ns() {
            unsafe {
                Scr::write_ns(true);
            }
        }

        let regs = Self {
            csselr: Csselr::read(),
            sctlr: Sctlr::read(),
            actlr: Actlr::read(),
            ttbr0: Ttbr0::read(),
            ttbr1: Ttbr1::read(),
            ttbcr: Ttbcr::read(),
            dacr: Dacr::read(),
            dfsr: Dfsr::read(),
            ifsr: Ifsr::read(),
            adfsr: Adfsr::read(),
            aifsr: Aifsr::read(),
            dfar: Dfar::read(),
            ifar: Ifar::read(),
            par: Par::read(),
            prrr: Prrr::read(),
            nmrr: Nmrr::read(),
            vbar: Vbar::read(),
            fcseidr: Fcseidr::read(),
            contextidr: Contextidr::read(),
            tpidrurw: Tpidrurw::read(),
            tpidruro: Tpidruro::read(),
            tpidrprw: Tpidrprw::read(),
        };

        if !d.ns() {
            unsafe {
                Scr::write_ns(false);
            }
        }

        regs
    }

    pub unsafe fn write(&self) {
        let d = Scr::read();
        if !d.ns() {
            unsafe {
                Scr::write_ns(true);
            }
        }

        unsafe {
            Csselr::write(self.csselr);
            Sctlr::write(self.sctlr);
            Actlr::write(self.actlr);
            Ttbr0::write(self.ttbr0);
            Ttbr1::write(self.ttbr1);
            Ttbcr::write(self.ttbcr);
            Dacr::write(self.dacr);
            Dfsr::write(self.dfsr);
            Ifsr::write(self.ifsr);
            Adfsr::write(self.adfsr);
            Aifsr::write(self.aifsr);
            Dfar::write(self.dfar);
            Ifar::write(self.ifar);
            Par::write(self.par);
            Prrr::write(self.prrr);
            Nmrr::write(self.nmrr);
            Vbar::write(self.vbar);
            Fcseidr::write(self.fcseidr);
            Contextidr::write(self.contextidr);
            Tpidrurw::write(self.tpidrurw);
            Tpidruro::write(self.tpidruro);
            Tpidrprw::write(self.tpidrprw);
        }

        if !d.ns() {
            unsafe {
                Scr::write_ns(false);
            }
        }
    }
}

#[repr(u32)]
pub enum NsExitCause {
    Unknown = 0,
    Smc = 1,
    PrefetchAbort = 2,
    DataAbort = 3,
    Irq = 4,
    Fiq = 5,
}

impl From<u32> for NsExitCause {
    fn from(d: u32) -> Self {
        match d {
            1 => NsExitCause::Smc,
            2 => NsExitCause::PrefetchAbort,
            3 => NsExitCause::DataAbort,
            4 => NsExitCause::Irq,
            5 => NsExitCause::Fiq,
            _ => NsExitCause::Unknown,
        }
    }
}

const INIT_NS_SYSTEM_REGISTERS: NsSystemRegisters = NsSystemRegisters {
    csselr: Csselr::new_with_raw_value(0),
    sctlr: Sctlr::DEFAULT.with_nmfi(true).with_i(true).with_z(true),
    actlr: Actlr::DEFAULT,
    ttbr0: Ttbr0::DEFAULT,
    ttbr1: Ttbr1::DEFAULT,
    ttbcr: Ttbcr::DEFAULT,
    dacr: Dacr::new_with_raw_value(0),
    dfsr: Dfsr::new_with_raw_value(0),
    ifsr: Ifsr::new_with_raw_value(0),
    adfsr: Adfsr(0),
    aifsr: Aifsr(0),
    dfar: Dfar(0),
    ifar: Ifar(0),
    par: Par(0),
    prrr: Prrr::DEFAULT,
    nmrr: Nmrr::DEFAULT,
    vbar: Vbar(0),
    fcseidr: Fcseidr(0),
    contextidr: Contextidr(0),
    tpidrurw: Tpidrurw(0),
    tpidruro: Tpidruro(0),
    tpidrprw: Tpidrprw(0),
};

pub const fn initial_ns_system_registers() -> NsSystemRegisters {
    INIT_NS_SYSTEM_REGISTERS
}

unsafe extern "C" {
    fn _asm_launch_ns_world(core: *mut NsCoreRegisters, banked: *const NsBankedRegisters) -> u32;
    fn _asm_resume_ns_world(core: *mut NsCoreRegisters) -> u32;
}

pub unsafe fn launch_ns_world(ctx: &mut NsRegisters) -> NsExitCause {
    unsafe {
        Scr::write_ns(true);
        ctx.system.write();
    }

    let core = core::ptr::from_mut(&mut ctx.core);
    let banked = core::ptr::from_ref(&ctx.banked);
    let cause = unsafe { _asm_launch_ns_world(core, banked) };

    NsExitCause::from(cause)
}

pub unsafe fn resume_ns_world(core: &mut NsCoreRegisters) -> NsExitCause {
    let core = core::ptr::from_mut(core);
    let cause = unsafe { _asm_resume_ns_world(core) };

    NsExitCause::from(cause)
}
