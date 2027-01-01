//! State that components keep between two draws.
//!
//! A handle is `Copy` and points to a slot of the main thread. The slot belongs to the component
//! that made it and is freed when that component stops being drawn. A write asks for a new draw of
//! the view that holds the component, once the work in progress is over.

mod context;
mod hooks;
pub(crate) mod owner;
mod reactive;
pub(crate) mod runtime;
mod signal;
mod slot;
mod task;

pub use context::{Contexts, Provide, provide, try_use_context, use_context};
pub use hooks::{
    use_callback, use_drop, use_effect, use_hook, use_memo, use_reactive_effect, use_signal,
};
pub use signal::{CopyValue, Handle, Memo, ReadSignal, Signal, Unreadable, WriteRef};
pub use task::{Task, spawn};
