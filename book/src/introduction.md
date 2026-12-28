# Introduction

Welcome to the documentation for `smearor-translucency`.

`smearor-translucency` is a mono-workspace of three Rust crates that let the
Smearor desktop environment control *how transparent an application's window
is*: the backdrop opacity and tint, the descendants' backgrounds and
click-through input - all behind one D-Bus contract, `io.smearor.Surface1`.

## Why smearor-translucency?

On a smart-desk compositor, shells and launchers need a uniform way to tell an
application "fade your backdrop to 40%", "tint it blue" or "let input fall
through" - before launch and at runtime. Per-app configuration files cannot do
that, and compositor rules cannot express per-window intent. The
`io.smearor.Surface1` contract solves this with three pieces:

1. **Spawn-time configuration**: producers (the process manager, launchers)
   inject `IO_SMEAROR_SURFACE_*` environment variables before `exec`; the
   application applies them as its initial surface state.
2. **Runtime control**: the same properties are served on the application's
   D-Bus connection, so shells, menus and test tooling can read and change
   them live - every change is reported via `PropertiesChanged`.
3. **Backend abstraction**: any object implementing `SurfaceBackend` can
   serve the contract - a GTK4 `SmearorTranslucency` widget, a board's
   surface adapter, or a headless test double.

## The widget

`SmearorTranslucency` is a GTK4 bin widget that turns a window see-through
**without** fading its content. Wrap your window's content in it and you get
the three ingredients of a translucent window:

- **Backdrop opacity** - a dedicated background layer below the content
  fades between the theme window color and fully transparent. The content
  itself (text, icons, lists) always stays opaque.
- **Tinted backdrop** - an optional color replaces the theme color, so the
  desktop shines through a colored veil.
- **Child backgrounds** - a shared translucent background applied to every
  descendant widget (sidebars, list views, …) via CSS.
- **Click-through input** - an empty input region on the window surface, so
  pointer events fall through to whatever sits below.

<figure class="diagram">
  <img src="img/translucency-layers.svg" alt="Layer stack: the background layer fades between theme color and transparent while the content subtree on top stays fully opaque, the desktop beneath shows through wherever alpha is below one">
  <figcaption>only the backdrop layer fades - the content on top keeps full contrast</figcaption>
</figure>

Property changes can **fade** - opacity and color transitions animate on the
frame clock with a configurable duration and easing curve.

## The crates

- **`smearor-translucency-model`** - the wire vocabulary: the
  `IO_SMEAROR_SURFACE_*` variable names, the typed `SurfaceProperty` enum,
  `SurfaceConfig`/`SurfaceReport` and the `SurfaceCapabilities` bitflags.
  Pure `std` at the default feature set - headless producers depend on it
  without pulling GUI stacks.
- **`smearor-translucency`** - `SmearorTranslucency`, the GTK4 bin widget
  described above, plus the `SurfaceBackend` trait it implements with full
  capabilities.
- **`smearor-translucency-dbus`** - `SurfaceService`, which serves
  `io.smearor.Surface1` at `/io/smearor/Surface` on an application's bus
  connection, plus `EnvironmentOverrides`, which applies the spawn-time
  `IO_SMEAROR_SURFACE_*` configuration.

## Dependency map

```mermaid
graph LR
    model[smearor-translucency-model]
    translucency[smearor-translucency]
    dbus[smearor-translucency-dbus]
    contract[smearor-commons-contract]
    daemon[smearor-commons-daemon]

    dbus --> translucency
    dbus --> daemon
    translucency --> model
    dbus --> model
    model --> contract
    translucency -.-> gtk4[gtk4]
    model -.->|optional zbus feature| zbus[zbus]
```

## Getting started

Head over to the [Quick Start](quickstart.md) page to wrap a window's content
in a few lines. The [D-Bus Control](dbus.md) chapter documents every property
and method the `io.smearor.Surface1` interface declares.
