mod heap_allocator;
mod address;
mod page_table;

pub use address::{
    PhysAddr,
    VirtAddr,
    PhysPageNum,
    VirtPageNum,
    VPNRange,
    StepOne,
};

pub use page_table::PageTableEntry;
use page_table::PTEFlags;

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
}
