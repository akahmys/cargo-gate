# ADR-0007: Copyleft sources are never read, and the owner's other projects are kept in a local list, never named

- **Status**: Accepted
- **Date**: 2026-10-20

## Context

`deny.toml` kept copyleft code out of the dependency graph (ADR-0005), but nothing kept it
out of what an agent read. Code an agent has read can reach the project as a translation
or a memory of how it was written, and its licence comes with it. The owner works on other
projects beside each one made from this template, copyleft ones among them. Writing their
names into a rule or a guard would make every repository name its owner's other work.

Projects already made from the template had added such a rule, a local list outside the
repository read by a Claude Code hook. The human decided that the template carries it, so
that a new project starts with it, and chose one list per project over one list shared by
all of them.

## Decision

- AGENTS.md gained a "Sources" section, loaded every session and handed to every subagent.
  S1: outside code is read only under a licence on `deny.toml`'s allow-list, checked
  before reading; an unknown licence counts as copyleft; papers and public user
  documentation stay readable. S2: never read the source or design documents of a project
  in the owner's local list of forbidden sources; the repository names no other project of
  its owner's.
- The list is per project: `$<NAME>_FORBIDDEN_SOURCES`, or
  `~/.config/<NAME>/forbidden-sources`, `NAME` being written once, in
  `scripts/audit/project.py`.
- `scripts/hooks/provenance_guard.py`, a PreToolUse hook on Read, Grep, Glob, WebFetch,
  NotebookEdit and Bash, blocks a path or URL segment starting with a listed name, outside
  the repository. Its `COPYLEFT` list of third-party copyleft projects backs S1 and is
  empty in the template; each project fills it in for its field.
- The audit fails without the list or with an empty one (`--check`), and
  `scripts/audit/selftest.py` feeds the guard cases with a known answer, with a made-up
  name in a temporary list.

Shown to fire: with the guard made to ignore the list, `scripts/audit/selftest.py` failed
on every case that reads a listed project, and passed once it was restored; `--check`
failed with no list and with an empty one, and passed with one.

## Consequences

Every clone needs its list before the audit passes. A name written another way, a source
reached by a tool the guard does not see, and the repository naming none of the owner's
projects are held by nothing but the rules.
