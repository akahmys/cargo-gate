//! The command line, read into a [`Command`].

use std::fmt;

use gate_core::{Stage, UnknownStage};
use thiserror::Error;

/// What `--help` prints.
pub const USAGE: &str = "\
Usage: cargo gate <command>

  init                                 add the settings and hooks that are missing
  run [--stage <stage>] [-p <crate>]   check, and record the verdict
  status [--stage <stage>]             the recorded verdict on the content as it stands
  selftest [<check>]                   show that a check finds the defect it guards against
  hook <hook>                          called by an agent's or git's hook

Stages: quick, done (the default), push, milestone
Hooks:  stop, guard, pre-commit, commit-msg, pre-push
Exit:   0 PASS, 1 FAIL, 2 ERROR, 3 RUNNING, 4 STALE, 5 NONE";

/// What a run covers.
#[derive(Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every crate.
    Workspace,
    /// One crate, by its package name.
    Package(String),
}

/// Which checks a self-test covers.
#[derive(Debug, PartialEq, Eq)]
pub enum Checks {
    /// Every check.
    All,
    /// One check, by name.
    One(String),
}

/// The event a hook answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hook {
    /// An agent is about to report its work done.
    Stop,
    /// An agent is about to run a command.
    Guard,
    /// Git is about to commit.
    PreCommit,
    /// Git has a commit message to check.
    CommitMsg,
    /// Git is about to push.
    PrePush,
}

/// One invocation.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Print the usage.
    Help,
    /// Add the settings and hooks that are missing.
    Init,
    /// Check, and record the verdict.
    Run {
        /// The stage to run.
        stage: Stage,
        /// What the run covers.
        scope: Scope,
    },
    /// Answer from the records.
    Status {
        /// The stage asked about.
        stage: Stage,
    },
    /// Show that checks find the defects they guard against.
    Selftest(Checks),
    /// Answer a hook.
    Hook(Hook),
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Help => "help",
            Self::Init => "init",
            Self::Run { .. } => "run",
            Self::Status { .. } => "status",
            Self::Selftest(_) => "selftest",
            Self::Hook(_) => "hook",
        })
    }
}

/// A command line that asks for nothing the tool does.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum UsageError {
    /// No command was given.
    #[error("no command given")]
    NoCommand,
    /// The command is not one of the tool's.
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    /// The hook is not one of the tool's.
    #[error("unknown hook `{0}`")]
    UnknownHook(String),
    /// The stage is not one of the tool's.
    #[error(transparent)]
    UnknownStage(#[from] UnknownStage),
    /// An option or a command came without its value.
    #[error("`{0}` needs a value")]
    MissingValue(&'static str),
    /// An option was given twice.
    #[error("`{0}` is given twice")]
    Repeated(&'static str),
    /// An argument the command does not take.
    #[error("unexpected argument `{0}`")]
    Unexpected(String),
}

/// Reads the arguments after the program's name.
///
/// # Errors
///
/// [`UsageError`] when they are not a command the tool has, whole and with nothing over.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, UsageError> {
    let mut args = args.into_iter().peekable();
    // `cargo gate run` calls `cargo-gate gate run`; `cargo-gate run` calls it without.
    args.next_if(|first| first == "gate");
    let name = args.next().ok_or(UsageError::NoCommand)?;
    let command = match name.as_str() {
        "help" | "--help" | "-h" => Command::Help,
        "init" => Command::Init,
        "run" => {
            let (stage, scope) = options(&mut args, true)?;
            Command::Run { stage, scope }
        }
        "status" => Command::Status { stage: options(&mut args, false)?.0 },
        "selftest" => Command::Selftest(match args.next() {
            Some(check) if check.starts_with('-') => return Err(UsageError::Unexpected(check)),
            Some(check) => Checks::One(check),
            None => Checks::All,
        }),
        "hook" => Command::Hook(hook(&args.next().ok_or(UsageError::MissingValue("hook"))?)?),
        _ => return Err(UsageError::UnknownCommand(name)),
    };
    args.next().map_or(Ok(command), |extra| Err(UsageError::Unexpected(extra)))
}

/// Reads `--stage`, and `-p` where the command takes it.
fn options(
    args: &mut impl Iterator<Item = String>,
    takes_package: bool,
) -> Result<(Stage, Scope), UsageError> {
    let (mut stage, mut package) = (None, None);
    while let Some(arg) = args.next() {
        let (option, slot) = match arg.as_str() {
            "--stage" => ("--stage", &mut stage),
            "-p" if takes_package => ("-p", &mut package),
            _ => return Err(UsageError::Unexpected(arg)),
        };
        let value = args.next().filter(|v| !v.starts_with('-'));
        if slot.replace(value.ok_or(UsageError::MissingValue(option))?).is_some() {
            return Err(UsageError::Repeated(option));
        }
    }
    let stage = stage.map_or(Ok(Stage::Done), |name| name.parse())?;
    Ok((stage, package.map_or(Scope::Workspace, Scope::Package)))
}

fn hook(name: &str) -> Result<Hook, UsageError> {
    match name {
        "stop" => Ok(Hook::Stop),
        "guard" => Ok(Hook::Guard),
        "pre-commit" => Ok(Hook::PreCommit),
        "commit-msg" => Ok(Hook::CommitMsg),
        "pre-push" => Ok(Hook::PrePush),
        other => Err(UsageError::UnknownHook(other.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Command, UsageError> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn cargo_and_a_direct_call_read_the_same() {
        let expected = Ok(Command::Status { stage: Stage::Push });
        assert_eq!(read("gate status --stage push"), expected);
        assert_eq!(read("status --stage push"), expected);
    }

    #[test]
    fn a_run_covers_the_workspace_at_done_unless_told_otherwise() {
        assert_eq!(read("run"), Ok(Command::Run { stage: Stage::Done, scope: Scope::Workspace }));
        assert_eq!(
            read("run -p some-crate --stage quick"),
            Ok(Command::Run {
                stage: Stage::Quick,
                scope: Scope::Package("some-crate".to_owned())
            })
        );
    }

    #[test]
    fn every_documented_hook_is_read() {
        for (name, hook) in [
            ("stop", Hook::Stop),
            ("guard", Hook::Guard),
            ("pre-commit", Hook::PreCommit),
            ("commit-msg", Hook::CommitMsg),
            ("pre-push", Hook::PrePush),
        ] {
            assert_eq!(read(&format!("hook {name}")), Ok(Command::Hook(hook)));
        }
    }

    #[test]
    fn a_selftest_covers_every_check_or_the_one_named() {
        assert_eq!(read("selftest"), Ok(Command::Selftest(Checks::All)));
        let one = Checks::One("recursion".to_owned());
        assert_eq!(read("selftest recursion"), Ok(Command::Selftest(one)));
    }

    #[test]
    fn what_is_not_understood_is_an_error_that_names_it() {
        let unexpected = |arg: &str| Err(UsageError::Unexpected(arg.to_owned()));
        assert_eq!(read(""), Err(UsageError::NoCommand));
        assert_eq!(read("gate"), Err(UsageError::NoCommand));
        assert_eq!(read("check"), Err(UsageError::UnknownCommand("check".to_owned())));
        assert_eq!(read("hook post-merge"), Err(UsageError::UnknownHook("post-merge".to_owned())));
        assert_eq!(read("hook"), Err(UsageError::MissingValue("hook")));
        assert_eq!(read("run --stage"), Err(UsageError::MissingValue("--stage")));
        assert_eq!(read("run --stage -p x"), Err(UsageError::MissingValue("--stage")));
        assert_eq!(read("run -p a -p b"), Err(UsageError::Repeated("-p")));
        assert_eq!(read("status -p a"), unexpected("-p"));
        assert_eq!(read("init now"), unexpected("now"));
        assert_eq!(read("selftest --all"), unexpected("--all"));
    }
}
