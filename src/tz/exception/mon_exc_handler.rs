use crate::exception::ExcInfo;

#[unsafe(no_mangle)]
extern "C" fn mon_exc_handler(exc: &mut ExcInfo) {
    exc.dump();
    panic!();
}
