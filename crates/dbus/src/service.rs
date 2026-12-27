use crate::method::SurfaceMethod;
use crate::names::INTERFACE_NAME;
use crate::names::INTERFACE_XML;
use crate::names::OBJECT_PATH;
use crate::property::SurfaceProperty;
use glib::WeakRef;
use glib::prelude::*;
use gtk4::Application;
use gtk4::gio::DBusConnection;
use gtk4::gio::DBusNodeInfo;
use gtk4::gio::RegistrationId;
use gtk4::gio::prelude::ApplicationExt;
use smearor_commons_contract::well_known::ERROR_UNKNOWN_METHOD;
use smearor_commons_daemon::glib_forward::SignalForwarding;
use smearor_translucency::SmearorTranslucency;
use std::str::FromStr;
use tracing::error;
use tracing::info;
use tracing::warn;

/// Owns the `io.smearor.Surface1` registration of a
/// [`SmearorTranslucency`] on an application's D-Bus connection. Dropping
/// the service unregisters the object and detaches signal forwarding.
#[derive(Debug)]
pub struct SurfaceService {
    /// Connection the object was registered on; needed to unregister.
    connection: DBusConnection,
    /// Registration of the `io.smearor.Surface1` object; `Option` so
    /// `Drop` can take it without moving out of `&mut self`.
    registration_id: Option<RegistrationId>,
    /// Debounced `PropertiesChanged` forwarding.
    forwarding: SignalForwarding<WeakRef<SmearorTranslucency>, SurfaceProperty>,
}

impl SurfaceService {
    /// Registers `io.smearor.Surface1` at [`OBJECT_PATH`] on `connection`
    /// and drives `widget` from incoming method calls. `None` when the
    /// interface XML fails to parse or the registration is refused (e.g. no
    /// session bus). The registration closures keep `widget` alive for the
    /// lifetime of the service.
    pub fn register(connection: &DBusConnection, widget: &SmearorTranslucency) -> Option<Self> {
        let interface = match DBusNodeInfo::for_xml(INTERFACE_XML).ok().and_then(|node| node.lookup_interface(INTERFACE_NAME)) {
            Some(interface) => interface,
            None => {
                error!("surface service: failed to parse interface XML");
                return None;
            }
        };

        let method_widget = widget.clone();
        let property_widget = widget.clone();
        let set_widget = widget.clone();
        let registration_id = connection
            .register_object(OBJECT_PATH, &interface)
            .method_call(
                move |_connection, _sender, _path, _interface, method, parameters, invocation| match SurfaceMethod::from_str(method) {
                    Ok(method) => method.dispatch(&method_widget, &parameters, invocation),
                    Err(_) => invocation.return_dbus_error(ERROR_UNKNOWN_METHOD, method),
                },
            )
            .property(move |_connection, _sender, _path, _interface, property| match SurfaceProperty::from_str(property) {
                Ok(property) => property.variant(&property_widget),
                // gio only calls this for declared properties; a
                // default-variant fallback cannot leave the handler.
                Err(_) => ().to_variant(),
            })
            .set_property(move |_connection, _sender, _path, _interface, property, value| match SurfaceProperty::from_str(property) {
                Ok(property) => property.set(&set_widget, &value),
                Err(_) => false,
            })
            .build();

        match registration_id {
            Ok(registration_id) => {
                info!(%OBJECT_PATH, %INTERFACE_NAME, "surface service: D-Bus interface registered");
                let forwarding = SignalForwarding::watching(connection, widget);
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
