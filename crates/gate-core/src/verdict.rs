//! The verdict on one stage of one repository's content.

use std::fmt;

/// The answer to "has this content passed this stage?".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// This content has passed the stage.
    Pass,
    /// The code or a test is wrong.
    Fail,
    /// The check could not be made: a missing tool, a timeout, a bad argument.
    Error,
    /// A run is in progress.
    Running,
    /// The content changed after it was checked.
    Stale,
    /// Nothing is recorded.
    None,
}

impl Verdict {
    /// The process exit code that reports this verdict; only [`Verdict::Pass`] is zero.
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Fail => 1,
            Self::Error => 2,
            Self::Running => 3,
            Self::Stale => 4,
            Self::None => 5,
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Error => "ERROR",
            Self::Running => "RUNNING",
            Self::Stale => "STALE",
            Self::None => "NONE",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdicts_have_the_documented_names_and_codes() {
        let documented = [
            (Verdict::Pass, "PASS", 0),
            (Verdict::Fail, "FAIL", 1),
            (Verdict::Error, "ERROR", 2),
            (Verdict::Running, "RUNNING", 3),
            (Verdict::Stale, "STALE", 4),
            (Verdict::None, "NONE", 5),
        ];
        for (verdict, name, code) in documented {
            assert_eq!((verdict.to_string().as_str(), verdict.exit_code()), (name, code));
        }
    }
}
