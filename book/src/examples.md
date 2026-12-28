# Examples

## interactive_demo

An Adwaita window with live controls - opacity sliders, a backdrop
tint picker built from the Smearor brand palette (switching tints
lerps channels, "Theme" crossfades to the window backdrop),
click-through, animation speed and easing - driving the widget's
animated setters:

```sh
cargo run -p smearor-translucency --example interactive_demo
```

## remote_control

A minimal Adwaita application serving `io.smearor.Surface1`, so the
window can be faded externally the same way the process manager does it:

```sh
cargo run -p smearor-translucency-dbus --example remote_control

# in another terminal:
gdbus call --session --dest io.smearor.translucency.dbus_demo \
    --object-path /io/smearor/Surface \
    --method io.smearor.Surface1.SetBackgroundOpacity 0.5
```

Spawn-time configuration through the environment:

```sh
IO_SMEAROR_SURFACE_BACKGROUND_OPACITY=0.6 IO_SMEAROR_SURFACE_ANIMATIONS=true \
    cargo run -p smearor-translucency-dbus --example remote_control
```

## A minimal custom backend

Any `Debug` type can serve the contract. This headless adapter declares
only the click-through pair and reports region changes through `watch`:

```rust
use smearor_commons_contract::PspecName;
use smearor_translucency::translucency::surface_backend::WatchCallback;
use smearor_translucency::SurfaceBackend;
use smearor_translucency_model::SurfaceCapabilities;
use smearor_translucency_model::SurfaceRegion;
use std::cell::RefCell;

#[derive(Debug, Default)]
struct RegionProbe {
    region: RefCell<SurfaceRegion>,
    notify: RefCell<Option<WatchCallback>>,
}

impl SurfaceBackend for RegionProbe {
    fn click_through(&self) -> bool {
        true
    }

    fn click_through_region(&self) -> SurfaceRegion {
        self.region.borrow().clone()
    }

    fn capabilities(&self) -> SurfaceCapabilities {
        SurfaceCapabilities::CLICK_THROUGH | SurfaceCapabilities::CLICK_THROUGH_REGION
    }

    fn watch(&self, callback: WatchCallback) -> Option<Box<dyn FnOnce()>> {
        self.notify.replace(Some(callback));
        None
    }
}
```

After the adapter learns a new region it stores it and fires the
property's pspec name - the service emits the debounced
`PropertiesChanged`:

```rust
probe.region.replace(SurfaceRegion::from(vec![(0, 0, 1920, 40)]));
if let Some(notify) = probe.notify.borrow().as_ref() {
    notify(PspecName::new("click-through-region"));
}
```

Served with `SurfaceService::register_backend(&connection, Rc::new(probe))`,
its introspection declares `ClickThrough` and `ClickThroughRegion` plus
the always-present `SupportedProperties` - nothing else.

## busctl cheat sheet

```bash
# Everything the backend declares, one shot:
busctl --user call io.example.App /io/smearor/Surface \
    org.freedesktop.DBus.Properties GetAll s io.smearor.Surface1

# Read single values:
busctl --user call io.example.App /io/smearor/Surface \
    io.smearor.Surface1 GetClickThroughRegion
busctl --user call io.example.App /io/smearor/Surface \
    io.smearor.Surface1 GetSupportedProperties

# Write:
busctl --user call io.example.App /io/smearor/Surface \
    io.smearor.Surface1 SetBackgroundOpacity d 0.5
busctl --user call io.example.App /io/smearor/Surface \
    io.smearor.Surface1 SetBackgroundColor s "rgba(40,60,255,0.35)"

# Watch the live mirror:
busctl --user monitor io.example.App
```

## Hand-launching with overrides

```bash
IO_SMEAROR_SURFACE_BACKGROUND_OPACITY=0.6 \
IO_SMEAROR_SURFACE_ANIMATIONS=true \
IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS=600 \
IO_SMEAROR_SURFACE_ANIMATION_EASING=ease-out-cubic \
    my-app
```
