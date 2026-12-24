# Examples

## interactive_demo

An Adwaita window with live controls - opacity sliders, color toggles
(the backdrop toggle crossfades between tint and the theme backdrop),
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
