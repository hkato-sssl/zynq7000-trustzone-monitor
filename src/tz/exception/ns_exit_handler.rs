use crate::tz::exception::NsExitCause;
use aarch32_cpu::register::cpsr::ProcessorMode;

macro_rules! asm_ns_exit_handler {
    ($name:ident, $adjust:expr, $cause:expr) => {
        macro_rules! entry_name {
            () => {
                concat!("_asm_ns_exit_", stringify!($name))
            }
        }

        core::arch::global_asm!(
            ".arm",
            concat!(".pushsection .text.", entry_name!(), ", \"ax\""),
            concat!(".type ", entry_name!(), ", %function"),
            concat!(".global ", entry_name!()),
            concat!(entry_name!(), ":"),
            r#"
                // Save the Non-secure world general-purpose registers.

                sub     lr, lr, #{adjust}
                srsfd   sp!, #{mon_mode}
                ldr     lr, [sp, #8]
                stmia   lr!, {{r0-r12}}
                pop     {{r0, r1}}
                stmia   lr, {{r0, r1}}

                // Return to the caller launch_ns_world() or resume_ns_world().

                pop     {{r0, r4-r11, lr}}
                mov     r0, #{ns_exit_cause}
                bx      lr
            "#,
            concat!(".size ", entry_name!(), ", . - ", entry_name!(), "\n"),
            ".popsection\n",
            adjust = const $adjust as u8,
            mon_mode = const ProcessorMode::Mon as u8,
            ns_exit_cause = const $cause as u8,
        );
    }
}

asm_ns_exit_handler!(smc_handler, 4, NsExitCause::Smc);
asm_ns_exit_handler!(prefetch_abort_handler, 4, NsExitCause::PrefetchAbort);
asm_ns_exit_handler!(data_abort_handler, 8, NsExitCause::DataAbort);
asm_ns_exit_handler!(irq_handler, 4, NsExitCause::Irq);
asm_ns_exit_handler!(fiq_handler, 4, NsExitCause::Fiq);
