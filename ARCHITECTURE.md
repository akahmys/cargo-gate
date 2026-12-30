# Architecture

The design as it is now. Why each part is this shape is in [docs/adr/](docs/adr/README.md);
a change to it goes through an ADR first (PLANNING.md §2). What is built so far is
ROADMAP.md §1.

## 1. Purpose and scope

`cargo-gate` is one verification harness for any Rust repository (ADR-0008). A coding agent
ends its work on a recorded verdict, not on its reading of a tool's output.

It is not a compiler, a dialect of Rust, or an agent: it holds no language model, and it
suggests repairs without applying them. A check exists only where a standard lint or tool
cannot say the same.

## 2. Layers of the tool

| Layer | Contents | Kept in |
| :--- | :--- | :--- |
| Runner | Stages, records, queries, resource limits, the self-test | the tool |
| Standard checks | Lints, recursion, exceptions, the test list, dependencies, secrets | the tool |
| Profile | Which checks apply, at which limits, under a version | the tool |
| Settings | Layer order, files allowed `unsafe`, limits, in `gate.toml` | each repository |
| Own checks | External commands, counted in the same verdict | each repository |

| Crate | Contents |
| :--- | :--- |
| `gate-core` | Verdicts and stages; the runner, checks and profile are added here |
| `cargo-gate` | The command: reads arguments, prints, and sets the exit code |

The dependency order between crates is CODING.md Rule 11, listed in
`scripts/audit/project.py`.

## 3. Commands

```
cargo gate init
cargo gate run [--stage quick|done|push|milestone] [-p <crate>]
cargo gate status [--stage quick|done|push|milestone]
cargo gate selftest [<check>]
cargo gate hook stop|guard|pre-commit|commit-msg|pre-push
```

`run` checks and records. `status` runs nothing and answers for the content as it stands.
The stage is `done` when none is given.

| Stage | When | Checks |
| :--- | :--- | :--- |
| `quick` | While editing | Settings against the profile; clippy on the changed crates |
| `done` | Before work is reported done | Formatting, source checks, the test list; tests of the changed crates and those that depend on them |
| `push` | Before a push | Every test, features, dependencies, secrets, API compatibility, the self-test, own checks |
| `milestone` | Closing a milestone | Full mutation testing, Miri, fuzzing |

A stage includes those before it.

## 4. Verdicts

| Verdict | Meaning | Exit code |
| :--- | :--- | :--- |
| `PASS` | This content has passed the stage | 0 |
| `FAIL` | The code or a test is wrong | 1 |
| `ERROR` | The check could not be made: a missing tool, a timeout, a bad argument | 2 |
| `RUNNING` | A run is in progress | 3 |
| `STALE` | The content changed after it was checked | 4 |
| `NONE` | Nothing is recorded | 5 |

The last line of output starts with `GATE` and the verdict. What cannot be established is
never `PASS`: a missing tool, no input read and an interrupted run are each `ERROR`.

## 5. Records

- One record per check, keyed by the hash of the files the check reads, its scope and
  settings, and the versions of the tool, the check and `rustc`. A check that does not say
  what it reads is taken to read every file.
- The content's hash comes from a temporary git index and `git write-tree`, so it covers
  untracked files, leaves the real index alone, and is the same before and after a commit.
- A stage is `PASS` only when every check in it holds a valid pass. A run limited to one
  crate records that crate alone.
- A run whose content differs between its start and its end does not pass.
- Records live in `target/gate/`. Losing them gives `NONE`. CI ignores them and checks
  again.

## 6. Repository layout

```
./
├── AGENTS.md, ARCHITECTURE.md, ROADMAP.md, README.md
├── PLANNING.md, CODING.md, TESTING.md, AUDITING.md
├── SECURITY.md, LICENSE-MIT, LICENSE-APACHE
├── Cargo.toml, Cargo.lock, rust-toolchain.toml, clippy.toml, rustfmt.toml,
│   deny.toml, .betterleaks.toml
├── .claude/settings.json        # Claude Code: the guard hook
├── docs/adr/                    # decision records
├── scripts/audit/               # the audit, and project.py, its settings
├── scripts/hooks/               # git and Claude Code hooks
├── crates/                      # every workspace member but xtask
├── xtask/                       # project tooling, when there is any
├── spikes/                      # throwaway prototypes, never in the build
├── fuzz/                        # cargo-fuzz targets, outside the workspace (ADR-0006)
├── target/, out/                # build and run output, git-ignored
```
