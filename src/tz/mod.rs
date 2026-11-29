pub mod exception;
pub mod register;
pub mod slcr;

use crate::cpu::register::Scr;

pub use register::DmacRstCtrl;
pub use register::PortSecurityState;
pub use register::Security2Sdio0;
pub use register::Security3Sdio1;
pub use register::Security4Qspi;
pub use register::Security6ApbSlaves;
pub use register::Security7Smc;
pub use register::SecurityApb;
pub use register::SecurityFsswS0;
pub use register::SecurityFsswS1;
pub use register::SecurityState;
pub use register::TzDdrRam;
pub use register::TzDmaIrqNs;
pub use register::TzDmaNs;
pub use register::TzDmaPeriphNs;
pub use register::TzFpgaAfi;
pub use register::TzFpgaM;
pub use register::TzGem;
pub use register::TzOcm;
pub use register::TzOcmRam0;
pub use register::TzOcmRam1;
pub use register::TzSdio;
pub use register::TzUsb;

pub fn init() {}

pub fn set_scr_ns(ns: bool) {
    aarch32_cpu::asm::dsb();
    Scr::modify(|reg| reg.with_ns(ns));
    aarch32_cpu::asm::isb();
}

pub fn init_ns_world() {
    set_scr_ns(true);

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

    let d = SecurityApb::new_with_all_non_secure();
    d.write();
}

fn setup_ns_region() {}
