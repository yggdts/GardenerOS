mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use alloc::sync::Arc;
use lazy_static::*;

use crate::loader::get_app_data_by_name;

pub use context::TaskContext;

pub use manager::{
    add_task,
    fetch_task,
};

pub use pid::{
    pid_alloc,
    PidHandle,
    KernelStack,
    kernel_stack_position,
};

pub use processor::{
    run_tasks,
    take_current_task,
    current_task,
    current_user_token,
    current_trap_cx,
    schedule,
};

pub use switch::__switch;

pub use task::{
    TaskControlBlock,
    TaskStatus,
};

lazy_static! {
    pub static ref INITPROC: Arc<TaskControlBlock> = Arc::new(
        TaskControlBlock::new(
            get_app_data_by_name("initproc").unwrap()
        )
    );
}

pub fn add_initproc() {
    add_task(INITPROC.clone());
}
