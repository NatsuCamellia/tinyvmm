# 0002: x86_64 with KVM first, arm64 port later

- Status: Accepted
- Date: 2026-12-08

## Context

Both x86_64 and arm64 are interesting targets. The main development machine
is x86_64 Linux with KVM. For arm64, the options are:

- macOS on Apple Silicon with Hypervisor.framework (HVF). `kvm-ioctls` does
  not work there; `vm-memory`, `virtio-queue` and `linux-loader` are
  platform-independent. libkrun is a reference for HVF plus rust-vmm crates.
  Apple Silicon before M3 has no nested virtualization, so Linux VMs on such
  Macs have no KVM.
- arm64 Linux with KVM on real hardware (for example Asahi Linux), or
  emulated with `qemu-system-aarch64 -M virt,virtualization=on`, which is
  fully emulated and slow.

## Options considered

1. x86_64 KVM for v1, arm64 port as v2.
2. arm64 with HVF from the start: diverges from the KVM-based rust-vmm stack
   and has sparse documentation.
3. arm64 KVM from the start, on remote hardware or under emulation: slow
   edit-run cycle.

## Decision

Option 1. Booting x86_64 Linux via the 64-bit boot protocol only requires
filling data structures in Rust (registers, `boot_params`, GDT, page tables),
not writing assembly. M1 runs a few bytes of real-mode code provided as hex.

## Consequences

- Native speed, the most documentation, and the same stack as the rust-vmm
  crates are primarily developed for.
- The arm64 port is where architecture-specific code gets extracted behind
  traits (for example `Arch` or `Hypervisor`): abstraction driven by a real
  second implementation.
- The v2 platform (HVF or arm64 KVM) is decided after v1.0.
