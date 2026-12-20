use bitbybit::{bitenum, bitfield};

const SECURITY2_SDIO0: usize = 0xE020_0008;
const SECURITY3_SDIO1: usize = 0xE020_000C;
const SECURITY4_QSPI: usize = 0xE020_0010;
const SECURITY6_APB_SLAVES: usize = 0xE020_0018;
const SECURITY7_SMC: usize = 0xE020_001C;
const DMAC_RST_CTRL: usize = 0xF800_020C;
const TZ_OCM_RAM0: usize = 0xF800_0400;
const TZ_OCM_RAM1: usize = 0xF800_0404;
const TZ_OCM: usize = 0xF800_0408;
const TZ_DDR_RAM: usize = 0xF800_0430;
const TZ_DMA_NS: usize = 0xF800_0440;
const TZ_DMA_IRQ_NS: usize = 0xF800_0444;
const TZ_DMA_PERIPH_NS: usize = 0xF800_0448;
const TZ_GEM: usize = 0xF800_0450;
const TZ_SDIO: usize = 0xF800_0454;
const TZ_USB: usize = 0xF800_0458;
const TZ_FPGA_M: usize = 0xF800_0484;
const TZ_FPGA_AFI: usize = 0xF800_0488;
const SECURITY_FSSW_S0: usize = 0xF890_001C;
const SECURITY_FSSW_S1: usize = 0xF890_0020;
const SECURITY_APB: usize = 0xF890_0028;

macro_rules! impl_register {
    ($type:ty, $reg:expr) => {
        impl $type {
            pub fn read() -> Self {
                let d = unsafe { core::ptr::read_volatile($reg as *mut u32) };
                aarch32_cpu::asm::dmb();
                Self::new_with_raw_value(d)
            }

            pub unsafe fn write(&self) {
                let d = self.raw_value();
                aarch32_cpu::asm::dmb();
                unsafe { core::ptr::write_volatile($reg as *mut u32, d) }
            }

            pub unsafe fn modify<F>(f: F)
            where
                F: FnOnce(Self) -> Self,
            {
                unsafe {
                    f(Self::read()).write();
                }
            }
        }
    };
}

macro_rules! impl_tz_register {
    ($type:ty, $reg:expr, $all_ns:expr) => {
        impl_register!($type, $reg);
        impl $type {
            pub const fn new_all_non_secure() -> Self {
                Self::new_with_raw_value($all_ns)
            }
        }
    };
}

#[bitenum(u1, exhaustive = true)]
pub enum SecurityState {
    Secure = 0,
    NonSecure = 1,
}

#[bitenum(u1, exhaustive = true)]
pub enum PortSecurityState {
    Both = 0,
    NonSecure = 1,
}

#[bitfield(u32, default = 0)]
pub struct Security2Sdio0 {
    #[bit(0, w)]
    state: SecurityState,
}
impl_tz_register!(Security2Sdio0, SECURITY2_SDIO0, 0x0000_0001);

#[bitfield(u32, default = 0)]
pub struct Security3Sdio1 {
    #[bit(0, w)]
    state: SecurityState,
}
impl_tz_register!(Security3Sdio1, SECURITY3_SDIO1, 0x0000_0001);

#[bitfield(u32, default = 0)]
pub struct Security4Qspi {
    #[bit(0, w)]
    state: SecurityState,
}
impl_tz_register!(Security4Qspi, SECURITY4_QSPI, 0x0000_0001);

#[bitfield(u32, default = 0)]
pub struct Security6ApbSlaves {
    #[bit(14, w)]
    usb1_s_apb: SecurityState,
    #[bit(13, w)]
    usb0_s_apb: SecurityState,
    #[bit(12, w)]
    gem1_s_apb: SecurityState,
    #[bit(11, w)]
    gem0_s_apb: SecurityState,
    #[bit(10, w)]
    smc_s_apb: SecurityState,
    #[bit(9, w)]
    spi1_s_apb: SecurityState,
    #[bit(8, w)]
    spi0_s_abp: SecurityState,
    #[bit(7, w)]
    ua1_s_apb: SecurityState,
    #[bit(6, w)]
    ua0_s_apb: SecurityState,
    #[bit(5, w)]
    i2c1_s_apb: SecurityState,
    #[bit(4, w)]
    i2c0_s_apb: SecurityState,
    #[bit(3, w)]
    gpio_s_apb: SecurityState,
    #[bit(2, w)]
    qspi_s_apb: SecurityState,
    #[bit(1, w)]
    can1_s_apb: SecurityState,
    #[bit(0, w)]
    can0_s_apb: SecurityState,
}
impl_tz_register!(Security6ApbSlaves, SECURITY6_APB_SLAVES, 0x0000_7FFF);

#[bitfield(u32, default = 0)]
pub struct Security7Smc {
    #[bit(0, w)]
    state: SecurityState,
}
impl_tz_register!(Security7Smc, SECURITY7_SMC, 0x0000_0001);

#[bitfield(u32, default = 0)]
pub struct DmacRstCtrl {
    #[bit(0, rw)]
    dmac_rst: bool,
}
impl_register!(DmacRstCtrl, DMAC_RST_CTRL);

#[bitfield(u32, default = 0)]
pub struct TzOcmRam0 {
    #[bit(0, rw, stride = 1)]
    regions: [SecurityState; 32],
}
impl_tz_register!(TzOcmRam0, TZ_OCM_RAM0, 0xFFFF_FFFF);

#[bitfield(u32, default = 0)]
pub struct TzOcmRam1 {
    #[bit(0, rw, stride = 1)]
    regions: [SecurityState; 32],
}
impl_tz_register!(TzOcmRam1, TZ_OCM_RAM1, 0xFFFF_FFFF);

#[bitfield(u32, default = 0)]
pub struct TzOcm {
    #[bit(0, rw, stride = 1)]
    regions: [SecurityState; 32],
}
impl_tz_register!(TzOcm, TZ_OCM, 0xFFFF_FFFF);

#[bitfield(u32, default = 0)]
pub struct TzDdrRam {
    #[bit(0, rw, stride = 1)]
    regions: [SecurityState; 32],
}
impl_tz_register!(TzDdrRam, TZ_DDR_RAM, 0xFFFF_FFFF);

#[bitfield(u32, default = 0)]
pub struct TzDmaNs {
    #[bit(0, rw)]
    dmac_ns: bool,
}
impl_tz_register!(TzDmaNs, TZ_DMA_NS, 0x0000_00001);

#[bitfield(u32, default = 0)]
pub struct TzDmaIrqNs {
    #[bit(0, rw, stride = 1)]
    dma_irq_ns: [bool; 16],
}
impl_tz_register!(TzDmaIrqNs, TZ_DMA_IRQ_NS, 0x0000_FFFF);

#[bitfield(u32, default = 0)]
pub struct TzDmaPeriphNs {
    #[bit(0, rw, stride = 1)]
    dmac_periph_ns: [bool; 4],
}
impl_tz_register!(TzDmaPeriphNs, TZ_DMA_PERIPH_NS, 0x0000_000F);

#[bitfield(u32, default = 0)]
pub struct TzGem {
    #[bit(1, rw)]
    e1: SecurityState,
    #[bit(0, rw)]
    e0: SecurityState,
}
impl_tz_register!(TzGem, TZ_GEM, 0x0000_0003);

#[bitfield(u32, default = 0)]
pub struct TzSdio {
    #[bit(1, rw)]
    s1: SecurityState,
    #[bit(0, rw)]
    s0: SecurityState,
}
impl_tz_register!(TzSdio, TZ_SDIO, 0x0000_0003);

#[bitfield(u32, default = 0)]
pub struct TzUsb {
    #[bit(1, rw)]
    u1: SecurityState,
    #[bit(0, rw)]
    u0: SecurityState,
}
impl_tz_register!(TzUsb, TZ_USB, 0x0000_0003);

#[bitfield(u32, default = 0)]
pub struct TzFpgaM {
    #[bit(1, rw)]
    m1: PortSecurityState,
    #[bit(0, rw)]
    m0: PortSecurityState,
}
impl_tz_register!(TzFpgaM, TZ_FPGA_M, 0x0000_0003);

#[bitfield(u32, default = 0)]
pub struct TzFpgaAfi {
    #[bit(3, rw)]
    p3: PortSecurityState,
    #[bit(2, rw)]
    p2: PortSecurityState,
    #[bit(1, rw)]
    p1: PortSecurityState,
    #[bit(0, rw)]
    p0: PortSecurityState,
}
impl_tz_register!(TzFpgaAfi, TZ_FPGA_AFI, 0x0000_000F);

#[bitfield(u32, default = 0)]
pub struct SecurityFsswS0 {
    #[bit(0, r)]
    fssw_s0: bool,
}
impl_register!(SecurityFsswS0, SECURITY_FSSW_S0);

#[bitfield(u32, default = 0)]
pub struct SecurityFsswS1 {
    #[bit(0, r)]
    fssw_s1: bool,
}
impl_register!(SecurityFsswS1, SECURITY_FSSW_S1);

#[bitfield(u32, default = 0)]
pub struct SecurityApb {
    #[bit(5, w)]
    ddrc_apb: SecurityState,
    #[bit(4, w)]
    ttc1_apb: SecurityState,
    #[bit(3, w)]
    afi3_apb: SecurityState,
    #[bit(2, w)]
    afi2_apb: SecurityState,
    #[bit(1, w)]
    afi1_apb: SecurityState,
    #[bit(0, w)]
    afi0_apb: SecurityState,
}
impl_tz_register!(SecurityApb, SECURITY_APB, 0x0000_003F);
