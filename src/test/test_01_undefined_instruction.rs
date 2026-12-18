core::arch::global_asm!(
    r#"
        .global _test_start_undefined_instruction
        .global _test_end_undefined_instruction
        .pushsection .text.test, "ax"
        .balign 4
        .arm
    _test_start_undefined_instruction:
        ldr     r0, =0xDEADBEEF
        ldr     r1, [r0]
        .ltorg
    _test_end_undefined_instruction:
        .popsection
    "#,
);
