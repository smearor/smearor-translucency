//! Well-known names of the `io.smearor.Surface1` D-Bus contract.

/// D-Bus interface every smearor-integrated application implements.
pub const INTERFACE_NAME: &str = "io.smearor.Surface1";

/// Object path the interface is served at, below the application's own
/// well-known bus name.
pub const OBJECT_PATH: &str = "/io/smearor/Surface";

/// Prefix shared by all `io.smearor.Surface1` environment variables -
/// the interface name uppercased. One variable per property; see
/// `io.smearor.Surface1.xml` for the property names.
pub const ENV_PREFIX: &str = "IO_SMEAROR_SURFACE";

/// `org.freedesktop.DBus.Error.InvalidArgs` - returned when a method call's
/// parameters don't match the interface signature.
pub(crate) const ERROR_INVALID_ARGS: &str = "org.freedesktop.DBus.Error.InvalidArgs";

/// `org.freedesktop.DBus.Error.UnknownMethod` - returned for method names
/// the interface does not declare.
pub(crate) const ERROR_UNKNOWN_METHOD: &str = "org.freedesktop.DBus.Error.UnknownMethod";

/// The standard `org.freedesktop.DBus.Properties` interface - source of the
/// `PropertiesChanged` signal emitted on property changes.
pub(crate) const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// `org.freedesktop.DBus.Properties.PropertiesChanged` - emitted on the
/// [`PROPERTIES_INTERFACE`] carrying every property changed inside the
/// settle window.
pub(crate) const SIGNAL_PROPERTIES_CHANGED: &str = "PropertiesChanged";

/// The introspection XML of `io.smearor.Surface1`.
pub(crate) const INTERFACE_XML: &str = include_str!("io.smearor.Surface1.xml");

#[cfg(test)]
mod tests {
    use super::INTERFACE_NAME;
    use super::INTERFACE_XML;
    use crate::method::SurfaceMethod;
    use crate::property::SurfaceProperty;
    use gtk4::gio::DBusNodeInfo;
    use std::str::FromStr;

    #[test]
    fn interface_xml_parses_and_contains_surface1() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Surface1 must exist");
        assert_eq!(interface.name(), INTERFACE_NAME);
        for method in ["SetBackgroundOpacity", "GetBackgroundOpacity", "SetClickThrough"] {
            assert!(interface.lookup_method(method).is_some(), "missing method {method}");
        }
        assert!(interface.lookup_property("BackgroundOpacity").is_some());
    }

    /// Guards the XML <-> enum contract: every property must be declared
    /// together with its `Set`/`Get` method pair (the `Set`/`Get` names
    /// parse by construction once the property parses). gio exposes only
    /// `lookup_*`, so the check walks the enum side.
    #[test]
    fn declared_names_match_the_dispatch_enums() {
        let node = DBusNodeInfo::for_xml(INTERFACE_XML).expect("interface XML must parse");
        let interface = node.lookup_interface(INTERFACE_NAME).expect("io.smearor.Surface1 must exist");
        for property in SurfaceProperty::ALL {
            let name = property.dbus_name();
            assert!(interface.lookup_property(name).is_some(), "missing property {name}");
            assert!(interface.lookup_method(&format!("Get{name}")).is_some(), "missing method Get{name}");
            if property.is_writable() {
                assert!(interface.lookup_method(&format!("Set{name}")).is_some(), "missing method Set{name}");
            } else {
                assert!(interface.lookup_method(&format!("Set{name}")).is_none(), "read-only property declares Set{name}");
            }
        }
        // And the other direction: the declared names the service will
        // actually see must parse.
        for method in ["SetBackgroundOpacity", "GetClickThrough", "SetAnimationEasing", "GetChildBackgroundColor"] {
            assert!(SurfaceMethod::from_str(method).is_ok(), "declared method {method} does not parse");
        }
    }
}
