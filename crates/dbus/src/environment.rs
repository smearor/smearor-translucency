use crate::property::SurfaceProperty;
use smearor_translucency::SurfaceBackend;
use std::env;
use tracing::warn;

/// Widget configuration the process manager injects at spawn through
/// `IO_SMEAROR_SURFACE_*` environment variables.
///
/// One variable per `io.smearor.Surface1` property - the property's
/// D-Bus name in `SCREAMING_SNAKE_CASE` below
/// [`ENV_PREFIX`](crate::ENV_PREFIX):
///
/// | Variable                                        | Format                              |
/// |-------------------------------------------------|-------------------------------------|
/// | `IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`         | `f64`, `0.0`-`1.0`                  |
/// | `IO_SMEAROR_SURFACE_BACKGROUND_COLOR`           | CSS color string, `''` unsets       |
/// | `IO_SMEAROR_SURFACE_CLICK_THROUGH`              | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY`   | `f64`, `0.0`-`1.0`                  |
/// | `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR`     | CSS color string, `''` unsets       |
/// | `IO_SMEAROR_SURFACE_ANIMATIONS`                 | `true`/`false`, `1`/`0`, `on`/`off` |
/// | `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`         | `u64` milliseconds                  |
/// | `IO_SMEAROR_SURFACE_ANIMATION_EASING`           | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |
/// | `IO_SMEAROR_SURFACE_HIDDEN`                     | `true`/`false`, `1`/`0`, `on`/`off` - `true` starts unmapped |
///
/// The animatable properties are applied before `Animations`
/// (declaration order), so spawn-time values always land immediately
/// even when animations get enabled in the same environment.
pub struct EnvironmentOverrides {
    /// Collected `(property, raw value)` pairs, in `SurfaceProperty::ALL`
    /// order - absent variables stay absent.
    values: Vec<(SurfaceProperty, String)>,
}

impl EnvironmentOverrides {
    /// Collects every `IO_SMEAROR_SURFACE_*` variable present in the
    /// process environment.
    pub fn from_env() -> Self {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Collects via `lookup`; `from_env`'s testable core.
    fn from_lookup(lookup: impl Fn(&'static str) -> Option<String>) -> Self {
        let values = SurfaceProperty::ALL
            .iter()
            .filter_map(|property| property.env_name().and_then(&lookup).map(|raw| (*property, raw)))
            .collect();
        Self { values }
    }

    /// Whether any `IO_SMEAROR_SURFACE_*` variable was set.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Applies every collected value to `backend` through the property's
    /// setter - the same path a D-Bus `Properties.Set` takes. Unparsable
    /// values are dropped with a warning; undeclared properties skip
    /// the backend silently (`capabilities` gate inside `set`).
    pub fn apply(&self, backend: &dyn SurfaceBackend) {
        for (property, raw) in &self.values {
            let Some(variant) = property.parse_env(raw) else {
                warn!(
                    property = property.dbus_name().as_str(),
                    value = raw,
                    env = ?property.env_name(),
                    "ignoring unparsable surface env override"
                );
                continue;
            };
            property.set(backend, &variant);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EnvironmentOverrides;
    use crate::names::ENV_PREFIX;
    use crate::property::SurfaceProperty;
    use std::collections::HashMap;

    #[test]
    fn collects_only_present_variables() {
        let mut env = HashMap::new();
        env.insert("IO_SMEAROR_SURFACE_CLICK_THROUGH", "true".to_string());
        env.insert("IO_SMEAROR_SURFACE_BACKGROUND_COLOR", "rgba(40,60,255,0.35)".to_string());
        let overrides = EnvironmentOverrides::from_lookup(|name| env.get(name).cloned());
        assert_eq!(overrides.values.len(), 2);
        assert_eq!(overrides.values[0].0, SurfaceProperty::BackgroundColor);
        assert_eq!(overrides.values[1].0, SurfaceProperty::ClickThrough);
    }

    #[test]
    fn empty_when_nothing_is_set() {
        let overrides = EnvironmentOverrides::from_lookup(|_| None);
        assert!(overrides.is_empty());
    }

    #[test]
    fn parses_all_property_formats() {
        let samples: &[(&str, &str)] = &[
            ("IO_SMEAROR_SURFACE_BACKGROUND_OPACITY", "0.5"),
            ("IO_SMEAROR_SURFACE_BACKGROUND_COLOR", "#283cff59"),
            ("IO_SMEAROR_SURFACE_BACKGROUND_COLOR", "rgba(40,60,255,0.35)"),
            ("IO_SMEAROR_SURFACE_BACKGROUND_COLOR", ""),
            ("IO_SMEAROR_SURFACE_CLICK_THROUGH", "on"),
            ("IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY", "0.01"),
            ("IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR", "rebeccapurple"),
            ("IO_SMEAROR_SURFACE_ANIMATIONS", "1"),
            ("IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS", "400"),
            ("IO_SMEAROR_SURFACE_ANIMATION_EASING", "ease-out-cubic"),
        ];
        for (env_name, raw) in samples {
            let property = SurfaceProperty::ALL
                .iter()
                .find(|property| property.env_name() == Some(*env_name))
                .unwrap_or_else(|| panic!("no property for {env_name}"));
            assert!(property.parse_env(raw).is_some(), "{env_name}={raw} failed to parse");
        }
        for bad in ["true-ish", "x", "not-a-color"] {
            assert!(SurfaceProperty::ClickThrough.parse_env(bad).is_none());
            assert!(SurfaceProperty::AnimationSpeedMs.parse_env(bad).is_none());
            assert!(SurfaceProperty::AnimationEasing.parse_env(bad).is_none());
        }
    }

    #[test]
    fn env_names_share_the_prefix() {
        for property in SurfaceProperty::ALL {
            if let Some(env_name) = property.env_name() {
                assert!(env_name.starts_with(ENV_PREFIX));
            }
        }
    }
}
