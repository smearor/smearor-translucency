use crate::translucency::surface_backend::SurfaceBackend;
use crate::translucency::translucency::SmearorTranslucency;
use crate::translucency::translucency::TRANSPARENT_CSS;
use glib::ParamSpec;
use glib::Properties;
use glib::Value;
use glib::Variant;
use gtk4::Box;
use gtk4::CssProvider;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::gdk::Display;
use gtk4::gdk::RGBA;
use gtk4::graphene::Rect;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_translucency_model::AnimationEasing;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// Implementation details of [`SmearorTranslucency`].
///
/// The widget stacks two layers, both filling the full allocation: the
/// `background` box below and the `child` content on top. The content is
/// always rendered fully opaque - `background-opacity` scales only the
/// background layer, mirroring photo-book's `BackgroundManager` where the
/// backdrop picture fades while cards and text stay opaque.
///
/// `background` carries the `smearor-translucency-background` class whose
/// bundled rule paints the theme's window color; an explicit
/// `background-color` replaces that layer outright (painted in `snapshot`,
/// scaled by `background-opacity`), and its alpha below `1.0` tints the
/// see-through.
///
/// A `Gtk.Widget` without a layout manager does not allocate children by
/// itself, hence the explicit `measure`/`size_allocate` below.
#[derive(Debug, Properties)]
#[properties(wrapper_type = SmearorTranslucency)]
pub struct SmearorTranslucencyImpl {
    /// The wrapped window content; always rendered fully opaque.
    #[property(get, set = Self::set_child, nullable)]
    pub child: RefCell<Option<Widget>>,

    /// Background layer alpha: `1.0` opaque, `0.0` hidden. The setter
    /// clamps, so the pspec stays unbounded.
    #[property(get, set = Self::set_opacity, explicit_notify, default = 1.0, name = "background-opacity")]
    pub opacity: Cell<f64>,

    /// Optional tint replacing the theme background; an alpha below `1.0`
    /// lets the desktop show through tinted.
    #[property(get, set = Self::set_background_color, explicit_notify, nullable)]
    pub background_color: RefCell<Option<RGBA>>,

    /// Whether pointer input falls through the window to whatever is below.
    #[property(get, set = Self::set_click_through, explicit_notify)]
    pub click_through: Cell<bool>,

    /// Whether the widget applies the click-through input region
    /// itself. `false` delegates the surface region to the installed
    /// [`SurfaceBackend`] - or leaves it to the app when none is set -
    /// while `set_click_through` keeps storing state. Adapter wiring;
    /// not part of `io.smearor.Surface1`.
    #[property(get, set = Self::set_input_region_managed, default = true)]
    pub input_region_managed: Cell<bool>,

    /// The last input region reported through
    /// [`SmearorTranslucency::set_click_through_region`], as `a(iiii)`
    /// `(x, y, width, height)` rectangles in surface coordinates.
    /// Read-only: backends write it through the setter so `notify`
    /// fires only on real changes (frame-clock resyncs stay quiet).
    #[property(get, explicit_notify, builder(&*<Vec<(i32, i32, i32, i32)> as glib::variant::StaticVariantType>::static_variant_type()))]
    pub click_through_region: RefCell<Variant>,

    /// Alpha applied to the background every descendant widget paints;
    /// `1.0` leaves child styling untouched. The setter clamps, so the
    /// pspec stays unbounded.
    #[property(get, set = Self::set_child_background_opacity, explicit_notify, default = 1.0)]
    pub child_background_opacity: Cell<f64>,

    /// Optional color the descendants' backgrounds take instead of the
    /// theme's window color.
    #[property(get, set = Self::set_child_background_color, explicit_notify, nullable)]
    pub child_background_color: RefCell<Option<RGBA>>,

    /// Whether the `set_*_with_animation` setters animate transitions.
    /// `explicit_notify` + the dedup setters emit `notify` only on real
    /// changes.
    #[property(get, set = Self::set_animations_enabled, explicit_notify)]
    pub animations_enabled: Cell<bool>,

    /// Transition duration in milliseconds applied by the animated
    /// setters.
    #[property(get, set = Self::set_animation_speed_ms, explicit_notify)]
    pub animation_speed_ms: Cell<u64>,

    /// The [`AnimationEasing`] curve applied by the animated setters.
    #[property(get, set = Self::set_animation_easing, explicit_notify, builder(AnimationEasing::EaseInOut))]
    pub animation_easing: Cell<AnimationEasing>,

    /// Whether the surface stays unmapped while the process runs. The
    /// built-in apply drives `visible` on the toplevel window; an
    /// installed [`SurfaceBackend`] may own the apply (e.g. a daemon
    /// funnel that unmaps through board state).
    #[property(get, set = Self::set_hidden, explicit_notify)]
    pub hidden: Cell<bool>,

    /// Whether the `hidden` state was actually applied (by the widget
    /// or the backend) - gates the show side of [`Self::apply_hidden`]
    /// so an implicit re-apply with `hidden = false` never presents an
    /// un-presented window.
    hidden_applied: Cell<bool>,

    /// The theme backdrop's weight in the background composite: `1.0`
    /// renders the theme alone (the `background-color = None` rest
    /// state), `0.0` the tint alone. The crossfade between a tint and
    /// the theme animates this weight - the theme color itself never
    /// needs resolving, GTK composites its own node.
    pub theme_weight: Cell<f64>,

    /// The layer below the content painting the window backdrop.
    pub background: Box,

    /// The display-level provider carrying the blanket child-background
    /// rule - recreated on every property change.
    child_provider: RefCell<Option<CssProvider>>,

    /// The display `child_provider` was installed on, for removal.
    child_display: RefCell<Option<Display>>,

    /// The installed [`SurfaceBackend`] (`None` = built-in applies).
    backend: RefCell<Option<Rc<dyn SurfaceBackend>>>,
}

impl Default for SmearorTranslucencyImpl {
    fn default() -> Self {
        Self {
            child: RefCell::new(None),
            opacity: Cell::new(1.0),
            background_color: RefCell::new(None),
            click_through: Cell::new(false),
            child_background_opacity: Cell::new(1.0),
            child_background_color: RefCell::new(None),
            animations_enabled: Cell::new(false),
            animation_speed_ms: Cell::new(0),
            animation_easing: Cell::new(AnimationEasing::default()),
            hidden: Cell::new(false),
            hidden_applied: Cell::new(false),
            theme_weight: Cell::new(1.0),
            background: Box::new(Orientation::Vertical, 0),
            input_region_managed: Cell::new(true),
            click_through_region: RefCell::new(Vec::<(i32, i32, i32, i32)>::new().to_variant()),
            child_provider: RefCell::new(None),
            child_display: RefCell::new(None),
            backend: RefCell::new(None),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorTranslucencyImpl {
    const NAME: &'static str = "SmearorTranslucency";
    type Type = SmearorTranslucency;
    type ParentType = Widget;
}

impl ObjectImpl for SmearorTranslucencyImpl {
    fn properties() -> &'static [ParamSpec] {
        Self::derived_properties()
    }

    fn set_property(&self, id: usize, value: &Value, pspec: &ParamSpec) {
        self.derived_set_property(id, value, pspec);
    }

    fn property(&self, id: usize, pspec: &ParamSpec) -> Value {
        self.derived_property(id, pspec)
    }

    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj().clone();
        // Parented before `child`, so it snapshots underneath.
        self.background.add_css_class(crate::translucency::translucency::BACKGROUND_CLASS);
        self.background.set_parent(&obj);
        obj.connect_notify_local(Some("root"), |widget, _| {
            widget.imp().sync_see_through();
        });
        obj.connect_realize(|widget| {
            widget.imp().apply_input_region();
            widget.imp().apply_hidden();
            widget.imp().sync_see_through();
        });
    }

    fn dispose(&self) {
        let mut child = self.obj().first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            current.unparent();
        }
    }
}

impl SmearorTranslucencyImpl {
    /// `true` while anything makes the window see-through: a faded
    /// background, a translucent tint, translucent children or
    /// click-through mode.
    pub fn see_through(&self) -> bool {
        self.click_through.get()
            || self.opacity.get() < 1.0
            || self.children_translucent()
            || self.background_color.borrow().as_ref().is_some_and(|color| color.alpha() < 1.0)
    }

    /// `true` while descendants get the blanket background rule: either
    /// their alpha is scaled down or a child background color is set.
    fn children_translucent(&self) -> bool {
        self.child_background_opacity.get() < 1.0 || self.child_background_color.borrow().is_some()
    }

    /// Runs every sync depending on `see_through` and the window root.
    fn sync_see_through(&self) {
        self.sync_window_class();
        self.sync_child_background();
    }

    /// Keeps the `smearor-transparent` class on the toplevel in sync with
    /// `see_through` and installs the bundled stylesheet once per display.
    fn sync_window_class(&self) {
        let Some(root) = self.obj().root() else {
            return;
        };
        if self.see_through() {
            Self::install_provider(&WidgetExt::display(&root));
            root.add_css_class(crate::translucency::translucency::TRANSPARENT_CLASS);
        } else {
            root.remove_css_class(crate::translucency::translucency::TRANSPARENT_CLASS);
        }
    }

    /// Loads the bundled stylesheet on each display at most once.
    fn install_provider(display: &Display) {
        thread_local! {
            static PROVIDED_DISPLAYS: RefCell<HashSet<Display>> = RefCell::new(HashSet::new());
        }
        let fresh = PROVIDED_DISPLAYS.with(|displays| displays.borrow_mut().insert(display.clone()));
        if !fresh {
            return;
        }
        let provider = CssProvider::new();
        provider.load_from_string(TRANSPARENT_CSS);
        gtk4::style_context_add_provider_for_display(display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_USER);
    }

    /// Installs or removes the blanket child-background rule: while
    /// `children_translucent` the toplevel gets `CHILDREN_CLASS` and a
    /// provider painting every descendant's background with the scaled
    /// color. GTK CSS cannot scale each widget's own background - one
    /// shared color is as close as a generic rule gets.
    fn sync_child_background(&self) {
        let Some(root) = self.obj().root() else {
            return;
        };
        let class = crate::translucency::translucency::CHILDREN_CLASS;
        // A backend may own the descendant styling (e.g. card chrome on
        // a board surface) - it sees every state change (the rest state
        // arrives as `None`/`1.0`) so it can install and remove its own
        // rule; `true` means its rule replaces the blanket provider.
        let translucent = self.children_translucent();
        let backend_owned = self.backend.borrow().as_ref().is_some_and(|backend| {
            backend.apply_child_background(
                translucent.then_some(*self.child_background_color.borrow()).flatten(),
                if translucent { self.child_background_opacity.get() } else { 1.0 },
            )
        });
        if !translucent || backend_owned {
            root.remove_css_class(class);
            if let (Some(provider), Some(display)) = (self.child_provider.borrow_mut().take(), self.child_display.borrow_mut().take()) {
                gtk4::style_context_remove_provider_for_display(&display, &provider);
            }
            return;
        }
        Self::install_provider(&WidgetExt::display(&root));
        let css = self.child_background_css();
        let mut provider_slot = self.child_provider.borrow_mut();
        match provider_slot.as_mut() {
            Some(provider) => provider.load_from_string(&css),
            None => {
                let provider = CssProvider::new();
                provider.load_from_string(&css);
                gtk4::style_context_add_provider_for_display(&WidgetExt::display(&root), &provider, gtk4::STYLE_PROVIDER_PRIORITY_USER);
                self.child_display.replace(Some(WidgetExt::display(&root)));
                *provider_slot = Some(provider);
            }
        }
        drop(provider_slot);
        root.add_css_class(class);
    }

    /// The blanket rule's declaration block: the explicit child color scaled
    /// by `child-background-opacity`, or the theme's window color at that
    /// alpha. `color-mix` is the only GTK CSS function resolving named
    /// colors (`alpha(@window_bg_color, ..)` and `mix` drop the declaration,
    /// leaving opaque backgrounds); declarations cascade as fallbacks for
    /// themes/older GTK without the variables or the function.
    pub fn child_background_css(&self) -> String {
        let opacity = self.child_background_opacity.get();
        let declarations = match self.child_background_color.borrow().as_ref() {
            Some(color) => {
                let alpha = color.alpha() * opacity as f32;
                format!("background-color: {};", RGBA::new(color.red(), color.green(), color.blue(), alpha))
            }
            None => format!(
                "background-color: transparent; background-color: color-mix(in srgb, white {percent}%, transparent); background-color: color-mix(in srgb, @theme_bg_color {percent}%, transparent); background-color: color-mix(in srgb, @window_bg_color {percent}%, transparent);",
                percent = opacity * 100.0
            ),
        };
        format!(
            "window.{} *:not(.{}) {{ {} background-image: none; }}",
            crate::translucency::translucency::CHILDREN_CLASS,
            crate::translucency::translucency::BACKGROUND_CLASS,
            declarations
        )
    }

    /// Applies the click-through input region once a surface exists.
    /// Unmanaged mode delegates to the backend - or stays away
    /// entirely when the app applies regions manually.
    fn apply_input_region(&self) {
        if !self.input_region_managed.get() {
            if let Some(backend) = self.backend.borrow().as_ref() {
                backend.apply_input_region(self.click_through.get());
            }
            return;
        }
        let Some(surface) = self.obj().native().and_then(|native| native.surface()) else {
            return;
        };
        if self.click_through.get() {
            surface.set_input_region(Some(&gtk4::cairo::Region::create()));
        } else {
            surface.set_input_region(None);
        }
    }

    /// `input-region-managed` flips immediately re-route the apply:
    /// `true` restores the built-in empty/full region, `false` hands
    /// the surface to the backend (or the app).
    fn set_input_region_managed(&self, managed: bool) {
        self.input_region_managed.set(managed);
        self.apply_input_region();
    }

    /// Stores `region` on the read-only `click-through-region` pspec.
    /// Identical regions don't `notify` - frame-clock resyncs stay
    /// quiet and the D-Bus settle window doesn't fire.
    pub fn set_click_through_region(&self, region: &gtk4::cairo::Region) {
        let variant = region_variant(region);
        if self.click_through_region.replace(variant.clone()) != variant {
            self.obj().notify_click_through_region();
        }
    }

    /// Installs or clears the [`SurfaceBackend`] and re-runs the
    /// backend-delegated applies so it can claim (or hand back) its
    /// domains.
    pub fn set_backend(&self, backend: Option<Rc<dyn SurfaceBackend>>) {
        self.backend.replace(backend);
        self.apply_input_region();
        self.apply_hidden();
        self.sync_child_background();
    }

    /// Applies `hidden` to the toplevel: a backend may own the apply
    /// (`true` return - e.g. a daemon funnel that unmaps through board
    /// state); the built-in hides the window outright but only *shows*
    /// when the widget itself hid it before - an implicit run
    /// (`set_backend`, realize) with `hidden = false` must not present
    /// a window the app has not presented yet.
    fn apply_hidden(&self) {
        let hidden = self.hidden.get();
        if self.backend.borrow().as_ref().is_some_and(|backend| backend.apply_hidden(hidden)) {
            self.hidden_applied.set(hidden);
            return;
        }
        let Some(window) = self.obj().root().and_then(|root| root.downcast::<gtk4::Window>().ok()) else {
            return;
        };
        if hidden {
            window.set_visible(false);
            self.hidden_applied.set(true);
        } else if self.hidden_applied.replace(false) {
            window.set_visible(true);
        }
    }

    /// A set `background-color` replaces the theme backdrop: it rests at
    /// `theme_weight` `0.0`, hiding the box; a `background-opacity` of `0`
    /// hides it like photo-book hides its faded-out picture. During a
    /// crossfade the weight blends theme node and tint.
    fn sync_background(&self) {
        self.background.set_opacity(self.opacity.get() * self.theme_weight.get());
        self.background.set_visible(self.opacity.get() * self.theme_weight.get() > 0.0);
    }

    /// The tint↔theme crossfade's apply path: blends the theme backdrop
    /// node against the appended tint by `weight` (`1.0` theme only,
    /// `0.0` tint only) without touching `background_color`.
    pub(crate) fn set_theme_weight(&self, weight: f64) {
        self.theme_weight.set(weight.clamp(0.0, 1.0));
        self.sync_background();
        self.obj().queue_draw();
    }

    fn set_child(&self, child: Option<Widget>) {
        if let Some(old) = self.child.borrow_mut().take() {
            old.unparent();
        }
        if let Some(child) = child {
            child.set_parent(&*self.obj());
            self.child.replace(Some(child));
        }
        self.obj().queue_resize();
    }

    fn set_opacity(&self, opacity: f64) {
        let opacity = opacity.clamp(0.0, 1.0);
        if self.opacity.replace(opacity) == opacity {
            return;
        }
        self.sync_background();
        self.obj().queue_draw();
        self.obj().imp().sync_see_through();
        self.obj().notify_background_opacity();
    }

    fn set_background_color(&self, color: Option<RGBA>) {
        if *self.background_color.borrow() == color {
            return;
        }
        // Rest weight: a set tint composites alone, `None` shows the
        // theme - the crossfade drives the weight between the two.
        self.theme_weight.set(if color.is_some() { 0.0 } else { 1.0 });
        self.background_color.replace(color);
        self.sync_background();
        self.obj().queue_draw();
        self.obj().imp().sync_see_through();
        self.obj().notify_background_color();
    }

    fn set_click_through(&self, click_through: bool) {
        if self.click_through.replace(click_through) == click_through {
            return;
        }
        self.apply_input_region();
        self.obj().imp().sync_see_through();
        self.obj().notify_click_through();
    }

    fn set_child_background_opacity(&self, opacity: f64) {
        let opacity = opacity.clamp(0.0, 1.0);
        if self.child_background_opacity.replace(opacity) == opacity {
            return;
        }
        self.obj().imp().sync_see_through();
        self.obj().notify_child_background_opacity();
    }

    fn set_child_background_color(&self, color: Option<RGBA>) {
        if *self.child_background_color.borrow() == color {
            return;
        }
        self.child_background_color.replace(color);
        self.obj().imp().sync_see_through();
        self.obj().notify_child_background_color();
    }

    fn set_animations_enabled(&self, enabled: bool) {
        if self.animations_enabled.replace(enabled) != enabled {
            self.obj().notify_animations_enabled();
        }
    }

    fn set_animation_speed_ms(&self, speed_ms: u64) {
        if self.animation_speed_ms.replace(speed_ms) != speed_ms {
            self.obj().notify_animation_speed_ms();
        }
    }

    fn set_animation_easing(&self, easing: AnimationEasing) {
        if self.animation_easing.replace(easing) != easing {
            self.obj().notify_animation_easing();
        }
    }

    fn set_hidden(&self, hidden: bool) {
        if self.hidden.replace(hidden) == hidden {
            return;
        }
        self.apply_hidden();
        self.obj().notify_hidden();
    }
}

impl WidgetImpl for SmearorTranslucencyImpl {
    /// The child's size request; the background always fills.
    fn measure(&self, orientation: gtk4::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
        match self.child.borrow().as_ref() {
            Some(child) if child.is_visible() => child.measure(orientation, for_size),
            _ => (0, 0, -1, -1),
        }
    }

    /// Both layers receive the full allocation.
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        if self.background.is_visible() {
            self.background.allocate(width, height, baseline, None);
        }
        if let Some(child) = self.child.borrow().as_ref()
            && child.is_visible()
        {
            child.allocate(width, height, baseline, None);
        }
    }

    /// Paint order: theme background at `opacity * theme_weight`, then
    /// the tint scaled by `background-opacity` and the complement
    /// weight, then the always-opaque content.
    fn snapshot(&self, snapshot: &gtk4::Snapshot) {
        let widget = self.obj();
        widget.snapshot_child(&self.background, snapshot);
        if let Some(color) = self.background_color.borrow().as_ref() {
            let alpha = color.alpha() * self.opacity.get() as f32 * (1.0 - self.theme_weight.get()) as f32;
            if alpha > 0.0 {
                let bounds = Rect::new(0.0, 0.0, widget.width() as f32, widget.height() as f32);
                snapshot.append_color(&RGBA::new(color.red(), color.green(), color.blue(), alpha), &bounds);
            }
        }
        if let Some(child) = self.child.borrow().as_ref() {
            widget.snapshot_child(child, snapshot);
        }
    }
}

/// Decomposes `region` into the `a(iiii)` `(x, y, width, height)`
/// variant the `click-through-region` pspec carries.
fn region_variant(region: &gtk4::cairo::Region) -> Variant {
    let rects: Vec<(i32, i32, i32, i32)> = (0..region.num_rectangles())
        .map(|index| region.rectangle(index))
        .map(|rect| (rect.x(), rect.y(), rect.width(), rect.height()))
        .collect();
    rects.to_variant()
}
