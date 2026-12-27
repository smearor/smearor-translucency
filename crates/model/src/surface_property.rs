use crate::AnimationEasing;
use crate::InvalidSurfaceProperty;
use crate::SurfaceRegion;
use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_timing::Milliseconds;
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
    BackgroundOpacity(Alpha),
    /// `BackgroundColor` (s) - color of the surface backdrop; the
    /// empty wire string carries `None` ("unset").
    BackgroundColor(Option<Color<f64>>),
    /// `ClickThrough` (b) - pass input through the surface to windows below.
    ClickThrough(bool),
    /// `ClickThroughRegion` (a(iiii), read) - the surface-coordinate
    /// rectangles still taking input while `ClickThrough` is on; the
    /// wire-string form is `"x,y,w,h;x,y,w,h"` (empty = empty region).
    ClickThroughRegion(SurfaceRegion),
    /// `ChildBackgroundOpacity` (d) - opacity of the child backdrop.
    ChildBackgroundOpacity(Alpha),
    /// `ChildBackgroundColor` (s) - color of the child backdrop; the
    /// empty wire string carries `None` ("unset").
    ChildBackgroundColor(Option<Color<f64>>),
    /// `Animations` (b) - animate opacity transitions.
    Animations(bool),
    /// `AnimationSpeedMs` (t) - transition duration in milliseconds.
    AnimationSpeedMs(Milliseconds),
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
            Self::ClickThroughRegion(_) => property::CLICK_THROUGH_REGION,
            Self::ChildBackgroundOpacity(_) => property::CHILD_BACKGROUND_OPACITY,
            Self::ChildBackgroundColor(_) => property::CHILD_BACKGROUND_COLOR,
            Self::Animations(_) => property::ANIMATIONS,
            Self::AnimationSpeedMs(_) => property::ANIMATION_SPEED_MS,
            Self::AnimationEasing(_) => property::ANIMATION_EASING,
        }
    }

    /// Whether `Properties.Set` accepts this property - read-only
    /// report properties like `ClickThroughRegion` are skipped by
    /// writers (process manager forwarding) rather than rejected by
    /// each consumer.
    pub fn is_writable(&self) -> bool {
        !matches!(self, Self::ClickThroughRegion(_))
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
                .parse::<Alpha>()
                .map(Self::BackgroundOpacity)
                .map_err(|_| invalid(property::BACKGROUND_OPACITY)),
            property::BACKGROUND_COLOR => parse_color(value).map(Self::BackgroundColor).ok_or_else(|| invalid(property::BACKGROUND_COLOR)),
            property::CLICK_THROUGH => parse_flag(value).map(Self::ClickThrough).ok_or_else(|| invalid(property::CLICK_THROUGH)),
            property::CLICK_THROUGH_REGION => value
                .parse::<SurfaceRegion>()
                .map(Self::ClickThroughRegion)
                .map_err(|_| invalid(property::CLICK_THROUGH_REGION)),
            property::CHILD_BACKGROUND_OPACITY => value
                .parse::<Alpha>()
                .map(Self::ChildBackgroundOpacity)
                .map_err(|_| invalid(property::CHILD_BACKGROUND_OPACITY)),
            property::CHILD_BACKGROUND_COLOR => parse_color(value)
                .map(Self::ChildBackgroundColor)
                .ok_or_else(|| invalid(property::CHILD_BACKGROUND_COLOR)),
            property::ANIMATIONS => parse_flag(value).map(Self::Animations).ok_or_else(|| invalid(property::ANIMATIONS)),
            property::ANIMATION_SPEED_MS => value
                .parse::<Milliseconds>()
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
            Self::BackgroundColor(color) | Self::ChildBackgroundColor(color) => match color {
                Some(color) => color.fmt(f),
                None => Ok(()),
            },
            Self::ClickThrough(flag) | Self::Animations(flag) => flag.fmt(f),
            Self::ClickThroughRegion(region) => region.fmt(f),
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

/// Parses `value` as an optional [`Color`]: the empty wire string
/// carries `None` ("unset"), anything else must parse as a color.
fn parse_color(value: &str) -> Option<Option<Color<f64>>> {
    if value.is_empty() {
        return Some(None);
    }
    value.parse::<Color<f64>>().ok().map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Rectangle;

    /// `dbus_name`/`Display` round-trip through `from_wire`.
    #[test]
    fn test_from_wire_round_trip() {
        for property in [
            SurfaceProperty::BackgroundOpacity(Alpha::new(0.7)),
            SurfaceProperty::BackgroundColor(Some("#102030".parse().unwrap())),
            SurfaceProperty::ClickThrough(true),
            SurfaceProperty::ClickThroughRegion(SurfaceRegion::from(vec![Rectangle::from_xywh(23, 24, 1924, 38)])),
            SurfaceProperty::ChildBackgroundOpacity(Alpha::new(0.5)),
            SurfaceProperty::ChildBackgroundColor(Some("#203040".parse().unwrap())),
            SurfaceProperty::Animations(false),
            SurfaceProperty::AnimationSpeedMs(Milliseconds::new(250)),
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
