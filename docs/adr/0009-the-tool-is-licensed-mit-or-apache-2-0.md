# ADR-0009: The tool is licensed MIT OR Apache-2.0

- **Status**: Accepted
- **Date**: 2026-12-30

## Context

The tool is meant to run in repositories under any licence, and carries over parts of its
prototype (ADR-0008), which is under MIT OR Apache-2.0. The human chose the licence before
the first commit, so that no version exists without one.

## Decision

- Every crate is MIT OR Apache-2.0, stated once in `[workspace.package]` and inherited with
  `license.workspace = true`.
- `LICENSE-MIT` and `LICENSE-APACHE` are at the root. The MIT notice names `akahmys` as the
  copyright holder. Both texts were copied from the prototype, not written from memory.
- Publishing was not decided: `publish = false` stays (ROADMAP.md Q2).

## Consequences

Dependencies stay permissive (ADR-0005), and no code from a copyleft source is carried over
(ADR-0007), the owner's own copyleft repositories included.
