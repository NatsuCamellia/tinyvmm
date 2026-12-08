# 0001: Build a VMM from scratch on rust-vmm crates

- Status: Accepted
- Date: 2026-12-08

## Context

tinyvmm exists to learn Rust and virtualization by implementing a VMM:
booting Linux under KVM and implementing virtio devices. The work should
start from an empty directory, yet stay on the same building blocks that
production Rust VMMs use, and it must be divisible into small steps.

## Options considered

1. **Raw KVM ioctls and hand-written memory management**: maximum control,
   but most of the effort goes into unsafe plumbing that teaches little about
   virtio.
2. **Building on rust-vmm crates** for KVM, guest memory, kernel loading and
   legacy devices, and implementing the VMM and virtio devices on top.
3. **Extending an existing VMM** (Firecracker, Cloud Hypervisor, …): loses
   the from-scratch design work that is the point of the project.

## Decision

Option 2. Use `kvm-ioctls`, `kvm-bindings`, `vm-memory`, `linux-loader` and
`vm-superio` for the plumbing; write the VMM structure, boot setup, virtio
transport and devices in this repository.

## Consequences

- Covers Rust fundamentals, traits (device abstractions) and concurrency
  (vCPU and device threads, event loops) naturally.
- Visible progress early (Linux boot log by M3), with small milestones.
- The code stays close to how rust-vmm-based VMMs are structured.
