use arbitrary_int::{u2, u4, u6};
use bitbybit::{bitenum, bitfield};

#[derive(Debug)]
#[bitenum(u5, exhaustive = false)]
pub enum SpsrM {
    Usr = 0b10000,
    Fiq = 0b10001,
    Irq = 0b10010,
    Svc = 0b10011,
    Mon = 0b10110,
    Abt = 0b10111,
    Und = 0b11011,
    Sys = 0b11111,
}

#[bitfield(u32, default = 0)]
pub struct Spsr {
    #[bit(31, rw)]
    n: bool,
    #[bit(30, rw)]
    z: bool,
    #[bit(29, rw)]
    c: bool,
    #[bit(28, rw)]
    v: bool,
    #[bit(27, rw)]
    q: bool,
    #[bits(25..=26, rw)]
    it10: u2,
    #[bit(24, rw)]
    j: bool,
    #[bits(16..=19, rw)]
    ge: u4,
    #[bits(10..=15, rw)]
    it72: u6,
    #[bit(9, rw)]
    e: bool,
    #[bit(8, rw)]
    a: bool,
    #[bit(7, rw)]
    i: bool,
    #[bit(6, rw)]
    f: bool,
    #[bit(5, rw)]
    t: bool,
    #[bits(0..=4, rw)]
    m: Option<SpsrM>,
}
