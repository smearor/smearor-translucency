use gtk4::gdk::RGBA;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::PspecName;
use smearor_commons_timing::Milliseconds;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceCapabilities;
use smearor_translucency_model::SurfaceRegion;
use std::fmt::Debug;

/// Semantics behind `io.smearor.Surface1` - which object holds the
/// surface state and which of the contract properties are honored.
///
/// [`Self::capabilities`] gates the D-Bus surface; [`Self::watch`] is
/// the change source the service needs instead of GObject `notify`, so
/// GObject-free backends can serve the contract directly.
///
/// Getters and setters come in symmetric pairs per contract property.
/// A default setter is a no-op and a default getter answers the
/// property's default value - together they mark the property
/// unsupported. `click_through_region` backs the read-only live-state
/// property, so it has no setter.
///
/// On top of the contract state sit the app-pluggable *apply hooks*
/// (`apply_child_background`, `apply_input_region`) the trait started
/// with: only the semantics that differ across apps are delegated - the
/// surface backdrop rendering stays widget-owned (it IS the contract's
/// meaning). Install hooks via
/// [`SmearorTranslucency::set_backend`](crate::SmearorTranslucency::set_backend).
pub trait SurfaceBackend: Debug {
    /// `BackgroundOpacity` (d) - the background layer's alpha.
    fn background_opacity(&self) -> Alpha {
        Alpha::OPAQUE
    }

    /// Writes `BackgroundOpacity` - no-op when unsupported.
    fn set_background_opacity(&self, _opacity: Alpha) {}

    /// `BackgroundColor` (s) - the backdrop tint; `None` keeps the
    /// theme backdrop.
    fn background_color(&self) -> Option<Color<f64>> {
        None
    }

    /// Writes `BackgroundColor` - no-op when unsupported.
    fn set_background_color(&self, _color: Option<Color<f64>>) {}

    /// `ClickThrough` (b) - pointer input falls through the surface.
    fn click_through(&self) -> bool {
        false
    }

    /// Writes `ClickThrough` - no-op when unsupported.
    fn set_click_through(&self, _click_through: bool) {}

    /// `ClickThroughRegion` (a(iiii), read-only) - the live input
    /// region the backend reports; empty until one does.
    fn click_through_region(&self) -> SurfaceRegion {
        SurfaceRegion::default()
    }

    /// `ChildBackgroundOpacity` (d) - alpha applied to descendant
    /// backgrounds.
    fn child_background_opacity(&self) -> Alpha {
        Alpha::OPAQUE
    }

    /// Writes `ChildBackgroundOpacity` - no-op when unsupported.
    fn set_child_background_opacity(&self, _opacity: Alpha) {}

    /// `ChildBackgroundColor` (s) - the descendant background color;
    /// `None` keeps the theme color.
    fn child_background_color(&self) -> Option<Color<f64>> {
        None
    }

    /// Writes `ChildBackgroundColor` - no-op when unsupported.
    fn set_child_background_color(&self, _color: Option<Color<f64>>) {}

    /// `Animations` (b) - whether property transitions animate.
    fn animations(&self) -> bool {
        false
    }

    /// Writes `Animations` - no-op when unsupported.
    fn set_animations(&self, _enabled: bool) {}

    /// `AnimationSpeedMs` (t) - transition duration in milliseconds.
    fn animation_speed_ms(&self) -> Milliseconds {
        Milliseconds::default()
    }

    /// Writes `AnimationSpeedMs` - no-op when unsupported.
    fn set_animation_speed_ms(&self, _speed: Milliseconds) {}

    /// `AnimationEasing` (s) - the transition curve.
    fn animation_easing(&self) -> AnimationEasing {
        AnimationEasing::default()
    }

    /// Writes `AnimationEasing` - no-op when unsupported.
    fn set_animation_easing(&self, _easing: AnimationEasing) {}

    /// `Hidden` (b) - the surface stays unmapped while the process
    /// runs; engine state and D-Bus objects keep serving.
    fn hidden(&self) -> bool {
        false
    }

    /// Writes `Hidden` - no-op when unsupported.
    fn set_hidden(&self, _hidden: bool) {}

    /// `ChildBackground{Color,Opacity}` apply target - default paints
    /// the widget's child-provider rule; a board backend styles card
    /// chrome instead. `false` lets the widget's built-in apply run.
    fn apply_child_background(&self, color: Option<RGBA>, opacity: f64) -> bool {
        let _ = (color, opacity);
        false
    }

    /// `ClickThrough` region application - default writes the
    /// empty/full region; a board backend narrows to cards+chrome.
    /// `false` lets the widget's built-in apply run. Called only when
    /// `input-region-managed` is `false`.
    fn apply_input_region(&self, click_through: bool) -> bool {
        let _ = click_through;
        false
    }

    /// `Hidden` application - default unmaps/maps the toplevel window;
    /// a daemon backend returns `true` and routes the pick through its
    /// own state funnel instead (the funnel unmaps the surface).
    fn apply_hidden(&self, hidden: bool) -> bool {
        let _ = hidden;
        false
    }

    /// The contract properties this backend honors; gates the D-Bus
    /// surface (filtered `interface_xml`, `SupportedProperties`,
    /// caps-checked `Set`). `SupportedProperties` is always declared
    /// and not part of the flags.
    fn capabilities(&self) -> SurfaceCapabilities {
        SurfaceCapabilities::empty()
    }

    /// Change source replacing GObject `notify`: `callback` fires with
    /// the typed `PspecName` of every changed property. The return value
    /// is a drop-guard disconnecting the watch; `None` means the backend
    /// never reports spontaneous changes.
    ///
    /// Notify rule: a backend whose *capabilities* change fires
    /// `supported-properties` (the meta-property's canonical pspec
    /// name); ordinary state changes fire the property's own name.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let _ = callback;
        None
    }

    /// Periodic-diff hook for signal-free sources: a host with a
    /// frame/tick loop calls `poll` once per tick; the backend
    /// re-reads its source, diffs against the last seen value and
    /// fires the armed `watch` callback on a moved property. The
    /// default does nothing - sources with a real change signal (and
    /// control-path backends that fire directly) do not need it.
    fn poll(&self) {}
}

/// The change-report callback [`SurfaceBackend::watch`] receives:
/// fired with the `PspecName` of every property the backend changed.
pub type WatchCallback = Box<dyn Fn(PspecName<'static>)>;
