# Auditing

> **Phase: audit.** What is checked mechanically, and by what. The rules themselves are in
> [CODING.md](CODING.md) and [TESTING.md](TESTING.md).

One script runs everything, the tests last: [`scripts/audit/verify_compliance.sh`](scripts/audit/verify_compliance.sh).
It must end `=== AUDIT PASSED ===`. It needs `cargo`, `cargo-deny`, `betterleaks`,
`python3` and `git`, and stops if one is missing. It runs with `RUSTFLAGS` empty, which
overrides `rustflags` in any cargo configuration, so no configuration outside the
repository can switch a lint off.

Not in it: running the fuzzer, which builds on nightly; TESTING.md T6 says when it runs.

The project's own settings (its name, application crates, crates that read untrusted input,
targets) are in [`scripts/audit/project.py`](scripts/audit/project.py), read by the script
and by `workspace.py` and `source.py`.

## 1. The steps

Derive the list rather than trusting this table:

```bash
grep -E '^echo "\[' scripts/audit/verify_compliance.sh
```

| Step | Rules |
| :--- | :--- |
| Toolchain: `rust-version`, `rust-toolchain.toml` and the running `rustc` agree | — |
| `scripts/audit/workspace.py`: members, lint inheritance, layer order, version, dependency inheritance, `rustflags`, the fuzzer's reach | 4, 11, 19, 20, L1, V1, V3, T6 |
| `cargo clippy --workspace --all-targets -- -D warnings`, with the lints in `Cargo.toml` and the bans in `clippy.toml` | 1, 6, 7, 9, 10, 16, 17, 18, 19 |
| clippy's panic lints over `--lib --bins`, filtered by `scripts/audit/lint_filter.py` | 2 |
| `scripts/audit/source.py`: asserts, recursion and the lints an exception names, in production code | 2, 15, 18, 19 |
| clippy's `indexing_slicing` over each crate in `UNTRUSTED_INPUT`, its findings kept to that crate's files by `scripts/audit/lint_filter.py --under` | 3 |
| grep for `String` and `anyhow` errors | 8 |
| grep for `filter_map(Result::ok)` and its forms | 9 |
| `cargo fmt --all --check` | 10 |
| `cargo tree … -i cc` per member and target | 12 |
| test files in `src/` and `#[ignore]` reasons | T1 |
| `scripts/audit/documents.py`, and `cargo doc` with warnings denied | AGENTS.md writing rules 1, 2, 6, and no `CLAUDE.md`; Rule 10 |
| `cargo deny check` | 13 |
| `scripts/hooks/provenance_guard.py --check`: the local list of forbidden sources exists and names a project | S2 |
| hooks installed; betterleaks over the tree and the history, personal rules, `scripts/audit/paths.py` | 14 |
| `scripts/audit/selftest.py`: the provenance guard fed cases it must block and cases it must pass, and the rule its message names | S1, S2 |
| `cargo test --workspace` | TESTING.md §4 |

**Two traps the script guards against.** A path in `clippy.toml` that resolves to nothing
is a warning `-D warnings` does not promote, so the ban silently does nothing; the script
fails on it. A crate without `[lints] workspace = true` escapes every lint, `forbid`
included; `workspace.py` fails on it.

**A step that finds nothing must be shown to find something.** After changing a check,
break the rule once and watch the step fail (TESTING.md T3).

## 2. Secrets, personal data, paths outside the project, and forbidden sources

[`betterleaks`](.betterleaks.toml) runs in three places:

| Where | Reads |
| :--- | :--- |
| `scripts/hooks/pre-commit` | the staged change; also runs `paths.py` |
| `scripts/hooks/commit-msg` | the commit message; `commit_msg_check.py` also requires English, and an ADR for a rule change (AGENTS.md) |
| the audit | the working tree and the whole history; with the personal rules also every commit message and author |

**Getting round the hooks.** The audit fails while `core.hooksPath` is not `scripts/hooks`.
In Claude Code, [`.claude/settings.json`](.claude/settings.json) runs
`scripts/hooks/claude_guard.py` before every shell command, which blocks skipping the
hooks, a change to `core.hooksPath`, and pushing. A command written another way can pass
the guard; the history scan is the backstop.

**Forbidden sources.** The same file runs `scripts/hooks/provenance_guard.py` before every
read, search and fetch, and every shell command. It blocks a path or URL naming a source
AGENTS.md S2 forbids, a project in the owner's local list, kept outside the repository so
that it names no other project of the owner's; or one of the copyleft projects in the
guard's `COPYLEFT` list (S1), empty until a project fills it in. It matches names only, so
no directory on any machine is written into the repository; paths inside the repository
pass. In a shell command it matches the local list only, since the shell also runs the
listed tools. Its message names the rule that applies, S2 for the local list and S1 for
the rest. Nothing backs it up: what was read leaves no trace in the tree.

**The guard is itself checked.** `scripts/audit/selftest.py` feeds it cases with a known
answer, using a made-up name in a temporary local list, so a pattern that has stopped
matching fails the audit instead of passing every call. Its probes are built at run time,
since written out they would trip `paths.py`.

Install the hooks once per clone:

```bash
git config core.hooksPath scripts/hooks
```

**Everything fails closed.** A missing `betterleaks` or a missing personal rule file stops
the commit and fails the audit, and a missing or empty local list of forbidden sources
fails the audit; nothing is skipped silently.

**`.betterleaks.toml` extends the default rules** (`[extend] useDefault = true`); without
that line the file's own rules are the only ones. The audit fails when fewer than 100
rules load. It adds one rule, `path-outside-project`, for absolute paths into a home or
temporary directory. A relative path that leads outside the root is found by
`scripts/audit/paths.py`, which resolves each relative path against the file holding it.

**Personal data** (the owner's name) is matched by rules kept outside the repository,
because a committed rule naming a person leaks the name. The file is `$PERSONAL_LEAKS`,
or by default `~/.config/betterleaks/personal.toml`.

## 3. Licences and advisories (`cargo-deny`)

[`deny.toml`](deny.toml) is the one place the licence allow-list is written: permissive
licences only (ADR-0005). `cargo deny check` also fails on a known advisory, an unknown
registry or git source, and a wildcard version. Advisories need the network to refresh
their database.

An *unmatched license allowance* warning means no dependency uses that licence. It is
expected while the dependency tree is small.
