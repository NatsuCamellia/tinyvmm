# 0003: virtio-mmio transport

- Status: Accepted
- Date: 2026-12-08

## Context

virtio devices need a transport. The two practical choices are virtio-mmio
and virtio-pci.

## Options considered

1. **virtio-mmio**: a fixed register block per device; the guest learns about
   it from the kernel command line (`virtio_mmio.device=...`). Used by
   Firecracker.
2. **virtio-pci**: requires emulating PCI configuration space, BARs and
   capability lists before any virtio work starts. QEMU's default.

## Decision

virtio-mmio, so that the effort goes into virtqueues and device semantics
rather than PCI emulation.

## Consequences

- Less code before the first working virtio device (M5).
- virtio-pci stays available as an optional later milestone.
