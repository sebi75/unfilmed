//! Triangles, and the handful of shapes most things can be assembled from.
//! The packed vertex began as Ravine's (MIT, see THIRD-PARTY-NOTICES.md).
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Vec2, Vec3, vec2, vec3};
use std::f32::consts::TAU;

/// 28 bytes. In WGSL: position, normal + wind, tint + material, uv.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Vertex {
    pub p: [f32; 3],
    normal: [i8; 4],
    pub tint: [u8; 4],
    pub uv: [f32; 2],
}
impl Vertex {
    /// `mat` picks the surface in your shader (0 to 255). `wind` is 0 to 1 and arrives in `n.w` as its square root.
    pub fn new(p: Vec3, n: Vec3, tint: Vec3, mat: u8, u: f32, v: f32, wind: f32) -> Self {
        let byte = |x: f32| (x * 255.) as u8;
        let mut a = Self { p: p.to_array(), normal: [0, 0, 0, (wind.sqrt() * 127. + 0.5) as i8],
            tint: [byte(tint.x), byte(tint.y), byte(tint.z), mat], uv: [u, v] };
        a.set_normal(n);
        a
    }
    /// No uv and no wind.
    pub fn plain(p: Vec3, n: Vec3, tint: Vec3, mat: u8) -> Self { Self::new(p, n, tint, mat, 0., 0., 0.) }
    pub fn pos(&self) -> Vec3 { Vec3::from_array(self.p) }
    pub fn norm(&self) -> Vec3 { vec3(self.normal[0] as f32, self.normal[1] as f32, self.normal[2] as f32) / 127. }
    pub fn set_normal(&mut self, n: Vec3) { for k in 0..3 { self.normal[k] = (n[k] * 127.) as i8; } }
}

/// `mat` and `tint` apply to every shape added after they are set. `uv` is in metres unless noted.
#[derive(Clone)]
pub struct Mesh { pub verts: Vec<Vertex>, pub idx: Vec<u32>, pub mat: u8, pub tint: Vec3 }
impl Default for Mesh {
    fn default() -> Self { Self { verts: vec![], idx: vec![], mat: 0, tint: Vec3::splat(0.5) } }
}

/// Two unit vectors at right angles to `d` and each other.
pub fn frame(d: Vec3) -> (Vec3, Vec3) {
    let a = d.cross(if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y }).normalize();
    (a, a.cross(d).normalize())
}
/// A cable or rope between two points.
pub fn hang(a: Vec3, b: Vec3, sag: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; a.lerp(b, t) - Vec3::Y * 4. * sag * t * (1. - t) }).collect()
}

impl Mesh {
    pub fn clear(&mut self) { self.verts.clear(); self.idx.clear(); }
    pub fn paint(&mut self, mat: u8, tint: [f32; 3]) -> &mut Self { self.mat = mat; self.tint = tint.into(); self }
    /// Move everything added since `first` (a value from [`Mesh::base`]).
    pub fn place(&mut self, first: u32, by: Affine3A) {
        for v in &mut self.verts[first as usize..] {
            let n = by.transform_vector3(v.norm()).normalize_or(Vec3::Y);
            v.p = by.transform_point3(v.pos()).to_array();
            v.set_normal(n);
        }
    }
    pub fn base(&self) -> u32 { self.verts.len() as u32 }
    pub fn push(&mut self, a: Vertex) -> u32 { self.verts.push(a); self.base() - 1 }
    pub fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 { self.push(Vertex::new(p, n, self.tint, self.mat, uv.x, uv.y, 0.)) }
    /// Two triangles from four existing vertices, in order around the edge.
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) { self.idx.extend([a, b, c, c, d, a]); }
    fn grid(&mut self, first: u32, rows: u32, across: u32) {
        for i in 0..rows { for k in 0..across {
            let q = first + i * (across + 1) + k;
            self.quad(q, q + across + 1, q + across + 2, q + 1);
        } }
    }
    /// Flat four-sided face, corners in order.
    pub fn face(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let n = (b - a).cross(d - a).normalize_or_zero();
        let (w, h) = ((b - a).length(), (d - a).length());
        let i = [self.vert(a, n, vec2(0., 0.)), self.vert(b, n, vec2(w, 0.)), self.vert(c, n, vec2(w, h)), self.vert(d, n, vec2(0., h))];
        self.quad(i[0], i[1], i[2], i[3]);
    }
    /// Box from a centre and three half-extents.
    pub fn slab(&mut self, c: Vec3, x: Vec3, y: Vec3, z: Vec3) {
        for (a, b, d) in [(x, y, z), (y, z, x), (z, x, y)] {
            self.face(c + d - a - b, c + d + a - b, c + d + a + b, c + d - a + b);
            self.face(c - d - a - b, c - d - a + b, c - d + a + b, c - d + a - b);
        }
    }
    /// Axis-aligned box between two corners.
    pub fn block(&mut self, lo: Vec3, hi: Vec3) {
        let h = (hi - lo) * 0.5;
        self.slab((lo + hi) * 0.5, Vec3::X * h.x, Vec3::Y * h.y, Vec3::Z * h.z);
    }
    /// Rectangular bar from a to b, `w` across and `h` along `up`.
    pub fn bar(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3) {
        let d = b - a;
        let side = d.cross(up).normalize_or(Vec3::Z);
        let u = side.cross(d).normalize_or(Vec3::Y);
        self.slab((a + b) * 0.5, d * 0.5, side * w * 0.5, u * h * 0.5);
    }
    /// Round tube along a path. The frame is carried along, so it never twists.
    pub fn tube(&mut self, path: &[Vec3], r: f32, sides: u32) {
        let (first, n) = (self.base(), path.len());
        let (mut a, _) = frame((path[1] - path[0]).normalize());
        let mut length = 0.;
        for i in 0..n {
            let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::X);
            a = (a - d * a.dot(d)).normalize_or(frame(d).0);
            let b = d.cross(a);
            if i > 0 { length += path[i].distance(path[i - 1]); }
            for k in 0..=sides {
                let t = k as f32 / sides as f32 * TAU;
                let q = a * t.cos() + b * t.sin();
                self.vert(path[i] + q * r, q, vec2(length, t * r));
            }
        }
        self.grid(first, n as u32 - 1, sides);
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, sides: u32) { self.tube(&[a, b], r, sides); }
    /// Torus around `axis`.
    pub fn ring(&mut self, c: Vec3, axis: Vec3, radius: f32, r: f32, around: u32, sides: u32) {
        let ((x, y), first) = (frame(axis), self.base());
        for i in 0..=around {
            let a = i as f32 / around as f32 * TAU;
            let out = x * a.cos() + y * a.sin();
            for k in 0..=sides {
                let t = k as f32 / sides as f32 * TAU;
                let n = out * t.cos() + axis * t.sin();
                self.vert(c + out * radius + n * r, n, vec2(a * radius, t * r));
            }
        }
        self.grid(first, around, sides);
    }
    /// Surface of revolution. The profile is (distance along `dir`, radius). Sharp corners stay sharp.
    pub fn lathe(&mut self, o: Vec3, dir: Vec3, profile: &[Vec2], sides: u32) {
        let d = dir.normalize();
        let (a, b) = frame(d);
        let edge = |i: usize| (profile[i + 1] - profile[i]).normalize_or(Vec2::X);
        let mut run = 0.;
        for i in 0..profile.len() - 1 {
            let (first, e) = (self.base(), edge(i));
            let length = profile[i].distance(profile[i + 1]);
            for (j, v) in [profile[i], profile[i + 1]].into_iter().enumerate() {
                // Blend with the neighbouring edge only where the corner is shallow.
                let next = if j == 0 { i.checked_sub(1).map(edge) } else if i + 2 < profile.len() { Some(edge(i + 1)) } else { None };
                let s = next.filter(|f| f.dot(e) > 0.8).map_or(e, |f| (f + e).normalize());
                for k in 0..=sides {
                    let t = k as f32 / sides as f32 * TAU;
                    let c = a * t.cos() + b * t.sin();
                    self.vert(o + d * v.x + c * v.y, (c * s.x - d * s.y).normalize_or(d), vec2(run + j as f32 * length, t * v.y));
                }
            }
            run += length;
            self.grid(first, 1, sides);
        }
    }
    pub fn cylinder(&mut self, a: Vec3, b: Vec3, r: f32, sides: u32) {
        let l = a.distance(b);
        self.lathe(a, b - a, &[vec2(0., 0.), vec2(0., r), vec2(l, r), vec2(l, 0.)], sides);
    }
    pub fn sphere(&mut self, c: Vec3, r: f32, sides: u32) {
        let half = sides / 2;
        let profile: Vec<Vec2> = (0..=half).map(|i| { let a = i as f32 / half as f32 * TAU * 0.5; vec2(r - r * a.cos(), r * a.sin()) }).collect();
        self.lathe(c - Vec3::Y * r, Vec3::Y, &profile, sides);
    }
    /// Any surface `f(u, v)` over the unit square, with normals from the surface itself.
    /// `keep(u, v)` drops cells. Here `uv` is (u, v), not metres.
    pub fn sheet(&mut self, nu: u32, nv: u32, f: impl Fn(f32, f32) -> Vec3, keep: impl Fn(f32, f32) -> bool) {
        let (first, e) = (self.base(), 0.35 / nu.max(nv) as f32);
        for j in 0..=nv { for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            let du = f((u + e).min(1.), v) - f((u - e).max(0.), v);
            let dv = f(u, (v + e).min(1.)) - f(u, (v - e).max(0.));
            self.vert(f(u, v), du.cross(dv).normalize_or(Vec3::Y), vec2(u, v));
        } }
        for j in 0..nv { for i in 0..nu {
            if !keep((i as f32 + 0.5) / nu as f32, (j as f32 + 0.5) / nv as f32) { continue; }
            let q = first + j * (nu + 1) + i;
            self.quad(q, q + nu + 1, q + nu + 2, q + 1);
        } }
    }
}
