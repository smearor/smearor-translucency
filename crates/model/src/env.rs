//! The `IO_SMEAROR_SURFACE_*` environment variable names.
//!
//! One canonical name per `io.smearor.Surface1` property: the producer
//! side (process manager, launchers) writes them before `exec`, the
//! consumer side (`smearor-translucency-dbus`'s `EnvironmentOverrides`)
//! reads them at startup. Sharing the literals prevents drift between
//! the two repos.

/// `BackgroundOpacity` (d) - background layer alpha, `0.0`-`1.0`.
pub const IO_SMEAROR_SURFACE_BACKGROUND_OPACITY: &str = "IO_SMEAROR_SURFACE_BACKGROUND_OPACITY";

/// `BackgroundColor` (s, nullable) - CSS color string; `''` unsets the tint.
pub const IO_SMEAROR_SURFACE_BACKGROUND_COLOR: &str = "IO_SMEAROR_SURFACE_BACKGROUND_COLOR";

/// `ClickThrough` (b) - `true`/`false`, case-insensitive.
pub const IO_SMEAROR_SURFACE_CLICK_THROUGH: &str = "IO_SMEAROR_SURFACE_CLICK_THROUGH";

/// `ChildBackgroundOpacity` (d) - alpha applied to descendant backgrounds.
pub const IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY: &str = "IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY";

/// `ChildBackgroundColor` (s, nullable) - CSS color string; `''` unsets.
pub const IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR: &str = "IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR";

/// `Animations` (b) - `true`/`false`, case-insensitive.
pub const IO_SMEAROR_SURFACE_ANIMATIONS: &str = "IO_SMEAROR_SURFACE_ANIMATIONS";

/// `AnimationSpeedMs` (t) - fade duration in milliseconds.
pub const IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS: &str = "IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS";

/// `AnimationEasing` (s) - [`crate::AnimationEasing`]'s `Display` form.
pub const IO_SMEAROR_SURFACE_ANIMATION_EASING: &str = "IO_SMEAROR_SURFACE_ANIMATION_EASING";

/// `Hidden` (b) - `true`/`false`, case-insensitive; `true` starts the
/// surface unmapped.
pub const IO_SMEAROR_SURFACE_HIDDEN: &str = "IO_SMEAROR_SURFACE_HIDDEN";
