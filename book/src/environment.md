# Environment Variables

The process manager injects spawn-time configuration through
`IO_SMEAROR_SURFACE_*` environment variables - one per writable
`io.smearor.Surface1` property, named after the D-Bus property below the
`IO_SMEAROR_SURFACE` prefix (`smearor_translucency_dbus::ENV_PREFIX`).

```rust,no_run
# use smearor_translucency::SmearorTranslucency;
# use smearor_translucency_dbus::EnvironmentOverrides;
let widget = SmearorTranslucency::new();
EnvironmentOverrides::from_env().apply(&widget);
```

Each value goes through the same parsing and setter path a D-Bus
`Properties.Set` call takes, against any `SurfaceBackend` - the widget
or an app-side implementation. Unparsable values are skipped with a
warning, and properties the backend does not declare are skipped
silently (the `capabilities` gate inside `set`). The animatable
properties apply before `Animations`, so spawn-time values land
immediately even when animations get enabled in the same environment.

One variable per *writable* property - the read-only report properties
`ClickThroughRegion` and `SupportedProperties` carry live state and
have no variable. The names themselves are shared constants in
`smearor_translucency_model::env`, so producers and the consumer cannot
drift apart; a typed desired state renders them through
`SurfaceConfig::env_pairs` - see [The Contract Model](model.md).

| Variable                                      | Format                                                        |
|-----------------------------------------------|---------------------------------------------------------------|
| `IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`       | `f64`, `0.0`-`1.0`                                            |
| `IO_SMEAROR_SURFACE_BACKGROUND_COLOR`         | CSS color string, `''` unsets                                 |
| `IO_SMEAROR_SURFACE_CLICK_THROUGH`            | `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive)        |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY` | `f64`, `0.0`-`1.0`                                            |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR`   | CSS color string, `''` unsets                                 |
| `IO_SMEAROR_SURFACE_ANIMATIONS`               | `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive)        |
| `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`       | `u64` milliseconds                                            |
| `IO_SMEAROR_SURFACE_ANIMATION_EASING`         | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |

Example - start the demo faded in with animations on:

```sh
IO_SMEAROR_SURFACE_BACKGROUND_OPACITY=0.6 \
IO_SMEAROR_SURFACE_ANIMATIONS=true \
IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS=600 \
cargo run -p smearor-translucency-dbus --example remote_control
```
