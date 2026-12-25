use crate::AnimationEasing;
use crate::InvalidSurfaceProperty;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// One `io.smearor.Surface1` property together with its value - the
/// typed counterpart of the `(property-name, value)` pairs carried by
/// `Properties.GetAll`/`Set` and `a{sv}` reports.
///
/// [`SurfaceProperty::dbus_name`] maps to the interface's D-Bus name,
/// [`Display`] renders the value's wire-string form (the same spelling
/// `IO_SMEAROR_SURFACE_*` consumers accept); [`SurfaceProperty::from_wire`]
/// is the fallible inverse. Adding a contract property is a compile
/// error in every `match` over this enum - there is no stringly-typed
/// fallback path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum SurfaceProperty {
    /// `BackgroundOpacity` (d) - opacity of the surface backdrop.
    BackgroundOpacity(f64),
    /// `BackgroundColor` (s) - CSS color of the surface backdrop.
    BackgroundColor(String),
    /// `ClickThrough` (b) - pass input through the surface to windows below.
    ClickThrough(bool),
    /// `ChildBackgroundOpacity` (d) - opacity of the child backdrop.
    ChildBackgroundOpacity(f64),
    /// `ChildBackgroundColor` (s) - CSS color of the child backdrop.
    ChildBackgroundColor(String),
    /// `Animations` (b) - animate opacity transitions.
    Animations(bool),
    /// `AnimationSpeedMs` (t) - transition duration in milliseconds.
    AnimationSpeedMs(u64),
    /// `AnimationEasing` (s) - the transition timing curve.
    AnimationEasing(AnimationEasing),
}

impl SurfaceProperty {
    /// The property's D-Bus name on `io.smearor.Surface1`.
    pub fn dbus_name(&self) -> &'static str {
        match self {
            Self::BackgroundOpacity(_) => property::BACKGROUND_OPACITY,
            Self::BackgroundColor(_) => property::BACKGROUND_COLOR,
            Self::ClickThrough(_) => property::CLICK_THROUGH,
            Self::ChildBackgroundOpacity(_) => property::CHILD_BACKGROUND_OPACITY,
            Self::ChildBackgroundColor(_) => property::CHILD_BACKGROUND_COLOR,
            Self::Animations(_) => property::ANIMATIONS,
            Self::AnimationSpeedMs(_) => property::ANIMATION_SPEED_MS,
            Self::AnimationEasing(_) => property::ANIMATION_EASING,
        }
    }

    /// Parses a `property`/`value` pair into the typed property - the
    /// inverse of [`Self::dbus_name`] + [`Display`]. Booleans accept
    /// `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive) - the same
    /// spellings `IO_SMEAROR_SURFACE_*` consumers accept.
    pub fn from_wire(property_name: &str, value: &str) -> Result<Self, InvalidSurfaceProperty> {
        let invalid = |name: &'static str| InvalidSurfaceProperty::InvalidValue {
            property: name,
            value: value.to_string(),
        };
        match property_name {
            property::BACKGROUND_OPACITY => value
                .parse::<f64>()
                .map(Self::BackgroundOpacity)
                .map_err(|_| invalid(property::BACKGROUND_OPACITY)),
            property::BACKGROUND_COLOR => Ok(Self::BackgroundColor(value.to_string())),
            property::CLICK_THROUGH => parse_flag(value).map(Self::ClickThrough).ok_or_else(|| invalid(property::CLICK_THROUGH)),
            property::CHILD_BACKGROUND_OPACITY => value
                .parse::<f64>()
                .map(Self::ChildBackgroundOpacity)
                .map_err(|_| invalid(property::CHILD_BACKGROUND_OPACITY)),
            property::CHILD_BACKGROUND_COLOR => Ok(Self::ChildBackgroundColor(value.to_string())),
            property::ANIMATIONS => parse_flag(value).map(Self::Animations).ok_or_else(|| invalid(property::ANIMATIONS)),
            property::ANIMATION_SPEED_MS => value
                .parse::<u64>()
                .map(Self::AnimationSpeedMs)
                .map_err(|_| invalid(property::ANIMATION_SPEED_MS)),
            property::ANIMATION_EASING => AnimationEasing::from_str(value)
                .map(Self::AnimationEasing)
                .map_err(|_| invalid(property::ANIMATION_EASING)),
            _ => Err(InvalidSurfaceProperty::UnknownName(property_name.to_string())),
        }
    }
}

impl Display for SurfaceProperty {
    /// The value's wire-string form - the same spelling
    /// `IO_SMEAROR_SURFACE_*` consumers accept.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BackgroundOpacity(opacity) | Self::ChildBackgroundOpacity(opacity) => opacity.fmt(f),
            Self::BackgroundColor(color) | Self::ChildBackgroundColor(color) => color.fmt(f),
            Self::ClickThrough(flag) | Self::Animations(flag) => flag.fmt(f),
            Self::AnimationSpeedMs(milliseconds) => milliseconds.fmt(f),
            Self::AnimationEasing(easing) => easing.fmt(f),
        }
    }
}

/// The boolean spellings `io.smearor.*` consumers accept:
/// `true`/`false`, `1`/`0`, `on`/`off`, case-insensitive.
fn parse_flag(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            SurfaceProperty::BackgroundOpacity(0.7),
            SurfaceProperty::BackgroundColor("#102030".to_string()),
            SurfaceProperty::ClickThrough(true),
            SurfaceProperty::ChildBackgroundOpacity(0.5),
            SurfaceProperty::ChildBackgroundColor("#203040".to_string()),
            SurfaceProperty::Animations(false),
            SurfaceProperty::AnimationSpeedMs(250),
            SurfaceProperty::AnimationEasing(AnimationEasing::EaseOut),
        ] {
            let parsed = SurfaceProperty::from_wire(property.dbus_name(), &property.to_string()).expect("parses");
            assert_eq!(parsed, property);
        }
    }

    /// Unknown names and malformed values are rejected distinctly.
    #[test]
    fn test_from_wire_rejects() {
        assert_eq!(
            SurfaceProperty::from_wire("NoSuchProperty", "x"),
            Err(InvalidSurfaceProperty::UnknownName("NoSuchProperty".to_string()))
        );
        assert_eq!(
            SurfaceProperty::from_wire("ClickThrough", "maybe"),
            Err(InvalidSurfaceProperty::InvalidValue {
                property: "ClickThrough",
                value: "maybe".to_string()
            })
        );
    }
}
