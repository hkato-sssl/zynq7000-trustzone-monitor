core::arch::global_asm!(
    r#"
        .global _test_start_smc
        .global _test_end_smc
        .pushsection .text.test, "ax"
        .balign 4
        .arm
        .arch_extension sec
    _test_start_smc:
        smc     #0
        b       _test_start_smc
        .ltorg
    _test_end_smc:
        .popsection
    "#,
);
