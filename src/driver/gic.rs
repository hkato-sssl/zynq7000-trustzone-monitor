use crate::println;
use zynq7000::gic::CpuInterfaceRegisters;
use zynq7000::gic::DistributorControlRegister;
use zynq7000::gic::DistributorRegisters;
use zynq7000::gic::InterfaceControl;
use zynq7000::gic::PriorityRegister;
use zynq7000::gic::TypeRegister;
use zynq7000_hal::gic::Configurator;

pub struct Gic {
    hal: Configurator,
}

impl Gic {
    pub fn new_mmio_fixed() -> Self {
        let gicc = unsafe { CpuInterfaceRegisters::new_mmio_fixed() };
        let gicd = unsafe { DistributorRegisters::new_mmio_fixed() };
        Self {
            hal: Configurator { gicc, gicd },
        }
    }

    pub fn init(&mut self) {
        self.init_distributor();
        self.init_cpu_interface();
    }

    pub fn dump(&self) {
        self.dump_cpu_interface();
        self.dump_distributor();
    }

    fn init_cpu_interface(&mut self) {
        let gicc = &mut self.hal.gicc;

        let d = PriorityRegister::new_with_raw_value(0);
        gicc.write_pmr(d);

        gicc.write_bpr(0);

        let d = InterfaceControl::builder()
            .with_sbpr(false)
            .with_fiq_en(true)
            .with_ack_ctrl(false)
            .with_enable_non_secure(true)
            .with_enable_secure(true)
            .build();
        gicc.write_icr(d);
    }

    fn init_distributor(&mut self) {
        if aarch32_cpu::asm::core_id() == 0 {
            self.disable_distributor();
            self.hal.initialize();
        }

        let gicd = &mut self.hal.gicd;

        gicd.write_isr(0, 0xFFFF_00FF).unwrap();
        if aarch32_cpu::asm::core_id() == 0 {
            for i in 1..gicd.len_isr() {
                gicd.write_isr(i, 0xFFFF_FFFF).unwrap();
            }
        }

        gicd.write_icer(0, 0xFFFF_FFFF).unwrap();
        if aarch32_cpu::asm::core_id() == 0 {
            for i in 1..gicd.len_icer() {
                gicd.write_icer(i, 0xFFFF_FFFF).unwrap();
            }
        }

        if aarch32_cpu::asm::core_id() == 0 {
            self.enable_distributor();
        }
    }

    fn disable_distributor(&mut self) {
        let d = DistributorControlRegister::builder()
            .with_enable_non_secure(false)
            .with_enable_secure(false)
            .build();
        self.hal.gicd.write_dcr(d);
    }

    fn enable_distributor(&mut self) {
        let d = DistributorControlRegister::builder()
            .with_enable_non_secure(true)
            .with_enable_secure(true)
            .build();
        self.hal.gicd.write_dcr(d);
    }

    fn dump_cpu_interface(&self) {
        let gicc = &self.hal.gicc;
        println!(
            "#### GIC CPU Interface#{} ####",
            aarch32_cpu::asm::core_id()
        );
        println!(" ICCICR: 0x{:08X}", gicc.read_icr().raw_value());
        println!(" ICCPMR: 0x{:08X}", gicc.read_pmr().raw_value());
        println!(" ICCBPR: 0x{:08X}", gicc.read_bpr());
        println!(" ICCRPR: 0x{:08X}", gicc.read_rpr().raw_value());
        println!("ICCHPIR: 0x{:08X}", gicc.read_hpir().raw_value());
        println!("ICCABPR: 0x{:08X}", gicc.read_abpr());
        println!("ICCIIDR: 0x{:08X}", gicc.read_iidr());
    }

    fn dump_distributor(&self) {
        let gicd = &self.hal.gicd;
        println!("#### GIC Distributor#{} ####", aarch32_cpu::asm::core_id());
        println!("ICDDCR: 0x{:08X}", gicd.read_dcr().raw_value());
        println!("ICDICTR: 0x{:08X}", gicd.read_ictr().raw_value());
        println!("ICDIIDR: 0x{:08X}", gicd.read_iidr());
        for i in 0..gicd.len_isr() {
            println!("ICDISR{}: 0x{:08X}", i, gicd.read_isr(i).unwrap());
        }
        for i in 0..gicd.len_iser() {
            println!("ICDISER{}: 0x{:08X}", i, gicd.read_iser(i).unwrap());
        }
        for i in 0..gicd.len_ispr() {
            println!("ICDISPR{}: 0x{:08X}", i, gicd.read_ispr(i).unwrap());
        }
        for i in 0..gicd.len_abr() {
            println!("ICDABR{}: 0x{:08X}", i, gicd.read_abr(i).unwrap());
        }
        for i in 0..gicd.len_ipr() {
            println!("ICDIPR{}: 0x{:08X}", i, gicd.read_ipr(i).unwrap());
        }
        for i in 0..gicd.len_iptr_sgi() {
            println!(
                "ICDIPTR{}: 0x{:08X}",
                i,
                gicd.read_iptr_sgi(i).unwrap().raw_value()
            );
        }
        let offset = gicd.len_iptr_sgi();
        for i in 0..gicd.len_iptr_ppi() {
            println!(
                "ICDIPTR{}: 0x{:08X}",
                (i + offset),
                gicd.read_iptr_ppi(i).unwrap().raw_value()
            );
        }
        let offset = gicd.len_iptr_sgi() + gicd.len_iptr_ppi();
        for i in 0..gicd.len_iptr_spi() {
            println!(
                "ICDIPTR{}: 0x{:08X}",
                (i + offset),
                gicd.read_iptr_spi(i).unwrap().raw_value()
            );
        }
        println!("ICDICFR0: 0x{:08X}", gicd.read_icfr_0_sgi());
        println!("ICDICFR1: 0x{:08X}", gicd.read_icfr_1_ppi());
        println!("ICDICFR2: 0x{:08X}", gicd.read_icfr_2_spi());
        println!("ICDICFR3: 0x{:08X}", gicd.read_icfr_3_spi());
        println!("ICDICFR4: 0x{:08X}", gicd.read_icfr_4_spi());
        println!("ICDICFR5: 0x{:08X}", gicd.read_icfr_4_spi());
        println!("PPI Status: 0x{:08X}", gicd.read_ppi_status());
        println!("SPI Status0: 0x{:08X}", gicd.read_spi_status_0());
        println!("SPI Status1: 0x{:08X}", gicd.read_spi_status_1());
    }
}
