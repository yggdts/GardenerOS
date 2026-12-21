mod heap_allocator;
mod address;
mod page_table;
mod frame_allocator;
mod memory_set;

use address::{VPNRange, StepOne};
pub use address::{
    PhysAddr,
    VirtAddr,
    PhysPageNum,
    VirtPageNum,
};

use page_table::{PageTable, PTEFlags};

pub use page_table::{
    PageTableEntry,
    translated_byte_buffer,
    translated_str,
    translated_refmut,
};

pub use frame_allocator::{FrameTracker, frame_alloc};

pub use memory_set::{
    MemorySet,
    KERNEL_SPACE,
    MapPermission,
};

pub use memory_set::remap_test;

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}
