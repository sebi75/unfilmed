//! The first forty-six seconds, inside the hall. The ship has not moved for thirty years; only we do.
use crate::{Shot, curve, film::{Light, State, mount}, smooth};
use glam::{Vec3, vec3};

/// Editorial cuts, in seconds. From the last one on, the film is a single unbroken shot.
pub const CUTS: [f32; 8] = [0., 9.0, 11.125, 13.25, 16.5, 19.5, 23.25, 26.75];

fn path(t: f32, keys: &[(f32, Vec3)]) -> Vec3 {
    let a = |k: usize| curve(t, &keys.iter().map(|(t, v)| (*t, v[k])).collect::<Vec<_>>());
    vec3(a(0), a(1), a(2))
}
fn look(eye: Vec3, aim: Vec3, fov: f32, focus: f32, aperture: f32) -> Shot {
    Shot { eye, aim, fov, focus, aperture, near: 0.04, far: 400., bloom: 1.1, ..Default::default() }
}

pub fn hall(t: f32, s: &mut State) {
    let k = CUTS.iter().rposition(|&c| t >= c).unwrap_or(0); let u = t - CUTS[k];
    // Midday through a broken roof. Each shot may choose where the hard light falls.
    let mut sun = (vec3(-0.22, 0.95, 0.17), vec3(1.0, 0.90, 0.76) * 21.); let mut around = (vec3(-14., 12., 0.), 52f32);
    let (mut up, mut down, mut panes, mut haze) = (vec3(0.060, 0.070, 0.080), vec3(0.036, 0.032, 0.026), 0.85, 0.0085);
    let mut torch = [([0f32; 4], [0f32; 4]); 2]; let mut prints = 1.0; let mut film = 0.92; let mut lamps = [0f32; 4]; let stop; let mut shaft = 0.;
    // A second hard key for close work: the roof is not in its shadow map, so a hole can be wherever it is needed.
    let mut key = Light { dir: Vec3::Y, radius: 10., deep: 14., ..Default::default() };
    let hard = |dir: Vec3, col: f32, center: Vec3, radius: f32| Light { dir: dir.normalize(), col: vec3(1.0, 0.90, 0.75) * col, outside: 0., center, radius, deep: 14. };
    let beam = |from: Vec3, to: Vec3, power: f32, cone: f32| { let d = (to - from).normalize(); ([from.x, from.y, from.z, power], [d.x, d.y, d.z, cone]) };
    s.shot = match k {
        // One move: along the black tiles with a lens almost touching them, then back and up until it is a ship in a hall.
        0 => {
            let eye = path(t, &[(0., vec3(-1.52, -0.98, 2.16)), (4.3, vec3(-0.62, -0.86, 1.78)), (5.5, vec3(1.0, -0.75, 2.9)), (6.9, vec3(8.6, -1.2, 4.3)), (9.0, vec3(17.5, -2.6, 2.2))]);
            let aim = path(t, &[(0., vec3(-1.98, -1.12, 1.52)), (4.3, vec3(-1.02, -0.98, 1.16)), (5.5, vec3(-1.8, -0.55, 0.7)), (6.9, vec3(-6.0, 1.6, 0.1)), (9.0, vec3(-10., 8.3, 0.0))]);
            let d = eye.distance(aim); stop = curve(t, &[(0., 1.5), (4.4, 1.5), (7., 1.0), (9., 0.95)]);
            key = hard(vec3(0.62, 0.50, 0.60), 15. * (1. - smooth(4.6, 5.6, t)), vec3(-1.5, -0.8, 1.2), 3.2); shaft = 0.17;
            // The sun creeps along with us, a little slower.
            let drift = eye - path(0., &[(0., vec3(-1.52, -0.98, 2.16))]); s.p[13] = [-1.93 + (0.62 + 0.25 * smooth(2.5, 4.3, t)) * drift.x, -1.02 + 0.4 * drift.y, 1.5, 0.];
            if t < 5.0 { around = (vec3(-1.4, 0., 0.5), 5.0); } else if t < 6.6 { around = (vec3(-4., 0., 0.), 14.); }
            look(eye, aim, curve(t, &[(0., 34.), (4.3, 36.), (8.6, 60.)]), curve(t, &[(0., 0.80), (4.3, 0.74), (5.6, 3.6), (7.2, 13.), (9., 26.)]).min(d + 8.), curve(t, &[(0., 0.0065), (4.3, 0.0065), (7., 0.004)]))
        }
        // Engine bells nobody lit.
        1 => { key = hard(vec3(-0.30, 0.55, 0.78), 9., vec3(-37., 0.5, 0.), 6.); haze = 0.0035; stop = 1.2;
            look(vec3(-42.6 + 0.16 * u, -3.7 + 0.10 * u, 3.9 - 0.14 * u), vec3(-35.0, 0.35, 0.10), 40., 7.4, 0.012) }
        // Tyres that never touched a runway.
        2 => { key = hard(vec3(0.80, 0.42, 0.42), 9., vec3(-22.6, -4.6, 4.), 2.6); key.deep = 5.; haze = 0.004; stop = 1.3;
            look(vec3(-20.4 - 0.10 * u, -5.62, 6.6 - 0.12 * u), vec3(-23.6, -5.15, 3.75), 34., 4.1, 0.010) }
        // From the crane: small, in all that height.
        3 => { stop = 1.05; look(vec3(20.0 - 0.55 * u, 41.0 - 0.9 * u, -13.0 + 0.5 * u), vec3(-17., -2., 0.8), 44., 50., 0.0) }
        // Head on. Nothing moves.
        4 => { stop = 1.05; look(vec3(7.2, -3.6, 3.5), vec3(-4.6, 4.9, -0.5), 58., 9., 0.0) }
        // The way in, worn by other people's boots. Late light, low along the floor.
        5 => {
            sun.1 = Vec3::ZERO; key = Light { dir: vec3(-0.30, 0.105, 0.90).normalize(), col: vec3(1.0, 0.86, 0.70) * 13., outside: 0., center: vec3(3., -4., 3.6), radius: 11.5, deep: 9. }; haze = 0.0024; up = vec3(0.034, 0.040, 0.052); down = vec3(0.018, 0.016, 0.014); panes = 0.42; stop = 1.45;
            let x = curve(u, &[(0., 12.4), (3.75, 9.0)]); look(vec3(x, -5.05 + 0.12 * u, 0.95 - 0.10 * u), vec3(x - 3.2, -5.95 + 0.42 * u, 0.05), 46., 2.6 + 0.9 * u, 0.006)
        }
        // Night. Somebody's torches from below, and then not.
        6 => {
            sun.1 = Vec3::ZERO; up = vec3(0.0085, 0.0120, 0.0180); down = vec3(0.0040, 0.0043, 0.0050); panes = 0.060; haze = 0.016; stop = 1.9; prints = 1.0;
            let a = 1. - smooth(2.55, 2.62, u); let b = smooth(0.15, 0.25, u) * (1. - smooth(2.05, 2.12, u));
            let q = curve(u, &[(0., 0.), (1.2, 0.55), (2.6, 1.)]);
            torch[0] = beam(vec3(9.5, -4.5, 3.9), vec3(-12.5 + 9.3 * q, 0.5 + 0.9 * (q * 3.1).sin(), 0.9), 230. * a, 0.14);
            torch[1] = beam(vec3(8.2, -4.7, -2.4), vec3(-1.0 - 6. * (u * 0.5).min(1.), -0.6 + 1.6 * (u * 0.5).min(1.), -0.3), 150. * b, 0.12);
            look(vec3(9.8 - 0.25 * u, -1.4, 6.4 - 0.2 * u), vec3(-5.0, 0.75, 0.3), 40., 13., 0.004)
        }
        // To the glass, and stay there. Then back out to the mount as it wakes. No cut from here to the end.
        _ => {
            sun.1 = Vec3::ZERO; haze = 0.012; prints = 0.;
            // A last patch of moonlight on the cockpit. It has gone by the time we get there.
            key = Light { dir: vec3(-0.12, 0.80, 0.58).normalize(), col: vec3(0.62, 0.78, 1.0) * 1.15 * (1. - smooth(28.2, 30.2, t)), outside: 0., center: vec3(-4.5, 0.8, 0.8), radius: 4.5, deep: 14. };
            let m = mount(46.0); let pull = curve(t, &[(41.9, 0.), (44.2, 0.42), (45.95, 1.)]);
            let eye = path(t, &[(26.75, vec3(0.9, 2.15, 2.55)), (28.6, vec3(-1.75, 1.72, 1.62)), (30.4, vec3(-3.10, 1.50, 1.06)), (34.0, vec3(-3.24, 1.47, 1.00)), (41.9, vec3(-3.10, 1.50, 1.05))]);
            let aim = path(t, &[(26.75, vec3(-5.0, 1.05, 0.70)), (28.6, vec3(-4.9, 0.98, 0.60)), (30.4, vec3(-4.75, 0.80, 0.50)), (42.6, vec3(-4.75, 0.78, 0.50))]);
            let dim = 1. - smooth(27.4, 30.3, t); let wake = smooth(41.0, 45.6, t);
            // Moonlight on the film of dust, going. Then only what the ship gives itself.
            up = vec3(0.017, 0.023, 0.034) * dim + vec3(0.050, 0.056, 0.062) * 0.30 * wake; down = vec3(0.007, 0.0075, 0.0085) * dim + vec3(0.034, 0.030, 0.025) * 0.30 * wake; panes = 0.17 * dim + 0.108 * wake; film = 0.92;
            lamps = [lamp(t, 37.30), lamp(t, 41.10), lamp(t, 42.20), curve(t, &[(42.6, 0.), (46.0, 0.75)])];
            stop = curve(t, &[(26.75, 2.2), (30.4, 2.0), (37., 1.5), (41.9, 1.6), (46., 2.1)]);
            look(eye.lerp(m.eye, pull), aim.lerp(m.aim, pull), 40. + 7. * pull, curve(t, &[(26.75, 5.6), (28.6, 3.0), (30.4, 1.72), (42.6, 1.72), (45.95, 7.4)]), curve(t, &[(26.75, 0.006), (30.4, 0.009), (42.6, 0.009), (45.95, 0.007)]))
        }
    };
    s.shot.exposure = stop;
    s.a = Light { dir: sun.0.normalize(), col: sun.1, outside: 0., center: around.0, radius: around.1, deep: 0. };
    s.b = key;
    s.p[0] = [haze, 0., 1., 0.92];
    s.p[1] = [0., 1., 0., 0.];
    s.p[3] = [-1., -1., 0., 0.];
    s.p[5] = lamps;
    s.p[6] = torch[0].0; s.p[7] = torch[0].1; s.p[8] = torch[1].0; s.p[9] = torch[1].1;
    s.p[10] = [up.x, up.y, up.z, panes]; s.p[11] = [down.x, down.y, down.z, 0.];
    s.p[15] = [film, t - crate::film::STRIKE, prints, shaft];
}

/// An old filament: a flicker, a doubt, then on.
fn lamp(t: f32, on: f32) -> f32 {
    curve(t - on, &[(0., 0.), (0.04, 0.5), (0.10, 0.08), (0.21, 0.10), (0.26, 0.75), (0.32, 0.45), (0.55, 0.9), (0.9, 1.)])
}
