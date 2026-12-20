use crate::mmu::ATTR_NS_RAM;
use crate::tz::device::Security2Sdio0;
use crate::tz::device::Security3Sdio1;
use crate::tz::device::Security4Qspi;
use crate::tz::device::Security6ApbSlaves;
use crate::tz::device::Security7Smc;
use crate::tz::device::TzDdrRam;
use crate::tz::device::TzDmaIrqNs;
use crate::tz::device::TzDmaNs;
use crate::tz::device::TzDmaPeriphNs;
use crate::tz::device::TzFpgaAfi;
use crate::tz::device::TzFpgaM;
use crate::tz::device::TzGem;
use crate::tz::device::TzOcm;
use crate::tz::device::TzOcmRam0;
use crate::tz::device::TzOcmRam1;
use crate::tz::device::TzSdio;
use crate::tz::device::TzUsb;
use crate::tz::slcr;

pub fn init() {
    slcr::unlock(|| {
        init_tz_configuration_registers();
    });
    setup_ns_region();
}

fn init_tz_configuration_registers() {
    unsafe {
        let d = Security2Sdio0::new_all_non_secure();
        d.write();

        let d = Security3Sdio1::new_all_non_secure();
        d.write();

        let d = Security4Qspi::new_all_non_secure();
        d.write();

        let d = Security6ApbSlaves::new_all_non_secure();
        d.write();

        let d = Security7Smc::new_all_non_secure();
        d.write();

        let d = TzOcmRam0::new_all_non_secure();
        d.write();

        let d = TzOcmRam1::new_all_non_secure();
        d.write();

        let d = TzOcm::new_all_non_secure();
        d.write();

        let d = TzDmaNs::new_all_non_secure();
        d.write();

        let d = TzDmaIrqNs::new_all_non_secure();
        d.write();

        let d = TzDmaPeriphNs::new_all_non_secure();
        d.write();

        let d = TzGem::new_all_non_secure();
        d.write();

        let d = TzSdio::new_all_non_secure();
        d.write();

        let d = TzUsb::new_all_non_secure();
        d.write();

        let d = TzFpgaM::new_all_non_secure();
        d.write();

        let d = TzFpgaAfi::new_all_non_secure();
        d.write();
    }
}

fn setup_ns_region() {
    crate::cache::d_clean_all();

    const ADDR: usize = 0x0000_0000;
    const SIZE: usize = (1024 - 64) * 1024 * 1024;
    if let Err(e) = crate::mmu::remap(ADDR, ADDR, SIZE, &ATTR_NS_RAM) {
        panic!("{:?}", e);
    }

    let d = TzDdrRam::new_with_raw_value(0x0000_7FFF);
    slcr::unlock(|| unsafe {
        d.write();
    });
}
