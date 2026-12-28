# Quick Start

This page wires `smearor-translucency` into a GTK4 application: one widget
wrapping the window's content, one service serving the D-Bus contract.

## Add the crates

```toml
[dependencies]
smearor-translucency       = "0.2"
smearor-translucency-dbus  = "0.2"
```

## Wrap the window's content

`SmearorTranslucency` is a `gtk4::Widget` bin: attach the content via `child`
and configure it with the chaining builders - every property has a `with_*`
builder mirroring its setter:

```rust,no_run
# use gtk4::prelude::*;
# use libadwaita::prelude::*;
use smearor_translucency::SmearorTranslucency;

let window = libadwaita::ApplicationWindow::builder()
    .application(application)
    .build();

let translucency = SmearorTranslucency::new()
    .with_animations_enabled(true)
    .with_animation_speed(400);

translucency.set_child(Some(content));
window.set_content(Some(&translucency));
```

```rust,no_run
let widget = SmearorTranslucency::new()
    .with_background_opacity(0.8)
    .with_background_color(Some(gtk4::gdk::RGBA::new(0.1, 0.1, 0.3, 0.9)))
    .with_child_background_opacity(0.5)
    .with_animations_enabled(true)
    .with_animation_speed(600)
    .with_animation_easing(smearor_translucency_model::AnimationEasing::EaseOutCubic);
```

## Apply spawn-time overrides

When a process manager launched the app with `IO_SMEAROR_SURFACE_*`
variables, `EnvironmentOverrides` applies them through the same setter path a
D-Bus `Properties.Set` takes - app defaults first, environment overrides win:

```rust,no_run
use smearor_translucency_dbus::EnvironmentOverrides;

EnvironmentOverrides::from_env().apply(&translucency);
```

## Serve the contract

`SurfaceService::register_for_application` registers `io.smearor.Surface1` at
`/io/smearor/Surface` on the application's D-Bus connection - the common
`GtkApplication`/`AdwApplication` case:

```rust,no_run
use smearor_translucency_dbus::SurfaceService;

if let Some(service) = SurfaceService::register_for_application(application, &translucency) {
    // Keep the service alive as long as the window lives - dropping it
    // unregisters the object and detaches signal forwarding.
    window.connect_close_request(move |_| {
        drop(service);
        glib::Propagation::Proceed
    });
}
```

`None` means the application is not registered on a bus.

## Drive it from the bus

With the service running, any D-Bus client can steer the window - see
[D-Bus Control](dbus.md):

```sh
gdbus call --session --dest <app-id> --object-path /io/smearor/Surface \
    --method io.smearor.Surface1.SetBackgroundOpacity 0.5
```

Changes made through Rust setters, D-Bus writes or environment overrides all
emit the same `PropertiesChanged` signal after a 200 ms settle window.
