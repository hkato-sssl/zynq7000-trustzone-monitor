use aarch32_cpu::register::{SysReg, SysRegRead, SysRegWrite};

pub struct Nsacr {}

impl SysReg for Nsacr {
    const CP: u32 = 15;
    const CRN: u32 = 1;
    const OP1: u32 = 0;
    const CRM: u32 = 1;
    const OP2: u32 = 2;
}

impl SysRegRead for Nsacr {}

impl SysRegWrite for Nsacr {}
