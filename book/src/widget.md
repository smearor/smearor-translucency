# The SmearorTranslucency Widget

`SmearorTranslucency` is a `gtk4::Widget` bin: attach the window content
via `child` and the widget paints a dedicated **background layer** below
it whose opacity and tint are configurable independently of the content.

<figure class="diagram">
  <img src="img/translucency-layers.svg" alt="Layer stack: the background layer fades between theme color and transparent while the content subtree on top stays fully opaque, the desktop beneath shows through wherever alpha is below one">
  <figcaption>only the backdrop layer fades - the content on top keeps full contrast</figcaption>
</figure>

## Properties

| Property                  | Type               | Default    | Description                                                                       |
|---------------------------|--------------------|------------|-----------------------------------------------------------------------------------|
| `child`                   | `gtk4::Widget`     | `None`     | The wrapped content.                                                              |
| `background-opacity`      | `f64` (`0.0`-`1.0`)| `1.0`      | Alpha of the background layer; `0` hides it entirely.                             |
| `background-color`        | `Option<RGBA>`     | `None`     | Tint replacing the theme `@window_bg_color`.                                      |
| `click-through`           | `bool`             | `false`    | Empty input region - all input falls through.                                     |
| `input-region-managed`    | `bool`             | `true`     | `false` delegates the click-through input region to the installed backend.        |
| `click-through-region`    | `a(iiii)`, read-only | empty    | The last input region a backend reported, as `(x, y, w, h)` surface rects.        |
| `child-background-opacity`| `f64` (`0.0`-`1.0`)| `1.0`      | Alpha applied to a shared descendant background; `1.0` disables the rule.         |
| `child-background-color`  | `Option<RGBA>`     | `None`     | Explicit descendant background color instead of the theme color.                  |
| `animations-enabled`      | `bool`             | `false`    | Whether `set_*_with_animation` animates.                                          |
| `animation-speed-ms`      | `u64`              | `0`        | Transition duration in milliseconds.                                              |
| `animation-easing`        | `AnimationEasing`  | `EaseInOut`| Easing curve of animated transitions.                                             |

All properties are GObject properties and emit `notify` - the D-Bus
service forwards them as debounced `PropertiesChanged`.
`input-region-managed` is adapter wiring, not part of the
`io.smearor.Surface1` contract; `click-through-region` is read-only
live state reported through `set_click_through_region`.

## How it renders

While any see-through option is active, the widget:

1. puts the `smearor-transparent` CSS class on the toplevel root and
   installs a per-display stylesheet making `window`, `headerbar`,
   `toolbarview` and `.navigation-view` backgrounds transparent,
2. paints the background layer (`.smearor-translucency-background`)
   with `@window_bg_color` - or the `background-color` tint - scaled by
   `background-opacity`,
3. installs a display-level provider emitting
   `background-color: color-mix(in srgb, <color> <opacity>%, transparent)`
   on `window.smearor-children-translucent *` for the child-background
   rule,
4. snapshots the content **fully opaque** on top.

Wayland has no per-surface alpha, so translucency is per-pixel alpha of
the rendered output - every widget that paints an opaque background
limits the effect, which is what the child-background rule addresses.

## Click-through

`click-through` installs an empty input region on the window surface.
Combined with a transparent backdrop this produces a heads-up-display
window. Caution: the window becomes unclickable - toggle it back from a
D-Bus client or the application itself.

With `input-region-managed` at `false` the widget stops writing the
region itself and asks the installed `SurfaceBackend`'s
`apply_input_region` instead - a board backend narrows the region to
its cards and chrome rather than toggling between empty and full. The
backend then reports the effective footprint through
`set_click_through_region`, keeping `click-through-region` (and
`surface_region`) a live mirror for D-Bus consumers. See
[Surface Backends](backends.md).
