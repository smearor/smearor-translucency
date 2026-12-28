# The Contract Model

`smearor-translucency-model` is the wire vocabulary of
`io.smearor.Surface1` - everything the widget, the D-Bus service and
headless producers (the process manager, launchers, tooling) share.
The default feature set is `std`-only: no glib, no GTK, so spawn
configs and profiles can depend on the contract without pulling GUI
stacks.

## Types

| Type                  | Purpose                                                                                          |
|-----------------------|--------------------------------------------------------------------------------------------------|
| `SurfaceProperty`     | A contract property *with* its value - the typed `(name, value)` pair of `Set`/`GetAll`/`a{sv}`; `dbus_name`/`Display`/`from_wire` carry the wire codec. |
| `SurfaceConfig`       | The writable desired state; `env_pairs` renders it as `IO_SMEAROR_SURFACE_*` pairs for spawn-time injection. |
| `SurfaceReport`       | The read-only live mirror - `ClickThroughRegion` and `SupportedProperties` filled from `GetAll`/`PropertiesChanged`. |
| `SurfaceCapabilities` | Bitflags over the properties a backend honors - what capability-gated serving filters by.        |
| `SupportedProperties` | The `as` payload of the `SupportedProperties` meta-property.                                     |
| `SurfaceRegion`       | The `ClickThroughRegion` payload: `(x, y, w, h)` rectangles in surface coordinates.              |
| `AnimationEasing`     | The transition curve enum shared by the widget, the wire and profiles.                           |
| `env` (module)        | The `IO_SMEAROR_SURFACE_*` variable names - one constant per writable property.                  |
| `property` (module)   | The D-Bus property names as `DBusPropertyName` constants.                                        |

The desired/reported split is deliberate: `SurfaceConfig` carries what
a profile or spawn config may own; `SurfaceReport` mirrors what the
live surface actually is. Both deserialize the same wire shapes, and
the `apply` methods sort each typed `SurfaceProperty` into the right
side - `SurfaceConfig::apply` for writable state, `SurfaceReport::apply`
for the live mirror.

## Features

`serde` is unconditional. Optional integrations gate per dependency:

| Feature         | Adds                                                              |
|-----------------|-------------------------------------------------------------------|
| `glib`          | `glib::Enum` wiring used by the widget's `ParamSpec`s             |
| `zbus`          | `zbus` variant conversions for D-Bus consumers                    |
| `schemars`      | JSON-schema derivations for model-shaped consumers                |
| `async-graphql` | GraphQL enum derivations                                          |
