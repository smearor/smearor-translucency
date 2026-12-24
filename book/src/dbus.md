# D-Bus Control

The `smearor-translucency-dbus` crate serves `io.smearor.Surface1` at
`/io/smearor/Surface` on the host application's own session-bus
connection - external tools control translucency the same way MPRIS
controls media players.

<img src="img/dbus-debounce.svg" alt="notify storm collapses into one debounced PropertiesChanged">

## Registration

```rust,no_run
# use gtk4::prelude::*;
# fn activate(application: &gtk4::Application, translucency: &smearor_translucency::SmearorTranslucency) {
let service = smearor_translucency_dbus::SurfaceService::register_for_application(application, translucency);
# }
```

`register` takes any `DBusConnection`; `register_for_application` covers
the common `GtkApplication`/`AdwApplication` case. Dropping the service
unregisters the object and detaches signal forwarding.

## Contract

|             |                       |
|-------------|-----------------------|
| Interface   | `io.smearor.Surface1` |
| Object path | `/io/smearor/Surface` |

Every property is `readwrite` and reachable three ways: its
`Set<Name>`/`Get<Name>` method pair, the standard
`org.freedesktop.DBus.Properties` interface, and the GObject property
itself. All eight declare `EmitsChangedSignal=true` - property changes
emit `PropertiesChanged` after a **200 ms settle window**, so animated
fades and application-side changes collapse into one signal carrying the
settled values.

| Property                  | Type | Notes                                                        |
|---------------------------|------|--------------------------------------------------------------|
| `BackgroundOpacity`       | `d`  | `0.0`-`1.0`; writes animate                                  |
| `BackgroundColor`         | `s`  | CSS color string, `''` = theme backdrop; writes animate      |
| `ClickThrough`            | `b`  | Empty input region                                           |
| `ChildBackgroundOpacity`  | `d`  | `0.0`-`1.0`; writes animate                                  |
| `ChildBackgroundColor`    | `s`  | CSS color string, `''` = theme color; writes animate         |
| `Animations`              | `b`  | Master switch for the animated writes                        |
| `AnimationSpeedMs`        | `t`  | Duration in milliseconds                                     |
| `AnimationEasing`         | `s`  | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |

Colors accept `#rrggbb[aa]`, `rgb()`/`rgba()`, `hsl()`/`hsla()` or CSS
named colors on write (parsed by `smearor-commons-color`), and read back
as hex strings - `''` when unset.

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

# Via the standard Properties interface:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF BackgroundOpacity "<0.75>"
```

The full method table lives in [DBUS.md](https://github.com/smearor/smearor-translucency/blob/main/DBUS.md).
