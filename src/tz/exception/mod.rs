mod mon_exc_handler;
mod mon_exc_unused_handler;
mod ns_exit_handler;

core::arch::global_asm!(
    r#"
        .pushsection .vector_table, "ax"
        .arm
        .global _mon_vector_table
        .type _mon_vector_table, %function
        .balign 32
    _mon_vector_table:
        nop
        nop
        ldr     pc, =_asm_ns_exit_smc_handler
        ldr     pc, =_asm_ns_exit_prefetch_abort_handler
        ldr     pc, =_asm_ns_exit_data_abort_handler
        nop
        ldr     pc, =_asm_ns_exit_irq_handler
        ldr     pc, =_asm_ns_exit_fiq_handler
        .size _mon_vector_table, . - _mon_vector_table
        .popsection
    "#
);

#[derive(Debug)]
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
