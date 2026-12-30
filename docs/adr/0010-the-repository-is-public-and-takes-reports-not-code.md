# ADR-0010: The repository is public, and takes reports, not code

- **Status**: Accepted
- **Date**: 2026-12-30

## Context

The human decided to make the repository public before the tool ran a check. Code offered
from outside is often written by agents, and nothing can show what it was written from,
while AGENTS.md's "Sources" holds what reaches the code.

## Decision

- The source is public on GitHub, from its first commit. Publishing to crates.io was not
  decided: `publish = false` stays (ROADMAP.md Q2).
- AGENTS.md S3 was added: issues are taken as reports, no code is taken from outside, and
  only collaborators open pull requests, by GitHub's `pull_request_creation_policy`.
- A vulnerability is reported through GitHub's private reporting alone, as `SECURITY.md`
  says.
- `main` is protected on GitHub against a forced push and deletion, the owner included.
- Pushing stays the human's to approve, each time, and `scripts/hooks/claude_guard.py`
  still blocks an agent's push from this repository.
- No hosted CI was added: the gate needs two files kept on the owner's machine (AUDITING.md
  §2), and leaving those checks out elsewhere is a rule change of its own.

## Consequences

A fix offered as code is written again here from the report. GitHub's settings are its
owner's to keep; the gate reads none of them. `scripts/audit/documents.py` fails the links
to `SECURITY.md` if it is removed.
