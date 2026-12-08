# tinyvmm

A tiny KVM-based virtual machine monitor (VMM) written in Rust, built from
scratch on top of the [rust-vmm](https://github.com/rust-vmm) crates.

This is a learning project. The goal is to understand, by implementing it,
how a VMM boots Linux and how virtio devices work: from the first `KVM_RUN`
to a guest that mounts a virtio-blk disk. Each milestone comes with a short
write-up of what was learned (in Traditional Chinese, under
[`docs/notes/`](docs/notes/)).

## Status

Milestone **M0** (project setup). See [`docs/ROADMAP.md`](docs/ROADMAP.md)
for the full plan and progress.

## Requirements

- Linux on x86_64 with KVM (`/dev/kvm` readable and writable by your user)
- A stable Rust toolchain (installed automatically by `rustup` from
  `rust-toolchain.toml`)

## Building and testing

```sh
cargo build
cargo test        # integration tests skip themselves if /dev/kvm is missing
```

## Documentation

- [`docs/ROADMAP.md`](docs/ROADMAP.md): milestones and progress
- [`docs/adr/`](docs/adr/): architecture decision records, i.e. why things
  are the way they are
- [`docs/notes/`](docs/notes/): per-milestone learning notes (中文)

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[BSD 3-Clause License](LICENSE-BSD-3-Clause), at your option, the same
licensing as rust-vmm.
