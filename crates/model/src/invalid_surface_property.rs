use smearor_commons_contract::DBusPropertyName;

/// The failure modes of parsing a `io.smearor.Surface1`
/// `property`/`value` pair - either the interface has no property of
/// that name, or the value does not match the property's type.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum InvalidSurfaceProperty {
    /// `io.smearor.Surface1` has no property of this name.
    #[error("unknown io.smearor.Surface1 property '{0}'")]
    UnknownName(String),
    /// The property exists but `value` does not parse into its type.
    #[error("invalid value '{value}' for io.smearor.Surface1.{property}")]
    InvalidValue {
        /// The rejected property's D-Bus name.
        property: DBusPropertyName<'static>,
        /// The rejected value.
        value: String,
    },
}
