# 0006: Owner implements; agents write tests and review

- Status: Accepted
- Date: 2026-12-08

## Context

The project exists so the owner learns Rust and virtio by writing the code.
AI agents help, possibly across many sessions and different tools, and each
step needs a clear, concrete starting point.

## Decision

- The owner writes all implementation code for milestone features.
- For M1–M3 an agent commits failing acceptance tests to a `mN-<slug>`
  branch; from M4 the owner writes tests and the agent reviews them.
- Every milestone is a PR that the agent reviews and the owner merges.
- The plan and decisions live in the repository (`AGENTS.md`,
  `docs/ROADMAP.md`, these ADRs), not in any one agent session, so any agent
  can pick up the work.

## Consequences

- A failing test always defines the next concrete step.
- The PR history shows clearly who wrote what (see the authorship rule in
  `AGENTS.md`).
- Agents must resist "just fixing it"; `AGENTS.md` states this rule first.
