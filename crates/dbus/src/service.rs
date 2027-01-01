use crate::backend_source::BackendSource;
use crate::method::SurfaceMethod;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::SurfaceProperty;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_translucency::SmearorTranslucency;
use smearor_translucency::SurfaceBackend;
use std::rc::Rc;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Surface1` registration on an application's
/// D-Bus connection. The served object is a [`SurfaceBackend`] - a
/// [`SmearorTranslucency`] widget or an app-side implementation; its
/// [`SurfaceBackend::capabilities`] select which contract members get
/// declared. Dropping the service unregisters the object and detaches
/// signal forwarding.
#[derive(Debug)]
pub struct SurfaceService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Surface1` object; `Option` so
    /// `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `PropertiesChanged` forwarding.
    forwarding: SignalForwarding<BackendSource, SurfaceProperty>,
}

impl SurfaceService {
    /// Registers `io.smearor.Surface1` at [`OBJECT_PATH`] on `connection`
    /// and drives `backend` from incoming method calls. `None` when the
    /// interface XML fails to parse or the registration is refused (e.g. no
    /// session bus). The registration closures keep `backend` alive for the
    /// lifetime of the service.
    ///
    /// The interface is restricted to `backend.capabilities()`; value
    /// reads (`Get`/`GetAll`/`PropertiesChanged`) and
    /// [`SurfaceBackend::watch`]-driven change forwarding run
    /// through the trait - no GObject is required on the far end. The
    /// registration closures hold `backend` for the registration's
    /// lifetime; the forwarding reads through a weak handle, so
    /// nothing else has to keep it alive.
    pub fn register_backend(connection: &DBusConnection, backend: Rc<dyn SurfaceBackend>) -> Option<Self> {
        Self::register_backend_at(connection, OBJECT_PATH, backend)
    }

    /// Like [`Self::register_backend`], but the object hangs at
    /// `object_path` instead of [`OBJECT_PATH`] - the instance
    /// variant. `PropertiesChanged` and contract signals emit from
    /// `object_path`, so watchers on `/io/smearor/Surface/<id>` only
    /// see emissions coming from exactly that path.
    pub fn register_backend_at(connection: &DBusConnection, object_path: &str, backend: Rc<dyn SurfaceBackend>) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(&backend.capabilities().interface_xml(INTERFACE_XML))
            .ok()
            .and_then(|node| node.lookup_interface(INTERFACE_NAME))
        {
            Some(interface) => interface,
            None => {
                error!("surface service: failed to parse interface XML");
                return None;
            }
        };

        let method_backend = backend.clone();
        let get_backend = backend.clone();
        let set_backend = backend.clone();
        let registration_id = connection
            .register_object(object_path, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match SurfaceMethod::from_str(method) {
                    Ok(method) => method.dispatch(&*method_backend, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| match SurfaceProperty::from_str(property) {
                Ok(property) => property.variant(&*get_backend),
                // gio only calls this for declared properties; a
                // default-variant fallback cannot leave the handler.
                Err(_) => ().to_variant(),
            })
            .set_property(move |_connection, _sender, _path, _interface, property, value| match SurfaceProperty::from_str(property) {
                Ok(property) => property.set(&*set_backend, &value),
                Err(_) => false,
            })
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%object_path, %INTERFACE_NAME, "surface service: D-Bus interface registered");
                let mut forwarding = SignalForwarding::new_at(connection, BackendSource::new(&backend), object_path);
                forwarding.watch_fn(|notify| backend.watch(notify), |_| true);
                Some(Self {
                    connection: connection.clone(),
                    registration_id: Some(registration_id),
                    forwarding,
                })
            }
            Err(error) => {
                warn!(%error, "surface service: failed to register D-Bus object");
                None
            }
        }
    }

    /// The widget path of [`SurfaceService::register_backend`] - the
    /// widget's own `SurfaceBackend` impl declares every contract
    /// property and forwards `notify` from its pspecs.
    pub fn register(connection: &DBusConnection, widget: &SmearorTranslucency) -> Option<Self> {
        Self::register_backend(connection, Rc::new(widget.clone()))
    }

    /// Registers the service on the application's D-Bus connection, when it
    /// has one. Convenience over [`SurfaceService::register`] for the
    /// common `GtkApplication`/`AdwApplication` case; `None` when the
    /// application is not registered on a bus.
    pub fn register_for_application(application: &impl IsA<Application>, widget: &SmearorTranslucency) -> Option<Self> {
        application
            .upcast_ref::<Application>()
            .dbus_connection()
            .and_then(|connection| Self::register(&connection, widget))
    }
}

impl Drop for SurfaceService {
    fn drop(&mut self) {
        self.forwarding.disconnect();
        if let Some(registration_id) = self.registration_id.take()
            && let Err(error) = self.connection.unregister_object(registration_id)
        {
            warn!(%error, "surface service: failed to unregister D-Bus object");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::backend_source::BackendSource;
    use crate::names::INTERFACE_NAME;
    use crate::names::INTERFACE_XML;
    use crate::names::OBJECT_PATH;
    use crate::property::SurfaceProperty;
    use glib::MainContext;
    use glib::Variant;
    use glib::prelude::*;
    use gtk4::gio;
    use gtk4::gio::DBusNodeInfo;
    use smearor_commons_contract::ContractCapabilities;
    use smearor_commons_contract::PspecName;
    use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
    use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
    use smearor_commons_daemon::glib_forward::ContractSource;
    use smearor_commons_daemon::glib_forward::SignalForwarding;
    use smearor_translucency::SurfaceBackend;
    use smearor_translucency::property_name;
    use smearor_translucency::translucency::surface_backend::WatchCallback;
    use smearor_translucency_model::SurfaceCapabilities;
    use smearor_translucency_model::SurfaceRegion;
    use std::borrow::Cow;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Duration;
    use std::time::Instant;

    /// A minimal `SurfaceBackend`: `ClickThrough` in a cell plus a
    /// `ClickThroughRegion` report, `caps = CLICK_THROUGH |
    /// CLICK_THROUGH_REGION`, and a captured `watch` callback the test
    /// fires manually.
    struct MockBackend {
        /// Current `ClickThrough` value - `click_through`/
        /// `set_click_through` round-trips it.
        click_through: Cell<bool>,
        /// The live input region `click_through_region` reports.
        region: RefCell<SurfaceRegion>,
        /// The callback `watch` was armed with, if any.
        watch_cb: RefCell<Option<WatchCallback>>,
    }

    impl std::fmt::Debug for MockBackend {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("MockBackend").field("click_through", &self.click_through).finish()
        }
    }

    impl Default for MockBackend {
        fn default() -> Self {
            Self {
                click_through: Cell::new(false),
                region: RefCell::new(SurfaceRegion::default()),
                watch_cb: RefCell::new(None),
            }
        }
    }

    impl MockBackend {
        /// Runs the captured `watch` callback as `notify(name)` would.
        fn fire(&self, name: PspecName<'static>) {
            if let Some(callback) = self.watch_cb.borrow().as_ref() {
                callback(name);
            }
        }
    }

    impl SurfaceBackend for MockBackend {
        fn click_through(&self) -> bool {
            self.click_through.get()
        }

        fn set_click_through(&self, click_through: bool) {
            self.click_through.set(click_through);
        }

        fn click_through_region(&self) -> SurfaceRegion {
            self.region.borrow().clone()
        }

        fn capabilities(&self) -> SurfaceCapabilities {
            SurfaceCapabilities::CLICK_THROUGH.union(SurfaceCapabilities::CLICK_THROUGH_REGION)
        }

        fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
            *self.watch_cb.borrow_mut() = Some(callback);
            None
        }
    }

    /// `capabilities()` cuts the canonical XML to the declared
    /// members: `ClickThrough`/`ClickThroughRegion` plus the
    /// always-declared `SupportedProperties`.
    #[test]
    fn minimal_backend_filters_interface_xml() {
        let backend = MockBackend::default();
        let xml = backend.capabilities().interface_xml(INTERFACE_XML);
        let node = DBusNodeInfo::for_xml(&xml).expect("filtered XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Surface1 must exist");
        assert!(interface.lookup_property("ClickThrough").is_some());
        assert!(interface.lookup_method("SetClickThrough").is_some());
        assert!(interface.lookup_method("GetClickThrough").is_some());
        assert!(interface.lookup_property("ClickThroughRegion").is_some());
        assert!(interface.lookup_method("GetClickThroughRegion").is_some());
        // Read-only report property: no setter.
        assert!(interface.lookup_method("SetClickThroughRegion").is_none());
        for property in SurfaceProperty::ALL {
            if matches!(
                property,
                SurfaceProperty::ClickThrough | SurfaceProperty::ClickThroughRegion | SurfaceProperty::SupportedProperties
            ) {
                continue;
            }
            let name = property.dbus_name();
            assert!(interface.lookup_property(name.as_str()).is_none(), "{name} should be filtered");
            assert!(interface.lookup_method(&format!("Set{name}")).is_none());
            assert!(interface.lookup_method(&format!("Get{name}")).is_none());
        }
        // `SupportedProperties` is always declared - read-only meta-info.
        assert!(interface.lookup_property("SupportedProperties").is_some());
        assert!(interface.lookup_method("GetSupportedProperties").is_some());
        assert!(interface.lookup_method("SetSupportedProperties").is_none());
    }

    /// `set` rejects writes the backend's capabilities do not declare
    /// and read-only reports - the `false` `dispatch` answers with
    /// `InvalidArgs`/`PropertyReadOnly` - and applies declared ones
    /// through the trait.
    #[test]
    fn unsupported_and_readonly_property_set_is_rejected() {
        let backend = MockBackend::default();
        assert!(!SurfaceProperty::BackgroundOpacity.set(&backend, &0.5_f64.to_variant()));
        assert!(!SurfaceProperty::Animations.set(&backend, &true.to_variant()));
        assert!(!SurfaceProperty::ClickThroughRegion.set(&backend, &Vec::<(i32, i32, i32, i32)>::new().to_variant()));
        assert!(!SurfaceProperty::SupportedProperties.set(&backend, &vec!["ClickThrough".to_string()].to_variant()));
        assert!(SurfaceProperty::ClickThrough.set(&backend, &true.to_variant()));
        assert!(backend.click_through());
        // And `variant` reads the same state back.
        assert_eq!(SurfaceProperty::ClickThrough.variant(&backend).get::<bool>(), Some(true));
    }

    /// `caps = ALL` short-circuits to the canonical XML verbatim -
    /// `Cow::Borrowed`, byte-identical to introspection.
    #[test]
    fn all_capabilities_return_the_canonical_xml() {
        let Cow::Borrowed(xml) = SurfaceCapabilities::ALL.interface_xml(INTERFACE_XML) else {
            panic!("ALL should not allocate a filtered XML");
        };
        assert_eq!(xml, INTERFACE_XML);
    }

    /// `GetAll`/`Get` on `SupportedProperties` answers exactly the
    /// names the backend declares - the `as` the sidebar's
    /// property-gating reads.
    #[test]
    fn supported_properties_reports_the_declared_names() {
        let backend = MockBackend::default();
        let variant = SurfaceProperty::SupportedProperties.variant(&backend);
        assert_eq!(
            variant.get::<Vec<String>>(),
            Some(vec!["ClickThrough".to_string(), "ClickThroughRegion".to_string(), "SupportedProperties".to_string()])
        );
    }

    /// `watch_fn` arms the backend's `watch`; its `PspecName` callback
    /// maps through `from_pspec_name` into a debounced
    /// `PropertiesChanged` carrying the live backend value. Uses the
    /// session bus when one is available, and skips otherwise.
    #[test]
    fn backend_watch_emits_properties_changed() {
        let Ok(connection) = gio::bus_get_sync(gio::BusType::Session, None::<&gio::Cancellable>) else {
            return;
        };
        let mock = Rc::new(MockBackend::default());
        let backend: Rc<dyn SurfaceBackend> = mock.clone();
        mock.set_click_through(true);

        let mut forwarding = SignalForwarding::new(&connection, BackendSource::new(&backend));
        forwarding.watch_fn(|notify| backend.watch(notify), |_| true);

        let seen = Rc::new(Cell::new(false));
        let check = seen.clone();
        let _subscription = connection.subscribe_to_signal(
            None::<&str>,
            Some(PROPERTIES_INTERFACE),
            Some(SIGNAL_PROPERTIES_CHANGED),
            Some(OBJECT_PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |signal| {
                let Some((_interface, changed, _invalidated)) = signal.parameters.get::<(String, HashMap<String, Variant>, Vec<String>)>() else {
                    return;
                };
                check.set(changed.contains_key("ClickThrough"));
            },
        );

        mock.fire(property_name::CLICK_THROUGH);

        // The 200 ms settle window plus the bus round-trip: poll the
        // default main context until the signal lands.
        let deadline = Instant::now() + Duration::from_secs(2);
        while Instant::now() < deadline && !seen.get() {
            MainContext::default().iteration(false);
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(seen.get(), "PropertiesChanged with ClickThrough was not emitted");
        assert_eq!(
            BackendSource::new(&backend)
                .variant_of(&SurfaceProperty::ClickThrough)
                .and_then(|v| v.get::<bool>()),
            Some(true)
        );
    }
}
