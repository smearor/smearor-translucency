use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rectangle;
use std::fmt::Display;
use std::fmt::Formatter;
use std::str::FromStr;

/// The click-through region of `io.smearor.Surface1` - the
/// axis-aligned rectangles in surface coordinates that still take
/// input while `ClickThrough` is on.
///
/// GUI-free by design: the `cairo::Region` decomposition lives in
/// `smearor-translucency`'s widget; this type only carries the
/// rectangle list between contract peers. The wire-string form is
/// `"x,y,w,h;x,y,w,h"` ([`Display`]/[`FromStr`]); the empty string is
/// the empty region.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct SurfaceRegion(pub Vec<Rectangle<i32>>);

impl SurfaceRegion {
    /// Creates a region from surface-coordinate rectangles.
    pub fn new(rects: Vec<Rectangle<i32>>) -> Self {
        Self(rects)
    }

    /// The rectangles in surface coordinates.
    pub fn rects(&self) -> &[Rectangle<i32>] {
        &self.0
    }

    /// Whether the region holds no rectangles.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The `a(iiii)` `(x, y, width, height)` tuples of the D-Bus wire
/// shape - the convenient conversion for `Variant` decoders.
impl From<Vec<(i32, i32, i32, i32)>> for SurfaceRegion {
    fn from(rects: Vec<(i32, i32, i32, i32)>) -> Self {
        rects
            .into_iter()
            .map(|(x, y, width, height)| Rectangle::from_xywh(x, y, width, height))
            .collect()
    }
}

impl From<Vec<Rectangle<i32>>> for SurfaceRegion {
    fn from(rects: Vec<Rectangle<i32>>) -> Self {
        Self(rects)
    }
}

impl FromIterator<Rectangle<i32>> for SurfaceRegion {
    fn from_iter<T: IntoIterator<Item = Rectangle<i32>>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Display for SurfaceRegion {
    /// The `"x,y,w,h;x,y,w,h"` wire form - empty for an empty region.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let rects = self
            .0
            .iter()
            .map(|rect| format!("{},{},{},{}", rect.min.x, rect.min.y, rect.size.x, rect.size.y))
            .collect::<Vec<_>>()
            .join(";");
        rects.fmt(f)
    }
}

impl FromStr for SurfaceRegion {
    type Err = ();

    /// Parses the `"x,y,w,h;x,y,w,h"` wire form; the empty string
    /// yields the empty region. Malformed rectangles fail the whole
    /// parse - there is no partial region.
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value.is_empty() {
            return Ok(Self::default());
        }
        value
            .split(';')
            .map(|rect| {
                let mut parts = rect.split(',');
                let next = |parts: &mut std::str::Split<'_, char>| parts.next().and_then(|part| part.parse::<i32>().ok());
                let (x, y, w, h) = (next(&mut parts)?, next(&mut parts)?, next(&mut parts)?, next(&mut parts)?);
                if parts.next().is_some() {
                    return None;
                }
                Some(Rectangle::from_xywh(x, y, w, h))
            })
            .collect::<Option<Vec<_>>>()
            .map(Self)
            .ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Rectangle;

    /// The string codec round-trips rectangle lists.
    #[test]
    fn wire_round_trip() {
        let region = SurfaceRegion::new(vec![Rectangle::from_xywh(23, 24, 1924, 38), Rectangle::from_xywh(49, 85, 138, 46)]);
        let wire = region.to_string();
        assert_eq!(wire, "23,24,1924,38;49,85,138,46");
        assert_eq!(wire.parse::<SurfaceRegion>(), Ok(region));
    }

    /// The empty wire string is the empty region.
    #[test]
    fn empty_wire_is_empty_region() {
        assert_eq!("".parse::<SurfaceRegion>(), Ok(SurfaceRegion::default()));
        assert_eq!(SurfaceRegion::default().to_string(), "");
    }

    /// Malformed parts fail the whole parse.
    #[test]
    fn malformed_rects_are_rejected() {
        for raw in ["1,2,3", "1,2,3,4,5", "a,b,c,d", "1,2,3,4;"] {
            assert!(raw.parse::<SurfaceRegion>().is_err(), "input: {raw}");
        }
    }
}
