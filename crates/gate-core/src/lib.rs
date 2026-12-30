//! What a verification harness decides, apart from how it is called: the stages a
//! repository is checked in, and the verdict on each.

mod stage;
mod verdict;

pub use stage::{Stage, UnknownStage};
pub use verdict::Verdict;
