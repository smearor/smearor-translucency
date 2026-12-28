# The Contract Model

`smearor-translucency-model` is the wire vocabulary of
`io.smearor.Surface1`. Everything in it is `std`-only at the default
feature set, so headless producers - the process manager, tests,
tooling - can depend on the contract without pulling GTK, D-Bus or
compositor stacks. `serde` is unconditional; `glib`, `schemars`,
`async-graphql` and `zbus` integrations live behind feature gates named
after their dependency.

## What's inside

- **`property`** - one `DBusPropertyName` constant per declared contract
  property (`BACKGROUND_OPACITY`, `CLICK_THROUGH_REGION`, …
  `SUPPORTED_PROPERTIES`), shared by the service, the typed enum and the
  interface XML so wire names cannot drift.
- **`env`** - the `IO_SMEAROR_SURFACE_*` variable names, one per writable
  property; producers write them before `exec`, the consumer reads them
  at startup.
- **`SurfaceProperty`** - the typed enum counterpart of the
  `(property-name, value)` pairs carried by `Properties.GetAll`/`Set`
  and `a{sv}` reports.
- **`SurfaceConfig` / `SurfaceReport`** - the desired-state seed and the
  read-only live mirror.
- **`SurfaceCapabilities`** - bitflags over the nine declarable
  properties; which of them a backend honors.
- **`SupportedProperties` / `SurfaceRegion`** - the meta-property and
  live-state payload wrappers.
- **`AnimationEasing`** - the transition curve enum shared by the
  widget, the wire and profiles.

## SurfaceProperty

One enum variant per contract property, carrying its typed value:

```rust
pub enum SurfaceProperty {
    BackgroundOpacity(Alpha),
    BackgroundColor(Option<Color<f64>>),
    ClickThrough(bool),
    ClickThroughRegion(SurfaceRegion),
    ChildBackgroundOpacity(Alpha),
    ChildBackgroundColor(Option<Color<f64>>),
    Animations(bool),
    AnimationSpeedMs(Milliseconds),
    AnimationEasing(AnimationEasing),
    SupportedProperties(SupportedProperties),
}
```

Three codecs connect it to the wire:

- `dbus_name()` - the D-Bus name declared in the interface XML;
- `Display` - the value's wire-string form, the same spelling the
  `IO_SMEAROR_SURFACE_*` consumers accept;
- `from_wire(name, value)` - the fallible inverse, returning
  `InvalidSurfaceProperty::UnknownName` or `InvalidValue`.

Adding a contract property is a compile error in every `match` over the
enum - there is no stringly-typed fallback path. Behind the `zbus`
feature, `DBusVariantProperty` decodes `GetAll`/`PropertiesChanged`
`(name, OwnedVariant)` pairs directly.

## SurfaceConfig - the desired-state seed

`SurfaceConfig` is the spawn-side twin of the writable properties: one
`Option` field per pick, `None` meaning "leave the variable absent so
the child keeps its own default". `env_pairs()` renders it into the
`(env name, value)` list a process manager injects at spawn - in
contract order, so the animatable properties precede `Animations` like
the child's `EnvironmentOverrides` expects; `apply()` is the typed
inverse used on the consumer side.

```rust
use smearor_translucency_model::SurfaceConfig;

let config = SurfaceConfig {
    background_opacity: Some(0.75.into()),
    animations: Some(true),
    ..Default::default()
};
// [("IO_SMEAROR_SURFACE_BACKGROUND_OPACITY", "0.75"),
//  ("IO_SMEAROR_SURFACE_ANIMATIONS", "true")]
let pairs = config.env_pairs();
```

Serialized `camelCase` (`{"backgroundOpacity":0.5,"clickThrough":true}`)
- with `schemars` enabled it also carries a JSON schema.

## SurfaceReport - the live mirror

`SurfaceReport` carries what the live surface *is*:
`click_through_region` and `supported_properties`, filled from
`GetAll`/`PropertiesChanged` so consumers see the effective surface
state without a second probe. Its `apply()` accepts the read-only
variants and ignores writable ones - the mirror image of
`SurfaceConfig::apply`.

```mermaid
graph LR
    subgraph Desired["desired state (writable)"]
        Config[SurfaceConfig]
        P1["BackgroundOpacity · BackgroundColor · ClickThrough<br/>ChildBackgroundOpacity · ChildBackgroundColor<br/>Animations · AnimationSpeedMs · AnimationEasing"]
        Config --- P1
    end
    subgraph Live["live state (read-only)"]
        Report[SurfaceReport]
        P2["ClickThroughRegion<br/>SupportedProperties"]
        Report --- P2
    end
    Config -->|"env_pairs() / apply()"| Wire[SurfaceProperty]
    Wire -->|"apply()"| Report
```

## SurfaceCapabilities

Bitflags (`u16`) over the nine declarable properties - which of them a
`SurfaceBackend` honors:

```rust
SurfaceCapabilities::BACKGROUND_OPACITY | SurfaceCapabilities::CLICK_THROUGH
```

`SupportedProperties` is meta-information, not a capability bit: every
backend serves it, so it lives in `ALWAYS_DECLARED` and
`supports_property()` answers `true` for it even on an empty flag set.
`ClickThroughRegion` is the special case - read-only live state *with* a
flag: a backend without a region source omits it from `GetAll` and
introspection. `SurfaceCapabilities::ALL` is the `SmearorTranslucency`
path. The flag algebra - `supports_property`, `supported_properties`,
`interface_xml` filtering - rides on `smearor-commons-contract`'s
`ContractCapabilities`.

## Features

| Feature         | Adds                                                              |
|-----------------|-------------------------------------------------------------------|
| `glib`          | `glib::Enum` wiring used by the widget's `ParamSpec`s             |
| `zbus`          | `zbus` variant conversions for D-Bus consumers                    |
| `schemars`      | JSON-schema derivations for model-shaped consumers                |
| `async-graphql` | GraphQL enum derivations                                          |
