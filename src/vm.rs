//! A KVM virtual machine and its guest memory.

use vm_memory::GuestAddress;

use crate::{Result, Vcpu};

/// A virtual machine: the KVM VM file descriptor plus its guest memory.
///
/// M1 scaffolding: the fields are yours to choose. You will probably need
/// the `kvm_ioctls::Kvm` handle, a `kvm_ioctls::VmFd` and a
/// `vm_memory::GuestMemoryMmap`.
pub struct Vm {}

impl Vm {
    /// Opens `/dev/kvm`, creates a VM and gives it `mem_size` bytes of guest
    /// memory starting at guest physical address 0.
    ///
    /// The memory must be registered with KVM
    /// (`KVM_SET_USER_MEMORY_REGION`) so that the guest can use it.
    pub fn new(mem_size: usize) -> Result<Self> {
        let _ = mem_size;
        todo!("M1: create the VM and its guest memory")
    }

    /// Copies `bytes` into guest memory at `addr`.
    pub fn load(&mut self, addr: GuestAddress, bytes: &[u8]) -> Result<()> {
        let _ = (addr, bytes);
        todo!("M1: write bytes into guest memory")
    }

    /// Creates a vCPU in 16-bit real mode whose first instruction is at
    /// guest physical address `entry`.
    ///
    /// Hint: in real mode the CPU fetches from `CS.base + IP`.
    pub fn create_vcpu(&self, entry: GuestAddress) -> Result<Vcpu> {
        let _ = entry;
        todo!("M1: create a vCPU and set up its registers")
    }
}
