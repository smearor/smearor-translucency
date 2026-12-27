//! The `io.smearor.Surface1` D-Bus property names.
//!
//! One canonical name per property of the interface: the serving side
//! (`smearor-translucency-dbus`) maps them to `ParamSpec`s, proxy
//! callers (process manager, `gdbus`) address them by these literals.
//! Sharing the names prevents drift between server and clients.

/// `BackgroundOpacity` (d) - opacity of the surface backdrop.
pub const BACKGROUND_OPACITY: &str = "BackgroundOpacity";

/// `BackgroundColor` (s) - CSS color of the surface backdrop.
pub const BACKGROUND_COLOR: &str = "BackgroundColor";

/// `ClickThrough` (b) - pass input through the surface to windows below.
pub const CLICK_THROUGH: &str = "ClickThrough";

/// `ClickThroughRegion` (a(iiii), read) - the surface-coordinate
/// rectangles still taking input while `ClickThrough` is on. Read-only
/// properties are not injected - there is no `IO_SMEAROR_SURFACE_*`
/// variable.
pub const CLICK_THROUGH_REGION: &str = "ClickThroughRegion";

/// `ChildBackgroundOpacity` (d) - opacity of the child backdrop.
pub const CHILD_BACKGROUND_OPACITY: &str = "ChildBackgroundOpacity";

/// `ChildBackgroundColor` (s) - CSS color of the child backdrop.
pub const CHILD_BACKGROUND_COLOR: &str = "ChildBackgroundColor";

/// `Animations` (b) - animate opacity transitions.
pub const ANIMATIONS: &str = "Animations";

/// `AnimationSpeedMs` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: &str = "AnimationSpeedMs";

/// `AnimationEasing` (s) - [`crate::AnimationEasing`]'s `Display` form.
pub const ANIMATION_EASING: &str = "AnimationEasing";
