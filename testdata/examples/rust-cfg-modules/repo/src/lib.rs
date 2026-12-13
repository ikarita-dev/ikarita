//! The parts of the shop that depend on the system.

#[cfg(unix)]
#[path = "imp_unix.rs"]
mod imp;
#[cfg(windows)]
#[path = "imp_windows.rs"]
mod imp;
