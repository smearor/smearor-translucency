use crate::translucency::imp::translucency::SmearorTranslucencyImpl;
use crate::translucency::surface_backend::SurfaceBackend;
use glib::ControlFlow;
use glib::Object;
use glib::subclass::prelude::*;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Widget;
use gtk4::cairo::Region;
use gtk4::gdk::RGBA;
use smearor_commons_animation::Interpolate;
use smearor_commons_animation::Span;
use smearor_commons_animation::TimedAnimation;
use smearor_commons_animation::drive;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_translucency_model::AnimationEasing;
use smearor_translucency_model::SurfaceRegion;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

/// CSS class applied to the toplevel while the widget renders see-through.
/// Apps can target it for extra rules (e.g. `window.smearor-transparent
/// .my-sidebar { background-color: transparent; }`).
pub const TRANSPARENT_CLASS: &str = "smearor-transparent";

/// CSS class on the widget's internal background layer painting the
/// window backdrop. `TRANSPARENT_CSS` gives it the theme's window color;
/// an explicit `background-color` replaces it.
pub const BACKGROUND_CLASS: &str = "smearor-translucency-background";

/// CSS class applied to the toplevel while descendants get the blanket
/// child-background rule (`child-background-opacity` below `1.0` or an
/// explicit `child-background-color`).
pub const CHILDREN_CLASS: &str = "smearor-children-translucent";

/// Stylesheet installed once per display while the widget is see-through:
/// transparent window chrome so what sits below the window shows through,
/// plus the default theme-colored backdrop for the background layer.
/// The color declarations cascade as fallbacks - the first one the theme
/// actually defines wins. App widgets painting their own backgrounds need
/// app rules for `TRANSPARENT_CLASS`. Bundled in `translucency.css`.
pub const TRANSPARENT_CSS: &str = include_str!("translucency.css");

glib::wrapper! {
    /// Bin widget turning a window's background translucent without
    /// fading its content: a tinted transparent backdrop and click-through
    /// input, while text, icons and every widget stay fully opaque.
    ///
    /// The widget stacks a `BACKGROUND_CLASS` layer below the wrapped
    /// `child`; `background-opacity` scales only that layer (like
    /// photo-book's background picture, never the cards above it).
    /// `background-color` replaces the theme backdrop with an explicit
    /// tint and `click-through` gives the window surface an empty input
    /// region. While any of these makes the window see-through,
    /// `TRANSPARENT_CLASS` is kept on the toplevel root and
    /// `TRANSPARENT_CSS` is loaded on the display - both revert once the
    /// widget is fully opaque again.
    ///
    /// Wayland has no per-surface alpha: translucency here is per-pixel
    /// alpha of the background over a transparent window surface.
    pub struct SmearorTranslucency(ObjectSubclass<SmearorTranslucencyImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl Default for SmearorTranslucency {
    fn default() -> Self {
        Self::new()
    }
}

impl SmearorTranslucency {
    /// Creates an empty widget; the content is attached via the `child`
    /// property (`set_child`).
    pub fn new() -> Self {
        Object::new()
    }

    /// Builder-style method to configure the background opacity.
    /// Defaults to [`Alpha::OPAQUE`] (theme backdrop).
    pub fn with_background_opacity(self, opacity: impl Into<Alpha>) -> Self {
        self.set_background_opacity(opacity.into().as_f64());
        self
    }

    /// Builder-style method to configure the backdrop tint. Defaults to
    /// `None` (theme backdrop).
    pub fn with_background_color(self, color: Option<RGBA>) -> Self {
        self.set_background_color(color);
        self
    }

    /// Builder-style method to configure click-through input.
    /// Defaults to `false`.
    pub fn with_click_through(self, click_through: bool) -> Self {
        self.set_click_through(click_through);
        self
    }

    /// Builder-style method to configure the descendants' background
    /// alpha. Defaults to [`Alpha::OPAQUE`] (child styling untouched).
    pub fn with_child_background_opacity(self, opacity: impl Into<Alpha>) -> Self {
        self.set_child_background_opacity(opacity.into().as_f64());
        self
    }

    /// Builder-style method to configure the descendants' background
    /// color. Defaults to `None` (theme color).
    pub fn with_child_background_color(self, color: Option<RGBA>) -> Self {
        self.set_child_background_color(color);
        self
    }

    /// Builder-style method to configure animated transitions.
    /// Defaults to `false`.
    pub fn with_animations_enabled(self, enabled: bool) -> Self {
        self.set_animations_enabled(enabled);
        self
    }

    /// Builder-style method to configure the transition duration in
    /// milliseconds. Defaults to `0`.
    pub fn with_animation_speed(self, speed_ms: u64) -> Self {
        self.set_animation_speed_ms(speed_ms);
        self
    }

    /// Builder-style method to configure the easing curve applied by
    /// animated transitions. Defaults to [`AnimationEasing::EaseInOut`].
    pub fn with_animation_easing(self, easing: AnimationEasing) -> Self {
        self.set_animation_easing(easing);
        self
    }

    /// Builder-style method to configure the surface's hidden state.
    /// Defaults to `false` (the window maps when the app presents it).
    pub fn with_hidden(self, hidden: bool) -> Self {
        self.set_hidden(hidden);
        self
    }

    /// Drives `span` on the frame clock applying each eased value, or
    /// lands on `span.to` immediately when animations are disabled or
    /// the configured duration is `0`.
    fn animate<T: Interpolate + Copy + 'static>(&self, span: Span<T>, apply: impl Fn(&Self, T) -> ControlFlow + 'static) {
        let imp = self.imp();
        if !imp.animations_enabled.get() || imp.animation_speed_ms.get() == 0 {
            apply(self, span.to);
            return;
        }
        let mut animation = TimedAnimation::new(span, Duration::from_millis(imp.animation_speed_ms.get()), imp.animation_easing.get().easing_function());
        animation.start();
        drive(self, animation, apply);
    }

    /// Sets the background layer's opacity, fading from the current
    /// value when animations are enabled - see
    /// [`Self::set_animations_enabled`].
    pub fn set_background_opacity_with_animation(&self, opacity: impl Into<Alpha>) {
        self.animate(Span::new(self.background_opacity(), opacity.into().as_f64()), |widget, opacity| {
            widget.set_background_opacity(opacity);
            ControlFlow::Continue
        });
    }

    /// Sets the backdrop tint, fading when animations are enabled - see
    /// [`Self::set_animations_enabled`]. Between two concrete colors the
    /// fade interpolates channel-wise; a `None` end (the theme backdrop)
    /// crossfades by blending the layers' composite weights - the theme
    /// color itself never needs resolving.
    pub fn set_background_color_with_animation(&self, color: Option<RGBA>) {
        match (self.background_color(), color) {
            (Some(from), Some(to)) => {
                // Superseded as soon as `background-color` no longer
                // holds the value this animation wrote last.
                let written = Cell::new(Some(from));
                self.animate(Span::new(Color::<f64>::from(from), Color::<f64>::from(to)), move |widget, color| {
                    if widget.background_color() != written.get() {
                        return ControlFlow::Break;
                    }
                    let rgba = RGBA::from(color);
                    widget.set_background_color(Some(rgba));
                    written.set(Some(rgba));
                    ControlFlow::Continue
                });
            }
            // Fading out to the theme: the tint property settles on the
            // last frame while the theme node blends in underneath.
            (Some(from), None) => {
                let start = self.imp().theme_weight.get();
                self.animate(Span::new(start, 1.0), move |widget, weight| {
                    if widget.background_color() != Some(from) {
                        return ControlFlow::Break;
                    }
                    if weight >= 1.0 {
                        widget.set_background_color(None::<RGBA>);
                    } else {
                        widget.imp().set_theme_weight(weight);
                    }
                    ControlFlow::Continue
                });
            }
            // Fading in from the theme: the tint is the property value
            // right away, its composite weight ramps up from where the
            // previous blend stood.
            (None, Some(to)) => {
                let start = self.imp().theme_weight.get();
                self.set_background_color(Some(to));
                self.imp().set_theme_weight(start);
                self.animate(Span::new(start, 0.0), move |widget, weight| {
                    if widget.background_color() != Some(to) {
                        return ControlFlow::Break;
                    }
                    widget.imp().set_theme_weight(weight);
                    ControlFlow::Continue
                });
            }
            (None, None) => self.set_background_color(None::<RGBA>),
        }
    }

    /// Sets the descendants' background alpha, fading from the current
    /// value when animations are enabled.
    pub fn set_child_background_opacity_with_animation(&self, opacity: impl Into<Alpha>) {
        self.animate(Span::new(self.child_background_opacity(), opacity.into().as_f64()), |widget, opacity| {
            widget.set_child_background_opacity(opacity);
            ControlFlow::Continue
        });
    }

    /// Sets the descendants' background color, fading channel-wise from
    /// the current color when animations are enabled. A `None` end
    /// lands immediately - the blanket descendant rule has no composite
    /// weight to crossfade.
    pub fn set_child_background_color_with_animation(&self, color: Option<RGBA>) {
        match (self.child_background_color(), color) {
            (Some(from), Some(to)) => self.animate(Span::new(Color::<f64>::from(from), Color::<f64>::from(to)), |widget, color| {
                widget.set_child_background_color(Some(RGBA::from(color)));
                ControlFlow::Continue
            }),
            (_, target) => self.set_child_background_color(target),
        }
    }

    /// The background opacity as an [`Alpha`] (clamped `0.0`-`1.0`;
    /// `OPAQUE` shows the theme backdrop, `TRANSPARENT` hides the layer).
    pub fn background_alpha(&self) -> Alpha {
        Alpha::from(self.background_opacity())
    }

    /// Sets the background layer's opacity; the [`Alpha`] clamps values
    /// to `0.0`-`1.0`. The content is unaffected.
    pub fn set_background_alpha(&self, alpha: impl Into<Alpha>) {
        self.set_background_opacity(alpha.into().as_f64());
    }

    /// The descendants' background opacity as an [`Alpha`] (`OPAQUE`
    /// leaves child styling untouched).
    pub fn child_background_alpha(&self) -> Alpha {
        Alpha::from(self.child_background_opacity())
    }

    /// Sets the alpha applied to every descendant widget's background.
    /// GTK CSS cannot scale each widget's own background - the blanket
    /// rule paints them all with the theme's window color (or
    /// `child-background-color`) at this alpha.
    pub fn set_child_background_alpha(&self, alpha: impl Into<Alpha>) {
        self.set_child_background_opacity(alpha.into().as_f64());
    }

    /// `true` while the widget makes the window see-through: a faded
    /// background, a translucent tint or click-through mode.
    pub fn see_through(&self) -> bool {
        self.imp().see_through()
    }

    /// Installs `backend` for the app-specific applies (`None`
    /// restores the built-ins); see [`SurfaceBackend`].
    pub fn set_backend(&self, backend: Option<Rc<dyn SurfaceBackend>>) {
        self.imp().set_backend(backend);
    }

    /// Reports the effective input region - backends call this after
    /// applying their `ClickThrough` region so D-Bus consumers see the
    /// live footprint. Identical regions don't `notify`
    /// `click-through-region`, keeping frame-clock resyncs quiet.
    pub fn set_click_through_region(&self, region: &Region) {
        self.imp().set_click_through_region(region);
    }

    /// The last reported click-through region as the contract's
    /// [`SurfaceRegion`]; empty until a backend reports one.
    pub fn surface_region(&self) -> SurfaceRegion {
        self.click_through_region()
            .get::<Vec<(i32, i32, i32, i32)>>()
            .map(SurfaceRegion::from)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glib::MainContext;
    use gtk4::CssProvider;
    use gtk4::Orientation;
    use gtk4::STYLE_PROVIDER_PRIORITY_USER;
    use gtk4::Snapshot;
    use gtk4::WidgetPaintable;
    use gtk4::cairo::RectangleInt;
    use gtk4::cairo::Region;
    use gtk4::gdk::Display;
    use gtk4::gsk::RenderNode;
    use gtk4::prelude::*;
    use gtk4::style_context_add_provider_for_display;
    use gtk4::style_context_remove_provider_for_display;
    use std::cell::RefCell;

    /// GTK initializes once per process and pins the initializing
    /// thread - each `#[test]` would run on its own thread, so all
    /// widget checks share this one.
    #[test]
    fn widget_behaviors() {
        if gtk4::init().is_err() {
            return;
        }
        opacity_scales_the_background_layer_not_the_child();
        background_color_replaces_the_theme_backdrop();
        theme_weight_tracks_the_tint_state();
        background_opacity_is_clamped();
        see_through_tracks_opacity_background_and_click_through();
        see_through_tracks_child_background();
        child_background_css_parses_without_errors();
        child_background_css_actually_paints();
        click_through_region_reports_and_dedups();
        unmanaged_input_region_delegates_to_the_backend();
        hidden_delegates_to_the_backend();
    }

    /// `set_click_through_region` decomposes the cairo region into
    /// `a(iiii)` on the pspec and only notifies on real changes.
    fn click_through_region_reports_and_dedups() {
        let widget = SmearorTranslucency::new();
        let notifies = Rc::new(Cell::new(0u32));
        let count = notifies.clone();
        widget.connect_notify_local(Some("click-through-region"), move |_, _| count.set(count.get() + 1));

        let region = Region::create_rectangle(&RectangleInt::new(23, 24, 1924, 38));
        let _ = region.union_rectangle(&RectangleInt::new(49, 85, 138, 46));
        widget.set_click_through_region(&region);
        assert_eq!(notifies.get(), 1);
        let rects = widget.click_through_region().get::<Vec<(i32, i32, i32, i32)>>().unwrap_or_default();
        assert_eq!(rects.len(), 2);
        assert!(rects.contains(&(23, 24, 1924, 38)), "rects: {rects:?}");
        assert!(!widget.surface_region().is_empty());

        // Same region again: no notify.
        widget.set_click_through_region(&region);
        assert_eq!(notifies.get(), 1);
    }

    /// `input-region-managed=false` routes `ClickThrough` to the
    /// backend; `true` keeps the widget's own apply.
    fn unmanaged_input_region_delegates_to_the_backend() {
        #[derive(Debug, Default)]
        struct Probe {
            calls: RefCell<Vec<bool>>,
        }
        impl SurfaceBackend for Probe {
            fn apply_input_region(&self, click_through: bool) -> bool {
                self.calls.borrow_mut().push(click_through);
                true
            }
        }
        let widget = SmearorTranslucency::new();
        let probe = Rc::new(Probe::default());
        widget.set_backend(Some(probe.clone()));

        // Managed (default): the backend stays out of region applies.
        widget.set_click_through(true);
        assert!(probe.calls.borrow().is_empty());

        widget.set_input_region_managed(false);
        assert_eq!(probe.calls.borrow().as_slice(), &[true]);
        widget.set_click_through(false);
        assert_eq!(probe.calls.borrow().as_slice(), &[true, false]);

        widget.set_backend(None);
        widget.set_click_through(true);
        assert_eq!(probe.calls.borrow().as_slice(), &[true, false]);
    }

    /// `apply_hidden` claims the toplevel `visible` toggle for the
    /// installed backend; the `hidden` pspec still stores and notifies.
    fn hidden_delegates_to_the_backend() {
        #[derive(Debug, Default)]
        struct Probe {
            calls: RefCell<Vec<bool>>,
        }
        impl SurfaceBackend for Probe {
            fn apply_hidden(&self, hidden: bool) -> bool {
                self.calls.borrow_mut().push(hidden);
                true
            }
        }
        let widget = SmearorTranslucency::new();
        let probe = Rc::new(Probe::default());
        widget.set_backend(Some(probe.clone()));

        // `set_backend` re-runs the apply so the backend can claim it.
        assert_eq!(probe.calls.borrow().as_slice(), &[false]);
        widget.set_hidden(true);
        assert!(widget.hidden());
        assert_eq!(probe.calls.borrow().as_slice(), &[false, true]);

        // Handing the apply back does not present an un-shown window:
        // with no root and nothing applied by the widget itself the
        // built-in show path stays quiet.
        widget.set_backend(None);
        widget.set_hidden(false);
        assert_eq!(probe.calls.borrow().as_slice(), &[false, true]);
    }

    fn opacity_scales_the_background_layer_not_the_child() {
        let widget = SmearorTranslucency::new();
        let child = gtk4::Box::new(Orientation::Vertical, 0);
        widget.set_child(Some(child.upcast_ref::<Widget>()));
        widget.set_background_opacity(0.5);
        assert_eq!(widget.background_opacity(), 0.5);
        // GTK stores a widget's opacity quantized to u8 - 0.5 reads back
        // as 128/255.
        assert_eq!(widget.imp().background.opacity(), 128.0 / 255.0);
        assert_eq!(child.opacity(), 1.0);
        widget.set_background_opacity(0.0);
        assert!(!widget.imp().background.is_visible());
        widget.set_background_opacity(1.0);
        assert!(widget.imp().background.is_visible());
    }

    fn background_color_replaces_the_theme_backdrop() {
        let widget = SmearorTranslucency::new();
        assert!(widget.imp().background.is_visible());
        widget.set_background_color(Some(RGBA::new(0.0, 0.0, 1.0, 1.0)));
        assert!(!widget.imp().background.is_visible());
        widget.set_background_color(None::<RGBA>);
        assert!(widget.imp().background.is_visible());
    }

    /// `theme_weight` is the composite's theme share: `1.0` at the
    /// `None` rest, `0.0` with a tint - the animated setters blend it.
    fn theme_weight_tracks_the_tint_state() {
        let widget = SmearorTranslucency::new();
        assert_eq!(widget.imp().theme_weight.get(), 1.0);
        widget.set_background_color(Some(RGBA::new(0.0, 0.0, 1.0, 1.0)));
        assert_eq!(widget.imp().theme_weight.get(), 0.0);
        widget.set_background_color(None::<RGBA>);
        assert_eq!(widget.imp().theme_weight.get(), 1.0);
        // Mid-fade the weight shows the theme node under the tint.
        widget.set_background_color(Some(RGBA::new(1.0, 0.0, 0.0, 0.5)));
        widget.imp().set_theme_weight(0.4);
        assert!(widget.imp().background.is_visible());
        assert_eq!(widget.imp().background.opacity(), 0.4);
        widget.imp().set_theme_weight(0.0);
        assert!(!widget.imp().background.is_visible());
    }

    fn background_opacity_is_clamped() {
        let widget = SmearorTranslucency::new();
        widget.set_background_opacity(1.5);
        assert_eq!(widget.background_opacity(), 1.0);
        widget.set_background_opacity(-0.5);
        assert_eq!(widget.background_opacity(), 0.0);
    }

    fn see_through_tracks_opacity_background_and_click_through() {
        let widget = SmearorTranslucency::new();
        assert!(!widget.see_through());

        widget.set_background_opacity(0.8);
        assert!(widget.see_through());
        widget.set_background_opacity(1.0);
        assert!(!widget.see_through());

        let opaque = RGBA::new(0.0, 0.0, 1.0, 1.0);
        widget.set_background_color(Some(opaque));
        assert!(!widget.see_through());
        let tinted = RGBA::new(0.0, 0.0, 1.0, 0.3);
        widget.set_background_color(Some(tinted));
        assert!(widget.see_through());
        widget.set_background_color(None::<RGBA>);
        assert!(!widget.see_through());

        widget.set_click_through(true);
        assert!(widget.see_through());
    }

    fn see_through_tracks_child_background() {
        let widget = SmearorTranslucency::new();
        assert!(!widget.see_through());

        widget.set_child_background_opacity(0.6);
        assert!(widget.see_through());
        widget.set_child_background_opacity(1.0);
        assert!(!widget.see_through());

        widget.set_child_background_color(Some(RGBA::new(1.0, 0.0, 0.0, 1.0)));
        assert!(widget.see_through());
        widget.set_child_background_color(None::<RGBA>);
        assert!(!widget.see_through());
    }

    fn child_background_css_parses_without_errors() {
        let widget = SmearorTranslucency::new();
        for (opacity, color) in [
            (0.5, None),
            (0.0, None),
            (1.0, Some(RGBA::new(0.2, 0.4, 1.0, 0.8))),
            (0.5, Some(RGBA::new(0.1, 0.1, 0.1, 1.0))),
        ] {
            widget.set_child_background_opacity(opacity);
            widget.set_child_background_color(color);
            let css = widget.imp().child_background_css();
            let provider = CssProvider::new();
            let errors = Rc::new(Cell::new(0u32));
            let count = errors.clone();
            provider.connect_parsing_error(move |_, _, _| count.set(count.get() + 1));
            provider.load_from_string(&css);
            assert_eq!(errors.get(), 0, "css failed to parse: {css}");
        }
    }

    /// The generated blanket rule must not just parse - it must produce a
    /// background on a descendant. GTK silently drops declarations it can
    /// not resolve (e.g. `alpha(@var, ..)`), which only shows as a missing
    /// `ColorNode` in the widget's render tree.
    fn child_background_css_actually_paints() {
        let widget = SmearorTranslucency::new();
        widget.set_child_background_opacity(0.5);
        let Some(display) = Display::default() else {
            return;
        };
        let provider = CssProvider::new();
        // A defined variable so the @window_bg_color branch is taken.
        provider.load_from_string(&format!("@define-color window_bg_color #202020; {}", widget.imp().child_background_css()));
        style_context_add_provider_for_display(&display, &provider, STYLE_PROVIDER_PRIORITY_USER);

        let probe = gtk4::Box::new(Orientation::Vertical, 0);
        probe.set_size_request(50, 50);
        let window = gtk4::Window::new();
        window.add_css_class(CHILDREN_CLASS);
        window.set_child(Some(&probe));
        window.present();
        // Mapping a toplevel takes an async configure roundtrip with the
        // compositor - pump until the probe is actually mapped, give up
        // on headless setups.
        let context = MainContext::default();
        let mut settle = 0;
        for _ in 0..150 {
            while context.pending() {
                context.iteration(false);
            }
            if !probe.is_mapped() {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            }
            // Keep pumping past the map until the compositor has run a
            // few frames - the paintable snapshots nothing before.
            settle += 1;
            if settle > 20 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if !probe.is_mapped() {
            window.close();
            return;
        }

        /// Collects every `ColorNode` alpha in the subtree - the blanket
        /// rule's contribution is the one at `child-background-opacity`.
        fn color_alphas(node: &RenderNode, depth: usize, found: &mut Vec<f32>) {
            if depth > 24 {
                return;
            }
            if let Some(color) = node.downcast_ref::<gtk4::gsk::ColorNode>() {
                found.push(color.color().alpha());
                return;
            }
            let children: Vec<RenderNode> = if let Some(node) = node.downcast_ref::<gtk4::gsk::ContainerNode>() {
                (0..node.n_children()).map(|i| node.child(i)).collect()
            } else if let Some(node) = node.downcast_ref::<gtk4::gsk::TransformNode>() {
                vec![node.child().clone()]
            } else if let Some(node) = node.downcast_ref::<gtk4::gsk::ClipNode>() {
                vec![node.child().clone()]
            } else if let Some(node) = node.downcast_ref::<gtk4::gsk::OpacityNode>() {
                vec![node.child().clone()]
            } else if let Some(node) = node.downcast_ref::<gtk4::gsk::RoundedClipNode>() {
                vec![node.child().clone()]
            } else {
                Vec::new()
            };
            for child in &children {
                color_alphas(child, depth + 1, found);
            }
        }

        // `WidgetPaintable` on the window's direct child snapshots an
        // empty node - the window's own paintable carries the subtree.
        let paintable = WidgetPaintable::new(Some(&window));
        let snapshot = Snapshot::new();
        paintable.snapshot(&snapshot, 100.0, 100.0);
        let mut alphas = Vec::new();
        if let Some(node) = snapshot.to_node() {
            color_alphas(&node, 0, &mut alphas);
        }
        assert!(alphas.contains(&0.5), "blanket rule did not paint a 0.5-alpha background (nodes: {alphas:?})");
        window.close();
        style_context_remove_provider_for_display(&display, &provider);
    }
}
