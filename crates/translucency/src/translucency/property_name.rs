//! GObject property names of [`SmearorTranslucency`], in kebab-case.
//!
//! Shared by the `ParamSpec` registration in `imp`, the public setters
//! routing through `set_property`, `connect_notify_local` subscriptions
//! and the `smearor-translucency-dbus` property mapping - one canonical
//! name per property instead of string literals spread across the code.

/// `background-opacity` (d) - background layer alpha, `0.0`-`1.0`.
pub const BACKGROUND_OPACITY: &str = "background-opacity";

/// `background-color` (boxed `GdkRGBA`, nullable) - explicit tint
/// replacing the theme backdrop.
pub const BACKGROUND_COLOR: &str = "background-color";

/// `click-through` (b) - empty input region on the surface.
pub const CLICK_THROUGH: &str = "click-through";

/// `input-region-managed` (b, default `true`) - whether the widget
/// applies the click-through input region itself; `false` delegates
/// the surface region to the installed backend (or the app).
/// Adapter wiring, not part of the `io.smearor.Surface1` contract.
pub const INPUT_REGION_MANAGED: &str = "input-region-managed";

/// `click-through-region` (variant `a(iiii)`, read-only) - the last
/// input region the backend reported, as `(x, y, width, height)`
/// rectangles in surface coordinates.
pub const CLICK_THROUGH_REGION: &str = "click-through-region";

/// `child-background-opacity` (d) - alpha applied to descendant
/// backgrounds, `0.0`-`1.0`.
pub const CHILD_BACKGROUND_OPACITY: &str = "child-background-opacity";

/// `child-background-color` (boxed `GdkRGBA`, nullable) - explicit
/// color for descendant backgrounds.
pub const CHILD_BACKGROUND_COLOR: &str = "child-background-color";

/// `animations-enabled` (b) - whether `set_*_with_animation` animates.
pub const ANIMATIONS_ENABLED: &str = "animations-enabled";

/// `animation-speed-ms` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: &str = "animation-speed-ms";

/// `animation-easing` (enum `AnimationEasing`) - easing curve applied
/// by animated transitions.
pub const ANIMATION_EASING: &str = "animation-easing";
