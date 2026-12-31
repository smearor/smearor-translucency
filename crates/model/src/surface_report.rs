use crate::SurfaceProperty;
use crate::SurfaceRegion;
use serde::Deserialize;
use serde::Serialize;

/// The read-only live mirror of `io.smearor.Surface1` - filled from
/// `GetAll`/`Report*`/`PropertiesChanged` so consumers see the
/// effective surface state without a second probe.
///
/// [`SurfaceConfig`](crate::SurfaceConfig) carries the writable
/// desired state; this report carries what the live surface actually
/// is. The split keeps profiles and spawn configs free of runtime
/// state they cannot own.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[must_use]
pub struct SurfaceReport {
    /// `ClickThroughRegion` - the surface-coordinate rectangles still
    /// taking input while `ClickThrough` is on.
    pub click_through_region: Option<SurfaceRegion>,

    /// `SupportedProperties` - the `io.smearor.Surface1` properties
    /// the backend declares; empty until reported.
    pub supported_properties: Vec<String>,
}

impl SurfaceReport {
    /// Applies one read-only `io.smearor.Surface1` property. Writable
    /// variants are desired state and ignored here; they belong to
    /// [`SurfaceConfig::apply`](crate::SurfaceConfig::apply).
    pub fn apply(&mut self, property: SurfaceProperty) {
        match property {
            SurfaceProperty::ClickThroughRegion(region) => self.click_through_region = Some(region),
            SurfaceProperty::SupportedProperties(names) => self.supported_properties = names.into_vec(),
            SurfaceProperty::BackgroundOpacity(_)
            | SurfaceProperty::BackgroundColor(_)
            | SurfaceProperty::ClickThrough(_)
            | SurfaceProperty::ChildBackgroundOpacity(_)
            | SurfaceProperty::ChildBackgroundColor(_)
            | SurfaceProperty::Animations(_)
            | SurfaceProperty::AnimationSpeedMs(_)
            | SurfaceProperty::AnimationEasing(_)
            | SurfaceProperty::Hidden(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_color::Alpha;
    use smearor_commons_geometry::Rectangle;

    /// `apply` fills only the mirrored live fields.
    #[test]
    fn test_apply() {
        let mut report = SurfaceReport::default();
        let region = SurfaceRegion::from(vec![Rectangle::from_xywh(1, 2, 3, 4)]);
        report.apply(SurfaceProperty::ClickThroughRegion(region.clone()));
        assert_eq!(report.click_through_region, Some(region));
        report.apply(SurfaceProperty::BackgroundOpacity(Alpha::new(0.5)));
        assert!(report.click_through_region.is_some());
    }
}
