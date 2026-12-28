# Quick Start

Wrap the window's content in a `SmearorTranslucency`, configure it with
the chaining builders, and register the D-Bus service:

```rust,no_run
# use gtk4::prelude::*;
# use libadwaita::prelude::*;
use smearor_translucency::SmearorTranslucency;
use smearor_translucency_dbus::EnvironmentOverrides;
use smearor_translucency_dbus::SurfaceService;

fn build_ui(application: &libadwaita::Application, content: &gtk4::Widget) {
    let window = libadwaita::ApplicationWindow::builder()
        .application(application)
        .build();

    // App defaults first, environment overrides win.
    let translucency = SmearorTranslucency::new()
        .with_animations_enabled(true)
        .with_animation_speed(400);
    EnvironmentOverrides::from_env().apply(&translucency);

    translucency.set_child(Some(content));
    window.set_content(Some(&translucency));

    if let Some(service) = SurfaceService::register_for_application(application, &translucency) {
        // Keep the service alive as long as the window lives.
        window.connect_close_request(move |_| {
            drop(service);
            glib::Propagation::Proceed
        });
    }
    window.present();
}
```

Then drive it at runtime - see [D-Bus Control](dbus.md):

```sh
gdbus call --session --dest <app-id> --object-path /io/smearor/Surface \
    --method io.smearor.Surface1.SetBackgroundOpacity 0.5
```

## Chaining builders

Every property has a `with_*` builder mirroring its setter:

```rust,no_run
let widget = SmearorTranslucency::new()
    .with_background_opacity(0.8)
    .with_background_color(Some(gtk4::gdk::RGBA::new(0.1, 0.1, 0.3, 0.9)))
    .with_child_background_opacity(0.5)
    .with_animations_enabled(true)
    .with_animation_speed(600)
    .with_animation_easing(smearor_translucency_model::AnimationEasing::EaseOutCubic);
```
