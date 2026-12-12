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
