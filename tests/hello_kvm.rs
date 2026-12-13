//! M1: run a few bytes of real-mode guest code that adds two numbers and
//! writes the result to an I/O port.

mod common;

use tinyvmm::{VcpuExit, Vm};
use vm_memory::GuestAddress;

/// I/O port the guest writes its result to. 0xe9 is the "port E9 hack"
/// debug port of Bochs and QEMU; nothing else in tinyvmm uses it.
const DEBUG_PORT: u16 = 0xe9;

/// Where the guest code is loaded and where the vCPU starts.
const ENTRY: u64 = 0x1000;

/// 16-bit real-mode guest code.
#[rustfmt::skip]
const GUEST_CODE: &[u8] = &[
    0xb0, 0x02, // mov al, 2
    0x04, 0x02, // add al, 2
    0xe6, 0xe9, // out 0xe9, al
    0xf4,       // hlt
];

#[test]
fn guest_adds_two_numbers_and_halts() {
    if !common::kvm_available() {
        return;
    }

    let mut vm = Vm::new(0x10000).expect("create VM with 64 KiB of memory");
    vm.load(GuestAddress(ENTRY), GUEST_CODE)
        .expect("load guest code");
    let mut vcpu = vm
        .create_vcpu(GuestAddress(ENTRY))
        .expect("create real-mode vCPU");

    assert_eq!(
        vcpu.run().expect("first exit"),
        VcpuExit::IoOut {
            port: DEBUG_PORT,
            data: vec![4],
        },
        "the guest should write 2 + 2 to the debug port"
    );
    assert_eq!(
        vcpu.run().expect("second exit"),
        VcpuExit::Hlt,
        "the guest should halt after writing the result"
    );
}
