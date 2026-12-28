use crate::property::SurfaceProperty;
use crate::unknown_method::UnknownMethod;
use glib::Variant;
use gtk4::gio::DBusMethodInvocation;
use smearor_commons_contract::well_known::ERROR_INVALID_ARGS;
use smearor_translucency::SurfaceBackend;
use std::str::FromStr;

/// A method declared by `io.smearor.Surface1` (see
/// `io.smearor.Surface1.xml`). Every property `X` of the interface is
/// reachable through a `SetX`/`GetX` method pair - read-only
/// properties like `ClickThroughRegion` only declare `Get`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SurfaceMethod {
    /// `SetX(v value)` - applies `value` to property `X`, e.g.
    /// `SetBackgroundOpacity`, `SetClickThrough`.
    Set(SurfaceProperty),
    /// `GetX() -> (v value)` - returns property `X`'s current value, e.g.
    /// `GetBackgroundOpacity`, `GetClickThrough`.
    Get(SurfaceProperty),
}

impl SurfaceMethod {
    /// Dispatches the call against `backend` and replies on `invocation`.
    /// Parameter mismatches are answered with
    /// `org.freedesktop.DBus.Error.InvalidArgs`.
    pub(crate) fn dispatch(&self, backend: &dyn SurfaceBackend, parameters: &Variant, invocation: DBusMethodInvocation) {
        match self {
            Self::Set(property) => {
                let valid = property.is_writable() && parameters.n_children() == 1 && property.set(backend, &parameters.child_value(0));
                if valid {
                    invocation.return_value(None);
                } else {
                    self.invalid_args(invocation);
                }
            }
            Self::Get(property) => {
                let result = Variant::tuple_from_iter([property.variant(backend)]);
                invocation.return_value(Some(&result));
            }
        }
    }

    /// Replies `InvalidArgs` with this method's expected signature.
    fn invalid_args(&self, invocation: DBusMethodInvocation) {
        let hint = match self {
            Self::Set(property) => match property {
                SurfaceProperty::BackgroundOpacity | SurfaceProperty::ChildBackgroundOpacity => "expected (value: d)",
                _ => "expected (value)",
            },
            Self::Get(_) => "expected ()",
        };
        invocation.return_dbus_error(ERROR_INVALID_ARGS, hint);
    }
}

impl FromStr for SurfaceMethod {
    type Err = UnknownMethod;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.strip_prefix("Set")
            .and_then(|property| SurfaceProperty::from_str(property).ok().filter(SurfaceProperty::is_writable).map(Self::Set))
            .or_else(|| {
                name.strip_prefix("Get")
                    .and_then(|property| SurfaceProperty::from_str(property).ok().map(Self::Get))
            })
            .ok_or_else(|| UnknownMethod(name.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::SurfaceMethod;
    use crate::property::SurfaceProperty;
    use std::str::FromStr;

    #[test]
    fn parses_declared_method_names() {
        assert_eq!(SurfaceMethod::from_str("SetBackgroundOpacity"), Ok(SurfaceMethod::Set(SurfaceProperty::BackgroundOpacity)));
        assert_eq!(SurfaceMethod::from_str("GetBackgroundColor"), Ok(SurfaceMethod::Get(SurfaceProperty::BackgroundColor)));
        assert_eq!(SurfaceMethod::from_str("SetAnimationEasing"), Ok(SurfaceMethod::Set(SurfaceProperty::AnimationEasing)));
    }

    #[test]
    fn rejects_unknown_method_names() {
        assert!(SurfaceMethod::from_str("set_background_opacity").is_err());
        assert!(SurfaceMethod::from_str("Fade").is_err());
        assert!(SurfaceMethod::from_str("SetFoo").is_err());
        assert!(SurfaceMethod::from_str("").is_err());
    }
}
