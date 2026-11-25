use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};

pub struct Sder {}

impl SysReg for Sder {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 1;
}

impl SysRegRead for Sder {}

impl SysRegWrite for Sder {}
