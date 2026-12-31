//! Triangle container and the handful of shapes everything here is assembled from.
use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3, vec2, vec3};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Vertex { pub p: [f32; 3], n: [i8; 4], pub tint: [u8; 4], pub uv: [f32; 2], pub part: u32 }

/// Surface kinds. The numbers are read by surface.wgsl.
pub mod mat {
    pub const STEEL: u8 = 0; pub const FLOOR: u8 = 1; pub const HULL: u8 = 2; pub const PANE: u8 = 3;
    pub const METAL: u8 = 4; pub const RUBBER: u8 = 5; pub const LAMP: u8 = 6; pub const CABLE: u8 = 7;
    pub const CLOTH: u8 = 8; pub const CABIN: u8 = 9; pub const DOOR: u8 = 10; pub const GROUND: u8 = 11;
    pub const FLAKE: u8 = 12; pub const GLASS: u8 = 13; pub const FRAME: u8 = 14; pub const WALL: u8 = 15;
}

#[derive(Clone)]
pub struct Mesh { pub verts: Vec<Vertex>, pub idx: Vec<u32>, pub part: u32, pub flag: u32, pub mat: u8, pub tint: Vec3 }
impl Default for Mesh {
    fn default() -> Self { Self { verts: vec![], idx: vec![], part: 0, flag: 0, mat: 0, tint: Vec3::splat(0.5) } }
}

pub fn frame(d: Vec3) -> (Vec3, Vec3) {
    let r = if d.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
    let a = d.cross(r).normalize(); (a, a.cross(d).normalize())
}

impl Mesh {
    pub fn clear(&mut self) { self.verts.clear(); self.idx.clear(); }
    pub fn set(&mut self, part: u32, mat: u8, tint: [f32; 3]) -> &mut Self {
        self.part = part; self.mat = mat; self.tint = Vec3::from(tint); self
    }
    pub fn vert(&mut self, p: Vec3, n: Vec3, uv: Vec2) -> u32 {
        let b = |v: f32| (v.clamp(-1., 1.) * 127.) as i8; let c = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        self.verts.push(Vertex { p: p.into(), n: [b(n.x), b(n.y), b(n.z), 0],
            tint: [c(self.tint.x), c(self.tint.y), c(self.tint.z), self.mat], uv: uv.into(), part: self.part | self.flag });
        self.verts.len() as u32 - 1
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) { self.idx.extend([a, b, c]); }
    /// Flat quad, corners in order. UVs are metres along its first two edges.
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let n = (b - a).cross(d - a).normalize_or_zero(); let (w, h) = ((b - a).length(), (d - a).length());
        let i = [self.vert(a, n, vec2(0., 0.)), self.vert(b, n, vec2(w, 0.)), self.vert(c, n, vec2(w, h)), self.vert(d, n, vec2(0., h))];
        self.idx.extend([i[0], i[1], i[2], i[0], i[2], i[3]]);
    }
    /// Box from a centre and three half-extent vectors.
    pub fn slab(&mut self, c: Vec3, x: Vec3, y: Vec3, z: Vec3) {
        for (a, b, d) in [(x, y, z), (y, z, x), (z, x, y)] {
            self.quad(c + d - a - b, c + d + a - b, c + d + a + b, c + d - a + b);
            self.quad(c - d - a - b, c - d - a + b, c - d + a + b, c - d + a - b);
        }
    }
    pub fn block(&mut self, lo: Vec3, hi: Vec3) {
        let h = (hi - lo) * 0.5; self.slab((lo + hi) * 0.5, Vec3::X * h.x, Vec3::Y * h.y, Vec3::Z * h.z);
    }
    /// Rectangular bar from a to b, `w` across and `h` along `up`.
    pub fn bar(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3) {
        let d = b - a; let side = d.cross(up).normalize_or(Vec3::Z); let u = side.cross(d).normalize_or(Vec3::Y);
        self.slab((a + b) * 0.5, d * 0.5, side * w * 0.5, u * h * 0.5);
    }
    pub fn ibeam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3) {
        let t = (w * 0.10).max(0.012); let d = (b - a).normalize(); let side = d.cross(up).normalize_or(Vec3::Z); let u = side.cross(d);
        let o = u * (h - t) * 0.5;
        self.bar(a + o, b + o, w, t, u); self.bar(a - o, b - o, w, t, u); self.bar(a, b, t, h - 2. * t, u);
    }
    pub fn tube(&mut self, path: &[Vec3], r: f32, sides: usize) {
        let mut length = 0.; let base = self.verts.len() as u32; let n = path.len();
        let (mut a, _) = frame((path[1] - path[0]).normalize());
        for i in 0..n {
            let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::X);
            a = (a - d * a.dot(d)).normalize_or(frame(d).0); let b = d.cross(a);
            if i > 0 { length += path[i].distance(path[i - 1]); }
            for k in 0..=sides {
                let t = k as f32 / sides as f32 * std::f32::consts::TAU; let q = a * t.cos() + b * t.sin();
                self.vert(path[i] + q * r, q, vec2(length, t * r));
            }
        }
        let w = sides as u32 + 1;
        for i in 0..n as u32 - 1 { for k in 0..sides as u32 {
            let q = base + i * w + k; self.idx.extend([q, q + w, q + 1, q + 1, q + w, q + w + 1]);
        } }
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize) { self.tube(&[a, b], r, sides); }
    /// Surface of revolution. Profile is (distance along dir, radius); normals follow the profile.
    pub fn lathe(&mut self, o: Vec3, dir: Vec3, profile: &[Vec2], sides: usize) {
        let d = dir.normalize(); let (a, b) = frame(d); let base = self.verts.len() as u32; let n = profile.len();
        let mut run = 0.;
        // Each segment has its own ring pair so hard corners stay hard.
        for i in 0..n - 1 {
            let (p, q) = (profile[i], profile[i + 1]); let e = (q - p).normalize_or(Vec2::X);
            for (j, v) in [p, q].into_iter().enumerate() { for k in 0..=sides {
                let t = k as f32 / sides as f32 * std::f32::consts::TAU; let c = a * t.cos() + b * t.sin();
                let smooth = |x: Option<&[Vec2]>| x.map(|w| (w[1] - w[0]).normalize_or(e)).filter(|f| f.dot(e) > 0.8);
                let f = if j == 0 { smooth(if i > 0 { profile.get(i - 1..=i) } else { None }) } else { smooth(profile.get(i + 1..=i + 2)) };
                let e = f.map_or(e, |f| (f + e).normalize());
                self.vert(o + d * v.x + c * v.y, (c * e.x - d * e.y).normalize_or(d), vec2(run + if j == 1 { p.distance(q) } else { 0. }, t * v.y.max(0.02)));
            } }
            run += p.distance(q);
        }
        let w = sides as u32 + 1;
        for i in 0..n as u32 - 1 { for k in 0..sides as u32 {
            let q = base + i * 2 * w + k; self.idx.extend([q, q + w, q + 1, q + 1, q + w, q + w + 1]);
        } }
    }
    pub fn cylinder(&mut self, a: Vec3, b: Vec3, r: f32, sides: usize) {
        let l = a.distance(b); self.lathe(a, b - a, &[vec2(0., 0.), vec2(0., r), vec2(l, r), vec2(l, 0.)], sides);
    }
    pub fn bolt(&mut self, p: Vec3, n: Vec3, r: f32) {
        self.lathe(p, n, &[vec2(0., r * 1.7), vec2(r * 0.25, r * 1.7), vec2(r * 0.25, r), vec2(r * 0.9, r), vec2(r * 1.05, r * 0.8), vec2(r * 1.05, 0.)], 6);
    }
    /// Parametric sheet with normals from the surface itself. keep(u,v) drops cells.
    pub fn sheet(&mut self, nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3, uv: impl Fn(f32, f32) -> Vec2, keep: impl Fn(f32, f32) -> bool, flip: bool) {
        let base = self.verts.len() as u32; let e = 0.35 / nu.max(nv) as f32;
        for j in 0..=nv { for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32); let p = f(u, v);
            let du = f((u + e).min(1.), v) - f((u - e).max(0.), v); let dv = f(u, (v + e).min(1.)) - f(u, (v - e).max(0.));
            let mut n = du.cross(dv).normalize_or(Vec3::Y); if flip { n = -n; }
            self.vert(p, n, uv(u, v));
        } }
        let w = nu as u32 + 1;
        for j in 0..nv { for i in 0..nu {
            if !keep((i as f32 + 0.5) / nu as f32, (j as f32 + 0.5) / nv as f32) { continue; }
            let q = base + j as u32 * w + i as u32; self.idx.extend([q, q + 1, q + w, q + 1, q + w + 1, q + w]);
        } }
    }
    /// Square lattice girder with four chords.
    pub fn girder(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, up: Vec3, bays: usize, t: f32) {
        let d = (b - a).normalize(); let side = d.cross(up).normalize_or(Vec3::Z) * w * 0.5; let u = side.normalize().cross(d) * h * 0.5;
        let c = [side + u, -side + u, -side - u, side - u];
        for q in c { self.bar(a + q, b + q, t, t, u); }
        for i in 0..bays {
            let (p, q) = (a.lerp(b, i as f32 / bays as f32), a.lerp(b, (i + 1) as f32 / bays as f32));
            for k in 0..4 {
                let (m, n) = (c[k], c[(k + 1) % 4]); let (s, e) = if (i + k) % 2 == 0 { (m, n) } else { (n, m) };
                self.bar(p + s, q + e, t * 0.6, t * 0.6, m + n); self.bar(p + m, p + n, t * 0.55, t * 0.55, d);
            }
        }
    }
    /// Handrail: posts, two rails and a toe board along a straight edge.
    pub fn rail(&mut self, a: Vec3, b: Vec3, up: Vec3) {
        let n = (a.distance(b) / 1.5).ceil().max(1.) as usize;
        for i in 0..=n { let p = a.lerp(b, i as f32 / n as f32); self.rod(p, p + up * 1.1, 0.021, 6); }
        for h in [0.55, 1.1] { self.rod(a + up * h, b + up * h, 0.021, 6); }
        self.bar(a + up * 0.08, b + up * 0.08, 0.012, 0.15, up);
    }
}

/// Small repeatable random stream.
pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); let x = self.0 ^ self.0 >> 15; (x.wrapping_mul(0x2c1b3c6d) >> 8) as f32 / 16777216. }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
pub fn hang(a: Vec3, b: Vec3, sag: f32, n: usize) -> Vec<Vec3> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; a.lerp(b, t) - vec3(0., 4. * sag * t * (1. - t), 0.) }).collect()
}
impl Vertex {
    /// Flip the stored normal if it points away from `out`.
    pub fn outward(&mut self, out: Vec3) {
        let n = vec3(self.n[0] as f32, self.n[1] as f32, self.n[2] as f32);
        if n.dot(out) < 0. { for k in 0..3 { self.n[k] = -self.n[k]; } }
    }
}
