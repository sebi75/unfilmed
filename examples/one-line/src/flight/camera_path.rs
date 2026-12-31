use crate::Shot;
use glam::{Vec3, vec3};

#[derive(Clone, Copy)]
struct Key { t: f32, eye: Vec3, aim: Vec3, fov: f32, bank: f32, pupil: f32 }

// A time-aware Hermite spline preserves velocity across every choreography cue.
// Starting frame is an exact perspective match to the studio's screen graphic.
fn keys() -> [Key; 18] {
    let h = 1.5 / 0.67 / 2.0;
    let base = -2.36 + 0.09 * h;
    let f = 2.0 * (h * 0.5 / 2.05_f32).atan().to_degrees();
    [
        Key { t: 0.0, eye: vec3(0.,base,4.555), aim: vec3(0.,base,2.505), fov:f, bank:0., pupil:0. },
        Key { t: 1.8, eye: vec3(0.,base,4.555), aim: vec3(0.,base,2.505), fov:f, bank:0., pupil:0. },
        Key { t: 3.3, eye: vec3(0.08,-2.12,4.95), aim: vec3(0.,-2.20,2.38), fov:36., bank:-0.018, pupil:0.001 },
        Key { t: 7.7, eye: vec3(0.25,-1.97,5.12), aim: vec3(0.,-2.17,2.15), fov:38., bank:0., pupil:0.002 },
        Key { t: 10.6, eye: vec3(0.28,-1.92,5.05), aim: vec3(0.,-2.17,2.15), fov:38., bank:0., pupil:0.002 },
        Key { t: 12.4, eye: vec3(-1.55,-1.65,4.7), aim: vec3(-0.1,-2.22,1.5), fov:40., bank:-0.09, pupil:0.007 },
        Key { t: 14.2, eye: vec3(-1.4,-2.0,3.25), aim: vec3(0.,-2.22,1.0), fov:40., bank:-0.12, pupil:0.005 },
        Key { t: 15.5, eye: vec3(-0.8,-2.1,3.08), aim: vec3(0.,-2.20,0.7), fov:42., bank:-0.05, pupil:0.002 },
        Key { t: 16.8, eye: vec3(-1.0,-2.10,1.8), aim: vec3(0.,-2.18,0.1), fov:46., bank:0.045, pupil:0.002 },
        Key { t: 18.2, eye: vec3(-1.0,-1.85,1.25), aim: vec3(0.,-1.65,0.), fov:48., bank:0.06, pupil:0.0015 },
        Key { t: 19.4, eye: vec3(-0.85,-0.85,1.45), aim: vec3(0.,-0.80,0.), fov:51., bank:0.025, pupil:0.001 },
        Key { t: 20.6, eye: vec3(-0.65,0.,2.0), aim: vec3(0.,0.,0.), fov:54., bank:-0.035, pupil:0.001 },
        Key { t: 22.0, eye: vec3(-1.7,3.3,18.), aim: vec3(0.,5.7,0.), fov:50., bank:-0.04, pupil:0.005 },
        Key { t: 23.6, eye: vec3(-0.7,4.1,21.), aim: vec3(0.,5.7,0.), fov:49., bank:0.018, pupil:0.006 },
        Key { t: 25.0, eye: vec3(1.5,9.,25.), aim: vec3(1.5,3.8,0.), fov:50., bank:0.04, pupil:0.004 },
        Key { t: 27.0, eye: vec3(13.,30.,18.), aim: vec3(13.,0.,-2.), fov:50., bank:0.025, pupil:0.002 },
        Key { t: 30.0, eye: vec3(36.85,59.5,-0.19), aim: vec3(36.85,0.,-4.95), fov:49.47, bank:0., pupil:0. },
        Key { t: 31.0, eye: vec3(36.85,59.5,-0.19), aim: vec3(36.85,0.,-4.95), fov:49.47, bank:0., pupil:0. },
    ]
}

// Componentwise monotone cubic tangents prevent overshoot through the foil,
// preserve the exact surface crossing and hold the last overhead composition.
fn tangent(prev: f32, next: f32, before: f32, after: f32) -> f32 {
    if prev * next <= 0.0 { 0.0 }
    else {
        let w1 = 2.0 * after + before;
        let w2 = after + 2.0 * before;
        (w1 + w2) / (w1 / prev + w2 / next)
    }
}

fn sample(k: &[Key], i: usize, t: f32, get: impl Fn(Key) -> f32) -> f32 {
    let dt = k[i + 1].t - k[i].t;
    let a = get(k[i]);
    let b = get(k[i + 1]);
    let d = (b - a) / dt;
    let m0 = if i == 0 { 0.0 } else {
        let prev_dt = k[i].t - k[i - 1].t;
        tangent((a - get(k[i - 1])) / prev_dt, d, prev_dt, dt)
    };
    let m1 = if i + 2 == k.len() { 0.0 } else {
        let next_dt = k[i + 2].t - k[i + 1].t;
        tangent(d, (get(k[i + 2]) - b) / next_dt, dt, next_dt)
    };
    let u = ((t - k[i].t) / dt).clamp(0.0, 1.0);
    let u2 = u * u;
    let u3 = u2 * u;
    (2.*u3-3.*u2+1.)*a + (u3-2.*u2+u)*dt*m0
        + (-2.*u3+3.*u2)*b + (u3-u2)*dt*m1
}

pub(super) fn camera(t: f32) -> Shot {
    let t = t.clamp(0.,31.);
    let k = keys();
    let i = k.windows(2).position(|w| t <= w[1].t).unwrap_or(k.len()-2);
    let s = |f: fn(Key)->f32| sample(&k, i, t, f);
    let eye = vec3(s(|k|k.eye.x),s(|k|k.eye.y),s(|k|k.eye.z));
    let aim = vec3(s(|k|k.aim.x),s(|k|k.aim.y),s(|k|k.aim.z));
    // Focus shifts from the near tip to the strut, then holds the complete rig.
    let tip = vec3(-0.16,-2.18,2.40);
    let focus_target = tip.lerp(aim, super::smooth(15.5,17.2,t));
    let focus = if t < 11. { eye.distance(aim) }
        else { (focus_target-eye).dot((aim-eye).normalize()).max(0.25) };
    // Local 738 (global 1554) begins the last six frames, all shutter samples black.
    let black = t >= 30.75;
    Shot {
        eye, aim, blur:0., fov:s(|k|k.fov), bank:s(|k|k.bank), focus,
        aperture:s(|k|k.pupil)*super::smooth(11.0,12.4,t), light:vec3(-0.47,0.58,-0.68).normalize(),
        center:vec3(0.,4.,0.), radius:20., near:0.012, far:650.,
        exposure:if black {0.} else {1.},
        bloom:if black {0.} else {0.65*super::smooth(1.70,2.20,t)},
    }
}
