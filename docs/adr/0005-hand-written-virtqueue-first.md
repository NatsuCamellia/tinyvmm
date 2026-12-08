# 0005: Hand-written virtqueue first, then `virtio-queue`

- Status: Accepted
- Date: 2026-12-08

## Context

The virtqueue is the core of virtio, and understanding it is the main
learning goal. rust-vmm provides the `virtio-queue` crate, the standard
implementation used by rust-vmm-based VMMs and device backends.

## Options considered

1. Write a split virtqueue by hand (descriptor table, available ring, used
   ring), then replace it with `virtio-queue`.
2. Use `virtio-queue` from the start.
3. Write everything by hand, including KVM and memory plumbing.

## Decision

Option 1. The hand-written queue is used in M5 and M6; M7 swaps in
`virtio-queue` and documents the differences. KVM and memory plumbing use
rust-vmm crates from the start ([ADR 0001](0001-from-scratch-vmm-on-rust-vmm.md)).

## Consequences

- The descriptor chain walk, index wrap-around and memory barriers are
  implemented and tested here, not taken on faith.
- The swap in M7 is a refactoring exercise backed by the existing tests, and
  shows how the standard crate solves the same problems.
