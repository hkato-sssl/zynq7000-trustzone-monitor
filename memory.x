MEMORY {
    DDR_ROX  : ORIGIN = 0x3c000000, LENGTH = 1M
    DDR_RW   : ORIGIN = 0x3c100000, LENGTH = 2M
    DDR_RW_2 : ORIGIN = 0x3c300000, LENGTH = 1M
}

REGION_ALIAS("VECTORS", DDR_ROX);
REGION_ALIAS("CODE", DDR_ROX);
REGION_ALIAS("DATA", DDR_RW);
REGION_ALIAS("STACKS", DDR_RW);
REGION_ALIAS("MON_STACKS", DDR_RW_2);

PROVIDE(_hyp_stack_size = 0);
PROVIDE(_und_stack_size = 16K);
PROVIDE(_svc_stack_size = 16K);
PROVIDE(_abt_stack_size = 16K);
PROVIDE(_irq_stack_size = 16K);
PROVIDE(_fiq_stack_size = 16K);
PROVIDE(_sys_stack_size = 16K);
PROVIDE(_mon_stack_size = 16K);

PROVIDE(_num_cores = 2);
