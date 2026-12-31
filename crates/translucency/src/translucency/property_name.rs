//! GObject property names of [`SmearorTranslucency`], in kebab-case.
//!
//! Shared by the `ParamSpec` registration in `imp`, the public setters
//! routing through `set_property`, `connect_notify_local` subscriptions
//! and the `smearor-translucency-dbus` property mapping - one canonical
//! name per property instead of string literals spread across the code.

use smearor_commons_contract::PspecName;

/// `background-opacity` (d) - background layer alpha, `0.0`-`1.0`.
pub const BACKGROUND_OPACITY: PspecName<'static> = PspecName::new("background-opacity");

/// `background-color` (boxed `GdkRGBA`, nullable) - explicit tint
/// replacing the theme backdrop.
pub const BACKGROUND_COLOR: PspecName<'static> = PspecName::new("background-color");

/// `click-through` (b) - empty input region on the surface.
pub const CLICK_THROUGH: PspecName<'static> = PspecName::new("click-through");

/// `input-region-managed` (b, default `true`) - whether the widget
/// applies the click-through input region itself; `false` delegates
/// the surface region to the installed backend (or the app).
/// Adapter wiring, not part of the `io.smearor.Surface1` contract.
pub const INPUT_REGION_MANAGED: PspecName<'static> = PspecName::new("input-region-managed");

/// `click-through-region` (variant `a(iiii)`, read-only) - the last
/// input region the backend reported, as `(x, y, width, height)`
/// rectangles in surface coordinates.
pub const CLICK_THROUGH_REGION: PspecName<'static> = PspecName::new("click-through-region");

/// `child-background-opacity` (d) - alpha applied to descendant
/// backgrounds, `0.0`-`1.0`.
pub const CHILD_BACKGROUND_OPACITY: PspecName<'static> = PspecName::new("child-background-opacity");

/// `child-background-color` (boxed `GdkRGBA`, nullable) - explicit
/// color for descendant backgrounds.
pub const CHILD_BACKGROUND_COLOR: PspecName<'static> = PspecName::new("child-background-color");

/// `animations-enabled` (b) - whether `set_*_with_animation` animates.
pub const ANIMATIONS_ENABLED: PspecName<'static> = PspecName::new("animations-enabled");

/// `animation-speed-ms` (t) - transition duration in milliseconds.
pub const ANIMATION_SPEED_MS: PspecName<'static> = PspecName::new("animation-speed-ms");

/// `animation-easing` (enum `AnimationEasing`) - easing curve applied
/// by animated transitions.
pub const ANIMATION_EASING: PspecName<'static> = PspecName::new("animation-easing");

/// `hidden` (b) - the surface stays unmapped; the default apply drives
/// `visible` on the toplevel window, a backend may own it via
/// [`SurfaceBackend::apply_hidden`].
pub const HIDDEN: PspecName<'static> = PspecName::new("hidden");

/// `supported-properties` - the canonical notify name the
/// `io.smearor.Surface1` contract maps `SupportedProperties` onto.
/// There is no real pspec (the declaration is static per backend), so
/// `watch` never sees it.
pub const SUPPORTED_PROPERTIES: PspecName<'static> = PspecName::new("supported-properties");
