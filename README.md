# cargo-gate

One verification harness for any Rust repository, written for work done by coding agents.
It runs a repository's checks in stages, records the verdict against the exact content that
was checked, and answers later whether that content has passed. The language and the
compiler stay as they are.

The commands are parsed and nothing is run yet: each one ends in `GATE ERROR` and exit code
2. [ROADMAP.md](ROADMAP.md) says where the work is, and [ARCHITECTURE.md](ARCHITECTURE.md)
what the design is. Contributors, human or agent, start with [AGENTS.md](AGENTS.md).

## Setting up a clone

1. Install the hooks, once per clone:

   ```bash
   git config core.hooksPath scripts/hooks
   ```

2. Install what the gate needs: `rustup` (it selects the toolchain pinned in
   `rust-toolchain.toml`), `cargo-deny`, `betterleaks` and `python3`.
3. Write the two files kept outside the repository: the personal rules (AUDITING.md §2) and
   the local list of forbidden sources (AGENTS.md S2).
4. Run the gate:

   ```bash
   ./scripts/audit/verify_compliance.sh
   ```

## Building

```bash
cargo build --workspace
cargo test --workspace
cargo run -p cargo-gate -- --help
```

## Issues and pull requests

[Issues](https://github.com/akahmys/cargo-gate/issues) are welcome: a bug with the steps
that show it and the result you expected, or a request. Report a vulnerability privately, as
[SECURITY.md](SECURITY.md) says, not in an issue.

Pull requests are not accepted, and only collaborators can open one. The project must hold
no code derived from a copyleft source, and of code written elsewhere that cannot be shown,
however good it is. A fix is written here from an issue's steps and expected result
(AGENTS.md S3).

## Licence

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your
option.
