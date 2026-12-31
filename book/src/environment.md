# Environment Variables

The spawn-time half of the contract: producers inject
`IO_SMEAROR_SURFACE_*` variables before `exec`; the consumer side reads
them at startup through `EnvironmentOverrides` and applies them through
the same setter path a D-Bus `Properties.Set` takes - one variable per
writable `io.smearor.Surface1` property, named after the D-Bus property
below the `IO_SMEAROR_SURFACE` prefix
(`smearor_translucency_dbus::ENV_PREFIX`).

## The variables

| Variable                                      | Format                                                        | Example                     |
|-----------------------------------------------|---------------------------------------------------------------|-----------------------------|
| `IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`       | `f64`, `0.0`-`1.0`                                            | `0.6`                       |
| `IO_SMEAROR_SURFACE_BACKGROUND_COLOR`         | CSS color string, `''` unsets                                 | `rgba(40,60,255,0.35)`      |
| `IO_SMEAROR_SURFACE_CLICK_THROUGH`            | `true`/`1`/`on`, `false`/`0`/`off`                            | `true`                      |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY` | `f64`, `0.0`-`1.0`                                            | `0.5`                       |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR`   | CSS color string, `''` unsets                                 | `rebeccapurple`             |
| `IO_SMEAROR_SURFACE_ANIMATIONS`               | `true`/`1`/`on`, `false`/`0`/`off`                            | `true`                      |
| `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`       | `u64` milliseconds                                            | `600`                       |
| `IO_SMEAROR_SURFACE_ANIMATION_EASING`         | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` | `ease-out-cubic` |
| `IO_SMEAROR_SURFACE_HIDDEN`                   | `true`/`1`/`on`, `false`/`0`/`off`                            | `true`                      |

All spellings are case-insensitive. The read-only `ClickThroughRegion`
and `SupportedProperties` have no variable - they describe the live
surface and cannot be pre-seeded.

## The pipeline

```mermaid
flowchart LR
    subgraph Producer["producer side"]
        PM["process manager /<br/>launcher"]
        CFG["SurfaceConfig<br/>.env_pairs()"]
        PM --> CFG
    end

    subgraph Spawn["exec"]
        ENV["IO_SMEAROR_SURFACE_*<br/>in child env"]
    end

    subgraph Consumer["consumer side (the app)"]
        EO["EnvironmentOverrides<br/>.from_env()"]
        APP["apply(backend)<br/>= the Properties.Set path"]
        BE["SurfaceBackend"]
        EO --> APP --> BE
    end

    CFG --> ENV --> EO
```

<figure class="diagram">
  <img src="img/env-injection.svg" alt="The process manager builds SurfaceConfig env pairs, injects them at exec, the app collects them with EnvironmentOverrides::from_env and applies them to the backend">
  <figcaption>one canonical name per writable property - shared literals prevent drift between the repos</figcaption>
</figure>

## Consuming

```rust,no_run
# use smearor_translucency::SmearorTranslucency;
# use smearor_translucency_dbus::EnvironmentOverrides;
let widget = SmearorTranslucency::new();
EnvironmentOverrides::from_env().apply(&widget);
```

- `from_env` collects every present variable in `SurfaceProperty::ALL`
  order; absent variables stay absent, so the app's own defaults
  survive.
- `apply` parses each raw value into the setter's variant (`parse_env`)
  and drops unparsable input with a `warn!` - a mistyped
  `maybe` opacity never reaches the backend. Properties the backend does
  not declare are skipped silently (the `capabilities` gate inside
  `set`), and `apply` works against any `SurfaceBackend` - the widget or
  an app-side implementation.
- The animatable properties are applied before `Animations`
  (declaration order), so spawn-time values land immediately even when
  animations get enabled in the same environment.

## Producing

On the producer side, `SurfaceConfig::env_pairs()` renders the same
variables from a typed config - see [the model crate](model.md). The
names themselves are shared constants in
`smearor_translucency_model::env`, so producers and the consumer cannot
drift apart:

```rust
use smearor_translucency_model::SurfaceConfig;
use std::process::Command;

let config = SurfaceConfig {
    background_opacity: Some(0.6.into()),
    animations: Some(true),
    ..Default::default()
};

let mut command = Command::new("my-app");
for (name, value) in config.env_pairs() {
    command.env(name, value);
}
command.spawn()?;
```

## Hand-launching

Start the demo faded in with animations on:

```sh
IO_SMEAROR_SURFACE_BACKGROUND_OPACITY=0.6 \
IO_SMEAROR_SURFACE_ANIMATIONS=true \
IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS=600 \
cargo run -p smearor-translucency-dbus --example remote_control
```
