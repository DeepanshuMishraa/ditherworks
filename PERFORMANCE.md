# Rendering performance

To measure the Rust library, run `cargo bench -p dither-core --bench render`.
The benchmark calls the public API, constructs inputs before timing and uses
`black_box` on each result. It warms each case once and reports the median of
nine batches of eight frames. The allocation counter totals requested heap bytes
per frame, including the returned grid. It does not measure process RSS, GPU
memory, window layout, painting or terminal I/O.

## Release measurements

These are medians of three alternating runs of the baseline
[`941a1cb`](https://github.com/DeepanshuMishraa/ditherworks/commit/941a1cb)
and [`6e1b0b4`](https://github.com/DeepanshuMishraa/ditherworks/commit/6e1b0b4)
on one logical CPU in a shared Linux x86-64 VM with Rust 1.99.1. Timings
vary with host load. Both columns use the allocating API.

| Case | Grid | Before (µs) | After (µs) | Before (bytes) | After (bytes) |
| --- | --- | ---: | ---: | ---: | ---: |
| Two-tone gradient | 400×180 | 3,594 | 419 | 360,000 | 360,000 |
| Aurora | 400×180 | 2,554 | 1,108 | 360,000 | 360,000 |
| Area | 400×180 | 3,249 | 2,155 | 372,888 | 360,136 |
| Area with Aura bloom | 400×180 | 6,420 | 3,721 | 732,888 | 360,136 |
| Bars | 400×180 | 1,128 | 113 | 360,072 | 360,072 |
| Sparkline with 100,000 samples | 160×32 | 228 | 129 | 854,464 | 25,640 |
| Radar | 180×180 | 720 | 209 | 162,184 | 162,160 |
| Pie | 180×180 | 1,855 | 1,384 | 162,016 | 162,016 |
| Meter | 400×16 | 202 | 27 | 32,000 | 32,000 |
| Button | 96×24 | 62.5 | 9.4 | 11,520 | 11,520 |

With `render_into` and an existing grid, Aurora requested **0 bytes** per
frame and the area chart with Aura requested **136 bytes** for two series.
A grid owns its pixels until it is dropped. Use one grid per surface you
need to retain, sized to the dot count.

## Where the savings come from

- A sparkline borrows the input samples. Autoscaling still scans the data.
  Area and line plots keep only the current and previous stroke rows per
  visible series. Bloom writes in place because a glow is too faint to
  seed another glow.
- Linear gradients, bars, meters and buttons reuse shades along rows or
  columns. Color conversion uses the full sRGB formula wherever rounding
  could change the byte. Radar fills use scanline intersections.
- Rune retains only the latest element for each canvas key and shares its
  shape. The cache holds at most 128 entries and 262,144 grid cells per
  thread. The actual geometry size depends on the number and style of dots.
- With `kitty::flush`, unchanged placements keep a fingerprint after upload.
  Repeated draws of a placement before a flush replace its pending upload.
  The embedded fallback limits cached encoded data to 8 MiB per thread.
  The upload path compresses 32 device rows at a time. Calling
  `Kitty::image` explicitly still returns the complete RGBA buffer.
- Blood's `Grid` uses four bytes per dot. The Blood tests enforce zero heap
  allocations and zero buffer copies when reusing the grid for gradients,
  meters, buttons, animated backgrounds, sparklines, bloom and shimmer.
  Multi-series and circular plots use temporary geometry buffers.


## Terminal upload measurement

In a separate release-mode Ratatui consumer, a changed 1600×1000 kitty image
requested **10,210,481 bytes** per frame before strip compression
([`b119614`](https://github.com/DeepanshuMishraa/ditherworks/commit/b119614))
and **1,483,895 bytes** after
([`54a55d5`](https://github.com/DeepanshuMishraa/ditherworks/commit/54a55d5)).
An unchanged image requested 16 bytes per frame in both runs. These are
cumulative allocations using the same counter as the core benchmark.

The test used 160×50 cells, `Kitty::new(10, 20)`, a purple-to-blue gradient,
a reused Ratatui buffer and one changed pixel per frame. Each frame called
`Raster::paint` and `kitty::flush` with an I/O sink. This measures client-side
rendering and encoding, excluding terminal transport and display. The Rust
tests decompress streamed images and compare them against `Kitty::image`.
