# Roadmap

Where the work is, what is next, and what is still open. Rules are in the phase documents;
the design is in [ARCHITECTURE.md](ARCHITECTURE.md).

"The prototype" is the harness the tool is built from (ADR-0008). It is not changed before
M5: it is run on a copy.

## 1. Status

Overwritten at the end of every unit of work (PLANNING.md §1). History is in git.

- **Done**: the repository, its harness and licence, verdicts, stages, and argument parsing. No command
  runs a check; each ends in `GATE ERROR`.
- **Next**: Q1 (the dependencies `gate.toml` needs), then the content's hash (M1).
- **Unresolved problems**: none.

## 2. Milestones

Every milestone closes with a retrospective and refactoring (PLANNING.md §7) and a fuzz
round with no finding (TESTING.md T6), before its version is set (TESTING.md V2). No crate
reads untrusted input yet, so there is no fuzz target.

### M0 — Foundations

- [x] The first crates, and `scripts/audit/project.py`
- [x] Choose a licence (ADR-0009)
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** the gate passes and a licence is recorded

### M1 — Run, record, answer

- [ ] The content's hash, from a temporary index
- [ ] `gate.toml`, with own checks as external commands
- [ ] `run` and `status`, with records, stages and a run in progress
- [ ] Memory and CPU limits on a test's process tree
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when**, on a copy of the prototype's repository with its scripts as own
  checks, `run` gives the prototype's verdict on a commit that passed and on each defect
  its self-test plants, and `status` turns `STALE` after an edit

### M2 — Standard checks

- [ ] Each common check moved into the tool, one at a time, and the profile's `base`
- [ ] `selftest`, with a planted defect for every standard check
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** every moved check and the script it replaces agree on sound content
  and on the planted defects, and `push` takes no longer than the prototype

### M3 — Hooks

- [ ] `init` and `hook`: `stop`, `guard`, `pre-commit`, `commit-msg`, `pre-push`
- [ ] The same tasks done with and without `stop`, compared
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** work reported done while failing or unchecked falls by half, and no
  unsound content is answered `PASS`

### M4 — A second repository

- [ ] A repository of another kind, with many checks of its own, on a copy
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** it is held with settings and own checks alone, no exception added to
  a standard check

### M5 — Adoption

- [ ] The prototype's repository switches, by its owner's decision and its own ADR
- [ ] This repository is held by the tool in place of `scripts/audit/`
- [ ] Retrospective and refactoring (PLANNING.md §7)
- [ ] **Accepted when** both have passed `push` with the tool alone

## 3. Open questions and spikes

Each question is answered by a spike's measurement and an ADR, never in passing by an
implementation (PLANNING.md §2). Q1 and Q2 are the human's to decide.

| # | Question | Answered by |
| :--- | :--- | :--- |
| Q1 | Which crates read `gate.toml` and write records (CODING.md Rule 20)? | the human |
| Q2 | When is the tool published on crates.io? | the human |
| Q3 | Do source checks read tokens, as the prototype does, or a syntax tree? | a spike comparing findings on the same sources |
| Q4 | Which of the prototype's limits belong in the profile's `base`? | findings on repositories of several kinds |
| Q5 | How long does a pass that rests on an advisory database stay valid? | the human |
| Q6 | How is an agent without a stop hook brought to ask for `status`? | a trial |

| Spike | What | Answers |
| :--- | :--- | :--- |

## 4. Administrative items still open

- Hosted CI, once `run` checks something (M1): the gate without the two checks that need
  files on the owner's machine (ADR-0010).

## 5. Releases

Each version, per TESTING.md V2 and V3.

| Version | Date | Milestones closed |
| :--- | :--- | :--- |
