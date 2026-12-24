use std::fmt;
use std::fmt::Display;

/// Error returned by [`AnimationEasing`](crate::AnimationEasing)'s
/// `FromStr` when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAnimationEasing {
    /// The input that did not match a variant name.
    pub input: String,
}

impl Display for UnknownAnimationEasing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unknown animation easing '{}': expected \"linear\", \"ease-in\", \"ease-in-out\", \"ease-out\", \"ease-out-cubic\" or \"ease-out-sine\"",
            self.input
        )
    }
}

impl std::error::Error for UnknownAnimationEasing {}
