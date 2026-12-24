use thiserror::Error;

/// Error returned by [`AnimationEasing`](crate::AnimationEasing)'s
/// `FromStr` when the input names no variant.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown animation easing '{input}': expected \"linear\", \"ease-in\", \"ease-in-out\", \"ease-out\", \"ease-out-cubic\" or \"ease-out-sine\"")]
pub struct UnknownAnimationEasing {
    /// The input that did not match a variant name.
    pub input: String,
}
