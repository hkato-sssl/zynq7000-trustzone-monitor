pub mod mon_handlers;
pub mod mon_unexpected_exception_handler;
pub mod mon_vector;

use crate::println;

#[repr(C)]
pub struct MonInfo {
    pub reg: [u32; 13],
    pub usr_sp: u32,
    pub usr_lr: u32,
    pub svc_sp: u32,
    pub svc_lr: u32,
    pub abt_sp: u32,
    pub abt_lr: u32,
    pub und_sp: u32,
    pub und_lr: u32,
    pub irq_sp: u32,
    pub irq_lr: u32,
    pub fiq_reg: [u32; 5],
    pub fiq_sp: u32,
    pub fiq_lr: u32,
    pub pc: u32,
    pub spsr: u32,
}

#[repr(C)]
pub struct SmcInfo {
    pub reg: [u32; 13],
    pub usr_sp: u32,
    pub usr_lr: u32,
    pub svc_sp: u32,
    pub svc_lr: u32,
    pub pc: u32,
    pub spsr: u32,
}

impl MonInfo {
    pub fn dump(&self) {
        println!("     PC: 0x{:08X}", self.pc);
        println!("   SPSR: 0x{:08X}", self.spsr);
        println!("     R0: 0x{:08X}", self.reg[0]);
        println!("     R1: 0x{:08X}", self.reg[1]);
        println!("     R2: 0x{:08X}", self.reg[2]);
        println!("     R3: 0x{:08X}", self.reg[3],);
        println!("     R4: 0x{:08X}", self.reg[4]);
        println!("     R5: 0x{:08X}", self.reg[5]);
        println!("     R6: 0x{:08X}", self.reg[6]);
        println!("     R7: 0x{:08X}", self.reg[7]);
        println!("     R8: 0x{:08X}", self.reg[8]);
        println!("     R9: 0x{:08X}", self.reg[9]);
        println!("R10(SL): 0x{:08X}", self.reg[10]);
        println!("R11(FP): 0x{:08X}", self.reg[11]);
        println!("R12(IP): 0x{:08X}", self.reg[12]);
        println!("USR  SP: 0x{:08X}  LR: 0x{:08X}", self.usr_sp, self.usr_lr);
        println!("SVC  SP: 0x{:08X}  LR: 0x{:08X}", self.svc_sp, self.svc_lr);
        println!("ABT  SP: 0x{:08X}  LR: 0x{:08X}", self.abt_sp, self.abt_lr);
        println!("UND  SP: 0x{:08X}  LR: 0x{:08X}", self.und_sp, self.und_lr);
        println!("IRQ  SP: 0x{:08X}  LR: 0x{:08X}", self.irq_sp, self.irq_lr);
        println!("FIQ  SP: 0x{:08X}  LR: 0x{:08X}", self.fiq_sp, self.fiq_lr);
        println!("     R8: 0x{:08X}", self.fiq_reg[0]);
        println!("     R9: 0x{:08X}", self.fiq_reg[1]);
        println!("    R10: 0x{:08X}", self.fiq_reg[2]);
        println!("    R11: 0x{:08X}", self.fiq_reg[3]);
        println!("    R12: 0x{:08X}", self.fiq_reg[4]);
    }
}
