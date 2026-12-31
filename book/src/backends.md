# Surface Backends

`smearor_translucency::SurfaceBackend` is the semantics behind
`io.smearor.Surface1` - which object holds the surface state and which of
the contract properties are honored. The D-Bus service is backend-agnostic:
it serves any `Rc<dyn SurfaceBackend>`, so board adapters, panel
integrations and test doubles can expose the contract without a GTK widget.

```mermaid
graph TD
    Service["SurfaceService<br/>(io.smearor.Surface1)"]
    Trait{{"SurfaceBackend"}}
    Widget["SmearorTranslucency<br/>capabilities: ALL"]
    Board["app-side adapter<br/>capabilities: partial"]
    Mock["test double<br/>capabilities: minimal"]

    Service --> Trait
    Trait -.implements.- Widget
    Trait -.implements.- Board
    Trait -.implements.- Mock
```

<figure class="diagram">
  <img src="img/backend-roles.svg" alt="The two roles of SurfaceBackend: inside the widget, set_backend installs app-side apply hooks for the child background and the input region; behind the service, register_backend serves any trait object whose capabilities filter the interface and whose watch drives PropertiesChanged">
  <figcaption>apply hooks inside the widget - the served object behind the service</figcaption>
</figure>

## Getter/setter pairs

Getters and setters come in symmetric pairs per writable contract property.
**A default setter is a no-op and a default getter answers the property's
default value** - together they mark the property unsupported:

```rust
pub trait SurfaceBackend: Debug {
    fn background_opacity(&self) -> Alpha { Alpha::OPAQUE }
    fn set_background_opacity(&self, _opacity: Alpha) {}
    // … background_color, click_through,
    //   child_background_opacity, child_background_color,
    //   animations, animation_speed_ms, animation_easing, hidden …

    // read-only live state - no setter:
    fn click_through_region(&self) -> SurfaceRegion { SurfaceRegion::default() }
}
```

## Apply hooks inside the widget

`SmearorTranslucency::set_backend` installs an app-side backend for the
applies whose shape differs across applications:

- **`apply_child_background(color, opacity)`** - where
  `ChildBackground{Color,Opacity}` get painted. `false` keeps the widget's
  built-in blanket CSS rule; a board backend returns `true` and styles card
  chrome instead.
- **`apply_input_region(click_through)`** - the input region written for
  `ClickThrough`. Consulted only while `input-region-managed` is `false`;
  `false` keeps the widget's built-in empty/full region. The backend reports
  the effective region back through `set_click_through_region`, keeping
  `click-through-region` (and `surface_region`) a live mirror.
- **`apply_hidden(hidden)`** - how `Hidden` unmaps the surface. `false`
  keeps the widget's built-in `visible` toggle on the toplevel window; a
  daemon backend returns `true` and routes the pick through its own state
  funnel (e.g. a `SetVisibility` board command) so the daemon-side state
  stays the single truth.

The surface backdrop rendering stays widget-owned - it *is* the contract's
meaning; only the app-specific applies are delegated.

## Capabilities

`capabilities()` gates the entire D-Bus surface:

```rust
fn capabilities(&self) -> SurfaceCapabilities {
    SurfaceCapabilities::empty()
}
```

- **Filtered introspection** - `interface_xml` rewrites the interface XML to
  declare only the honored properties (plus the always-declared
  `SupportedProperties`).
- **`SupportedProperties`** - the meta-property reports the declared names.
- **Caps-checked writes** - `Properties.Set`/`SetX` on an undeclared
  property is rejected with `InvalidArgs` before the setter runs.

`SupportedProperties` itself is meta-information every backend serves - it
lives in `ALWAYS_DECLARED`, not in the flags. `ClickThroughRegion` is
read-only live state: its flag gates the *declaration* (a backend without a
region source omits it from `GetAll` and introspection); writability stays
orthogonal.

## watch - GObject-free change reporting

`watch` is the change source the service needs *instead* of GObject
`notify`:

```rust
fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> { None }
```

`callback` fires with the `PspecName` of every changed property; the return
value is a drop-guard disconnecting the watch, and `None` means the backend
never reports spontaneous changes. The notify rule: a backend whose
*capabilities* change fires `supported-properties`; ordinary state changes
fire the property's own name.

## The widget as backend

`SmearorTranslucency` implements the trait itself: it declares
`SurfaceCapabilities::ALL`, arms `connect_notify_local` over its pspecs as
the watch source and routes writes through the animated setters - the same
path a D-Bus `Set` always took. `SurfaceService::register` and
`register_for_application` are convenience wrappers over this impl; the
generic entry point is `SurfaceService::register_backend` - see
[D-Bus Control](dbus.md).

## OpacitySurfaceBackend - a ready-made cell backend

`OpacitySurfaceBackend` is a `SurfaceBackend` over a shared
`Rc<Cell<Alpha>>` for engine-driven apps whose backdrop alpha lives
outside the widget - no `SmearorTranslucency` in the tree at all.
`BackgroundOpacity` maps onto the cell, so a contract write is
indistinguishable from the app's own slider pick: cell write, repaint,
persist.

- **`capabilities() = BACKGROUND_OPACITY`** - `ClickThrough` needs region
  machinery the backend does not own, and the child/color/animation
  properties have no cell counterpart; the filtered XML drops them.
- **`poll()`** - the cell has no change signal, so the app's frame tick
  calls `poll` once per frame and the armed `watch` fires on a moved
  alpha. Contract writes and in-app picks surface through the same diff;
  echoed writes leave the cell untouched, so nothing fires and the
  report/forward loop stays closed.

```rust
let backend = Rc::new(OpacitySurfaceBackend::new(opacity_cell, needs_frame, persist));
SurfaceEnvironmentOverrides::from_env().apply(&*backend);
let service = SurfaceService::register_backend(connection, backend.clone());
```

The diff seeds from the live cell at construction - an unusual launch
value is not a change worth a `PropertiesChanged`. Keep the `Rc` alive
for the session and call `backend.poll()` from the same loop that repaints;
parcman and air-hockey use it for their `background_opacity` backdrop
cells.
