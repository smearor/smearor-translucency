use crate::names::INTERFACE_NAME;
use crate::names::OBJECT_PATH;
use crate::unknown_property::UnknownProperty;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;
use smearor_commons_daemon::glib_forward::Contract;
use smearor_commons_timing::Milliseconds;
use smearor_translucency::SurfaceBackend;
use smearor_translucency::property_name;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::env;
use smearor_translucency_model::property;
use std::str::FromStr;

/// A property declared by `io.smearor.Surface1` (see
/// `io.smearor.Surface1.xml`). Reads and writes dispatch onto a
/// [`SurfaceBackend`] - a `SmearorTranslucency` or an app-side
/// implementation; the backend's
/// [`SurfaceCapabilities`](smearor_translucency_model::SurfaceCapabilities)
/// gate which properties get declared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SurfaceProperty {
    /// `BackgroundOpacity` (d, readwrite) - alpha of the dedicated
    /// background layer; writes animate.
    BackgroundOpacity,
    /// `BackgroundColor` (s, readwrite) - CSS color string tinting the
    /// backdrop, `''` = theme backdrop; writes animate.
    BackgroundColor,
    /// `ClickThrough` (b, readwrite) - empty input region on the surface.
    ClickThrough,
    /// `ClickThroughRegion` (a(iiii), read) - the surface-coordinate
    /// rectangles still taking input while click-through is on.
    /// Read-only live state reported by the region backend.
    ClickThroughRegion,
    /// `ChildBackgroundOpacity` (d, readwrite) - alpha applied to
    /// descendant backgrounds; writes animate.
    ChildBackgroundOpacity,
    /// `ChildBackgroundColor` (s, readwrite) - explicit descendant
    /// background color, `''` = theme color; writes animate.
    ChildBackgroundColor,
    /// `Animations` (b, readwrite) - animate property transitions.
    Animations,
    /// `AnimationSpeedMs` (t, readwrite) - transition duration.
    AnimationSpeedMs,
    /// `AnimationEasing` (s, readwrite) - `"linear"`, `"ease-in"`,
    /// `"ease-in-out"`, `"ease-out"`, `"ease-out-cubic"` or
    /// `"ease-out-sine"`.
    AnimationEasing,
    /// `Hidden` (b, readwrite) - the surface stays unmapped while the
    /// process runs; daemon-side state keeps serving.
    Hidden,
    /// `SupportedProperties` (as, read) - the property names the
    /// backend declares.
    SupportedProperties,
}

impl SurfaceProperty {
    /// Every declared property - the lookup table `FromStr`,
    /// `from_pspec_name` and the XML-parity test share. The animatable
    /// properties precede `Animations`, so a spawn-time environment
    /// override always lands immediately even when animations get
    /// enabled in the same environment.
    pub(crate) const ALL: &'static [Self] = &[
        Self::BackgroundOpacity,
        Self::BackgroundColor,
        Self::ClickThrough,
        Self::ChildBackgroundOpacity,
        Self::ChildBackgroundColor,
        Self::Animations,
        Self::AnimationSpeedMs,
        Self::AnimationEasing,
        Self::Hidden,
        Self::ClickThroughRegion,
        Self::SupportedProperties,
    ];

    /// The D-Bus property name declared in the interface XML.
    pub(crate) fn dbus_name(&self) -> DBusPropertyName<'static> {
        match self {
            Self::BackgroundOpacity => property::BACKGROUND_OPACITY,
            Self::BackgroundColor => property::BACKGROUND_COLOR,
            Self::ClickThrough => property::CLICK_THROUGH,
            Self::ClickThroughRegion => property::CLICK_THROUGH_REGION,
            Self::ChildBackgroundOpacity => property::CHILD_BACKGROUND_OPACITY,
            Self::ChildBackgroundColor => property::CHILD_BACKGROUND_COLOR,
            Self::Animations => property::ANIMATIONS,
            Self::AnimationSpeedMs => property::ANIMATION_SPEED_MS,
            Self::AnimationEasing => property::ANIMATION_EASING,
            Self::Hidden => property::HIDDEN,
            Self::SupportedProperties => property::SUPPORTED_PROPERTIES,
        }
    }

    /// The GObject property name emitted by `notify` -
    /// `smearor_translucency::property_name`, kebab-case on
    /// `SmearorTranslucency`.
    fn pspec_name(&self) -> PspecName<'static> {
        match self {
            Self::BackgroundOpacity => property_name::BACKGROUND_OPACITY,
            Self::BackgroundColor => property_name::BACKGROUND_COLOR,
            Self::ClickThrough => property_name::CLICK_THROUGH,
            Self::ClickThroughRegion => property_name::CLICK_THROUGH_REGION,
            Self::ChildBackgroundOpacity => property_name::CHILD_BACKGROUND_OPACITY,
            Self::ChildBackgroundColor => property_name::CHILD_BACKGROUND_COLOR,
            Self::Animations => property_name::ANIMATIONS_ENABLED,
            Self::AnimationSpeedMs => property_name::ANIMATION_SPEED_MS,
            Self::AnimationEasing => property_name::ANIMATION_EASING,
            Self::Hidden => property_name::HIDDEN,
            Self::SupportedProperties => property_name::SUPPORTED_PROPERTIES,
        }
    }

    /// Environment variable the process manager injects for this
    /// property at spawn - the shared `smearor_translucency_model::env`
    /// names (`IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`,
    /// `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`, ...).
    pub(crate) fn env_name(&self) -> Option<&'static str> {
        Some(match self {
            Self::BackgroundOpacity => env::IO_SMEAROR_SURFACE_BACKGROUND_OPACITY,
            Self::BackgroundColor => env::IO_SMEAROR_SURFACE_BACKGROUND_COLOR,
            Self::ClickThrough => env::IO_SMEAROR_SURFACE_CLICK_THROUGH,
            Self::ChildBackgroundOpacity => env::IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY,
            Self::ChildBackgroundColor => env::IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR,
            Self::Animations => env::IO_SMEAROR_SURFACE_ANIMATIONS,
            Self::AnimationSpeedMs => env::IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS,
            Self::AnimationEasing => env::IO_SMEAROR_SURFACE_ANIMATION_EASING,
            Self::Hidden => env::IO_SMEAROR_SURFACE_HIDDEN,
            // Read-only live state is reported, not injected.
            Self::ClickThroughRegion | Self::SupportedProperties => return None,
        })
    }

    /// Whether `Properties.Set`/`SetX` accept the property - read-only
    /// report properties are skipped by writers.
    pub(crate) fn is_writable(&self) -> bool {
        !matches!(self, Self::ClickThroughRegion | Self::SupportedProperties)
    }

    /// Parses a `IO_SMEAROR_SURFACE_*` environment value into the
    /// variant `Self::set` consumes; `None` for unparsable input.
    /// Booleans accept `true`/`false`, `1`/`0` and `on`/`off`
    /// (case-insensitive), colors and `AnimationEasing` use their
    /// `FromStr` names, `''` unsets a color.
    pub(crate) fn parse_env(&self, raw: &str) -> Option<Variant> {
        if !self.is_writable() {
            return None;
        }
        Some(match self {
            Self::BackgroundOpacity | Self::ChildBackgroundOpacity => raw.parse::<f64>().ok()?.to_variant(),
            Self::AnimationSpeedMs => raw.parse::<u64>().ok()?.to_variant(),
            Self::AnimationEasing => AnimationEasing::from_str(raw).ok()?.to_string().to_variant(),
            Self::BackgroundColor | Self::ChildBackgroundColor => {
                parse_wire_color(raw)?;
                raw.to_variant()
            }
            Self::ClickThrough | Self::Animations | Self::Hidden => parse_env_bool(raw)?.to_variant(),
            // Guarded by `is_writable` above - read-only properties
            // have no environment override.
            Self::ClickThroughRegion | Self::SupportedProperties => None?,
        })
    }

    /// Current value as a D-Bus variant, read live from `backend` -
    /// the shared dispatch for `Get`, `GetAll` and `PropertiesChanged`
    /// (as [`BackendSource`](crate::backend_source::BackendSource)'s
    /// `ContractSource` impl).
    pub(crate) fn variant(&self, backend: &dyn SurfaceBackend) -> Variant {
        match self {
            Self::BackgroundOpacity => backend.background_opacity().as_f64().to_variant(),
            Self::BackgroundColor => wire_color(backend.background_color()).to_variant(),
            Self::ClickThrough => backend.click_through().to_variant(),
            Self::ClickThroughRegion => backend
                .click_through_region()
                .rects()
                .iter()
                .map(|rect| (rect.min.x, rect.min.y, rect.size.x, rect.size.y))
                .collect::<Vec<(i32, i32, i32, i32)>>()
                .to_variant(),
            Self::ChildBackgroundOpacity => backend.child_background_opacity().as_f64().to_variant(),
            Self::ChildBackgroundColor => wire_color(backend.child_background_color()).to_variant(),
            Self::Animations => backend.animations().to_variant(),
            Self::AnimationSpeedMs => backend.animation_speed_ms().as_u64().to_variant(),
            Self::AnimationEasing => backend.animation_easing().to_string().to_variant(),
            Self::Hidden => backend.hidden().to_variant(),
            Self::SupportedProperties => backend
                .capabilities()
                .supported_properties()
                .map(|name| name.as_str().to_string())
                .collect::<Vec<_>>()
                .to_variant(),
        }
    }

    /// Applies a `org.freedesktop.DBus.Properties.Set` call to
    /// `backend`; `false` when the property is read-only
    /// (`ClickThroughRegion`), the backend does not declare it, or the
    /// variant does not match the declared type (gio reports
    /// `InvalidArgs` to the caller).
    pub(crate) fn set(&self, backend: &dyn SurfaceBackend, value: &Variant) -> bool {
        if !backend.capabilities().supports_property(self.dbus_name()) {
            return false;
        }
        match self {
            // Read-only report property - gio reports the failed set as
            // a read-only property to the caller.
            Self::ClickThroughRegion | Self::SupportedProperties => false,
            Self::BackgroundOpacity => value.get::<Alpha>().is_some_and(|alpha| {
                backend.set_background_opacity(alpha);
                true
            }),
            Self::BackgroundColor => value.get::<String>().is_some_and(|v| match parse_wire_color(&v) {
                Some(color) => {
                    backend.set_background_color(color);
                    true
                }
                None => false,
            }),
            Self::ClickThrough => value.get::<bool>().is_some_and(|v| {
                backend.set_click_through(v);
                true
            }),
            Self::ChildBackgroundOpacity => value.get::<Alpha>().is_some_and(|alpha| {
                backend.set_child_background_opacity(alpha);
                true
            }),
            Self::ChildBackgroundColor => value.get::<String>().is_some_and(|v| match parse_wire_color(&v) {
                Some(color) => {
                    backend.set_child_background_color(color);
                    true
                }
                None => false,
            }),
            Self::Animations => value.get::<bool>().is_some_and(|v| {
                backend.set_animations(v);
                true
            }),
            Self::AnimationSpeedMs => value.get::<u64>().is_some_and(|v| {
                backend.set_animation_speed_ms(Milliseconds::new(v));
                true
            }),
            Self::AnimationEasing => value.get::<String>().is_some_and(|v| {
                let Ok(easing) = v.parse::<AnimationEasing>() else {
                    return false;
                };
                backend.set_animation_easing(easing);
                true
            }),
            Self::Hidden => value.get::<bool>().is_some_and(|v| {
                backend.set_hidden(v);
                true
            }),
        }
    }
}

/// Parses the wire color form into `Option<Color>`: `""` unsets
/// (theme default), otherwise a CSS color string - hex,
/// `rgb()`/`rgba()`, `hsl()`/`hsla()` or a named color. `None` for
/// unparsable input.
fn parse_wire_color(raw: &str) -> Option<Option<Color<f64>>> {
    if raw.is_empty() {
        return Some(None);
    }
    Color::<f64>::from_str(raw).ok().map(Some)
}

/// The wire color form of `color`: hex string for `Some`, `""` for
/// `None`.
fn wire_color(color: Option<Color<f64>>) -> String {
    color.map(|color| color.to_string()).unwrap_or_default()
}

/// `true`/`false`, `1`/`0` or `on`/`off`, case-insensitive.
fn parse_env_bool(raw: &str) -> Option<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" => Some(true),
        "false" | "0" | "off" => Some(false),
        _ => None,
    }
}

impl Contract for SurfaceProperty {
    const INTERFACE_NAME: &'static str = INTERFACE_NAME;
    const OBJECT_PATH: &'static str = OBJECT_PATH;
    const ALL: &'static [Self] = Self::ALL;

    fn dbus_name(&self) -> DBusPropertyName<'static> {
        self.dbus_name()
    }

    fn pspec_name(&self) -> PspecName<'static> {
        self.pspec_name()
    }
}

impl FromStr for SurfaceProperty {
    type Err = UnknownProperty;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|property| property.dbus_name() == name)
            .ok_or_else(|| UnknownProperty(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::SurfaceProperty;
    use smearor_commons_contract::PspecName;
    use smearor_commons_daemon::glib_forward::Contract;
    use std::str::FromStr;

    #[test]
    fn parses_declared_property_names() {
        assert_eq!(SurfaceProperty::from_str("BackgroundOpacity"), Ok(SurfaceProperty::BackgroundOpacity));
        assert_eq!(SurfaceProperty::from_str("ClickThrough"), Ok(SurfaceProperty::ClickThrough));
        assert_eq!(SurfaceProperty::from_str("AnimationEasing"), Ok(SurfaceProperty::AnimationEasing));
    }

    #[test]
    fn rejects_unknown_property_names() {
        assert!(SurfaceProperty::from_str("background-opacity").is_err());
        assert!(SurfaceProperty::from_str("").is_err());
    }

    #[test]
    fn maps_notify_pspec_names() {
        assert_eq!(
            SurfaceProperty::from_pspec_name(&PspecName::new("background-opacity")),
            Some(SurfaceProperty::BackgroundOpacity)
        );
        assert_eq!(SurfaceProperty::from_pspec_name(&PspecName::new("animations-enabled")), Some(SurfaceProperty::Animations));
        assert_eq!(SurfaceProperty::from_pspec_name(&PspecName::new("child")), None);
    }
}
