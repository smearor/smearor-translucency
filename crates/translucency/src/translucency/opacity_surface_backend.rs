//! `OpacitySurfaceBackend` - a ready-made [`SurfaceBackend`] over a
//! shared alpha cell for apps whose surface state lives outside the
//! [`SmearorTranslucency`](crate::SmearorTranslucency) widget
//! (engine-driven apps with their own backdrop alpha cell).

use crate::translucency::property_name;
use crate::translucency::surface_backend::SurfaceBackend;
use crate::translucency::surface_backend::WatchCallback;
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
/// repaint + persist). `caps = BACKGROUND_OPACITY` alone:
/// `ClickThrough` needs region machinery this backend does not own,
/// and the child/color/animation properties have no cell
/// counterpart.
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
        }
    }

    /// Diffs the cell once per frame tick and fires the armed
    /// callback when the alpha moved.
    pub fn poll(&self) {
        let opacity = self.opacity.get();
        if opacity != self.last.replace(opacity)
            && let Some(callback) = self.watch.borrow().as_ref()
        {
            callback(property_name::BACKGROUND_OPACITY);
        }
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

    fn capabilities(&self) -> SurfaceCapabilities {
        SurfaceCapabilities::BACKGROUND_OPACITY
    }

    /// The cell fires no signal - `poll` does the diffing; the
    /// returned closure disarms the callback.
    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        let cell = self.watch.clone();
        *cell.borrow_mut() = Some(callback);
        Some(Box::new(move || *cell.borrow_mut() = None))
    }
}
