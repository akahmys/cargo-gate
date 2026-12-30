//! `cargo gate`: one verification harness for any Rust repository.
#![expect(clippy::print_stdout, reason = "the verdict is the command's output")]

mod args;

use std::ffi::OsString;
use std::process::ExitCode;

use args::Command;
use gate_core::Verdict;

fn main() -> ExitCode {
    let (verdict, detail) = answer(std::env::args_os().skip(1));
    println!("{detail}");
    ExitCode::from(verdict.exit_code())
}

/// The verdict on one invocation, and the text to print, its last line the verdict's.
fn answer(args: impl Iterator<Item = OsString>) -> (Verdict, String) {
    let args: Result<Vec<String>, OsString> = args.map(OsString::into_string).collect();
    let error = match args.map(args::parse) {
        Ok(Ok(Command::Help)) => return (Verdict::Pass, args::USAGE.to_owned()),
        Ok(Ok(command)) => format!("`{command}` is not implemented yet"),
        Ok(Err(usage)) => format!("{usage} (see cargo gate --help)"),
        Err(argument) => format!("the argument {} is not UTF-8", argument.display()),
    };
    (Verdict::Error, format!("GATE {} {error}", Verdict::Error))
}
