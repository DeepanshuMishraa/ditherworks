---
name: ditherworks
description: Build ordered-dither charts, buttons, gradients, animated backgrounds, avatars and meters in desktop and terminal apps with Ditherworks. Use for Blood projects with the dither package or Rust projects using dither-core, dither-gpui, dither-ratatui or dither-rune, or when the user asks for dithered / pixel / retro-textured components in Blood UI, GPUI Kit, Rune or Ratatui apps.
---

# Ditherworks

Choose the package that matches the host language. Blood uses the native `dither`
package. Rust frontends paint a `dither_core::PixelGrid`.

## Blood

Use Blood 0.0.28. In the consuming package run
`blood pkg add https://github.com/DeepanshuMishraa/ditherworks.git --branch main --path blood/dither`.
Keep `package.lock`. Only applications that use Blood UI need the separate `ui` dependency.

```blood
let grid = dither.Grid.new(200, 72)? // caller fails { std.Overflow }
grid.gradient(dither.Gradient { from: .Blue, to: .Some(.Purple) })
grid.shimmer(1.25) // elapsed seconds
```

- The drawing methods `grid.meter(value, tone, fill)`, `grid.gradient(spec)`,
  `grid.background(spec, seconds)`, `grid.button(tone, style, density)`,
  `grid.sparkline(values, tone, progress)`, `grid.chart(series, spec)`,
  `grid.pie(slices, spec)` and `grid.radar(series, progress)` replace the previous frame.
  `dither.avatar(name, .None)` returns a new 8×8 grid.
- Use `dither.Series { tone: .Blue, values: [3.0, 8.0, 5.0] }` and
  `dither.Chart { kind: .Area, stacked: true }`. Apply `grid.bloom(.Low)` or
  `grid.shimmer(seconds)` once after drawing. Reuse the grid at a fixed size.
- Pass `grid.rgba()` to `window.upload_image` and update with `window.replace_image`.
  Release the image on teardown. Custom painters can use `grid.runs { x, y, len, ink => ... }`.
  The host owns text, hit testing, scheduling and reduced motion.
- Check signatures with `blood map --sig 'dither.*'`. In Ditherworks run `blood test`,
  `blood check`, `blood lint` and `blood run gallery.main`. See the
  [Blood UI gallery](https://github.com/DeepanshuMishraa/ditherworks/blob/main/blood/gallery/main.blood).

## Rust

Use Git dependencies for the current rendering and memory improvements. Pick the
matching integration and keep the application’s existing lockfile.

| Crate | Use for | Setup |
| --- | --- | --- |
| `dither-gpui` | GPUI Kit desktop apps | [GPUI Kit commands](https://dither.dipxsy.app/#gpui) |
| `dither-ratatui` | Ratatui terminal apps | [Ratatui commands](https://dither.dipxsy.app/#ratatui) |
| `dither-rune` | Rune desktop apps | [Rune setup](#rune-dither-rune) |
| `dither-core` | Other renderers | [Rust core command](https://dither.dipxsy.app/#rust) |

```sh
# GPUI Kit
cargo add dither-gpui --git https://github.com/DeepanshuMishraa/ditherworks
cargo add gpui-kit@=0.7.3

# Ratatui
cargo add dither-ratatui --git https://github.com/DeepanshuMishraa/ditherworks
cargo add ratatui@0.30

# Standalone renderer
cargo add dither-core --git https://github.com/DeepanshuMishraa/ditherworks
```

### Compatibility

- MSRV is **Rust 1.95**, edition 2024.
- `dither-gpui` requires `gpui-kit` pinned to **exactly `=0.7.3`** (the version `gpui-motion-kit 0.5` is built against). Do not bump it.
- `dither-ratatui` needs a **truecolor terminal**. `Raster::current()` auto-picks kitty graphics (real round dots; kitty and Ghostty, not in tmux) or braille (2×4 dots per cell) elsewhere. `Raster::HalfBlock` is the old `▀` mode. Override with `Raster::set_default(..)`, per widget with `.raster(..)`, or with `DITHER_RASTER=kitty|braille|halfblock`. Call `dither_ratatui::kitty::flush(&mut stdout)` after each `terminal.draw(..)` so kitty uploads can't be lost under overlays.
- GPUI and Ratatui re-export the core as `dither_core`; do not add `dither-core` separately unless you use it directly.
- On Linux, GPUI needs `libfontconfig-dev libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libvulkan1` and a Vulkan driver.

## Rune (`dither-rune`)

`dither-rune` paints `dither-core`'s `PixelGrid` as Rune shapes, one rectangle per
horizontal run of equal pixels. Rune is Git-only at the pinned revision below, so
keep `rune` and Rune’s patch crates on that same revision. Fetch `dither-rune` from Ditherworks. Cargo
patches belong in the application workspace root; patches in a dependency are not
inherited. This frontend requires Rust **1.99.1+** (the rest of this workspace uses
1.95) and Linux builds need `libxkbcommon-dev libwayland-dev`.

```toml
[dependencies]
dither-rune = { git = "https://github.com/DeepanshuMishraa/ditherworks", package = "dither-rune" }
rune = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }

[patch.crates-io]
winit = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }
accesskit_windows = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }
accesskit_macos = { git = "https://github.com/anomalyco/rune", rev = "30c564251a9c0e2687720a5b12c903af04d5f2b1" }
```

Rune helpers return elements: `canvas`, `pixels`, `meter`, `avatar`, `sparkline`,
`gradient`, `background` and `chart`. For cached elements use a stable key and pass
every rasterization input (including animated frame) as the inputs value. `canvas`
sizes the grid to Rune's laid-out element size; it paints nothing before layout, so
allow a subsequent frame. The app owns labels, legends, hit handling and redraw
scheduling. For backgrounds, derive a bounded frame with `dither_rune::frame(time,
fps)` and use it as an input to `background`; schedule modest redraws and stop when
reduced motion is enabled. `dither_rune::shimmer(frame, fps, || view)` makes every canvas built
inside the closure shimmer, and `dither_rune::dots(DotStyle::Round, || view)` draws round dots
instead of square pixels. See the [Rune gallery](https://github.com/DeepanshuMishraa/ditherworks/blob/main/crates/dither-rune/examples/gallery.rs),
[Rune dependency setup](https://github.com/anomalyco/rune/blob/30c564251a9c0e2687720a5b12c903af04d5f2b1/crates/rune/README.md#depending-on-rune)
and [Rune hello example](https://github.com/anomalyco/rune/tree/30c564251a9c0e2687720a5b12c903af04d5f2b1/examples/hello).

## Shared vocabulary (`dither_core`, in the Rust preludes)

| Type | Values |
| --- | --- |
| `Tone` | `Green` `Blue` `Purple` `Pink` `Orange` `Red` `Grey`, or `Tone::Hue(0.0..360.0)`. `tone.shade(0.0..=1.0)` gives an OKLCH ramp. `Tone::parse("blue")`. |
| `Fill` | `Gradient` (Bayer 8×8, default), `Dotted`, `Hatched`, `Solid` |
| `Bloom` | `Off` `Low` `High` `Aura` — dithered glow around lit pixels |
| `Matrix` | `Bayer2` `Bayer4` `Bayer8` `Halftone` `Noise` |
| `Field` | `Plasma` `Waves` `Ripple` `Noise` `Aurora` (animated backgrounds) |
| `Direction` | `Up` `Down` `Left` `Right` `Radial` |
| `ButtonStyle` | `Solid` `Outline` `Ghost` |
| `CartesianKind` | `Area` `Line` `Bar` |

Data types:

```rust
Series::new("Desktop", Tone::Blue, vec![186., 305., 237.]).fill(Fill::Hatched).hidden(false)
Slice::new("Chrome", 275.0, Tone::Blue).fill(Fill::Dotted)
```

## GPUI Kit (`dither-gpui`)

```rust
use dither_gpui::prelude::{Fill, *}; // Disambiguate Fill from gpui_kit::Fill.
use gpui_kit::*;
```

Components are `RenderOnce` values. Interactive ones take an `id` (`impl Into<ElementId>`);
hover, selection, entrance progress and tooltip position live in keyed element state, so
you only pass data. Give each instance a **unique, stable id**.

| Component | Constructor | Notable builders |
| --- | --- | --- |
| Cartesian chart | `DitherChart::area/line/bar(id, Vec<Series>)` or `::new(id, kind, series)` | `.labels([..])` `.stacked(bool)` `.height(px)` `.legend(bool)` `.clickable_legend(bool)` `.tooltip(bool)` `.y_axis(bool)` `.interactive(bool)` `.marker_index(Option<usize>)` `.description(str)` `.on_hover_change(..)` `.on_selection_change(..)` |
| Pie / donut | `DitherPie::new(id, Vec<Slice>)` | `.inner_radius(0.0..1.0)` `.size(px)` `.legend(bool)` `.on_hover_change(..)` |
| Radar | `DitherRadar::new(id, Vec<Series>, axes)` | `.size(px)` `.legend(bool)` |
| Sparkline | `DitherSparkline::new(id, Vec<f64>, Tone)` | `.height(px)` `.hovered(bool)` |
| Button | `DitherButton::new(id, label)` | `.tone(Tone)` `.variant(ButtonStyle)` `.outline()` `.ghost()` `.pixel_size(px)` `.on_click(..)` `.disabled(bool)` |
| Gradient | `DitherGradient::new(Tone)` | `.to(Tone)` `.direction(Direction)` `.matrix(Matrix)` `.density(f32)` `.pixel_size(px)` |
| Background | `DitherBackground::new(id, Field, Tone)` | `.accent(Tone)` `.density(f32)` `.matrix(Matrix)` `.pixel_size(px)` `.speed(f32)` |
| Avatar | `DitherAvatar::new(name)` | `.size(px)` `.hue(f32)` |
| Meter | `DitherMeter::new(id, 0.0..=1.0, Tone)` | `.fill(Fill)` `.height(px)` `.pixel_size(px)` `.label(str)` |

All charts (`DitherChart`, `DitherPie`, `DitherRadar`, `DitherSparkline`) also have
`.animate(bool)`, `.animation_duration(Duration)`, `.replay_token(u64)` (change the value to
replay the entrance), `.bloom(Bloom)`, `.pixel_size(px)` (default 3px) and `.shimmer(bool)`
(the dots keep breathing and sparkling after the entrance; paused under reduced motion).
`DitherGradient`, `DitherBackground`, `DitherMeter` and `DitherButton` take `.shimmer(bool)`
too. Every component takes `.dot_style(DotStyle::Square | DotStyle::Round)`; set the app-wide
default with `dither_gpui::set_dot_style(DotStyle::Round, cx)` (default square). Round draws a
disc per pixel with gaps, matching the terminal's kitty dots.

Callbacks take `&Option<usize>`, so they work with `cx.listener`:

```rust
DitherChart::area("visitors", vec![
    Series::new("Desktop", Tone::Blue, vec![186., 305., 237., 73., 209., 214.]),
    Series::new("Mobile",  Tone::Pink, vec![80., 200., 120., 190., 130., 140.]).fill(Fill::Hatched),
])
.labels(["Jan", "Feb", "Mar", "Apr", "May", "Jun"])
.stacked(true)
.bloom(Bloom::Low)
.replay_token(self.replay)
.on_hover_change(cx.listener(|this, index: &Option<usize>, _, cx| {
    this.focus = *index;
    cx.notify();
}))
```

Minimal app:

```rust
fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Dashboard { replay: 0 }))
            .expect("open window");
    });
}
```

Built in, do not reimplement: theme tokens (axes/tooltips/legends follow the active Kit
theme, light and dark), reduced-motion handling, focus/Tab/Enter/Space on buttons (wraps
Kit's `Button`), accessibility roles (charts are labelled `Figure`s, meters are
`ProgressIndicator`s). Lower level: `pixel_canvas`, `paint_grid`, `hsla`, `tone_color`,
`legend(entries, on_click, cx)`, `swatch(tone)`, `Clock`.

## Ratatui (`dither-ratatui`)

```rust
use dither_ratatui::{Avatar, Background, Button, ButtonState, Chart, Gradient, Legend, LegendItem,
    Meter, PieChart, RadarChart, Sparkline, Theme, prelude::*};
use dither_ratatui::dither_core::ease;
```

The prelude renames core types that clash with widgets: `GradientSpec` (core `Gradient`) and
`BackgroundSpec` (core `Background`).

Widgets are plain values borrowing your data; **all state lives in your app**
(hover index, selection, animation progress, time). Render with `frame.render_widget`.

| Widget | Constructor | Builders |
| --- | --- | --- |
| `Chart` | `Chart::area/line/bar(&series)` | `.labels(&labels)` `.stacked(bool)` `.progress(0..1)` `.hover(Option<usize>)` `.selected(Option<usize>)` `.bloom(Bloom)` `.legend(bool)` `.theme(Theme)` |
| `PieChart` | `PieChart::new(&slices)` | `.donut(inner_radius)` `.progress(..)` `.hover(..)` `.bloom(..)` |
| `RadarChart` | `RadarChart::new(&series, &axes)` | `.progress(..)` `.selected(..)` `.bloom(..)` |
| `Sparkline` | `Sparkline::new(&values, Tone)` | `.hovered(bool)` `.progress(..)` |
| `Button` | `Button::new("Deploy", Tone::Green)` | `.style(ButtonStyle)` `.state(ButtonState)` `.time(secs)` `.disabled(bool)` |
| `Gradient` | `Gradient::new(GradientSpec::new(Tone::Blue).to(Tone::Purple))` | `theme` field |
| `Background` | `Background::new(BackgroundSpec::new(Field::Aurora, Tone::Purple), time_secs)` | `theme` field |
| `Avatar` | `Avatar::new("Ada Lovelace")` | `.hue(f32)` `.scale(usize)`; `.size()` gives cells |
| `Meter` | `Meter::new(0.0..=1.0, Tone)` | `.fill(Fill)` |
| `Legend` | `Legend::new(vec![LegendItem { label, tone, hidden, selected }])` | `.centered()`; `.layout(area)`, `.hit(area, col, row)` |

`Theme::dark()` (default) and `Theme::light()`.

Mouse hit-testing (compute against the same `area` you render into):

```rust
let chart = Chart::area(&series).labels(&labels);
app.hover = chart.index_at(area, mouse.column, mouse.row);     // data index
if let Some(i) = chart.legend_hit(area, mouse.column, mouse.row) { /* toggle series i */ }
let slice = PieChart::new(&slices).index_at(area, col, row);
if ButtonState::hit(button_area, col, row) { app.button.hovered = true; }
app.button.tick(ButtonStyle::Solid, dt);                       // advance hover/press density
```

Entrance animation: keep a `t` that advances each frame and pass
`.progress(ease::out_cubic(t.min(1.0)))`. Animated `Background` and button sparkles take a
running time in seconds. Every widget takes `.shimmer(true).time(seconds)` to make its dots
breathe and sparkle; shapes don't move. Redraw on a timer (~30–60 fps) while anything animates.

## Core only (`dither-core`)

```rust
use dither_core::*;

let grid: PixelGrid = Gradient::new(Tone::Blue).to(Tone::Purple).direction(Direction::Radial).render(64, 32);
let grid = Background::new(Field::Plasma, Tone::Green).accent(Tone::Blue).render(w, h, time);
let grid = Cartesian::new(CartesianKind::Area, &series).render(w, h);
let grid = Pie::new(&slices).render(w, h);
let grid = avatar("Ada Lovelace", None);          // 8×8 mirrored identicon
let grid = meter(w, h, 0.62, Tone::Orange, Fill::Dotted);
let mut grid = sparkline(&values, Tone::Blue, w, h, false, 1.0);
grid.bloom(Bloom::Low);                            // in place, needs `mut`

for run in grid.runs() {
    // run.x, run.y, run.len, run.color: Rgba { r, g, b, a } — one horizontal run of equal pixels
}
```

Output is deterministic (ordered Bayer thresholds are stateless per pixel), so it is safe for
snapshot tests and does not flicker while animating. `grid.shimmer(time)` is the opt-in motion
the Rust frontends use. For repeated redraws, `Gradient`, `Background`, `Cartesian`, `Pie` and `Radar` provide `render_into` to reuse a grid.

## Reference

- Docs and live demos: https://dither.dipxsy.app/
- [Blood gallery](https://dither.dipxsy.app/#blood) and [terminal comparisons](https://dither.dipxsy.app/#terminal)
- [Measurement methodology](https://github.com/DeepanshuMishraa/ditherworks/blob/main/PERFORMANCE.md) and [benchmarks](https://dither.dipxsy.app/#performance)
- Rust galleries run with `cargo run -p <crate> --example gallery` for `dither-gpui`, `dither-ratatui` and `dither-rune`.
- Source: https://github.com/DeepanshuMishraa/ditherworks
