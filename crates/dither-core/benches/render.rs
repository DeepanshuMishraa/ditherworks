//! Run with `cargo bench -p dither-core --bench render`.
//! Counts cumulative heap bytes requested per frame, including the output grid.
use dither_core::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct CountBytes;
static BYTES: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOCATOR: CountBytes = CountBytes;

// SAFETY: forward each allocation and its matching layout unchanged to System.
unsafe impl GlobalAlloc for CountBytes {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn measure<T>(name: &str, mut render: impl FnMut() -> T) {
    black_box(render());
    let mut samples = [0.0; 9];
    const FRAMES: usize = 8;
    let before = BYTES.load(Relaxed);
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..FRAMES {
            black_box(render());
        }
        *sample = start.elapsed().as_secs_f64() * 1e6 / FRAMES as f64;
    }
    let bytes = (BYTES.load(Relaxed) - before) / (samples.len() * FRAMES);
    samples.sort_by(f64::total_cmp);
    println!(
        "{name:20} {:9.1} us  {bytes:9} B/frame",
        samples[samples.len() / 2]
    );
}

fn main() {
    let (w, h) = (400, 180);
    let series = [
        Series::new("One", Tone::Blue, [3., 8., 5., 9., 7., 4.]),
        Series::new("Two", Tone::Pink, [2., 4., 6., 3., 5., 1.]),
    ];
    let gradient = Gradient::new(Tone::Blue).to(Tone::Purple);
    measure("gradient", || gradient.render(w, h));
    let bg = Background::new(Field::Aurora, Tone::Green).accent(Tone::Blue);
    measure("aurora", || bg.render(w, h, black_box(1.25)));
    let mut grid = PixelGrid::new(w, h);
    measure("aurora reused", || {
        bg.render_into(&mut grid, black_box(1.25));
        black_box(&grid);
    });
    let mut area = Cartesian::new(CartesianKind::Area, &series);
    measure("area", || area.render(w, h));
    area.bloom = Bloom::Aura;
    measure("area + aura", || area.render(w, h));
    measure("area + aura reused", || {
        area.render_into(&mut grid);
        black_box(&grid);
    });
    let bars = Cartesian::new(CartesianKind::Bar, &series);
    measure("bars", || bars.render(w, h));
    let samples: Vec<_> = (0..100_000).map(|i| (i % 19) as f64).collect();
    measure("sparkline 100k", || {
        sparkline(&samples, Tone::Green, 160, 32, true, 1.0)
    });
    measure("radar", || Radar::new(&series).render(h, h));
    let slices = [Slice::new("A", 3., Tone::Blue), Slice::new("B", 2., Tone::Pink)];
    measure("pie", || Pie::new(&slices).render(h, h));
    measure("meter", || meter(w, 16, 0.8, Tone::Green, Fill::Gradient));
    measure("button", || {
        button_texture(96, 24, Tone::Blue, ButtonStyle::Solid, 0.5, 1.0)
    });
}
