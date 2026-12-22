macro_rules! impl_test_load_api {
    ($name:ident) => {
        paste::paste! {
            unsafe extern "C" {
                static [<$name _start>]: u8;
                static [<$name _end>]: u8;
            }

            const TEST_CODE_START: *const u8 = core::ptr::addr_of!([<$name _start>]);
            const TEST_CODE_END: *const u8 = core::ptr::addr_of!([<$name _end>]);

            pub fn load(addr: usize) {
                unsafe {
                    let size = TEST_CODE_END.offset_from(TEST_CODE_START) as usize;
                    core::ptr::copy_nonoverlapping(TEST_CODE_START, addr as *mut u8, size);
                }
                aarch32_cpu::asm::dsb();
                crate::cache::d_clean_and_invalidate_all();
            }
        }
    };
}

pub mod test_01_smc;

pub use test_01_smc as test_01;
