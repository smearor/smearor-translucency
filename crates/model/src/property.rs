//! The `io.smearor.Surface1` D-Bus property names.
//!
//! One canonical name per property of the interface: the serving side
//! (`smearor-translucency-dbus`) maps them to `ParamSpec`s, proxy
//! callers (process manager, `gdbus`) address them by these literals.
//! Sharing the names prevents drift between server and clients.

use smearor_commons_contract::DBusPropertyName;

/// `BackgroundOpacity` (d) - opacity of the surface backdrop.
pub const BACKGROUND_OPACITY: DBusPropertyName<'static> = DBusPropertyName::new("BackgroundOpacity");

/// `BackgroundColor` (s) - CSS color of the surface backdrop.
pub const BACKGROUND_COLOR: DBusPropertyName<'static> = DBusPropertyName::new("BackgroundColor");

/// `ClickThrough` (b) - pass input through the surface to windows below.
pub const CLICK_THROUGH: DBusPropertyName<'static> = DBusPropertyName::new("ClickThrough");

/// `ClickThroughRegion` (a(iiii), read) - the surface-coordinate
/// rectangles still taking input while `ClickThrough` is on. Read-only
/// properties are not injected - there is no `IO_SMEAROR_SURFACE_*`
/// variable.
pub const CLICK_THROUGH_REGION: DBusPropertyName<'static> = DBusPropertyName::new("ClickThroughRegion");

/// `ChildBackgroundOpacity` (d) - opacity of the child backdrop.
pub const CHILD_BACKGROUND_OPACITY: DBusPropertyName<'static> = DBusPropertyName::new("ChildBackgroundOpacity");

/// `ChildBackgroundColor` (s) - CSS color of the child backdrop.
pub const CHILD_BACKGROUND_COLOR: DBusPropertyName<'static> = DBusPropertyName::new("ChildBackgroundColor");

/// `Animations` (b) - animate opacity transitions.
pub const ANIMATIONS: DBusPropertyName<'static> = DBusPropertyName::new("Animations");

/// `AnimationSpeedMs` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: DBusPropertyName<'static> = DBusPropertyName::new("AnimationSpeedMs");

/// `AnimationEasing` (s) - [`crate::AnimationEasing`]'s `Display` form.
pub const ANIMATION_EASING: DBusPropertyName<'static> = DBusPropertyName::new("AnimationEasing");

/// `Hidden` (b) - the surface stays unmapped while the process runs.
pub const HIDDEN: DBusPropertyName<'static> = DBusPropertyName::new("Hidden");

/// `SupportedProperties` (as, read) - the property names the backend
/// declares. Read-only meta-information: no `IO_SMEAROR_SURFACE_*`
/// variable exists.
pub const SUPPORTED_PROPERTIES: DBusPropertyName<'static> = DBusPropertyName::new("SupportedProperties");
