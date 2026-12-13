# Architecture decision records

Each ADR records one decision: the context, the options considered, what was
chosen and why. Accepted ADRs are not edited to change their decision; a new
ADR supersedes them instead.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-from-scratch-vmm-on-rust-vmm.md) | Build a VMM from scratch on rust-vmm crates | Accepted |
| [0002](0002-x86-64-first-arm64-later.md) | x86_64 with KVM first, arm64 port later | Accepted |
| [0003](0003-virtio-mmio-transport.md) | virtio-mmio transport | Accepted |
| [0004](0004-prebuilt-guest-kernel.md) | Start with a prebuilt guest kernel | Accepted |
| [0005](0005-hand-written-virtqueue-first.md) | Hand-written virtqueue first, then `virtio-queue` | Accepted |
| [0006](0006-owner-implements-agents-test-and-review.md) | Owner implements; agents write tests and review | Accepted |
