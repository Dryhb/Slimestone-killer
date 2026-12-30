//! From a graph of segments that push and pull each other to a flying machine of real blocks, for Java 26.3.
pub mod catalog;
pub mod construct;
pub mod entry;
pub mod pl;
pub mod starting;

/// So many threads this computer can run at once.
pub fn default_jobs() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}
