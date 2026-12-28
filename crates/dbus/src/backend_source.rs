use crate::property::SurfaceProperty;
use glib::Variant;
use smearor_commons_daemon::glib_forward::ContractSource;
use smearor_translucency::SurfaceBackend;
use std::rc::Rc;
use std::rc::Weak;

/// The `ContractSource` a `SignalForwarding` reads
/// `io.smearor.Surface1` values from when the service is driven by a
/// [`SurfaceBackend`] - live reads through the trait, no cache.
///
/// Holds the backend weakly: once the owning `SurfaceService` (or the
/// registration closures, which keep their own strong reference) is
/// gone, `variant_of` reports `None` and the forwarding goes silent,
/// like a `WeakRef` whose object dropped.
#[derive(Debug)]
pub(crate) struct BackendSource(Weak<dyn SurfaceBackend>);

impl BackendSource {
    /// The weak read-end of `backend`.
    pub(crate) fn new(backend: &Rc<dyn SurfaceBackend>) -> Self {
        Self(Rc::downgrade(backend))
    }
}

impl Clone for BackendSource {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl ContractSource<SurfaceProperty> for BackendSource {
    fn variant_of(&self, property: &SurfaceProperty) -> Option<Variant> {
        self.0.upgrade().map(|backend| property.variant(&*backend))
    }
}
