# D-Bus Control

The `smearor-translucency-dbus` crate serves `io.smearor.Surface1` at
`/io/smearor/Surface` on the host application's own session-bus
connection - external tools control translucency the same way MPRIS
controls media players.

| | |
|---|---|
| **Interface** | `io.smearor.Surface1` |
| **Object path** | `/io/smearor/Surface` |
| **Env prefix** | `IO_SMEAROR_SURFACE` |

The interface XML lives in the service crate at
`crates/dbus/src/io.smearor.Surface1.xml`; a unit test walks the
declaration and the dispatch enums in both directions, so the XML, the
method parser and the property table cannot drift apart.

## Registration

Three entry points, in increasing convenience:

```rust,no_run
// Any backend - the generic path:
let service = SurfaceService::register_backend(&connection, backend);

// The widget path - SmearorTranslucency declares every property:
let service = SurfaceService::register(&connection, &widget);

// The GtkApplication/AdwApplication case - uses the app's own connection:
let service = SurfaceService::register_for_application(&application, &widget);
```

`register_backend` filters the interface XML through
`backend.capabilities()` before registering, so introspection only shows
what the backend honors. The registration closures hold the backend
strongly for the service's lifetime; nothing else has to keep it alive.
Dropping the service unregisters the object and detaches signal
forwarding.

## Desired state vs. live state

The contract separates *what the surface should look like* from *what it
actually is*:

- **Writable properties** carry desired picks - the visual four
  (`BackgroundOpacity`, `BackgroundColor`, `ChildBackgroundOpacity`,
  `ChildBackgroundColor`) fade when `Animations` is enabled and
  `AnimationSpeedMs` is above `0`.
- **Read-only live state** (`ClickThroughRegion`) reports what the
  running surface actually is - the rectangles still taking input while
  click-through is on.
- **Read-only meta-information** (`SupportedProperties`) declares which
  properties the serving backend honors - see
  [capabilities](backends.md#capabilities).

All changes emit `org.freedesktop.DBus.Properties.PropertiesChanged`
after a **200 ms settle window**, so a burst of writes collapses into
one signal.

<figure class="diagram">
  <img src="img/surface-contract.svg" alt="The eleven contract properties in three groups: nine writable desired-state properties, ClickThroughRegion as read-only live state and SupportedProperties as read-only meta-information">
  <figcaption>nine writable picks, one live-state mirror, one capability listing</figcaption>
</figure>

## Properties

| Property                  | Type      | Access    | Env variable                                   | Notes                                                        |
|---------------------------|-----------|-----------|------------------------------------------------|--------------------------------------------------------------|
| `BackgroundOpacity`       | `d`       | readwrite | `IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`        | `0.0`-`1.0`; writes animate                                  |
| `BackgroundColor`         | `s`       | readwrite | `IO_SMEAROR_SURFACE_BACKGROUND_COLOR`          | CSS color string, `''` = theme backdrop; writes animate      |
| `ClickThrough`            | `b`       | readwrite | `IO_SMEAROR_SURFACE_CLICK_THROUGH`             | Empty input region                                           |
| `ClickThroughRegion`      | `a(iiii)` | read      | -                                              | `(x, y, w, h)` surface rects still taking input              |
| `ChildBackgroundOpacity`  | `d`       | readwrite | `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY`  | `0.0`-`1.0`; writes animate                                  |
| `ChildBackgroundColor`    | `s`       | readwrite | `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR`    | CSS color string, `''` = theme color; writes animate         |
| `Animations`              | `b`       | readwrite | `IO_SMEAROR_SURFACE_ANIMATIONS`                | Master switch for the animated writes                        |
| `AnimationSpeedMs`        | `t`       | readwrite | `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`        | Duration in milliseconds                                     |
| `AnimationEasing`         | `s`       | readwrite | `IO_SMEAROR_SURFACE_ANIMATION_EASING`          | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |
| `Hidden`                  | `b`       | readwrite | `IO_SMEAROR_SURFACE_HIDDEN`                    | Surface stays unmapped; daemon state keeps serving           |
| `SupportedProperties`     | `as`      | read      | -                                              | The property names the serving backend declares              |

## Methods

Every writable property `X` is reachable through a `SetX`/`GetX` method
pair - the read-only properties declare `Get` only:

```
SetBackgroundOpacity(d)       GetBackgroundOpacity() -> (d)
SetBackgroundColor(s)         GetBackgroundColor() -> (s)
SetClickThrough(b)            GetClickThrough() -> (b)
                              GetClickThroughRegion() -> (a(iiii))
SetChildBackgroundOpacity(d)  GetChildBackgroundOpacity() -> (d)
SetChildBackgroundColor(s)    GetChildBackgroundColor() -> (s)
SetAnimations(b)              GetAnimations() -> (b)
SetAnimationSpeedMs(t)        GetAnimationSpeedMs() -> (t)
SetAnimationEasing(s)         GetAnimationEasing() -> (s)
SetHidden(b)                  GetHidden() -> (b)
                              GetSupportedProperties() -> (as)
```

Unknown method names are answered with
`org.freedesktop.DBus.Error.UnknownMethod`; writes to read-only or
undeclared properties and parameter mismatches are answered with
`org.freedesktop.DBus.Error.InvalidArgs`. The standard
`org.freedesktop.DBus.Properties` interface works alongside the
`Get`/`Set` pairs - `GetAll` reports every declared property.

## Wire spellings

| Type | Spellings |
|---|---|
| colors | `#rrggbb[aa]`, `rgb()`/`rgba()`, `hsl()`/`hsla()` or CSS named colors; `''` unsets |
| `AnimationEasing` | `linear`, `ease-in`, `ease-in-out`, `ease-out`, `ease-out-cubic`, `ease-out-sine` |
| booleans | `true`/`1`/`on`, `false`/`0`/`off` (case-insensitive) |
| `SurfaceRegion` | `x,y,w,h;x,y,w,h` - the wire-string form used by `from_wire` |

Colors are parsed by `smearor-commons-color` and read back as hex
strings - `''` when unset.

## Request flow

```mermaid
sequenceDiagram
    participant Client as D-Bus client
    participant Bus as Session bus
    participant Svc as SurfaceService
    participant BE as SurfaceBackend
    participant W as SmearorTranslucency

    Client->>Bus: SetBackgroundOpacity(0.5)
    Bus->>Svc: method_call "SetBackgroundOpacity"
    Svc->>Svc: SurfaceMethod::from_str
    Svc->>BE: set_background_opacity(0.5)
    BE->>W: set_background_opacity_with_animation
    Svc-->>Client: return ()
    Note over BE,Svc: backend fires watch callback<br/>notify "background-opacity" per frame
    Svc->>Svc: settle window (200 ms)
    Svc->>Bus: PropertiesChanged { BackgroundOpacity: 0.5 }
    Bus-->>Client: PropertiesChanged
```

Reads (`Get`, `GetAll`, `Properties.Get`) and writes (`Set*`,
`Properties.Set`) dispatch through the `SurfaceMethod` /
`SurfaceProperty` enums onto the backend. Value reads run *live* through
the trait - `BackendSource` keeps a `Weak` handle, so once the service
is gone the forwarding goes silent instead of serving a stale cache.

## Error surface

| Condition | Reply |
|---|---|
| Unknown method name | `org.freedesktop.DBus.Error.UnknownMethod` |
| Wrong signature, write to read-only/undeclared property | `org.freedesktop.DBus.Error.InvalidArgs` |
| Unknown property in a `Properties` call | gio answers on its own - only logged |

## Change forwarding

`SignalForwarding` (from `smearor-commons-daemon`) connects
`SurfaceBackend::watch` to `PropertiesChanged`: every notify the backend
fires is collected, and after a **200 ms settle window** - rearmed on
each change - one `PropertiesChanged` carrying the settled values is
emitted.

<figure class="diagram">
  <img src="img/dbus-debounce.svg" alt="A burst of backend notifies during an animated fade collapses into one PropertiesChanged after the 200 ms settle window">
  <figcaption>subscribers see one settled valueset per burst, not every intermediate frame</figcaption>
</figure>

The mapping from `PspecName` to contract property goes through
`from_pspec_name` - only names the interface declares are forwarded;
foreign pspec names like `child` or `input-region-managed` are ignored.

## Object lifetime

```mermaid
graph LR
    Reg["register_object()<br/>method_call · property · set_property"]
    Svc["SurfaceService"]
    Fwd["SignalForwarding<br/>(BackendSource: Weak)"]
    Drop["Drop:<br/>disconnect + unregister_object"]

    Reg --> Svc --> Fwd
    Svc --> Drop
```

The service is `!Send` like the rest of the GTK side - register and drop
on the main context thread.

## Examples

```bash
DEST=io.gitlab.news_flash.NewsFlash
OBJ=/io/smearor/Surface
IF=io.smearor.Surface1

# Enable fades, then dim the backdrop:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetAnimations true
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetAnimationSpeedMs 600
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetBackgroundOpacity 0.5

# Blue-tinted backdrop:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetBackgroundColor "rgba(40,60,255,0.35)"

# Which properties does the served backend declare?
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetSupportedProperties

# The live input-region footprint while click-through is on:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetClickThroughRegion

# Via the standard Properties interface:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF BackgroundOpacity "<0.75>"
```

Caution: `SetClickThrough true` makes the window unclickable - it can
only be re-enabled from another client (e.g. a second `gdbus` call).

The full method table lives in [DBUS.md](https://github.com/smearor/smearor-translucency/blob/main/DBUS.md).
