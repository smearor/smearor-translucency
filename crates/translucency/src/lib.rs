//! smearor-translucency: GTK4 bin widget for translucent windows
//!
//! [`SmearorTranslucency`] wraps a window's content and provides the three
//! ingredients of a see-through window:
//!
//! - **Content opacity** (`opacity`/`set_opacity_factor`): the whole child
//!   subtree is rendered with a uniform alpha, fading it over whatever the
//!   window below shows.
//! - **Tinted transparent background** (`background-color`): a color rect
//!   painted behind the child; an alpha below `1.0` tints the desktop
//!   showing through.
//! - **Click-through input** (`click-through`): an empty input region on
//!   the window surface, so pointer events fall through to whatever sits
//!   below.
//!
//! Whenever the widget is see-through it keeps the `smearor-transparent`
//! CSS class on its toplevel root and installs a small bundled stylesheet
//! per display (transparent window and headerbar backgrounds). Opaque
//! backgrounds painted by app-specific widgets still need app CSS.
//!
//! Transitions can be animated - see `animations-enabled`,
//! `animation-speed-ms` and `animation-easing` plus the
//! `set_*_with_animation` setters on [`SmearorTranslucency`]. The
//! `io.smearor.Surface1` D-Bus service and the `IO_SMEAROR_SURFACE_*`
//! environment overrides live in the sibling `smearor-translucency-dbus`
//! crate.

pub mod translucency;

pub use translucency::opacity_surface_backend::OpacitySurfaceBackend;
pub use translucency::property_name;
pub use translucency::surface_backend::SurfaceBackend;
pub use translucency::translucency::SmearorTranslucency;
pub use translucency::translucency::TRANSPARENT_CLASS;
