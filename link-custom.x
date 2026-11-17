SECTIONS {
    .stack.mon (NOLOAD) : ALIGN(_stack_alignment)
    {
        /* Stack for MON mode */
        _mon_stack_low_end = .;
        . += (_mon_stack_size * _num_cores);
        _mon_stack_high_end = .;

	_stacks_high_end = .;
    } > MON_STACKS
}
