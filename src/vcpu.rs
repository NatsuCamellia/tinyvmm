//! A virtual CPU and the exits tinyvmm understands.

/// Why the guest stopped running and handed control back to the VMM.
///
/// Unlike `kvm_ioctls::VcpuExit`, this type owns its data, so it does not
/// borrow the vCPU and can be compared in tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VcpuExit {
    /// The guest wrote `data` to I/O port `port` (`KVM_EXIT_IO`, direction
    /// out).
    IoOut { port: u16, data: Vec<u8> },
    /// The guest executed `hlt` (`KVM_EXIT_HLT`).
    Hlt,
}

/// A virtual CPU belonging to a [`crate::Vm`].
///
/// M1 scaffolding: the fields are yours to choose (you will need a
/// `kvm_ioctls::VcpuFd`).
pub struct Vcpu {}

impl Vcpu {
    /// Runs the guest until its next exit and returns it.
    ///
    /// Return an error for any exit not listed in [`VcpuExit`].
    pub fn run(&mut self) -> crate::Result<VcpuExit> {
        todo!("M1: call KVM_RUN and translate the exit")
    }
}
