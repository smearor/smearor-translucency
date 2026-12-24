# smearor-translucency

[![Version](https://img.shields.io/badge/version-0.2.0-f5b700.svg)](https://github.com/smearor/smearor-translucency)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![GTK4](https://img.shields.io/badge/GTK4-v4__20-dc0073.svg)](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Book](https://img.shields.io/badge/book-mdBook-89fc00.svg)](https://smearor.github.io/smearor-translucency/book/)
[![Docs](https://img.shields.io/badge/docs-rustdoc-04e762.svg)](https://smearor.github.io/smearor-translucency/docs/)
[![crates.io](https://img.shields.io/badge/crates.io-publish-dc0073.svg)](https://crates.io/crates/smearor-translucency)

`smearor-translucency` is a high-performance, robust, and idiomatically written Rust library providing a specialized GTK4 widget
(`SmearorTranslucency`) that renders a window's backdrop translucent or tinted - while every child widget stays fully opaque. It ships
eased transitions, a crossfade compositor for theme-bound color changes, full `io.smearor.Surface1` D-Bus remote control, and
pixel-exact click-through input masking.

---

<img src="assets/smearor.png">

## Abstract

In modern Linux desktop environments, translucency is traditionally an all-or-nothing affair: making a window see-through usually
means dropping the opacity of the entire widget tree, fading text, icons, and controls along with the backdrop. Compositing a
readable translucent surface requires splitting the background from the content - and animating between tinted and theme-driven
backdrops without ever resolving the theme color in code.

`smearor-translucency` provides a modern, production-grade GTK4 bin widget-`SmearorTranslucency`-built on Rust Edition 2024. It
leverages GTK4's modular snapshot pipeline to composite a theme-aware background layer below fully opaque content, adds a blanket
`color-mix` CSS rule for descendant backgrounds, an eased animation system driven by the frame clock, and a complete D-Bus surface
contract with environment-based spawn-time configuration.

## Description

`SmearorTranslucency` (internally registered in GObject as `SmearorTranslucency` subclassing `gtk4::Widget`) wraps any single GTK4
widget. Instead of relying on `opacity` (which fades the whole subtree) or heavyweight compositor tricks, the library paints the
backdrop itself:

1. **Layered Snapshot Compositing**:
    - A dedicated `background` layer carries the theme's window color, resolved by GTK's own CSS machinery (`@window_bg_color` with
      cascade fallbacks) - `io.smearor.Style1` palette overrides apply automatically.
    - An optional `background-color` tint is appended as a `ColorNode` scaled by `background-opacity`; an alpha below `1.0` tints
      the see-through.
    - The content is always rendered fully opaque - like a photo-book where the backdrop picture fades while cards and text stay
      crisp.

2. **Composite-Weight Crossfade**:
    - Color transitions between a tint and the theme backdrop (`None`) animate a blend weight between the theme node and the
      appended tint - the theme color is never resolved in code, so no theme dependency and no deprecated `StyleContext` lookup.
    - Tint-to-tint transitions interpolate `Color<f64>` channels (including alpha) through `smearor-commons-color`.

3. **Blanket Descendant Rule**:
    - `child-background-opacity`/`child-background-color` install a display-level `CssProvider` emitting
      `color-mix(in srgb, @window_bg_color X%, transparent)` - painting every descendant's background at a shared alpha, the
      closest generic equivalent to per-widget opacity scaling that GTK CSS supports.

4. **Click-Through Input Masking**:
    - `click-through` applies an empty `cairo::Region` as the surface input region, so all pointer events fall through to whatever
      window sits below.

5. **D-Bus Remote Control (`smearor-translucency-dbus`)**:
    - `io.smearor.Surface1` on `/io/smearor/Surface`: eight readwrite properties plus explicit `Set*`/`Get*` methods, routing
      writes through the animated setters.
    - Every property change accumulates into a debounced `PropertiesChanged` signal - subscribers see the settled value once a
      fade ends.
    - `IO_SMEAROR_SURFACE_*` environment variables offer the full property surface at spawn time, injected by the process manager.

---

## How it works

<img src="book/src/img/translucency-layers.svg">

---

## Usage

Add `smearor-translucency` to your `Cargo.toml`. Below is a minimal example wrapping an interactive widget in a translucent,
click-through window backdrop:

```rust
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Button};
use smearor_translucency::SmearorTranslucency;

fn main() -> glib::ExitCode {
    let application = Application::builder()
        .application_id("io.smearor.translucency.example")
        .build();

    application.connect_activate(|app| {
        let window = ApplicationWindow::builder()
            .application(app)
            .title("Minimal Translucency Example")
            .default_width(400)
            .default_height(400)
            .build();

        // 1. Create your interactive child widget
        let button = Button::with_label("Click Me!");
        button.connect_clicked(|_| println!("Button stays fully opaque and clickable."));

        // 2. Wrap it inside the translucent bin
        let translucency = SmearorTranslucency::new()
            .with_background_opacity(0.6)
            .with_animations_enabled(true)
            .with_animation_speed(600);
        translucency.set_child(Some(&button.upcast::<gtk4::Widget>()));

        // 3. Add it to your window
        window.set_child(Some(&translucency));
        window.present();
    });

    application.run()
}
```

Serve `io.smearor.Surface1` with `smearor-translucency-dbus` and control the window externally:

```rust
let service = smearor_translucency_dbus::SurfaceService::register_for_application(&application, &translucency);
smearor_translucency_dbus::EnvironmentOverrides::from_env().apply(&translucency);
```

```sh
gdbus call --session --dest io.smearor.translucency.app \
    --object-path /io/smearor/Surface \
    --method io.smearor.Surface1.SetBackgroundOpacity 0.5
```

---

## Features

- **Selective Translucency**: `background-opacity` fades only the backdrop layer - text, icons, and controls stay at full opacity.
- **Theme-Aware Tinting**: `background-color` replaces the theme backdrop; `None` restores it. Colors parse and format via
  `smearor-commons-color` (hex, `rgb()`/`rgba()`, `hsl()`/`hsla()`, CSS named colors).
- **Eased Transitions**: `set_*_with_animation` setters drive `TimedAnimation` on the frame clock - alpha lerps for opacity,
  channel-wise color lerps, and a composite-weight crossfade for theme-bound ends. Six curated easing curves
  (`linear` … `ease-out-sine`), configurable duration.
- **Descendant Dimming**: a blanket `color-mix` rule paints every descendant's background at a shared alpha or explicit color.
- **Pixel-Exact Click-Through**: an empty input region makes the entire surface transparent to pointer events.
- **Full D-Bus Surface Contract**: `io.smearor.Surface1` with readwrite properties, `Set*`/`Get*` methods, and a debounced
  `PropertiesChanged` settle window - mirrors the rotation crate's service architecture.
- **Spawn-Time Configuration**: `IO_SMEAROR_SURFACE_*` variables expose every property to the process manager, no IPC required.
- **Rust Edition 2024 & Idiomatic Subclassing**: clean encapsulation, `Alpha`/`Color` domain types, panic-free code paths
  (no `unwrap`/`expect` in critical paths).

---

## Configurability

### Builder API

- **`with_background_opacity(impl Into<Alpha>)`** / **`with_child_background_opacity`** - backdrop and descendant alpha.
- **`with_background_color(Option<RGBA>)`** / **`with_child_background_color`** - backdrop and descendant tints.
- **`with_click_through(bool)`** - input fall-through.
- **`with_animations_enabled(bool)`**, **`with_animation_speed(u64)`**, **`with_animation_easing(AnimationEasing)`** - transition
  behavior.

### Control APIs

- **`set_background_opacity_with_animation`** / **`set_child_background_opacity_with_animation`** - eased alpha fades.
- **`set_background_color_with_animation`**: `Some → Some` lerps channels; `Some ↔ None` crossfades the composite weight.
- **`background_alpha()`** / **`set_background_alpha(impl Into<Alpha>)`** - clamped `Alpha` domain accessors.
- **`see_through()`** - `true` while anything renders the window transparent (faded backdrop, translucent tint, child dimming, or
  click-through).

### Environment

Every D-Bus property maps to `IO_SMEAROR_SURFACE_<PROPERTY>` - see [DBUS.md](DBUS.md) for the complete contract.

---

## Compositing Pipeline

```mermaid
graph TD
%% styling
    classDef default fill: #1e1e1e, stroke: #333333, stroke-width: 1px, color: #ffffff
    classDef widget fill: #00a1e4, stroke: #ffffff, stroke-width: 2px, color: #ffffff
    classDef layer stroke: #00a1e4, stroke-width: 2px, stroke-dasharray: 5 5
    classDef weight stroke: #dc0073, stroke-width: 2px, stroke-dasharray: 5 5
    classDef event fill: #89fc00, stroke: #333333, stroke-width: 2px, color: #000000
    classDef tint fill: #f5b700, stroke: #333333, stroke-width: 1px, color: #000000
    classDef out fill: #04e762, stroke: #333333, stroke-width: 1px, color: #000

    subgraph Snapshot [SmearorTranslucency::snapshot]
        A["background Box<br>(@window_bg_color<br>× opacity<br>× weight)"] --> C["tint ColorNode<br>(color × opacity × 1-weight)"];
        C --> D["child content (always opaque)"];
    end

    subgraph Animation [Crossfade]
        W["theme_weight 0.0 ↔ 1.0"] --> A;
        W --> C;
    end

    subgraph Surface1 [io.smearor.Surface1]
        E["Set BackgroundColor<br>'rgba(...)'"] --> F["set_background_color_with_animation"];
        F --> W;
        G["notify::*"] --> H["debounced<br>PropertiesChanged<br>(200ms)"];
    end

    class E event;
    class F widget;
    class A layer;
    class C tint;
    class D widget;
    class W weight;
    class G layer;
    class H out;
```

---
