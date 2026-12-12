use crate::tz::ATTR_NS_RAM;
use crate::tz::Security2Sdio0;
use crate::tz::Security3Sdio1;
use crate::tz::Security4Qspi;
use crate::tz::Security6ApbSlaves;
use crate::tz::Security7Smc;
use crate::tz::TzDdrRam;
use crate::tz::TzDmaIrqNs;
use crate::tz::TzDmaNs;
use crate::tz::TzDmaPeriphNs;
use crate::tz::TzFpgaAfi;
use crate::tz::TzFpgaM;
use crate::tz::TzGem;
use crate::tz::TzOcm;
use crate::tz::TzOcmRam0;
use crate::tz::TzOcmRam1;
use crate::tz::TzSdio;
use crate::tz::TzUsb;
use crate::tz::remap;
use crate::tz::slcr;

pub fn init() {
    crate::println!("Start");
    init_ns_world();
    crate::println!("Done");
}

fn init_ns_world() {
    slcr::unlock(|| {
        init_tz_configuration_registers();
    });
    setup_ns_region();
}

fn init_tz_configuration_registers() {
    let d = Security2Sdio0::new_with_all_non_secure();
    d.write();

    let d = Security3Sdio1::new_with_all_non_secure();
    d.write();

    let d = Security4Qspi::new_with_all_non_secure();
    d.write();

    let d = Security6ApbSlaves::new_with_all_non_secure();
    d.write();

    let d = Security7Smc::new_with_all_non_secure();
    d.write();

    let d = TzOcmRam0::new_with_all_non_secure();
    d.write();

    let d = TzOcmRam1::new_with_all_non_secure();
    d.write();

    let d = TzOcm::new_with_all_non_secure();
    d.write();

    let d = TzDdrRam::new_with_all_non_secure();
    d.write();

    let d = TzDmaNs::new_with_all_non_secure();
    d.write();

    let d = TzDmaIrqNs::new_with_all_non_secure();
    d.write();

    let d = TzDmaPeriphNs::new_with_all_non_secure();
    d.write();

    let d = TzGem::new_with_all_non_secure();
    d.write();

    let d = TzSdio::new_with_all_non_secure();
    d.write();

    let d = TzUsb::new_with_all_non_secure();
    d.write();

    let d = TzFpgaM::new_with_all_non_secure();
    d.write();

    let d = TzFpgaAfi::new_with_all_non_secure();
    d.write();
}

fn setup_ns_region() {
    const ADDR: usize = 0x0000_0000;
    const SIZE: usize = (1024 - 64) * 1024 * 1024;
    crate::cache::d_clean_all();
    if let Err(e) = remap(ADDR, ADDR, SIZE, &ATTR_NS_RAM) {
        panic!("{:?}", e);
    }
}
