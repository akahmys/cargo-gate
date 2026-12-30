# Security

## Reporting a vulnerability

Report a vulnerability privately, through GitHub's private vulnerability reporting:
[open a report](https://github.com/akahmys/cargo-gate/security/advisories/new) from the
repository's Security tab. Do not report one in a public issue.

Say which version or commit, the steps that show it, and what happened. One person
maintains cargo-gate: a report is answered once it is read, and no time is promised.

## What is in scope

- An answer of `PASS` for content that did not pass the stage asked about.
- A name, a path or a file's contents in a checked repository that makes the tool run a
  command the repository's settings do not name.

Out of scope: a command that `gate.toml` names doing harm. Running the tool on a repository
runs that repository's build scripts, tests and own checks, as `cargo test` does, so run it
only on code you trust. The tool is not a sandbox, and its hooks catch oversights, not an
agent set on getting round them.

No command runs a check yet, so there is nothing to misjudge so far.

## Supported versions

There is no release yet. Once there is, the latest alone is fixed.
