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

Both serve the widget's own `SurfaceBackend` implementation.
`register_backend` serves any `Rc<dyn SurfaceBackend>` instead, so a
GObject-free object can own the surface - see
[Surface Backends](backends.md). The backend's `capabilities()` restrict
the declared interface: unsupported properties are filtered from the
introspection, `Set` on them is rejected, and `SupportedProperties`
reports the declared set. Value reads (`Get`, `GetAll`,
`PropertiesChanged`) run live through the trait - the service holds only
a weak handle, no cache.

## Contract

|             |                       |
|-------------|-----------------------|
| Interface   | `io.smearor.Surface1` |
| Object path | `/io/smearor/Surface` |

Every writable property is reachable three ways: its
`Set<Name>`/`Get<Name>` method pair, the standard
`org.freedesktop.DBus.Properties` interface, and the backend's
getter/setter pair (the widget's GObject property). The two read-only
properties declare `Get<Name>` only. All ten declare
`EmitsChangedSignal=true` - property changes emit `PropertiesChanged`
after a **200 ms settle window**, so animated fades and
application-side changes collapse into one signal carrying the settled
values.

| Property                  | Type      | Access      | Notes                                                        |
|---------------------------|-----------|-------------|--------------------------------------------------------------|
| `BackgroundOpacity`       | `d`       | readwrite   | `0.0`-`1.0`; writes animate                                  |
| `BackgroundColor`         | `s`       | readwrite   | CSS color string, `''` = theme backdrop; writes animate      |
| `ClickThrough`            | `b`       | readwrite   | Empty input region                                           |
| `ClickThroughRegion`      | `a(iiii)` | read        | `(x, y, w, h)` surface rects still taking input              |
| `ChildBackgroundOpacity`  | `d`       | readwrite   | `0.0`-`1.0`; writes animate                                  |
| `ChildBackgroundColor`    | `s`       | readwrite   | CSS color string, `''` = theme color; writes animate         |
| `Animations`              | `b`       | readwrite   | Master switch for the animated writes                        |
| `AnimationSpeedMs`        | `t`       | readwrite   | Duration in milliseconds                                     |
| `AnimationEasing`         | `s`       | readwrite   | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |
| `SupportedProperties`     | `as`      | read        | The property names the serving backend declares              |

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

# Which properties does the served backend declare?
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.GetSupportedProperties

# Via the standard Properties interface:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF BackgroundOpacity "<0.75>"
```

The full method table lives in [DBUS.md](https://github.com/smearor/smearor-translucency/blob/main/DBUS.md).
