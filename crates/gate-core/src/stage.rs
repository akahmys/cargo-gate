//! The stages a repository is checked in, each including those before it.

use std::fmt;
use std::str::FromStr;

use thiserror::Error;

/// When a set of checks is run. Stages are ordered, and a later one includes the earlier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    /// While editing.
    Quick,
    /// Before work is reported done.
    Done,
    /// Before a push.
    Push,
    /// Closing a milestone.
    Milestone,
}

impl Stage {
    /// Whether running this stage also runs the checks of `other`.
    #[must_use]
    pub fn includes(self, other: Self) -> bool {
        other <= self
    }
}

/// A name that is no stage's.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("unknown stage `{0}`: expected quick, done, push or milestone")]
pub struct UnknownStage(pub String);

impl FromStr for Stage {
    type Err = UnknownStage;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "quick" => Ok(Self::Quick),
            "done" => Ok(Self::Done),
            "push" => Ok(Self::Push),
            "milestone" => Ok(Self::Milestone),
            other => Err(UnknownStage(other.to_owned())),
        }
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Quick => "quick",
            Self::Done => "done",
            Self::Push => "push",
            Self::Milestone => "milestone",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const IN_ORDER: [Stage; 4] = [Stage::Quick, Stage::Done, Stage::Push, Stage::Milestone];

    #[test]
    fn a_stage_reads_back_from_its_name() {
        for stage in IN_ORDER {
            assert_eq!(stage.to_string().parse(), Ok(stage));
        }
    }

    #[test]
    fn a_misspelt_stage_is_an_error_that_names_it() {
        assert_eq!("Done".parse::<Stage>(), Err(UnknownStage("Done".to_owned())));
    }

    #[test]
    fn a_stage_includes_itself_and_the_earlier_ones_only() {
        for (i, later) in IN_ORDER.iter().enumerate() {
            for (j, earlier) in IN_ORDER.iter().enumerate() {
                assert_eq!(later.includes(*earlier), j <= i, "{later} includes {earlier}");
            }
        }
    }
}
