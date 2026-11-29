pub mod exception;
pub mod register;
pub mod slcr;

use crate::cpu::register::Scr;

pub use register::{
    DmacRstCtrl, PortSecurityState, Security2Sdio0, Security3Sdio1, Security4Qspi,
    Security6ApbSlaves, Security7Smc, SecurityApb, SecurityFsswS0, SecurityFsswS1, SecurityState,
    TzDdrRam, TzDmaIrqNs, TzDmaNs, TzDmaPeriphNs, TzFpgaAfi, TzFpgaM, TzGem, TzOcm, TzOcmRam0,
    TzOcmRam1, TzSdio, TzUsb,
};

pub fn init() {}

pub fn set_scr_ns(ns: bool) {
    Scr::modify(|reg| reg.with_ns(ns));
    aarch32_cpu::asm::isb();
}

pub fn init_ns_world() {
    set_scr_ns(true);

    setup_ns_region();
}

fn setup_ns_region() {}
