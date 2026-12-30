# Architecture decision records

Why a rule or the design is the way it is. The design itself is in
[ARCHITECTURE.md](../../ARCHITECTURE.md); what needs a record is PLANNING.md §2.

## Writing one

- **One topic per record.** Before adding a record, check whether an existing one on the
  topic can be amended: add a dated `## Amendment` section and set its Status to
  `Amended`. A new record is for a new topic, or for reversing an old one.
- **Past tense**, under a page. If it needs more, the design belongs in ARCHITECTURE.md.
- A record is not deleted. A reversed one is marked `Superseded by ADR-NNNN`.

```
# ADR-NNNN: <the decision, as a statement>

- **Status**: Proposed | Accepted | Amended | Superseded by ADR-NNNN
- **Date**: YYYY-MM-DD

## Context
## Decision
## Consequences
```

A record is `Proposed` until the human accepts it.

## Index

| # | Decision |
| :--- | :--- |
| [0001](0001-the-rules-are-split-by-question.md) | The rules and the design are split by the question each document answers |
| [0002](0002-code-rules-held-by-the-compiler-and-clippy.md) | Code rules are held by the compiler and clippy, and Power of 10 is adopted in part |
| [0003](0003-commits-are-scanned-and-the-hooks-guarded.md) | Commits are scanned for secrets, personal data and outside paths, and the hooks are guarded |
| [0004](0004-a-retrospective-and-refactoring-close-every-milestone.md) | A retrospective and refactoring close every milestone |
| [0005](0005-dependencies-are-pure-rust-and-permissively-licensed.md) | Dependencies are pure Rust, permissively licensed, and declared once |
| [0006](0006-untrusted-input-is-fuzzed-outside-the-workspace-and-the-gate.md) | Untrusted input is fuzzed, outside the workspace and the gate |
| [0007](0007-copyleft-sources-are-never-read-and-other-projects-never-named.md) | Copyleft sources are never read, and the owner's other projects are kept in a local list, never named |
| [0008](0008-one-harness-is-a-tool-not-a-copied-script.md) | One harness is a tool every repository runs, not a script each one copies |
| [0009](0009-the-tool-is-licensed-mit-or-apache-2-0.md) | The tool is licensed MIT OR Apache-2.0 |
| [0010](0010-the-repository-is-public-and-takes-reports-not-code.md) | The repository is public, and takes reports, not code |
