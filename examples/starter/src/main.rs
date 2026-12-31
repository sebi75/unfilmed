//! Starter: a gyroscope spins up in a shaft of light. 6 seconds.
//! Copy this folder to begin a film. The geometry and camera are here, the light is in gyro.wgsl.
use glam::{Affine3A, Quat, Vec3, vec2, vec3};
use unfilmed::{Scene, Shot, curve, film, math::Rng, mesh::Mesh, path, smooth};
use std::f32::consts::TAU;

// Materials. gyro.wgsl reads the same numbers.
const FLOOR: u8 = 0;
const BRASS: u8 = 1;
const STEEL: u8 = 2;
const EMBER: u8 = 3;
const DUST: u8 = 4;

const HEART: Vec3 = Vec3::new(0., 1.25, 0.);

/// Turns made by time `t`. Adding up speed, never multiplying time by a changing speed, keeps motion smooth.
fn turns(t: f32, top_speed: f32) -> f32 { top_speed * t * t / (t + 2.5) }

struct Gyro;
impl Scene for Gyro {
    fn frames(&self) -> u32 { 144 }
    fn shader(&self) -> String { include_str!("gyro.wgsl").into() }

    fn build(&self, m: &mut Mesh) {
        m.paint(FLOOR, [0.05, 0.05, 0.055]).sheet(2, 2, |u, v| vec3(u - 0.5, 0., 0.5 - v) * 60., |_, _| true);
        // The stand: a turned foot, a column and a fork.
        m.paint(STEEL, [0.20, 0.21, 0.23]);
        m.lathe(Vec3::ZERO, Vec3::Y, &[vec2(0., 0.), vec2(0., 0.42), vec2(0.03, 0.44), vec2(0.06, 0.42), vec2(0.08, 0.20), vec2(0.14, 0.07), vec2(0.24, 0.045), vec2(0.27, 0.045)], 96);
        let fork: Vec<Vec3> = (0..=48).map(|i| { let a = TAU * (0.5 + 0.5 * i as f32 / 48.); HEART + vec3(a.cos(), a.sin(), 0.) * 0.98 }).collect();
        m.tube(&fork, 0.028, 20);
        for x in [-1., 1.] { m.cylinder(HEART + vec3(x * 1.03, 0., 0.), HEART + vec3(x * 0.86, 0., 0.), 0.045, 40); }
    }

    fn animate(&self, m: &mut Mesh, t: f32) {
        let turn = |axis: Vec3, a: f32| Quat::from_axis_angle(axis, a * TAU);
        let outer = turn(Vec3::X, 0.06 + turns(t, 0.32));
        let inner = outer * turn(Vec3::Y, 0.10 + turns(t, 0.55));
        let rotor = inner * turn(Vec3::Z, 0.18) * turn(Vec3::Y, turns(t, 4.2));
        let at = |q: Quat| Affine3A::from_rotation_translation(q, HEART);

        // Two rings, each hung inside the last on a pair of pins.
        for (r, q, pin, holder) in [(0.84, outer, Vec3::Y, 0.10), (0.66, inner, Vec3::X, 0.08)] {
            let first = m.base();
            m.paint(BRASS, [0.83, 0.58, 0.25]);
            m.lathe(-Vec3::Z * 0.03, Vec3::Z, &[vec2(0., r - 0.045), vec2(0., r + 0.02), vec2(0.008, r + 0.028), vec2(0.052, r + 0.028), vec2(0.06, r + 0.02), vec2(0.06, r - 0.045), vec2(0., r - 0.045)], 160);
            m.paint(STEEL, [0.45, 0.46, 0.48]);
            for s in [-1., 1.] { m.cylinder(pin * s * (r - holder), pin * s * (r + 0.05), 0.022, 24); }
            m.place(first, at(q));
        }
        // The rotor: a heavy rim, five spokes, and an ember that wakes with the speed.
        let first = m.base();
        m.paint(BRASS, [0.90, 0.64, 0.28]);
        m.lathe(-Vec3::Y * 0.055, Vec3::Y, &[vec2(0., 0.38), vec2(0., 0.48), vec2(0.012, 0.50), vec2(0.045, 0.50), vec2(0.050, 0.488), vec2(0.060, 0.488), vec2(0.065, 0.50), vec2(0.098, 0.50), vec2(0.11, 0.48), vec2(0.11, 0.38), vec2(0., 0.38)], 160);
        m.paint(STEEL, [0.5, 0.5, 0.52]);
        for i in 0..5 {
            let d = Quat::from_rotation_y(i as f32 / 5. * TAU) * Vec3::X;
            m.bar(d * 0.09, d * 0.39, 0.05, 0.035, Vec3::Y);
        }
        m.rod(-Vec3::Y * 0.56, Vec3::Y * 0.56, 0.02, 24);
        m.paint(EMBER, [1.; 3]).sphere(Vec3::ZERO, 0.115, 48);
        m.place(first, at(rotor));

        // Dust. One small face per speck, so the light has something to hit.
        m.paint(DUST, [1.; 3]);
        let mut rng = Rng(7);
        for _ in 0..500 {
            let drift = rng.cube() * vec3(0.05, 0.03, 0.05);
            let p = rng.cube() * vec3(2.2, 1.6, 2.2) + vec3(0., 1.7, 0.) + drift * t;
            let (r, a) = (rng.range(0.0012, 0.0035), rng.angle() + t);
            let (x, y) = (vec3(a.cos(), a.sin(), 0.) * r, vec3(-a.sin(), a.cos(), 0.4) * r);
            m.face(p - x, p - y, p + x, p + y);
        }
    }

    fn camera(&self, t: f32) -> Shot {
        // Begin close enough to see tool marks, then learn what it is.
        let eye = path(t, &[(0., vec3(0.62, 1.34, 1.02)), (1.6, vec3(0.80, 1.42, 1.20)), (4.2, vec3(1.75, 1.35, 3.05)), (6., vec3(1.15, 0.95, 3.75))]);
        let aim = path(t, &[(0., vec3(0.30, 1.27, 0.30)), (1.6, vec3(0.16, 1.26, 0.20)), (4.2, vec3(0., 1.12, 0.)), (6., vec3(0., 1.10, 0.))]);
        Shot {
            eye, aim, fov: 36., focus: eye.distance(aim) - curve(t, &[(0., 0.02), (4., 0.35)]),
            aperture: curve(t, &[(0., 0.012), (3., 0.02), (6., 0.014)]),
            light: vec3(-0.55, 0.80, -0.22).normalize(), center: HEART, radius: 2.0,
            near: 0.05, far: 60., bloom: 1.1, ..Default::default()
        }
    }

    fn params(&self, t: f32) -> [[f32; 4]; 8] {
        let mut p = [[0.; 4]; 8];
        p[0] = [HEART.x, HEART.y, HEART.z, smooth(0.6, 4.4, t)]; // The ember, and how awake it is.
        p
    }
}

fn main() { film("starter", &[("gyro", &Gyro)]); }
