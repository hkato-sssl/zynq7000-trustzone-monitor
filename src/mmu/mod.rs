mod asm;
mod init;
mod map;
mod page_table_pool;

pub use aarch32_cpu::mmu::AccessPermissions;
pub use aarch32_cpu::mmu::AccessPermissions::*;
pub use aarch32_cpu::mmu::CachePolicy;
pub use aarch32_cpu::mmu::CachePolicy::*;
pub use aarch32_cpu::mmu::L1EntryType;
pub use aarch32_cpu::mmu::MemoryRegionAttributes;
pub use aarch32_cpu::mmu::MemoryRegionAttributes::*;

pub use init::init;
pub(crate) use map::{L1Table, PageTable};
pub use map::{MapAttributes, MmuError, map, remap};

use arbitrary_int::u4;

const NUM_POOL_ELEMENTS: usize = 256;

const MAX_L1_ENTRIES: usize = 4096;
const NUM_L2_ENTRIES: usize = 256;

pub const SECTION_SIZE: usize = 1024 * 1024;
pub const SUPER_SECTION_SIZE: usize = 16 * SECTION_SIZE;
pub const PAGE_SIZE: usize = 4 * 1024;
pub const LARGE_PAGE_SIZE: usize = 64 * 1024;

pub const ATTR_RAM_ROX: MapAttributes = MapAttributes {
    non_secure: false,
    non_global: false,
    shareable: true,
    access: ReadOnly,
    memory_attrs: CacheableMemory {
        inner: WriteBackWriteAlloc,
        outer: WriteBackWriteAlloc,
    },
    domain: u4::new(0),
    execute_never: false,
};

pub const ATTR_RAM_RW: MapAttributes = MapAttributes {
    non_secure: false,
    non_global: false,
    shareable: true,
    access: FullAccess,
    memory_attrs: CacheableMemory {
        inner: WriteBackWriteAlloc,
        outer: WriteBackWriteAlloc,
    },
    domain: u4::new(0),
    execute_never: true,
};

pub const ATTR_NS_RAM: MapAttributes = MapAttributes {
    non_secure: true,
    non_global: false,
    shareable: true,
    access: FullAccess,
    memory_attrs: CacheableMemory {
        inner: WriteBackWriteAlloc,
        outer: WriteBackWriteAlloc,
    },
    domain: u4::new(0),
    execute_never: true,
};

pub const ATTR_DEVICE: MapAttributes = MapAttributes {
    non_secure: false,
    non_global: false,
    shareable: false,
    access: FullAccess,
    memory_attrs: ShareableDevice,
    domain: u4::new(0),
    execute_never: false,
};

pub unsafe fn debug() {
    let entries = unsafe { &*map::SYS_L1_PAGE_TABLE.entries.get() };

    for e in entries.iter().enumerate() {
        crate::println!("{:03X}: {:08X}", e.0, e.1);
    }
}
