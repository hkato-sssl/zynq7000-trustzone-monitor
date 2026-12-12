use crate::exception::ExcInfo;

#[unsafe(no_mangle)]
extern "C" fn mon_exc_unused_handler(exc: &mut ExcInfo) -> ! {
    exc.dump();
    loop {}
}
