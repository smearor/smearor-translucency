# Animated Transitions

The four visual properties fade smoothly when animations are enabled -
the widget interpolates on the frame clock via
`smearor-commons-animation`'s `TimedAnimation`:

<figure class="diagram">
  <img src="img/opacity-fade.svg" alt="An ease-in-out curve fading opacity from 1.0 to 0.5 over the configured animation speed, with frame-clock notify ticks along the way">
  <figcaption>interpolated values ride the frame clock - subscribers see the settled value</figcaption>
</figure>

## Animated setters

| Setter                                   | Trajectory                              |
|------------------------------------------|-----------------------------------------|
| `set_background_opacity_with_animation`  | `Span<f64>` - alpha lerp                |
| `set_child_background_opacity_with_animation` | `Span<f64>` - alpha lerp           |
| `set_background_color_with_animation`    | `Span<Color<f64>>` - channel-wise lerp  |
| `set_child_background_color_with_animation` | `Span<Color<f64>>` - channel-wise lerp |

Between two concrete colors the fade interpolates channel-wise; a
`None` end on `background-color` (the theme backdrop) crossfades by
blending the theme node and the tint's composite weight - the theme
color itself is never resolved in code, so `io.smearor.Style1` palette
overrides ride along automatically. `child-background-color` is the
exception: the blanket descendant rule has no composite weight to
blend, so a `None` end lands immediately there. `click-through` is a
boolean and always applies instantly.

Value lerps emit `notify` per frame, which the D-Bus service collects
into its debounced `PropertiesChanged` - subscribers see the settled
value once the fade ends. The color crossfade emits `notify` only when
the property itself flips (at the end for a fade to `None`, at the
start for a fade from `None`).

## Configuration

- **`animations-enabled`** - master switch; `false` means all animated
  setters apply instantly. Defaults to `false`.
- **`animation-speed-ms`** - duration per transition; `0` applies
  instantly even with animations enabled.
- **`animation-easing`** - the `AnimationEasing` curve. A curated subset
  of `EasingFunction`: `Linear`, `EaseIn`, `EaseOut`, `EaseInOut`
  (default), `EaseOutCubic`, `EaseOutSine`. Overshoot curves are
  deliberately absent - extrapolated alpha clamps at `0`/`1` and reads
  as a flicker, not a settle.

`AnimationEasing` lives in `smearor-translucency-model`, so headless
contract peers share it. It implements `Display`/`FromStr` for its
wire names (`"ease-in-out"` etc.) - the same names the D-Bus interface
and the `IO_SMEAROR_SURFACE_ANIMATION_EASING` variable take; `ALL`
lists every declared curve.

```rust,no_run
# use smearor_translucency::SmearorTranslucency;
# use smearor_translucency_model::AnimationEasing;
let widget = SmearorTranslucency::new()
    .with_animations_enabled(true)
    .with_animation_speed(600)
    .with_animation_easing(AnimationEasing::EaseOutCubic);
widget.set_background_opacity_with_animation(0.5);
```
