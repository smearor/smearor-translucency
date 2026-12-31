//! `OpacitySurfaceBackend` - a ready-made [`SurfaceBackend`] over a
//! shared alpha cell for apps whose surface state lives outside the
//! [`SmearorTranslucency`](crate::SmearorTranslucency) widget
//! (engine-driven apps with their own backdrop alpha cell).

use crate::translucency::property_name;
use crate::translucency::surface_backend::SurfaceBackend;
use crate::translucency::surface_backend::WatchCallback;
use gtk4::Window;
use gtk4::prelude::*;
use smearor_commons_color::Alpha;
use smearor_translucency_model::SurfaceCapabilities;
use std::cell::Cell;
use std::cell::RefCell;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::rc::Rc;

/// `io.smearor.Surface1` on a shared `Rc<Cell<Alpha>>`:
/// `BackgroundOpacity` maps onto the cell - a contract write is
/// indistinguishable from the app's own slider pick (cell write +
/// repaint + persist). `caps = BACKGROUND_OPACITY` alone, plus
/// `HIDDEN` once [`Self::with_hidden`] binds a window: `Hidden` then
/// maps onto its mapping - a contract write unmaps/maps the toplevel
/// while the process keeps running. `ClickThrough` still needs
/// region machinery this backend does not own, and the
/// child/color/animation properties have no cell counterpart.
///
/// The cell has no change signal: [`Self::poll`] diffs it once per
/// frame tick and fires the armed `watch` callback - it catches
/// contract writes and in-app picks alike. Echoed writes leave the
/// value untouched, so nothing fires and the report/forward loop
/// stays closed.
pub struct OpacitySurfaceBackend {
    /// Backdrop alpha - `1.0` is opaque.
    opacity: Rc<Cell<Alpha>>,
    /// Forces a repaint while the world is quiet.
    needs_frame: Rc<Cell<bool>>,
    /// Persists the whole setting set - the alpha cell is a settings
    /// member.
    persist: Rc<dyn Fn()>,
    /// The armed `watch` callback - `None` until the service arms it.
    watch: Rc<RefCell<Option<WatchCallback>>>,
    /// The alpha the last `poll` saw.
    last: Cell<Alpha>,
    /// The toplevel `Hidden` maps/unmaps - `None` keeps `HIDDEN` out
    /// of `capabilities`.
    window: Option<Window>,
    /// The desired `Hidden` pick - reports like the widget's pspec:
    /// the requested state, not `window.is_visible()`.
    hidden: Cell<bool>,
    /// The pick the last `poll` saw.
    last_hidden: Cell<bool>,
}

impl Debug for OpacitySurfaceBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpacitySurfaceBackend").finish()
    }
}

impl OpacitySurfaceBackend {
    /// A backend bound to the app's shared opacity cell; writes
    /// repaint through `needs_frame` and persist through `persist`.
    pub fn new(opacity: Rc<Cell<Alpha>>, needs_frame: Rc<Cell<bool>>, persist: Rc<dyn Fn()>) -> Self {
        // The diff seeds from the live cell - an unusual launch
        // value is not a change worth a `PropertiesChanged`.
        let last = Cell::new(opacity.get());
        Self {
            opacity,
            needs_frame,
            persist,
            watch: Rc::new(RefCell::new(None)),
            last,
            window: None,
            hidden: Cell::new(false),
            last_hidden: Cell::new(false),
        }
    }

    /// Binds `Hidden` to `window`'s mapping and declares `HIDDEN`:
    /// `SetHidden true` unmaps the toplevel (`set_visible(false)`),
    /// `false` maps it back - the unmap keeps the whole widget tree
    /// and engine state resident.
    pub fn with_hidden(mut self, window: &impl IsA<Window>) -> Self {
        self.window = Some(window.clone().upcast());
        self
    }
}

impl SurfaceBackend for OpacitySurfaceBackend {
    fn background_opacity(&self) -> Alpha {
        self.opacity.get()
    }

    /// A slider pick by another name - cell write, repaint, persist;
    /// an unchanged value does none, so the report/forward echo
    /// stays silent.
    fn set_background_opacity(&self, opacity: Alpha) {
        if self.opacity.get() == opacity {
            return;
        }
        self.opacity.set(opacity);
        self.needs_frame.set(true);
        (self.persist)();
    }

    /// `Hidden` reports the pick, not the mapping - a desired
    /// `false` is honest while the window waits for its first
    /// `present`.
    fn hidden(&self) -> bool {
        self.hidden.get()
    }

    /// Unmaps/maps the bound window - the same pick a `Hide`/`Show`
    /// toggle would make. Without a bound window the property is not
    /// in `capabilities` and this is a no-op.
    fn set_hidden(&self, hidden: bool) {
        if self.hidden.get() == hidden {
            return;
        }
        self.hidden.set(hidden);
        if let Some(window) = &self.window {
            window.set_visible(!hidden);
        }
    }

    fn capabilities(&self) -> SurfaceCapabilities {
        let mut capabilities = SurfaceCapabilities::BACKGROUND_OPACITY;
        if self.window.is_some() {
            capabilities |= SurfaceCapabilities::HIDDEN;
        }
        capabilities
    }

    /// The cell fires no signal - `poll` does the diffing; the
    /// returned closure disarms the callback.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let cell = self.watch.clone();
        *cell.borrow_mut() = Some(callback);
        Some(Box::new(move || *cell.borrow_mut() = None))
    }

    /// Diffs the cells once per frame tick and fires the armed
    /// callback when a value moved.
    fn poll(&self) {
        let watch = self.watch.borrow();
        let Some(callback) = watch.as_ref() else { return };
        let opacity = self.opacity.get();
        if opacity != self.last.replace(opacity) {
            callback(property_name::BACKGROUND_OPACITY);
        }
        let hidden = self.hidden.get();
        if hidden != self.last_hidden.replace(hidden) {
            callback(property_name::HIDDEN);
        }
    }
}
