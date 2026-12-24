use crate::unknown_animation_easing::UnknownAnimationEasing;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_animation::EasingFunction;
use std::fmt;
use std::fmt::Display;
use std::str::FromStr;

/// The easing curve applied by the `set_*_with_animation` setters of
/// `SmearorTranslucency`.
///
/// A curated subset of [`EasingFunction`]: opacity and color fades read
/// best with symmetric or ease-out curves; overshoot curves are
/// deliberately absent - extrapolated alpha gets clamped at `0`/`1`,
/// which reads as a flicker rather than a settle.
///
/// The `Display`/`FromStr` pair carries the wire name used by
/// `io.smearor.Surface1`'s `AnimationEasing` and by the
/// `IO_SMEAROR_SURFACE_ANIMATION_EASING` environment variable.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "glib", derive(glib::Enum), enum_type(name = "SmearorTranslucencyAnimationEasing"))]
pub enum AnimationEasing {
    /// Constant speed.
    Linear,
    /// Slow start and end - the default fade feel.
    #[default]
    EaseInOut,
    /// Slow start, fast finish.
    EaseIn,
    /// Fast start, slow finish.
    EaseOut,
    /// Fast start, very slow finish (cubic) - the classic "arrive" curve.
    EaseOutCubic,
    /// Fast start, very slow finish (sine) - the gentlest curve.
    EaseOutSine,
}

impl AnimationEasing {
    /// Every declared easing - `FromStr`'s lookup table.
    pub const ALL: &'static [Self] = &[
        Self::Linear,
        Self::EaseInOut,
        Self::EaseIn,
        Self::EaseOut,
        Self::EaseOutCubic,
        Self::EaseOutSine,
    ];

    /// The [`EasingFunction`] this variant maps to.
    pub fn easing_function(&self) -> EasingFunction {
        match self {
            Self::Linear => EasingFunction::Linear,
            Self::EaseInOut => EasingFunction::EaseInOut,
            Self::EaseIn => EasingFunction::EaseIn,
            Self::EaseOut => EasingFunction::EaseOut,
            Self::EaseOutCubic => EasingFunction::EaseOutCubic,
            Self::EaseOutSine => EasingFunction::EaseOutSine,
        }
    }
}

impl Display for AnimationEasing {
    /// Canonical string form: `"linear"`, `"ease-in-out"`, `"ease-in"`,
    /// `"ease-out"`, `"ease-out-cubic"` or `"ease-out-sine"`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Linear => "linear",
            Self::EaseInOut => "ease-in-out",
            Self::EaseIn => "ease-in",
            Self::EaseOut => "ease-out",
            Self::EaseOutCubic => "ease-out-cubic",
            Self::EaseOutSine => "ease-out-sine",
        })
    }
}

impl FromStr for AnimationEasing {
    type Err = UnknownAnimationEasing;

    /// Parses [`AnimationEasing`]'s `Display` form.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|easing| easing.to_string() == name)
            .ok_or_else(|| UnknownAnimationEasing { input: name.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationEasing;
    use std::str::FromStr;

    #[test]
    fn display_and_from_str_round_trip() {
        for easing in AnimationEasing::ALL {
            assert_eq!(AnimationEasing::from_str(&easing.to_string()), Ok(*easing));
        }
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(AnimationEasing::from_str("bounce").is_err());
        assert!(AnimationEasing::from_str("").is_err());
    }

    #[test]
    fn serde_uses_kebab_case() {
        assert_eq!(serde_json::to_string(&AnimationEasing::EaseOutCubic).unwrap(), "\"ease-out-cubic\"");
    }
}
