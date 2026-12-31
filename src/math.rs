//! Seeded randomness and noise. Adapted from Ravine (MIT, see THIRD-PARTY-NOTICES.md).
use glam::{Vec3, vec3};
use std::f32::consts::TAU;
const SEED: u32 = 371209;

fn hash(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846ca68b);
    h ^ (h >> 16)
}
pub fn mix(x: f32, y: f32, t: f32) -> f32 { x + (y - x) * t }

/// A repeatable stream. The same seed gives the same film on every machine.
pub struct Rng(pub u32);
impl Rng {
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b9);
        (hash(self.0) >> 8) as f32 * (1. / 16777216.)
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { mix(a, b, self.unit()) }
    pub fn angle(&mut self) -> f32 { self.unit() * TAU }
    /// A point in the cube from -1 to 1.
    pub fn cube(&mut self) -> Vec3 { vec3(self.unit(), self.unit(), self.unit()) * 2. - Vec3::ONE }
}

/// Smooth value noise, -1 to 1.
pub fn noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.) - 2. * f);
    let [x, y, z] = i.as_ivec3().to_array();
    let h = (x as u32).wrapping_mul(1597334677)
        .wrapping_add((y as u32).wrapping_mul(3812015801))
        .wrapping_add((z as u32).wrapping_mul(2798796415));
    let corner = |a: u32| (hash(a ^ SEED) as i32 as f32) * (1. / 2147483648.);
    let line = |a: u32| mix(corner(a), corner(a.wrapping_add(1597334677)), u.x);
    let layer = |a: u32| mix(line(a), line(a.wrapping_add(3812015801)), u.y);
    mix(layer(h), layer(h.wrapping_add(2798796415)), u.z)
}
/// Smooth minimum: blends two distance fields over a width `k`.
pub fn smin(a: f32, b: f32, k: f32) -> f32 { a.min(b) - (k - (a - b).abs()).max(0.).powi(2) * (0.25 / k) }

/// A repeatable random number for a grid cell, 0 to 1.
pub fn lattice(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let h = seed ^ (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    hash(h) as f32 / u32::MAX as f32
}
/// Value noise that repeats every `period` cells, 0 to 1.
pub fn tiled(p: [f32; 3], period: i32, seed: u32) -> f32 {
    let i = p.map(f32::floor);
    let u = [0, 1, 2].map(|k| { let f = p[k] - i[k]; f * f * f * (f * (f * 6. - 15.) + 10.) });
    let at = |dx: i32, dy: i32, dz: i32| lattice((i[0] as i32 + dx).rem_euclid(period),
        (i[1] as i32 + dy).rem_euclid(period), (i[2] as i32 + dz).rem_euclid(period), seed);
    let plane = |dz| mix(mix(at(0, 0, dz), at(1, 0, dz), u[0]), mix(at(0, 1, dz), at(1, 1, dz), u[0]), u[1]);
    mix(plane(0), plane(1), u[2])
}
/// Distance to the nearest scattered point, repeating every `period` cells, 0 to 1.
pub fn cells(p: [f32; 3], period: i32, seed: u32) -> f32 {
    let i = p.map(|v| v.floor() as i32);
    let mut best = 9f32;
    for z in -1..=1 { for y in -1..=1 { for x in -1..=1 {
        let c = [i[0] + x, i[1] + y, i[2] + z];
        let w = c.map(|v| v.rem_euclid(period));
        best = best.min((0..3).map(|k| (c[k] as f32 + lattice(w[0], w[1], w[2], seed + k as u32) - p[k]).powi(2)).sum());
    } } }
    best.sqrt().min(1.)
}

pub const VOLUME: usize = 128;
/// The noise volume every shader can read through `tex3`: puffy cloud, cells, soft fbm, fine noise.
pub fn volume() -> Vec<[u8; 4]> {
    let mut data = vec![[0u8; 4]; VOLUME.pow(3)];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = std::sync::Mutex::new(data.chunks_mut(VOLUME * VOLUME).enumerate());
    std::thread::scope(|s| for _ in 0..threads { s.spawn(|| loop {
        let Some((z, out)) = next.lock().unwrap().next() else { break };
        for y in 0..VOLUME { for x in 0..VOLUME {
            let p = [x, y, z].map(|v| (v as f32 + 0.5) / VOLUME as f32);
            let at = |f: i32| p.map(|v| v * f as f32);
            let fbm = |f: i32, seed: u32| (0..4).map(|o| tiled(at(f << o), f << o, seed + o as u32 * 7)
                * [0.53, 0.27, 0.13, 0.07][o as usize]).sum::<f32>();
            let lumps = |f: i32| 1. - (cells(at(f), f, 11) * 0.62 + cells(at(f * 2), f * 2, 23) * 0.26
                + cells(at(f * 4), f * 4, 37) * 0.12);
            let (gaps, soft) = (1. - lumps(4), fbm(4, 91));
            // The smooth field remapped by the cellular one: puffy tops, wispy gaps.
            let cloud = ((soft - gaps * 0.62) / (1. - gaps * 0.62)).clamp(0., 1.);
            out[y * VOLUME + x] = [cloud, lumps(8), fbm(8, 171), tiled(at(32), 32, 301)].map(|v| (v * 255. + 0.5) as u8);
        } }
    }); });
    drop(next);
    data
}
