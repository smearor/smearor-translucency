# Introduction

`smearor-translucency` is a GTK4 bin widget that turns a window
see-through **without** fading its content. Wrap your window's content
in a `SmearorTranslucency` and you get the three ingredients of a
translucent window:

- **Backdrop opacity** - a dedicated background layer below the content
  fades between the theme window color and fully transparent. The
  content itself (text, icons, lists) always stays opaque.
- **Tinted backdrop** - an optional color replaces the theme color, so
  the desktop shines through a colored veil.
- **Child backgrounds** - a shared translucent background applied to
  every descendant widget (sidebars, list views, …) via CSS.
- **Click-through input** - an empty input region on the window
  surface, so pointer events fall through to whatever sits below.

<img src="img/translucency-layers.svg" alt="Layer stack: background layer fades, content stays opaque">

Property changes can **fade** - opacity and color transitions animate
on the frame clock with a configurable duration and easing curve.

The workspace ships two integrations on top of the widget:

- **`smearor-translucency-dbus`** serves `io.smearor.Surface1` at
  `/io/smearor/Surface` so external tools control the window at
  runtime - see [D-Bus Control](dbus.md).
- **`IO_SMEAROR_SURFACE_*` environment variables** inject the same
  configuration at spawn time - see
  [Environment Variables](environment.md).

## Workspace layout

```
crates/
├── model/          # the io.smearor.Surface1 wire vocabulary: names,
│                   # SurfaceConfig/SurfaceReport, shared enums
├── translucency/   # the widget: properties, painting, CSS, animations,
│                   # the SurfaceBackend trait
└── dbus/           # io.smearor.Surface1 service + env overrides
```

The widget crate has no D-Bus dependency; consumers that need remote
control add the `smearor-translucency-dbus` sibling crate.
`smearor-translucency-model` is `std`-only at its default feature set,
so headless producers - the process manager, launchers, tooling - share
the contract vocabulary without pulling GUI stacks. See
[The Contract Model](model.md).
