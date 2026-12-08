# 0004: Start with a prebuilt guest kernel

- Status: Accepted
- Date: 2026-12-08

## Context

The VMM needs a guest kernel with the 8250 serial driver and virtio-mmio
support built in.

## Options considered

1. Use the prebuilt `vmlinux` that Firecracker publishes for its CI, which
   already has serial and virtio-mmio support built in.
2. Build a minimal kernel from a custom config from day one.

## Decision

Option 1. Kernel configuration is worth learning, but it would cost several
sessions before M2 on work unrelated to the VMM.

## Consequences

- Kernels live in the git-ignored `images/` directory; how to fetch one is
  documented when M2 needs it.
- Building a custom minimal kernel is an optional milestone.
