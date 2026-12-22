use crate::cpu::register::Adfsr;
use crate::cpu::register::Aifsr;
use crate::cpu::register::Contextidr;
use crate::cpu::register::Csselr;
use crate::cpu::register::Dacr;
use crate::cpu::register::Dfar;
use crate::cpu::register::Dfsr;
use crate::cpu::register::Fcseidr;
use crate::cpu::register::Ifar;
use crate::cpu::register::Ifsr;
use crate::cpu::register::Nmrr;
use crate::cpu::register::Par;
use crate::cpu::register::Prrr;
use crate::cpu::register::Sctlr;
use crate::cpu::register::Tpidrprw;
use crate::cpu::register::Tpidruro;
use crate::cpu::register::Tpidrurw;
use crate::cpu::register::Ttbcr;
use crate::cpu::register::Ttbr0;
use crate::cpu::register::Ttbr1;
use crate::cpu::register::Vbar;
use crate::cpu::register::{Spsr, SpsrM};
use crate::println;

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

    pub fn dump(&self) {
        println!("#### Registers ####");
        self.core.dump();
        println!("");
        self.banked.dump();
        println!("\n#### System Registers ####");
        self.system.dump();
    }
}

#[repr(C)]
pub struct NsCoreRegisters {
    pub regs: [u32; 13],
    pub usr_sp: u32,
    pub usr_lr: u32,
    pub pc: u32,
    pub spsr: Spsr,
}

impl NsCoreRegisters {
    const INIT_SPSR: Spsr = Spsr::new_with_raw_value(SpsrM::Svc as u32)
        .with_i(true)
        .with_f(true);

    pub const fn new() -> Self {
        Self {
            regs: [0; 13],
            usr_sp: 0,
            usr_lr: 0,
            pc: 0,
            spsr: Self::INIT_SPSR,
        }
    }

    pub fn dump(&self) {
        println!("   SPSR: 0x{:08X}", self.spsr.raw_value());
        println!("     PC: 0x{:08X}", self.pc);
        println!("     R0: 0x{:08X}", self.regs[0]);
        println!("     R1: 0x{:08X}", self.regs[1]);
        println!("     R2: 0x{:08X}", self.regs[2]);
        println!("     R3: 0x{:08X}", self.regs[3],);
        println!("     R4: 0x{:08X}", self.regs[4]);
        println!("     R5: 0x{:08X}", self.regs[5]);
        println!("     R6: 0x{:08X}", self.regs[6]);
        println!("     R7: 0x{:08X}", self.regs[7]);
        println!("     R8: 0x{:08X}", self.regs[8]);
        println!("     R9: 0x{:08X}", self.regs[9]);
        println!("R10(SL): 0x{:08X}", self.regs[10]);
        println!("R11(FP): 0x{:08X}", self.regs[11]);
        println!("R12(IP): 0x{:08X}", self.regs[12]);
        println!("USR  SP: 0x{:08X}  LR: 0x{:08X}", self.usr_sp, self.usr_lr);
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

    pub fn dump(&self) {
        println!("FIQ  R8: 0x{:08X}", self.fiq_regs[0]);
        println!("     R9: 0x{:08X}", self.fiq_regs[1]);
        println!("    R10: 0x{:08X}", self.fiq_regs[2]);
        println!("    R11: 0x{:08X}", self.fiq_regs[3]);
        println!("    R12: 0x{:08X}", self.fiq_regs[4]);
        println!(
            "     SP: 0x{:08X}  LR: 0x{:08X}  SPSR: 0x{:08X}",
            self.fiq_sp, self.fiq_lr, self.fiq_spsr
        );
        println!(
            "IRQ  SP: 0x{:08X}  LR: 0x{:08X}  SPSR: 0x{:08X}",
            self.irq_sp, self.irq_lr, self.irq_spsr
        );
        println!(
            "SVC  SP: 0x{:08X}  LR: 0x{:08X}  SPSR: 0x{:08X}",
            self.svc_sp, self.svc_lr, self.svc_spsr
        );
        println!(
            "ABT  SP: 0x{:08X}  LR: 0x{:08X}  SPSR: 0x{:08X}",
            self.abt_sp, self.abt_lr, self.abt_spsr
        );
        println!(
            "UND  SP: 0x{:08X}  LR: 0x{:08X}  SPSR: 0x{:08X}",
            self.und_sp, self.und_lr, self.und_spsr
        );
    }
}

#[repr(C)]
pub struct NsSystemRegisters {
    pub csselr: Csselr,
    pub sctlr: Sctlr,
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
            sctlr: Sctlr::DEFAULT.with_nmfi(true).with_i(true).with_z(true),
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
        unsafe {
            crate::cpu::with_non_secure(|| -> Self {
                Self {
                    csselr: Csselr::read(),
                    sctlr: Sctlr::read(),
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
                }
            })
        }
    }

    pub unsafe fn write(&self) {
        unsafe {
            crate::cpu::with_non_secure(|| {
                Csselr::write(self.csselr);
                Sctlr::write(self.sctlr);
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
            })
        }
    }

    pub fn dump(&self) {
        println!(
            "    CSSELR: 0x{:08X}  {:?}",
            self.csselr.raw_value(),
            self.csselr
        );
        println!(
            "     SCTLR: 0x{:08X}  {:?}",
            self.sctlr.raw_value(),
            self.sctlr
        );
        println!("     TTBR0: 0x{:08X}", self.ttbr0.raw_value());
        println!("     TTBR1: 0x{:08X}", self.ttbr1.raw_value());
        println!("     TTBCR: 0x{:08X}", self.ttbcr.raw_value());
        println!("      DACR: 0x{:08X}", self.dacr.raw_value());
        println!(
            "      DFSR: 0x{:08X}  {:?}",
            self.dfsr.raw_value(),
            self.dfsr
        );
        println!("      IFSR: 0x{:08X}", self.ifsr.raw_value());
        println!("     ADFSR: 0x{:08X}", self.adfsr.0);
        println!("     AIFSR: 0x{:08X}", self.aifsr.0);
        println!("      DFAR: 0x{:08X}", self.dfar.0);
        println!("      IFAR: 0x{:08X}", self.ifar.0);
        println!("       PAR: 0x{:08X}", self.par.0);
        println!("      PRRR: 0x{:08X}", self.prrr.raw_value());
        println!("      NMRR: 0x{:08X}", self.nmrr.raw_value());
        println!("      VBAR: 0x{:08X}", self.vbar.0);
        println!("   FCSEIDR: 0x{:08X}", self.fcseidr.0);
        println!("CONTEXTIDR: 0x{:08X}", self.contextidr.0);
        println!("  TPIDRURW: 0x{:08X}", self.tpidrurw.0);
        println!("  TPIDRURO: 0x{:08X}", self.tpidruro.0);
        println!("  TPIDRPRW: 0x{:08X}", self.tpidrprw.0);
    }
}
