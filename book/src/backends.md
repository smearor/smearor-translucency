# Surface Backends

`smearor_translucency::SurfaceBackend` is the trait carrying the
semantics behind `io.smearor.Surface1`: which object holds the surface
state and which of the contract properties are honored. It plays two
roles - apply hooks inside the widget, and the served object behind
the D-Bus service.

## Apply hooks inside the widget

`SmearorTranslucency::set_backend` installs an app-side backend for
the applies whose shape differs across applications:

- **`apply_child_background(color, opacity)`** - where
  `ChildBackground{Color,Opacity}` get painted. `false` keeps the
  widget's built-in blanket CSS rule; a board backend returns `true`
  and styles card chrome instead.
- **`apply_input_region(click_through)`** - the input region written
  for `ClickThrough`. Consulted only while `input-region-managed` is
  `false`; `false` keeps the widget's built-in empty/full region. The
  backend reports the effective region back through
  `set_click_through_region`.

The surface backdrop rendering stays widget-owned - it *is* the
contract's meaning; only the app-specific applies are delegated.

## Serving the contract

Every contract property has a symmetric getter/setter pair on the
trait. A default getter answers the property's default value and a
default setter is a no-op - together they mark the property
unsupported. Two members adapt the backend to the D-Bus surface:

- **`capabilities()`** - the `SurfaceCapabilities` flags naming the
  properties the backend honors. The service restricts the declared
  interface to them: a filtered introspection, caps-checked `Set`, and
  the `SupportedProperties` listing (`SupportedProperties` itself is
  always declared).
- **`watch(callback)`** - the change source replacing GObject
  `notify`. The callback fires with the `PspecName` of every changed
  property and the returned drop-guard disconnects the watch; `None`
  means the backend never reports spontaneous changes. A backend whose
  *capabilities* change fires `supported-properties`.

`SmearorTranslucency` implements the trait itself: it declares
`SurfaceCapabilities::ALL`, forwards `notify` as its watch source and
routes writes through the animated setters - the same path a D-Bus
`Set` always took. GObject-free backends can therefore serve the
contract directly via `SurfaceService::register_backend` - see
[D-Bus Control](dbus.md).
