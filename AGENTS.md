# AGENTS.md

Guidance for AI coding agents (and human collaborators) working on tinyvmm.

## What this project is

tinyvmm is the owner's **Rust learning project**: a KVM-based VMM written
from scratch on rust-vmm crates, up to a Linux guest with virtio-rng and
virtio-blk (v1.0), followed by an arm64 port (v2).

The owner wants to practise Rust fundamentals, traits/generics and
concurrency, and to understand virtio by implementing it. They usually work
in short (~30 minute) sessions, so every step must be small and clearly
defined.

## The one rule: the owner writes the implementation

**Do not write implementation code for milestone features** (anything under
`src/` that makes a milestone's tests pass), even if it would be faster, and
even if a test is failing. The point of the project is that the owner writes
it.

What agents *do*:

- Write the failing acceptance tests for a milestone (see "Who writes tests")
- Review the owner's pull requests: correctness, idiomatic Rust, unsafe
  soundness, error handling, and virtio/KVM semantics
- Explain concepts, point to the relevant spec section, kernel source or
  rust-vmm code, and give hints of increasing specificity when asked
- Give a full walkthrough of every milestone (see "Milestone walkthrough")
- Maintain project plumbing: CI, `Cargo.toml` dependencies a milestone needs,
  docs, ADRs, `docs/ROADMAP.md`
- Small scaffolding is fine (an empty module, a type signature the tests need
  in order to compile, with `todo!()` bodies)

If the owner explicitly asks you to write a piece of implementation, you may,
but say once that it skips the practice and keep it as small as possible.

## Starting a session

1. Read `docs/ROADMAP.md` to find the current milestone (first unchecked
   item) and its acceptance criteria.
2. Check `git status` and the current branch (`mN-<slug>` for milestone N).
3. Skim the ADRs in `docs/adr/` before proposing anything that changes the
   design. Do not silently reverse an accepted ADR; propose a new ADR that
   supersedes it, and let the owner decide.

## Workflow per milestone

1. The agent creates branch `mN-<slug>` from `main` and commits the failing
   tests (`test: ...`), plus any dependency or scaffolding changes, then gives
   the milestone walkthrough.
2. The owner implements until `cargo test` is green, commits, pushes, and
   opens a PR.
3. The agent reviews the PR; the owner addresses feedback and merges.
4. In the same PR the owner (or the agent, on request) ticks the milestone in
   `docs/ROADMAP.md` and adds the learning note `docs/notes/NN-<slug>.md`.

### Milestone walkthrough

The owner is here to learn Rust and how virtual machines work, not only to
make tests pass. For every milestone, explain in **Traditional Chinese**:

- **Goal**: what the milestone achieves, its acceptance criteria, and where
  it fits in the VMM as a whole.
- **How the VM works**: what the hardware, KVM and the guest do at this step
  (ioctls, CPU modes and registers, VM exits, memory mapping, devices,
  virtio), with diagrams where they help.
- **How the Rust code works**: the current tests and scaffolding, explained
  through the Rust concepts they use (modules, ownership and borrowing,
  lifetimes, traits, error handling, `unsafe`), including the design choices
  left to the owner.

Give it when the failing tests land, and update it when significant new code
lands. Explain concepts and APIs; do not hand over the implementation. When
the owner wants a readable copy, publish it as an artifact with diagrams.

### Who writes tests

- **M1–M3**: the agent writes the failing tests.
- **M4 onward**: the owner writes the tests; the agent states the acceptance
  criteria in prose and reviews the tests. The owner may move this boundary.

## Conventions

- **Commits**: Conventional Commits (`feat:`, `fix:`, `test:`, `docs:`,
  `ci:`, `chore:`, `refactor:`), imperative mood. Do not put session links
  or IDs (for example a `Claude-Session:` trailer) in commit messages.
- **Authorship**: commits written by an agent use the agent as the author,
  e.g. `git commit --author="Claude <noreply@anthropic.com>"`, with no
  `Co-Authored-By:` trailer; the committer stays the owner's git identity.
  Never change `user.name`/`user.email` in the repo config: the owner's own
  commits keep the owner as author. This keeps "who wrote what" visible in
  `git log`.
- **Language**: code, comments, README, `AGENTS.md`, `docs/ROADMAP.md` and
  ADRs in **English**. Learning notes in `docs/notes/` are written in
  **Traditional Chinese** by the owner.
- **Tests**: two layers.
  - Unit tests must not need KVM. Use `vm-memory`'s `GuestMemoryMmap` as fake
    guest memory to test virtqueue parsing, boot parameter layout, etc.
  - Integration tests (`tests/`) boot real VMs. When `/dev/kvm` is missing or
    not accessible they must print why and return early (skip), not fail.
- **CI** (`.github/workflows/ci.yml`): `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- **Unsafe**: every `unsafe` block gets a `// SAFETY:` comment explaining why
  it is sound. Reviews check these.
- **Dependencies**: prefer rust-vmm crates; add them only in the milestone
  that needs them.

## Where things are

- `docs/ROADMAP.md`: milestones, acceptance criteria, progress
- `docs/adr/`: why the design is the way it is
- `docs/notes/`: the owner's learning notes (中文)
- `images/` (git-ignored): guest kernel, initramfs, disk images
