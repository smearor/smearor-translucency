use crate::translucency::surface_backend::SurfaceBackend;
use crate::translucency::surface_backend::WatchCallback;
use crate::translucency::translucency::SmearorTranslucency;
use glib::prelude::*;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_contract::PspecName;
use smearor_commons_timing::Milliseconds;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceCapabilities;
use smearor_translucency_model::SurfaceRegion;
use std::rc::Rc;

/// The widget-as-backend path: [`SmearorTranslucency`] delegates its
/// contract state to the pspecs (values with animation-aware writes -
/// the same path D-Bus `Set` took before) and declares every property.
impl SurfaceBackend for SmearorTranslucency {
    fn background_opacity(&self) -> Alpha {
        Alpha::from(self.background_opacity())
    }

    fn set_background_opacity(&self, opacity: Alpha) {
        self.set_background_opacity_with_animation(opacity);
    }

    fn background_color(&self) -> Option<Color<f64>> {
        self.background_color().map(Color::<f64>::from)
    }

    fn set_background_color(&self, color: Option<Color<f64>>) {
        self.set_background_color_with_animation(color.map(gtk4::gdk::RGBA::from));
    }

    fn click_through(&self) -> bool {
        self.click_through()
    }

    fn set_click_through(&self, click_through: bool) {
        self.set_click_through(click_through);
    }

    fn click_through_region(&self) -> SurfaceRegion {
        self.surface_region()
    }

    fn child_background_opacity(&self) -> Alpha {
        Alpha::from(self.child_background_opacity())
    }

    fn set_child_background_opacity(&self, opacity: Alpha) {
        self.set_child_background_opacity_with_animation(opacity);
    }

    fn child_background_color(&self) -> Option<Color<f64>> {
        self.child_background_color().map(Color::<f64>::from)
    }

    fn set_child_background_color(&self, color: Option<Color<f64>>) {
        self.set_child_background_color_with_animation(color.map(gtk4::gdk::RGBA::from));
    }

    fn animations(&self) -> bool {
        self.animations_enabled()
    }

    fn set_animations(&self, enabled: bool) {
        self.set_animations_enabled(enabled);
    }

    fn animation_speed_ms(&self) -> Milliseconds {
        Milliseconds::new(self.animation_speed_ms())
    }

    fn set_animation_speed_ms(&self, speed: Milliseconds) {
        self.set_animation_speed_ms(speed.as_u64());
    }

    fn animation_easing(&self) -> AnimationEasing {
        self.animation_easing()
    }

    fn set_animation_easing(&self, easing: AnimationEasing) {
        self.set_animation_easing(easing);
    }

    fn hidden(&self) -> bool {
        self.hidden()
    }

    fn set_hidden(&self, hidden: bool) {
        self.set_hidden(hidden);
    }

    fn capabilities(&self) -> SurfaceCapabilities {
        SurfaceCapabilities::ALL
    }

    /// `notify` on any pspec forwards as a backend change - the same
    /// source `SignalForwarding::watching` consumed before.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let callback = Rc::new(callback);
        let handler = self.connect_notify_local(None, move |_, pspec| {
            if let Ok(name) = PspecName::try_new(pspec.name()) {
                callback(name);
            }
        });
        let widget = self.downgrade();
        Some(Box::new(move || {
            if let Some(widget) = widget.upgrade() {
                widget.disconnect(handler);
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::SmearorTranslucency;
    use crate::translucency::surface_backend::SurfaceBackend;
    use smearor_translucency_model::SurfaceCapabilities;

    #[test]
    fn widget_is_full_capabilities() {
        if gtk4::init().is_err() {
            return;
        }
        let widget = SmearorTranslucency::new();
        assert_eq!(widget.capabilities(), SurfaceCapabilities::ALL);
    }
}
