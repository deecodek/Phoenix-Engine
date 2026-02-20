//! Phoenix Core - Virtual Machine, Runtime, and Type System

pub mod vm;
pub mod runtime;
pub mod types;
pub mod gc;

pub use gc::GarbageCollector;
pub use runtime::Runtime;
pub use types::Value;
pub use vm::VirtualMachine;
