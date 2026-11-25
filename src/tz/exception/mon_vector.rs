core::arch::global_asm!(
    r#"
        .cpu cortex-a9
        .pushsection .vector_table, "ax"
        .arm
        .global _mon_vector_table
        .type _mon_vector_table, %function
        .balign 32
    _mon_vector_table:
        ldr     pc, =_asm_mon_unexpected_exception_handler
        ldr     pc, =_asm_mon_unexpected_exception_handler
        ldr     pc, =_asm_smc_handler
        ldr     pc, =_asm_mon_prefetch_abort_handler
        ldr     pc, =_asm_mon_data_abort_handler
        ldr     pc, =_asm_mon_unexpected_exception_handler
        ldr     pc, =_asm_mon_irq_handler
        ldr     pc, =_asm_mon_fiq_handler
        .size _mon_vector_table, . - _mon_vector_table
        .popsection
    "#
);
