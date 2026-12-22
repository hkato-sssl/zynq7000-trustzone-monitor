mod abt_handler;
mod fiq_handler;
mod hvc_handler;
mod irq_handler;
mod svc_handler;
mod und_handler;

use crate::println;

#[derive(Debug)]
#[repr(u32)]
pub enum ExcCause {
    Unknown = 0,
    UndefinedInstruction = 1,
    Svc = 2,
    PrefetchAbort = 3,
    DataAbort = 4,
    Irq = 5,
    Fiq = 6,
}

impl From<u32> for ExcCause {
    fn from(d: u32) -> Self {
        match d {
            1 => ExcCause::UndefinedInstruction,
            2 => ExcCause::Svc,
            3 => ExcCause::PrefetchAbort,
            4 => ExcCause::DataAbort,
            5 => ExcCause::Irq,
            6 => ExcCause::Fiq,
            _ => ExcCause::Unknown,
        }
    }
}

#[repr(C)]
pub struct ExcInfo {
    pub regs: [u32; 13],
    pub usr_sp: u32,
    pub usr_lr: u32,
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
    pub mon_sp: u32,
    pub mon_lr: u32,
    pub mon_spsr: u32,
    pub abt_sp: u32,
    pub abt_lr: u32,
    pub abt_spsr: u32,
    pub und_sp: u32,
    pub und_lr: u32,
    pub und_spsr: u32,
    pub pc: u32,
    pub spsr: u32,
}

impl ExcInfo {
    pub fn dump(&self) {
        println!("   SPSR: 0x{:08X}", self.spsr);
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
