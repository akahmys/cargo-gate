# ADR-0008: One harness is a tool every repository runs, not a script each one copies

- **Status**: Accepted
- **Date**: 2026-12-30

## Context

The aim was a Rust that coding agents write safely. Changing the language was considered
and dropped: existing crates and what models have learnt would be lost, and lints, types
and checks around the compiler reach most of the same ends.

The owner's repositories each carried a copy of one verification harness. On 2026-12-30
the main script differed in all 14 repositories that had it, and the ways of recording a
pass had split into three. A fix in one did not reach the others. No copy answered, when an
agent reported its work done, whether the content in front of it had passed.

## Decision

- The harness became one tool, `cargo-gate`, built from the most developed of those copies
  as its prototype. Where that prototype already had a mechanism, it was a reason to carry
  it over, not to leave it out.
- The runner, the standard checks and the profile are common. A repository keeps its
  settings and the checks that only it needs.
- A rule of one repository does not become everyone's by default; the profile says which
  rules are common and which are opted into.
- The tool was given its own repository, started from the owner's template, with
  `gate-core` for the library and `cargo-gate` for the command. `scripts/audit/project.py`
  lists both, and `cargo-gate` as an application crate.
- The tool holds no language model. Reasoning and repair stay with the agent.

Copying the script further, a fork of an existing agent toolkit, and a tool holding only
the parts the prototype lacked were rejected: the first is how the copies drifted, the
second has no record of verdicts to build on, and the third leaves the checks split.

## Consequences

A defect in the tool reaches every repository that uses it, so each pins a version and the
tool tests its own checks. Until the tool gives the prototype's verdicts, on sound content
and on content with a planted defect, no repository switches to it. This repository is held
by the template's scripts until the tool can hold it.
