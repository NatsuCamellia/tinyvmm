# Roadmap

Each milestone should take roughly two to four ~30-minute sessions. Tick a
milestone in the PR that completes it. Design rationale lives in
[`adr/`](adr/).

## v1.0: x86_64 Linux guest with virtio-blk

- [x] **M0: Project setup**
  - rustup installed locally; `cargo build` and `cargo test` work
  - Repository skeleton, dual license, README, `AGENTS.md`, ADRs
  - CI runs fmt, clippy and tests; record whether the GitHub runner exposes
    `/dev/kvm`
  - Local `/dev/kvm` is accessible to the owner's user
  - *Done when*: CI is green on the M0 PR.
  - *Result*: GitHub-hosted `ubuntu-latest` runners expose `/dev/kvm`, so
    KVM integration tests run in CI (PR #1).

- [ ] **M1: Hello, KVM**
  - Open `/dev/kvm`, create a VM, map guest memory with `vm-memory`, create
    one vCPU in real mode
  - Run a few bytes of guest code (provided as hex) that add two numbers and
    write the result to an I/O port, then `hlt`
  - Handle `KVM_EXIT_IO` and `KVM_EXIT_HLT`
  - Crates: `kvm-ioctls`, `kvm-bindings`, `vm-memory`
  - *Done when*: an integration test asserts the guest wrote `4` to the port.

- [ ] **M2: Booting into Linux**
  - Load the guest kernel with `linux-loader`; fill `boot_params` (zero
    page), e820 map and command line
  - Set up GDT, identity-mapped page tables, and 64-bit long-mode registers
    following the Linux x86 64-bit boot protocol
  - *Done when*: the vCPU executes kernel code and produces its first I/O
    exit (an integration test asserts on it); unit tests cover the
    `boot_params` and page-table layout.

- [ ] **M3: Serial console**
  - Emulate an 8250 UART with `vm-superio` on the standard COM1 ports
  - *Done when*: the full kernel boot log appears on stdout, ending in the
    expected "no init found" panic.

- [ ] **M4: Interactive shell**
  - Add a busybox initramfs
  - Feed host stdin to the serial device from a separate thread (channel to
    the vCPU/device side); put the host terminal in raw mode
  - *Done when*: an interactive busybox shell works; tests are written by
    the owner from this milestone on.

- [ ] **M5: virtio-mmio and virtio-rng**
  - virtio-mmio transport (register layout, device status state machine,
    feature negotiation), announced via the kernel command line
  - Hand-written split virtqueue: descriptor table, available ring, used ring
  - virtio-rng device behind a `VirtioDevice`-style trait
  - Notifications via ioeventfd/irqfd, served by an epoll event loop in a
    device thread
  - *Done when*: `cat /dev/hwrng` in the guest returns data; the virtqueue
    has thorough unit tests on fake guest memory.

- [ ] **M6: virtio-blk**
  - Request header parsing, read/write/flush/get-id, status byte, backing
    file on the host
  - *Done when*: the guest can `mount` a provided ext4 image, write a file,
    and the change is visible on the host after shutdown.

- [ ] **M7: Switch to `virtio-queue`**
  - Replace the hand-written virtqueue with the `virtio-queue` crate
  - Write a note comparing the two implementations
  - *Done when*: all tests pass unchanged (or with a documented reason).

**v1.0 released when M0–M7 are done.**

## v2: arm64

- Extract architecture-specific code behind traits and port to arm64. The
  platform (macOS Hypervisor.framework or KVM on arm64 Linux) is decided
  when v1.0 is done; see [ADR 0002](adr/0002-x86-64-first-arm64-later.md).

## Optional

- Build a minimal guest kernel from a custom config instead of the prebuilt
  one ([ADR 0004](adr/0004-prebuilt-guest-kernel.md)).
- virtio-net with a tap device.
- virtio-pci transport ([ADR 0003](adr/0003-virtio-mmio-transport.md)).
