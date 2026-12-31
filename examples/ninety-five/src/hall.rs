//! The assembly hall. World frame: the ship frame as it stands here, before anything moves.
use crate::mesh::{Mesh, Rng, hang, mat::*};
use crate::ship::FLOOR;
use glam::{Vec3, vec3};

pub const DOOR: f32 = -82.0;
pub const BACK: f32 = 36.0;
pub const SIDE: f32 = 34.0;
pub const ROOF: f32 = 74.0;
pub const LEAF: f32 = 23.0;
/// Where the platforms are hinged. Further out alongside the wings.
pub fn hinge(x: f32) -> f32 { if x < -16. { 13.6 } else { 10.4 } }
/// Deck wings: (station along x, height). Two per entry, one each side. Parts DECKS + 2 i + side.
pub const WINGS: [(f32, f32); 12] = [
    (-1.5, 0.35), (-7.8, 0.35), (-14.1, 0.35), (-1.5, 4.2), (-7.8, 4.2), (-14.1, 4.2),
    (-20.4, 4.2), (-26.7, 4.2), (-1.5, -3.3), (-7.8, -3.3), (-26.7, 8.6), (-33.0, 8.6),
];
pub const DECKS: u32 = 8;
pub const LINES: u32 = 34;
pub const LINE_TOPS: [Vec3; 6] = [vec3(-10.4, 17.5, 3.2), vec3(-13., 18., -3.4), vec3(-17.5, 17.5, 2.6), vec3(-21., 18., -2.6), vec3(-7.6, 16.5, -3.8), vec3(-24.5, 18., 3.4)];
const PAINT: [[f32; 3]; 4] = [[0.30, 0.33, 0.30], [0.42, 0.33, 0.13], [0.23, 0.27, 0.31], [0.34, 0.31, 0.27]];

pub fn build(m: &mut Mesh) {
    let mut r = Rng(41);
    floor(m, &mut r);
    // Side walls: lattice columns, girts, cladding with tall window strips between.
    let bays = 14; let pitch = (BACK - DOOR) / bays as f32;
    for side in [-1f32, 1.] {
        let z = SIDE * side; let inn = -side;
        for i in 0..=bays {
            let x = DOOR + pitch * i as f32;
            m.set(1, STEEL, PAINT[2]);
            m.girder(vec3(x, FLOOR, z + inn * 1.3), vec3(x, ROOF - 3., z + inn * 1.3), 1.0, 1.8, Vec3::Z, 28, 0.17);
            m.block(vec3(x - 0.8, FLOOR, z + inn * 1.3 - 1.1), vec3(x + 0.8, FLOOR + 0.5, z + inn * 1.3 + 1.1));
        }
        for j in 0..19 { let y = FLOOR + 3.2 + 4.2 * j as f32; m.ibeam(vec3(DOOR, y, z + inn * 0.25), vec3(BACK, y, z + inn * 0.25), 0.22, 0.34, Vec3::Y); }
        for i in 0..bays {
            let (x0, x1) = (DOOR + pitch * i as f32, DOOR + pitch * (i + 1) as f32); let (a, b) = (x0 + 2.0, x1 - 2.0);
            m.set(1, WALL, [0.27, 0.27, 0.255]);
            for (p, q, lo, hi) in [(x0, a, FLOOR, ROOF), (b, x1, FLOOR, ROOF), (a, b, FLOOR, 5.), (a, b, 63., ROOF), (a, b, 33., 36.)] { m.quad(vec3(p, lo, z), vec3(q, lo, z), vec3(q, hi, z), vec3(p, hi, z)); }
            // Glazing, one pane at a time. A good number are gone.
            for (lo, hi) in [(5f32, 33f32), (36., 63.)] {
                let (nx, ny) = (4, ((hi - lo) / 1.55) as usize);
                for iy in 0..ny { for ix in 0..nx {
                    let (w, h) = ((b - a) / nx as f32, (hi - lo) / ny as f32); let (px, py) = (a + w * ix as f32, lo + h * iy as f32);
                    let gone = r.f() < 0.13; if gone { continue; }
                    let t = r.r(0.35, 1.0); m.set(1, PANE, [t, t * r.r(0.95, 1.02), t * r.r(0.86, 1.0)]);
                    m.quad(vec3(px, py, z), vec3(px + w, py, z), vec3(px + w, py + h, z), vec3(px, py + h, z));
                } }
                m.set(1, STEEL, [0.17, 0.18, 0.18]);
                for ix in 0..=nx { let x = a + (b - a) * ix as f32 / nx as f32; m.block(vec3(x - 0.035, lo, z - 0.06), vec3(x + 0.035, hi, z + 0.06)); }
                for iy in 0..=ny { let y = lo + (hi - lo) * iy as f32 / ny as f32; m.block(vec3(a, y - 0.03, z - 0.05), vec3(b, y + 0.03, z + 0.05)); }
            }
        }
        // Pipes, cable trays, a wall ladder with hoops, drooping conduit.
        m.set(1, STEEL, PAINT[1]);
        for (y, rad) in [(2.2f32, 0.16f32), (2.75, 0.11), (3.1, 0.07)] { m.rod(vec3(DOOR + 2., y, z + inn * 2.45), vec3(BACK, y, z + inn * 2.45), rad, 12); }
        m.set(1, CABLE, [0.05, 0.05, 0.05]);
        for i in 0..bays { let x = DOOR + pitch * i as f32; for k in 0..3 { let y = 9. + 0.35 * k as f32; let path = hang(vec3(x, y, z + inn * 2.4), vec3(x + pitch, y, z + inn * 2.4), r.r(0.3, 1.6), 12); m.tube(&path, 0.035, 6); } }
        // Crane runway.
        m.set(1, STEEL, PAINT[1]); m.ibeam(vec3(DOOR + 1., 42., z + inn * 4.), vec3(BACK, 42., z + inn * 4.), 0.7, 1.7, Vec3::Y);
        m.set(1, STEEL, PAINT[2]); m.rail(vec3(DOOR + 1., 42.9, z + inn * 3.0), vec3(BACK, 42.9, z + inn * 3.0), Vec3::Y);
        for i in 0..=bays { let x = DOOR + pitch * i as f32; m.bar(vec3(x, 38.5, z + inn * 2.1), vec3(x, 41.1, z + inn * 4.), 0.35, 0.35, Vec3::X); }
    }
    roof(m, &mut r);
    crane(m, -33., 44., 1.); crane(m, 9., 44., -0.35);
    ends(m);
    scaffold(m, &mut r);
    clutter(m, &mut r);
}

fn floor(m: &mut Mesh, _r: &mut Rng) {
    m.set(1, FLOOR_, [0.30, 0.29, 0.27]);
    let (nx, nz) = (24, 14);
    for i in 0..nx { for j in 0..nz {
        let x = DOOR + (BACK - DOOR) * i as f32 / nx as f32; let z = -SIDE + 2. * SIDE * j as f32 / nz as f32; let (dx, dz) = ((BACK - DOOR) / nx as f32, 2. * SIDE / nz as f32);
        m.quad(vec3(x, FLOOR, z), vec3(x, FLOOR, z + dz), vec3(x + dx, FLOOR, z + dz), vec3(x + dx, FLOOR, z));
    } }
    // Rails the ship leaves on.
    m.set(1, CABLE, [0.075, 0.060, 0.050]);
    for z in [-3.6f32, 3.6, -5.0, 5.0] { m.ibeam(vec3(-560., FLOOR + 0.05, z), vec3(20., FLOOR + 0.05, z), 0.10, 0.12, Vec3::Y); }
}
use crate::mesh::mat::FLOOR as FLOOR_;

fn roof(m: &mut Mesh, r: &mut Rng) {
    let n = 14; let pitch = (BACK - DOOR) / n as f32;
    for i in 0..=n {
        let x = DOOR + pitch * i as f32; m.set(1, STEEL, PAINT[2]);
        m.girder(vec3(x, ROOF - 2.0, -SIDE), vec3(x, ROOF - 2.0, SIDE), 1.1, 3.6, Vec3::Y, 24, 0.16);
    }
    for k in 0..17 { let z = -SIDE + 2. * SIDE * k as f32 / 16.; m.ibeam(vec3(DOOR, ROOF + 0.1, z), vec3(BACK, ROOF + 0.1, z), 0.16, 0.24, Vec3::Y); }
    // Sheeting with glazed bands. The bands over the ship have lost most of their glass.
    let (cx, cz) = (2.1f32, 1.42f32); let (nx, nz) = (((BACK - DOOR) / cx) as i32, (2. * SIDE / cz) as i32);
    for ix in 0..nx { for iz in 0..nz {
        let (x, z) = (DOOR + cx * ix as f32, -SIDE + cz * iz as f32); let band = ((z.abs() - 12.6).abs() < 3.4) || z.abs() < 1.9;
        let far = ((x + 12.) / 30.).powi(2); let hole = band && r.f() < 0.10 + 0.42 * (-far * 1.4f32).exp();
        let torn = !band && r.f() < 0.012;
        if hole || torn { continue; }
        if band { let t = r.r(0.25, 0.9); m.set(1, PANE, [t, t, t * 0.94]); } else { m.set(1, WALL, [0.16, 0.16, 0.155]); }
        m.quad(vec3(x, ROOF + 0.3, z), vec3(x, ROOF + 0.3, z + cz), vec3(x + cx, ROOF + 0.3, z + cz), vec3(x + cx, ROOF + 0.3, z));
    } }
    m.set(1, STEEL, [0.15, 0.15, 0.15]);
    for iz in 0..=nz { let z = -SIDE + cz * iz as f32; if (z.abs() - 12.6).abs() < 4.0 || z.abs() < 2.4 { m.block(vec3(DOOR, ROOF + 0.24, z - 0.04), vec3(BACK, ROOF + 0.33, z + 0.04)); } }
    for ix in 0..=nx { let x = DOOR + cx * ix as f32; for c in [-12.6f32, 0., 12.6] { let w = if c == 0. { 1.9 } else { 3.4 }; m.block(vec3(x - 0.035, ROOF + 0.24, c - w), vec3(x + 0.035, ROOF + 0.33, c + w)); } }
    // Dead lamps on long stems.
    for i in 0..7 { for z in [-21f32, -7.5, 7.5, 21.] {
        let p = vec3(DOOR + 12. + 16. * i as f32, 52. + r.r(-0.4, 0.4), z);
        m.set(1, CABLE, [0.04, 0.04, 0.04]); m.rod(p, vec3(p.x, ROOF - 4., z), 0.02, 5);
        m.set(1, METAL, [0.22, 0.24, 0.22]); m.lathe(p, -Vec3::Y, &[glam::vec2(-0.2, 0.1), glam::vec2(0., 0.14), glam::vec2(0.35, 0.55), glam::vec2(0.42, 0.56), glam::vec2(0.40, 0.52), glam::vec2(0.05, 0.12)], 24);
    } }
    // The line over the ship. uv.x 22.. says which.
    for i in 0..7 {
        let p = vec3(-70. + 16. * i as f32, 25.2, 0.); m.set(1, CABLE, [0.04, 0.04, 0.04]); m.rod(p, vec3(p.x, ROOF - 4., 0.), 0.022, 6);
        m.set(1, METAL, [0.20, 0.22, 0.20]); m.lathe(p, -Vec3::Y, &[glam::vec2(-0.45, 0.10), glam::vec2(-0.1, 0.16), glam::vec2(0.0, 0.22), glam::vec2(0.45, 0.62), glam::vec2(0.52, 0.63), glam::vec2(0.50, 0.58), glam::vec2(0.10, 0.2)], 28);
        m.set(1, LAMP, [0.90, 1.0, 0.96]); let b = m.verts.len(); m.lathe(p - Vec3::Y * 0.1, -Vec3::Y, &[glam::vec2(0.0, 0.0), glam::vec2(0.02, 0.10), glam::vec2(0.18, 0.15), glam::vec2(0.32, 0.10), glam::vec2(0.36, 0.0)], 20);
        for v in &mut m.verts[b..] { v.uv = [22. + i as f32, 0.]; }
    }
    // Wires that came loose from above.
    m.set(1, CABLE, [0.045, 0.045, 0.045]);
    for _ in 0..34 { let (x, z) = (r.r(DOOR + 8., BACK - 4.), r.r(-24., 24.)); if z.abs() < 5. && x > -40. { continue; }
        let l = r.r(4., 34.); let s = r.r(-1.2, 1.2); let path: Vec<Vec3> = (0..=8).map(|i| { let t = i as f32 / 8.; vec3(x + s * t * t, ROOF - 4. - l * t, z + s * 0.6 * (t * 3.).sin()) }).collect(); m.tube(&path, 0.028, 5); }
}

fn crane(m: &mut Mesh, x: f32, y: f32, hook: f32) {
    m.set(1, STEEL, PAINT[1]); let w = SIDE - 4.;
    for d in [-1.6f32, 1.6] { m.girder(vec3(x + d, y + 1.2, -w), vec3(x + d, y + 1.2, w), 0.9, 2.2, Vec3::Y, 26, 0.16); }
    m.block(vec3(x - 2.4, y - 0.4, -w - 0.7), vec3(x + 2.4, y + 0.5, -w + 0.7)); m.block(vec3(x - 2.4, y - 0.4, w - 0.7), vec3(x + 2.4, y + 0.5, w + 0.7));
    m.set(1, STEEL, PAINT[0]); let z = 14. * hook; m.block(vec3(x - 1.5, y + 2.4, z - 1.6), vec3(x + 1.5, y + 3.9, z + 1.6));
    m.set(1, CABLE, [0.05, 0.05, 0.05]); for (a, b) in [(-0.3f32, -0.2f32), (0.3, -0.2), (-0.3, 0.2), (0.3, 0.2)] { m.rod(vec3(x + a, y + 2.4, z + b), vec3(x + a * 0.6, 22., z + b * 0.6), 0.025, 5); }
    m.set(1, STEEL, PAINT[1]); m.block(vec3(x - 0.45, 20.6, z - 0.32), vec3(x + 0.45, 22., z + 0.32));
    m.set(1, METAL, [0.2, 0.18, 0.16]); let hk: Vec<Vec3> = (0..=14).map(|i| { let a = -1.57 + i as f32 / 14. * 4.4; vec3(x + 0.42 * a.cos(), 19.6 + 0.42 * a.sin(), z) }).collect(); m.tube(&hk, 0.10, 10); m.rod(vec3(x, 20.6, z), vec3(x, 20.0, z), 0.09, 10);
}

fn ends(m: &mut Mesh) {
    // Back wall, plain. We only ever have it behind us.
    m.set(1, WALL, [0.25, 0.25, 0.24]); m.quad(vec3(BACK, FLOOR, SIDE), vec3(BACK, FLOOR, -SIDE), vec3(BACK, ROOF, -SIDE), vec3(BACK, ROOF, SIDE));
    // Door wall beside and above the opening.
    let open = LEAF * 1.0; let head = 66.0;
    for s in [-1f32, 1.] { m.quad(vec3(DOOR, FLOOR, open * s), vec3(DOOR, FLOOR, SIDE * s), vec3(DOOR, ROOF, SIDE * s), vec3(DOOR, ROOF, open * s)); }
    m.quad(vec3(DOOR, head, -open), vec3(DOOR, head, open), vec3(DOOR, ROOF, open), vec3(DOOR, ROOF, -open));
    m.set(1, STEEL, PAINT[2]);
    for z in [-open - 0.4, open + 0.4] { m.girder(vec3(DOOR + 1.0, FLOOR, z), vec3(DOOR + 1.0, ROOF - 3., z), 1.2, 1.2, Vec3::X, 40, 0.18); }
    m.girder(vec3(DOOR + 1.0, head + 1., -SIDE), vec3(DOOR + 1.0, head + 1., SIDE), 1.6, 2.2, Vec3::Y, 26, 0.2);
    // The two leaves: parts 3 and 4. Cladding outside, a deep braced frame inside.
    for (k, s) in [(3u32, -1f32), (4, 1.)] {
        let (a, b) = (0.03 * s, (LEAF + 0.8) * s); let x = DOOR - 0.7;
        m.set(k, DOOR_, [0.25, 0.27, 0.27]); m.block(vec3(x - 0.12, FLOOR + 0.15, a.min(b)), vec3(x, head + 1.2, a.max(b)));
        m.set(k, STEEL, PAINT[0]);
        for i in 0..=6 { let z = a + (b - a) * i as f32 / 6.; m.ibeam(vec3(x + 0.38, FLOOR + 0.15, z), vec3(x + 0.38, head + 1.2, z), 0.32, 0.7, Vec3::X); }
        for j in 0..=18 { let y = FLOOR + 0.4 + 4.0 * j as f32; m.ibeam(vec3(x + 0.32, y, a), vec3(x + 0.32, y, b), 0.25, 0.5, Vec3::X); }
        for j in 0..9 { for i in 0..3 { let (z0, z1) = (a + (b - a) * i as f32 / 3., a + (b - a) * (i + 1) as f32 / 3.); let y = FLOOR + 0.4 + 8.0 * j as f32; let (p, q) = if (i + j) % 2 == 0 { (z0, z1) } else { (z1, z0) }; m.bar(vec3(x + 0.62, y, p), vec3(x + 0.62, y + 8., q), 0.12, 0.2, Vec3::X); } }
        // Wheels, a lock housing at the meeting edge.
        m.set(k, METAL, [0.25, 0.23, 0.2]); for i in 0..5 { let z = a + (b - a) * (0.1 + 0.2 * i as f32); m.cylinder(vec3(x + 0.15, FLOOR + 0.32, z), vec3(x + 0.5, FLOOR + 0.32, z), 0.30, 24); }
        m.set(k, STEEL, PAINT[1]); for y in [2f32, 16., 30., 44., 58.] { m.block(vec3(x + 0.7, y - 0.7, (a + 0.1 * s).min(a + 1.3 * s)), vec3(x + 1.25, y + 0.7, (a + 0.1 * s).max(a + 1.3 * s))); }
    }
}
use crate::mesh::mat::DOOR as DOOR_;

/// Work platforms round the ship. The fixed towers belong to the hall; the wings are parts that fold.
fn scaffold(m: &mut Mesh, r: &mut Rng) {
    for side in [-1f32, 1.] {
        for i in 0..8 {
            let x = 1.8 - 6.3 * i as f32; let base = hinge(x - 3.); 
            for z in [base + 0.3, base + 5.4] {
                m.set(1, STEEL, PAINT[0]); m.girder(vec3(x, FLOOR, z * side), vec3(x, 19., z * side), 0.42, 0.42, Vec3::Z, 24, 0.07);
            }
            for y in [-3.3f32, 0.35, 4.2, 8.6, 13.0, 17.4] {
                m.set(1, STEEL, PAINT[0]); m.ibeam(vec3(x, y - 0.2, (base + 0.3) * side), vec3(x, y - 0.2, (base + 5.4) * side), 0.16, 0.26, Vec3::Y);
                if i < 7 {
                    let (za, zb) = ((base + 0.3) * side, (base + 5.4) * side); let x1 = x - 6.3;
                    for z in [za, zb] { m.ibeam(vec3(x, y - 0.2, z), vec3(x1, y - 0.2, z), 0.14, 0.24, Vec3::Y); }
                    m.set(1, STEEL, [0.20, 0.20, 0.185]); m.flag = 256; m.block(vec3(x1, y - 0.05, za.min(zb)), vec3(x, y, za.max(zb))); m.flag = 0;
                    m.set(1, STEEL, PAINT[1]); m.rail(vec3(x, y, zb), vec3(x1, y, zb), Vec3::Y);
                    if (i + (y as i32)) % 3 == 0 { m.bar(vec3(x, y - 3.4, zb), vec3(x1, y - 0.3, zb), 0.06, 0.06, Vec3::Z); }
                }
            }
        }
        // Ladders between levels.
        for (x, y0, y1) in [(-3.4f32, -6f32, 0.35f32), (-16., -6., 0.35), (-9.6, 0.35, 8.6), (-22.4, 4.2, 13.), (-28.4, -6., 8.6)] {
            m.set(1, STEEL, PAINT[1]); let z = (hinge(x) + 5.1) * side;
            for d in [-0.24f32, 0.24] { m.rod(vec3(x + d, y0, z), vec3(x + d, y1 + 1.1, z), 0.024, 6); }
            for k in 0..((y1 - y0 + 1.) / 0.3) as i32 { let y = y0 + 0.3 * k as f32; m.rod(vec3(x - 0.24, y, z), vec3(x + 0.24, y, z), 0.014, 5); }
        }
        // Things left on the decks: work lamps, boxes, a coil, tarpaulin over a rail.
        for i in 0..26 {
            let x = r.r(-40., 0.); let y = [-3.3f32, 0.35, 4.2, 8.6, 13.0][(r.f() * 5.) as usize]; let z = (hinge(x) + r.r(1.2, 4.8)) * side; let s = r.r(0.12, 0.42);
            if i % 3 == 0 { m.set(1, METAL, [0.16, 0.17, 0.16]); m.lathe(vec3(x, y + 0.9, z), vec3(0.3, -0.5, -side), &[glam::vec2(0., 0.05), glam::vec2(0.05, 0.16), glam::vec2(0.18, 0.19), glam::vec2(0.17, 0.17), glam::vec2(0.1, 0.05)], 20); m.rod(vec3(x, y, z), vec3(x, y + 0.9, z), 0.02, 6); }
            else { m.set(1, STEEL, PAINT[i % 4]); m.block(vec3(x - s, y, z - s * 0.7), vec3(x + s, y + s * 1.1, z + s * 0.7)); }
        }
    }
    // The wings themselves: plate, edge beam, ribs, handrail, hinge knuckles, padded lip.
    for (i, &(x, y)) in WINGS.iter().enumerate() { for (k, side) in [(0u32, -1f32), (1, 1.)] {
        let part = DECKS + 2 * i as u32 + k; let (x0, x1) = (x - 5.9, x + 0.1);
        let reach = if y > 4. || y < -3. { 5.9 } else { 7.1 };
        let hz = hinge(x); let (za, zb) = (hz * side, (hz - reach) * side);
        m.set(part, STEEL, [0.22, 0.22, 0.20]); m.flag = 256; m.block(vec3(x0, y - 0.05, za.min(zb)), vec3(x1, y, za.max(zb))); m.flag = 0;
        m.set(part, STEEL, PAINT[1]);
        for x in [x0 + 0.08, (x0 + x1) * 0.5, x1 - 0.08] { m.ibeam(vec3(x, y - 0.18, za), vec3(x, y - 0.18, zb), 0.12, 0.24, Vec3::Y); }
        for t in [0.05f32, 0.35, 0.68, 0.98] { let z = za + (zb - za) * t; m.ibeam(vec3(x0, y - 0.18, z), vec3(x1, y - 0.18, z), 0.10, 0.22, Vec3::Y); }
        for (a, b) in [(x0, x1), (x1, x0)] { m.bar(vec3(a, y - 0.27, za), vec3(b, y - 0.27, zb), 0.05, 0.05, Vec3::Y); }
        m.rail(vec3(x0, y, za), vec3(x0, y, zb), Vec3::Y); m.rail(vec3(x1, y, za), vec3(x1, y, zb), Vec3::Y);
        m.set(part, RUBBER, [0.06, 0.055, 0.05]); m.rod(vec3(x0, y - 0.08, zb), vec3(x1, y - 0.08, zb), 0.10, 12);
        m.set(part, METAL, [0.3, 0.28, 0.25]); for h in 0..5 { let x = x0 + 0.5 + 1.25 * h as f32; m.cylinder(vec3(x - 0.16, y - 0.18, za), vec3(x + 0.16, y - 0.18, za), 0.11, 14); }
    } }
    // Service lines from overhead to the ship's back. Parts LINES + i. They let go and swing.
    let feet = [(10.6f32, 0.55f32), (13.0, -0.6), (17.5, 0.45), (21.0, -0.5), (8.0, -0.72), (24.5, 0.6)];
    for (i, top) in LINE_TOPS.iter().enumerate() {
        let part = LINES + i as u32; let (s, t) = feet[i]; let foot = crate::ship::hull(s, t) + crate::ship::normal(s, t) * 0.12;
        m.set(part, CABLE, [0.055, 0.05, 0.045]);
        for k in 0..3 { let o = vec3(0.09 * k as f32 - 0.09, 0., 0.05 * (k % 2) as f32); let path: Vec<Vec3> = (0..=22).map(|j| { let u = j as f32 / 22.; let bow = (u * 3.14).sin(); top.lerp(foot, u) + o * (1. - u * 0.6) + vec3(0.9 * bow * u, -1.1 * bow * u, 0.5 * bow * (i as f32 - 2.5) * 0.3) }).collect(); m.tube(&path, [0.05, 0.034, 0.026][k], 10); }
        m.set(part, METAL, [0.36, 0.33, 0.28]); let n = crate::ship::normal(s, t); m.lathe(foot - n * 0.1, n, &[glam::vec2(0., 0.12), glam::vec2(0.05, 0.12), glam::vec2(0.06, 0.09), glam::vec2(0.2, 0.08), glam::vec2(0.24, 0.05)], 20);
    }
    m.set(1, STEEL, PAINT[1]); for x in [-8f32, -13., -18., -23.] { m.girder(vec3(x, 18.4, -hinge(x) - 0.3), vec3(x, 18.4, hinge(x) + 0.3), 0.5, 0.7, Vec3::Y, 14, 0.08); }
}

fn clutter(m: &mut Mesh, r: &mut Rng) {
    for i in 0..70 {
        let (x, z) = (r.r(DOOR + 6., 26.), r.r(15.5, 30.) * if i % 2 == 0 { 1. } else { -1. }); let p = vec3(x, FLOOR, z);
        match i % 5 {
            0 => { m.set(1, METAL, [[0.20, 0.24, 0.27], [0.33, 0.16, 0.09], [0.28, 0.27, 0.22]][i % 3]); let h = 0.88;
                m.lathe(p, Vec3::Y, &[glam::vec2(0., 0.29), glam::vec2(0.29, 0.29), glam::vec2(0.30, 0.305), glam::vec2(0.32, 0.29), glam::vec2(0.58, 0.29), glam::vec2(0.6, 0.305), glam::vec2(0.62, 0.29), glam::vec2(h, 0.29), glam::vec2(h + 0.01, 0.27), glam::vec2(h - 0.02, 0.26), glam::vec2(h - 0.02, 0.)], 28); }
            1 => { m.set(1, STEEL, PAINT[i % 4]); let (a, b, c) = (r.r(0.4, 1.4), r.r(0.5, 1.7), r.r(0.4, 1.0)); let t = r.r(-0.5, 0.5); m.slab(p + Vec3::Y * b * 0.5, vec3(t.cos(), 0., t.sin()) * a, Vec3::Y * b * 0.5, vec3(-t.sin(), 0., t.cos()) * c); }
            2 => { m.set(1, METAL, [0.24, 0.2, 0.16]); m.cylinder(p + vec3(0., 0.7, -0.4), p + vec3(0., 0.7, 0.4), 0.38, 24); for d in [-0.42f32, 0.42] { m.cylinder(p + vec3(0., 0.7, d - 0.03), p + vec3(0., 0.7, d + 0.03), 0.70, 32); } }
            3 => { m.set(1, STEEL, PAINT[1]); let h = r.r(2.0, 4.5); for d in [-0.25f32, 0.25] { m.rod(p + vec3(d, 0., 0.), p + vec3(d, h, -0.9), 0.025, 6); m.rod(p + vec3(d, 0., -1.8), p + vec3(d, h, -0.9), 0.02, 6); } for k in 1..(h / 0.3) as i32 { let t = k as f32 * 0.3 / h; m.rod(p + vec3(-0.25, h * t, -0.9 * t), p + vec3(0.25, h * t, -0.9 * t), 0.015, 5); } }
            _ => { m.set(1, CABLE, [0.05, 0.045, 0.04]); let mut path = vec![]; for k in 0..60 { let a = k as f32 * 0.42; let q = 0.35 + 0.012 * k as f32; path.push(p + vec3(q * a.cos(), 0.04 + 0.002 * k as f32, q * a.sin())); } m.tube(&path, 0.03, 6); }
        }
    }
}
