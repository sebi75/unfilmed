//! Mountains grown by tectonic uplift against river erosion (implicit stream-power
//! law on a priority-flood drainage tree) with a landslide slope limit. Snapshots of
//! the growth are kept, so ridges in the film rise the way ridges do. The first run takes
//! a minute or so and caches the result in `cache/`.
use crate::math::{lattice, tiled};
use std::{cmp::Reverse, collections::BinaryHeap, path::PathBuf};

pub const N: usize = 2048;
pub const CELL: f32 = 40.0;
pub const LAYERS: usize = 14;
const STEPS: usize = 112;

fn cache(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("cache");
    let _ = std::fs::create_dir_all(&dir);
    dir.join(name)
}

fn load(name: &str, len: usize) -> Option<Vec<f32>> {
    let bytes = std::fs::read(cache(name)).ok()?;
    (bytes.len() == len * 4).then(|| bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect())
}

fn fbm2(x: f32, y: f32, freq: f32, seed: u32) -> f32 {
    (0..6).map(|o| {
        let f = freq * (1 << o) as f32;
        tiled([x * f, y * f, 0.5], (f.round() as i32).max(1), seed + o) * 0.5f32.powi(o as i32 + 1)
    }).sum::<f32>() / 0.984
}

/// LAYERS snapshots of N*N heights in metres, rolled so the summit is at the centre.
pub fn heights() -> Vec<f32> {
    if let Some(data) = load("heights.bin", N * N * LAYERS) { return data; }
    let clock = std::time::Instant::now();
    let total = N * N;
    let mut uplift = vec![0f32; total];
    let mut h = vec![0f32; total];
    let mut soft = vec![0f32; total];
    for y in 0..N { for x in 0..N {
        let (u, v) = (x as f32 / N as f32, y as f32 / N as f32);
        let warp = (fbm2(u, v, 3., 5) - 0.5) * 0.16;
        let across = ((v - 0.5 + warp) / 0.30).abs().min(1.);
        let belt = (1. - across * across).max(0.).powf(0.85);
        let patch = 0.55 + 0.9 * fbm2(u, v, 5., 71);
        let (dx, dy) = ((u - 0.5) / 0.055, (v - 0.5) / 0.055);
        let summit = 0.75 * (-(dx * dx + dy * dy)).exp();
        uplift[y * N + x] = belt * (patch + summit);
        h[y * N + x] = (260. * fbm2(u, v, 9., 900) + 60. * fbm2(u, v, 80., 950)) * belt.min(1.);
        soft[y * N + x] = 0.55 + 0.9 * fbm2(u, v, 14., 400);
    } }
    // Metres of rock raised per step at uplift 1.
    let rise = 90f32;
    let k = 0.012f32;
    let slope_limit = 0.95f32;
    let mut layers: Vec<Vec<f32>> = Vec::new();
    let mut filled = vec![0f32; total];
    let mut parent = vec![0u32; total];
    let mut seen = vec![false; total];
    let mut order: Vec<u32> = Vec::with_capacity(total);
    let mut area = vec![1f32; total];
    let step_of = |i: usize, dx: i32, dy: i32| -> Option<usize> {
        let (x, y) = ((i % N) as i32 + dx, (i / N) as i32 + dy);
        (y >= 0 && y < N as i32).then(|| y as usize * N + x.rem_euclid(N as i32) as usize)
    };
    const AROUND: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
    for step in 0..STEPS {
        let mut heap: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::with_capacity(N * 16);
        seen.fill(false); order.clear(); area.fill(1.);
        // Positive floats order like their bit patterns.
        for x in 0..N { for y in [0, N - 1] {
            let i = y * N + x;
            h[i] = 0.; filled[i] = 0.; parent[i] = i as u32; seen[i] = true;
            heap.push(Reverse((0f32.to_bits(), i as u32)));
        } }
        while let Some(Reverse((_, i))) = heap.pop() {
            let i = i as usize;
            order.push(i as u32);
            for (dx, dy) in AROUND {
                let Some(j) = step_of(i, dx, dy) else { continue };
                if seen[j] { continue; }
                seen[j] = true;
                filled[j] = h[j].max(filled[i] + 1e-3);
                parent[j] = i as u32;
                heap.push(Reverse((filled[j].to_bits(), j as u32)));
            }
        }
        // Steepest descent on the filled surface; the flood parent is the fallback.
        for &i in &order {
            let i = i as usize;
            if parent[i] as usize == i { continue; }
            let mut best = 0f32;
            for (dx, dy) in AROUND {
                let Some(j) = step_of(i, dx, dy) else { continue };
                let run = if dx != 0 && dy != 0 { std::f32::consts::SQRT_2 } else { 1. };
                // A little chance in the choice hides the grid's eight directions.
                let drop = (filled[i] - filled[j]) / run * (0.62 + 0.76 * lattice(i as i32, j as i32, step as i32, 77));
                if drop > best { best = drop; parent[i] = j as u32; }
            }
        }
        for &i in order.iter().rev() {
            let (i, r) = (i as usize, parent[i as usize] as usize);
            if r != i { area[r] += area[i]; }
        }
        for &i in &order {
            let (i, r) = (i as usize, parent[i as usize] as usize);
            if r == i { continue; }
            let diagonal = (i % N != r % N) && (i / N != r / N);
            let run = CELL * if diagonal { std::f32::consts::SQRT_2 } else { 1. };
            // Drainage in cells; a floor keeps hillslopes from sharpening to spikes.
            let f = k * soft[i] * (area[i] * (CELL * CELL / 1600.) + 2.).powf(0.62);
            let raised = h[i] + rise * uplift[i];
            h[i] = ((raised + f * h[r]) / (1. + f)).min(h[r] + slope_limit * (0.7 + 0.6 * soft[i]) * run).max(0.);
        }
        // Hillslope creep softens single-cell facets.
        let before = h.clone();
        for y in 1..N - 1 { for x in 0..N {
            let i = y * N + x;
            let around = before[i - N] + before[i + N] + before[y * N + (x + 1) % N] + before[y * N + (x + N - 1) % N];
            h[i] += (around * 0.25 - before[i]) * 0.10;
        } }
        let done = (step + 1) as f32 / STEPS as f32;
        // Denser snapshots early, where the shape changes most.
        let want = (LAYERS as f32 * done.powf(0.62) + 1e-4) as usize;
        if layers.len() < want { layers.push(h.clone()); }
        if step % 16 == 0 { eprintln!("terrain {step}/{STEPS} | {:.0}s | top {:.0} m",
            clock.elapsed().as_secs_f32(), h.iter().copied().fold(0., f32::max)); }
    }
    while layers.len() < LAYERS { layers.push(h.clone()); }
    let last = layers.last().unwrap();
    let mut top = N / 2 * N + N / 2;
    for y in N * 3 / 8..N * 5 / 8 { for x in N * 3 / 8..N * 5 / 8 {
        if last[y * N + x] > last[top] { top = y * N + x; }
    } }
    let (tx, ty, scale) = (top % N, top / N, 8848. / last[top]);
    eprintln!("terrain summit at {tx},{ty} scale {scale:.3}");
    let mut out = Vec::with_capacity(N * N * LAYERS);
    for layer in &layers { for y in 0..N { for x in 0..N {
        let yy = (y + ty).saturating_sub(N / 2).min(N - 1);
        out.push(layer[yy * N + (x + tx + N / 2) % N] * scale);
    } } }
    let _ = std::fs::write(cache("heights.bin"), bytemuck::cast_slice(&out));
    out
}
