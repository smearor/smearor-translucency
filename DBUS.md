# D-Bus interface `io.smearor.Surface1`

Surface/translucency control for a
[`SmearorTranslucency`](crates/translucency/src/translucency/translucency.rs)-wrapped
window. Served by the `smearor-translucency-dbus` crate
([`SurfaceService`](crates/dbus/src/service.rs)) on the host
application's own D-Bus connection.

Semantics: only a dedicated **background layer** below the content fades -
the content itself (text, icons, lists) always stays fully opaque.
Implemented by the host application.

|             |                        |
|-------------|------------------------|
| Interface   | `io.smearor.Surface1`  |
| Object path | `/io/smearor/Surface`  |

## Methods

| Method                       | Signature          | Description                                                                                                  |
|------------------------------|--------------------|--------------------------------------------------------------------------------------------------------------|
| `SetBackgroundOpacity`       | `(d value) → ()`   | Opacity of the background layer, `0.0` (fully transparent) to `1.0`. At `0` the layer is hidden. Animated.   |
| `GetBackgroundOpacity`       | `() → (d value)`   | Current background opacity.                                                                                  |
| `SetBackgroundColor`         | `(s value) → ()`   | CSS color string tinting/replacing the theme backdrop. Empty string = theme backdrop. Animated.              |
| `GetBackgroundColor`         | `() → (s value)`   | Backdrop tint as a hex string, `''` if unset.                                                                |
| `SetClickThrough`            | `(b value) → ()`   | If `true`, an empty input region is set on the surface - all input falls through to windows below.           |
| `GetClickThrough`            | `() → (b value)`   | Whether input falls through.                                                                                 |
| `SetChildBackgroundOpacity`  | `(d value) → ()`   | Scales the alpha of a shared background color painted by **all descendant widgets**. `1.0` disables the rule. Animated. |
| `GetChildBackgroundOpacity`  | `() → (d value)`   | Current child-background opacity.                                                                            |
| `SetChildBackgroundColor`    | `(s value) → ()`   | Explicit color for the descendants' backgrounds. Empty string = theme color. Animated.                       |
| `GetChildBackgroundColor`    | `() → (s value)`   | Descendant background color as a hex string, `''` if unset.                                                  |
| `SetAnimations`              | `(b value) → ()`   | Animate property transitions.                                                                                |
| `GetAnimations`              | `() → (b value)`   | Whether `Animations` is enabled.                                                                             |
| `SetAnimationSpeedMs`        | `(t value) → ()`   | Transition duration in milliseconds.                                                                         |
| `GetAnimationSpeedMs`        | `() → (t value)`   | Current transition duration.                                                                                 |
| `SetAnimationEasing`         | `(s value) → ()`   | `"linear"`, `"ease-in"`, `"ease-in-out"`, `"ease-out"`, `"ease-out-cubic"` or `"ease-out-sine"`.               |
| `GetAnimationEasing`         | `() → (s value)`   | Current easing curve.                                                                                        |
| `SetHidden`                  | `(b value) → ()`   | If `true`, the surface stays unmapped while the process runs - the D-Bus objects keep serving.               |
| `GetHidden`                  | `() → (b value)`   | Whether the surface is hidden.                                                                               |

Every `Set<Name>`/`Get<Name>` pair mirrors
`org.freedesktop.DBus.Properties.Set`/`Get` on the equally-named
property. Writes to the `*Opacity`/`*Color` properties go through the
widget's `set_*_with_animation` setters, so they fade when `Animations`
is enabled and `AnimationSpeedMs` is above `0`.

## Properties

All `SmearorTranslucency` configuration is exposed as read-write
properties. Color values travel as strings - they accept `#rrggbb[aa]`,
`rgb()`/`rgba()`, `hsl()`/`hsla()` or CSS named colors on write, and
read back as hex strings (`''` when unset). Enum values travel as
strings.

| Property                  | Type | Access    | Description                                                            |
|---------------------------|------|-----------|------------------------------------------------------------------------|
| `BackgroundOpacity`       | `d`  | readwrite | Opacity of the dedicated background layer (`0.0`-`1.0`, default `1.0`); writes animate. |
| `BackgroundColor`         | `s`  | readwrite | Backdrop tint, `''` if unset (theme backdrop); writes animate.         |
| `ClickThrough`            | `b`  | readwrite | Whether input falls through the window.                                |
| `ChildBackgroundOpacity`  | `d`  | readwrite | Shared alpha for descendant backgrounds (`0.0`-`1.0`, default `1.0`); writes animate. |
| `ChildBackgroundColor`    | `s`  | readwrite | Explicit descendant background color, `''` if unset; writes animate.   |
| `Animations`              | `b`  | readwrite | Animate property transitions.                                          |
| `AnimationSpeedMs`        | `t`  | readwrite | Transition duration in milliseconds.                                   |
| `AnimationEasing`         | `s`  | readwrite | `"linear"`, `"ease-in"`, `"ease-in-out"`, `"ease-out"`, `"ease-out-cubic"` or `"ease-out-sine"`. |
| `Hidden`                  | `b`  | readwrite | Whether the surface stays unmapped (daemon-side state keeps serving). |

## Signals

`org.freedesktop.DBus.Properties.PropertiesChanged` carries every
property changed inside a 200 ms settle window - animated transitions,
D-Bus writes and application-side changes alike collapse into a single
emission once the values settle. All properties declare
`org.freedesktop.DBus.Property.EmitsChangedSignal=true`, so clients may
rely on the push notification instead of polling.

## Environment variables

The process manager passes the spawn-time configuration via
`IO_SMEAROR_SURFACE_*` environment variables - one per property, named
after the D-Bus property below the `IO_SMEAROR_SURFACE` prefix
(`smearor_translucency_dbus::ENV_PREFIX`).
`EnvironmentOverrides::from_env().apply(&widget)` applies them all
through the property setters; unparsable values are skipped with a
warning.

| Variable                                      | Format                                                        |
|-----------------------------------------------|---------------------------------------------------------------|
| `IO_SMEAROR_SURFACE_BACKGROUND_OPACITY`       | `f64`, `0.0`-`1.0`                                            |
| `IO_SMEAROR_SURFACE_BACKGROUND_COLOR`         | CSS color string, `''` unsets                                 |
| `IO_SMEAROR_SURFACE_CLICK_THROUGH`            | `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive)        |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_OPACITY` | `f64`, `0.0`-`1.0`                                            |
| `IO_SMEAROR_SURFACE_CHILD_BACKGROUND_COLOR`   | CSS color string, `''` unsets                                 |
| `IO_SMEAROR_SURFACE_ANIMATIONS`               | `true`/`false`, `1`/`0`, `on`/`off` (case-insensitive)        |
| `IO_SMEAROR_SURFACE_ANIMATION_SPEED_MS`       | `u64` milliseconds                                            |
| `IO_SMEAROR_SURFACE_ANIMATION_EASING`         | `linear`/`ease-in`/`ease-in-out`/`ease-out`/`ease-out-cubic`/`ease-out-sine` |

The animatable properties apply before `Animations`, so spawn-time
values always land immediately even when animations get enabled in the
same environment.

## Mechanism

- `SmearorTranslucency` adds a `smearor-transparent` CSS class to the
  toplevel plus a per-display stylesheet (`window`, `headerbar`,
  `toolbarview`, `.navigation-view` backgrounds transparent,
  `box-shadow: none`) while any see-through option is active.
- The background layer (class `smearor-translucency-background`) paints
  `@window_bg_color` (or the `BackgroundColor` tint) scaled by
  `BackgroundOpacity`.
- The child-background rule is a display-level provider emitting
  `background-color: color-mix(in srgb, @window_bg_color <op>%, transparent)`
  (with fallbacks) on `window.smearor-children-translucent
  *:not(.smearor-translucency-background)`. GTK CSS cannot scale each
  widget's *own* background color - the rule gives every descendant one
  shared translucent color. `io.smearor.Style1` named-color overrides
  (`window_bg_color` etc.) retint this rule automatically.
- Wayland has no per-surface alpha: translucency is per-pixel alpha of the
  rendered content, so every opaquely-painted widget background limits
  the effect.

## Examples

```bash
DEST=io.gitlab.news_flash.NewsFlash
OBJ=/io/smearor/Surface
IF=io.smearor.Surface1

# Enable fades:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetAnimations true
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetAnimationSpeedMs 600

# Half-transparent window backdrop, content stays opaque:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetBackgroundOpacity 0.5

# Blue-tinted backdrop (hex, rgba() and named colors all work):
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetBackgroundColor "rgba(40,60,255,0.35)"

# Descendant backgrounds (sidebars, lists) mostly transparent:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetChildBackgroundOpacity 0.01

# Write through the standard Properties interface instead:
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.Set $IF BackgroundOpacity "<0.75>"

# Reset:
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetChildBackgroundOpacity 1.0
gdbus call --session --dest $DEST --object-path $OBJ --method $IF.SetBackgroundOpacity 1.0
gdbus call --session --dest $DEST --object-path $OBJ --method org.freedesktop.DBus.Properties.GetAll $IF
```

Caution: `SetClickThrough true` makes the window unclickable - it can
only be re-enabled from another client (e.g. a second `gdbus` call).
