use crate::property;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_contract::ContractCapabilities;
use smearor_commons_contract::DBusPropertyName;

/// Bitflags over the `io.smearor.Surface1` properties - which of
/// them a `SurfaceBackend` honors.
///
/// `SurfaceCapabilities::ALL` is the `SmearorTranslucency` path. The
/// flag algebra, the `SupportedProperties` listing and the
/// introspection filter ride on [`ContractCapabilities`] - this type
/// contributes the flag constants and the member table.
/// `ClickThroughRegion` is read-only live state; its flag gates the
/// *declaration* (a backend without a region source omits it from
/// `GetAll` and introspection), writability stays orthogonal.
/// `SupportedProperties` itself is meta-information every backend
/// serves - it lives in `ALWAYS_DECLARED`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SurfaceCapabilities(u16);

impl SurfaceCapabilities {
    /// `BackgroundOpacity` (d) - background layer alpha.
    pub const BACKGROUND_OPACITY: Self = Self(1 << 0);
    /// `BackgroundColor` (s) - backdrop tint.
    pub const BACKGROUND_COLOR: Self = Self(1 << 1);
    /// `ClickThrough` (b) - empty input region on the surface.
    pub const CLICK_THROUGH: Self = Self(1 << 2);
    /// `ClickThroughRegion` (a(iiii), read) - the live input-region
    /// report; declaration-gated, read-only regardless.
    pub const CLICK_THROUGH_REGION: Self = Self(1 << 3);
    /// `ChildBackgroundOpacity` (d) - descendant background alpha.
    pub const CHILD_BACKGROUND_OPACITY: Self = Self(1 << 4);
    /// `ChildBackgroundColor` (s) - descendant background color.
    pub const CHILD_BACKGROUND_COLOR: Self = Self(1 << 5);
    /// `Animations` (b) - animated property transitions.
    pub const ANIMATIONS: Self = Self(1 << 6);
    /// `AnimationSpeedMs` (t) - transition duration.
    pub const ANIMATION_SPEED_MS: Self = Self(1 << 7);
    /// `AnimationEasing` (s) - transition curve.
    pub const ANIMATION_EASING: Self = Self(1 << 8);
    /// `Hidden` (b) - the surface stays unmapped.
    pub const HIDDEN: Self = Self(1 << 9);

    /// Every contract property - the `SmearorTranslucency` default.
    pub const ALL: Self = Self((1 << 10) - 1);

    /// The union of `self` and `other`.
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl ContractCapabilities for SurfaceCapabilities {
    const ALL: Self = Self::ALL;
    const ALWAYS_DECLARED: &'static [DBusPropertyName<'static>] = &[property::SUPPORTED_PROPERTIES];
    const PROPERTY_FLAGS: &'static [(Self, DBusPropertyName<'static>)] = &[
        (Self::BACKGROUND_OPACITY, property::BACKGROUND_OPACITY),
        (Self::BACKGROUND_COLOR, property::BACKGROUND_COLOR),
        (Self::CLICK_THROUGH, property::CLICK_THROUGH),
        (Self::CLICK_THROUGH_REGION, property::CLICK_THROUGH_REGION),
        (Self::CHILD_BACKGROUND_OPACITY, property::CHILD_BACKGROUND_OPACITY),
        (Self::CHILD_BACKGROUND_COLOR, property::CHILD_BACKGROUND_COLOR),
        (Self::ANIMATIONS, property::ANIMATIONS),
        (Self::ANIMATION_SPEED_MS, property::ANIMATION_SPEED_MS),
        (Self::ANIMATION_EASING, property::ANIMATION_EASING),
        (Self::HIDDEN, property::HIDDEN),
    ];

    fn from_bits(bits: u64) -> Self {
        Self(bits as u16)
    }

    fn to_bits(self) -> u64 {
        self.0 as u64
    }
}

smearor_commons_contract::impl_contract_capability_ops!(SurfaceCapabilities);

#[cfg(test)]
mod tests {
    use super::SurfaceCapabilities;
    use smearor_commons_contract::ContractCapabilities;

    #[test]
    fn flags_pick_out_single_properties() {
        assert!(SurfaceCapabilities::CLICK_THROUGH.supports_property(crate::property::CLICK_THROUGH));
        assert!(!SurfaceCapabilities::CLICK_THROUGH.supports_property(crate::property::BACKGROUND_COLOR));
        assert!(!SurfaceCapabilities::empty().supports_property(crate::property::ANIMATIONS));
    }

    /// `ALL` lists every contract property plus the always-declared
    /// meta-property - the full `SurfaceProperty::ALL` vocabulary.
    #[test]
    fn all_lists_every_declared_property() {
        let names = SurfaceCapabilities::ALL.supported_properties().collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![
                crate::property::BACKGROUND_OPACITY,
                crate::property::BACKGROUND_COLOR,
                crate::property::CLICK_THROUGH,
                crate::property::CLICK_THROUGH_REGION,
                crate::property::CHILD_BACKGROUND_OPACITY,
                crate::property::CHILD_BACKGROUND_COLOR,
                crate::property::ANIMATIONS,
                crate::property::ANIMATION_SPEED_MS,
                crate::property::ANIMATION_EASING,
                crate::property::HIDDEN,
                crate::property::SUPPORTED_PROPERTIES,
            ]
        );
    }
}
