use gtk4::gdk::RGBA;
use std::fmt::Debug;

/// App-pluggable apply hooks behind the [`SmearorTranslucency`]
/// properties; `false` lets the widget's built-in apply run.
///
/// Only the semantics that differ across apps are delegated - the
/// surface backdrop rendering stays widget-owned (it IS the
/// contract's meaning). Install via
/// [`SmearorTranslucency::set_backend`](crate::SmearorTranslucency::set_backend).
pub trait SurfaceBackend: Debug {
    /// `ChildBackground{Color,Opacity}` apply target - default paints
    /// the widget's child-provider rule; a board backend styles card
    /// chrome instead.
    fn apply_child_background(&self, color: Option<RGBA>, opacity: f64) -> bool {
        let _ = (color, opacity);
        false
    }

    /// `ClickThrough` region application - default writes the
    /// empty/full region; a board backend narrows to cards+chrome.
    /// Called only when `input-region-managed` is `false`.
    fn apply_input_region(&self, click_through: bool) -> bool {
        let _ = click_through;
        false
    }
}
