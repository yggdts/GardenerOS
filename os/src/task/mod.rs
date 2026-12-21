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
pub fn suspend_current_and_run_next() {
    // There must be an application running.
    let task = take_current_task().unwrap();

    // ---- access current TCB exclusively
    let mut task_inner = task.inner_exclusive_access();

    let task_cx_ptr =
        &mut task_inner.task_cx as *mut TaskContext;

    // Change status to Ready
    task_inner.task_status = TaskStatus::Ready;

    drop(task_inner);
    // ---- release current PCB

    // push back to ready queue.
    add_task(task);

    // jump to scheduling cycle
    schedule(task_cx_ptr);
}
