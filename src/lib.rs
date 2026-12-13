//! tinyvmm: a tiny KVM-based virtual machine monitor.
//!
//! The VMM logic lives in this library so that it can be unit-tested; the
//! binary in `main.rs` is a thin command-line wrapper around it.

pub mod vcpu;
pub mod vm;

pub use vcpu::{Vcpu, VcpuExit};
pub use vm::Vm;

/// Errors returned by tinyvmm.
///
/// M1 scaffolding: this enum is intentionally empty. Add a variant for each
/// way things can fail (opening `/dev/kvm`, creating the VM, mapping guest
/// memory, a `KVM_RUN` ioctl, an exit tinyvmm does not handle yet, ...).
/// Consider implementing `std::fmt::Display` and `std::error::Error`, and
/// `From<...>` conversions so that `?` works.
#[derive(Debug)]
pub enum Error {}

/// Shorthand for results whose error type is [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
