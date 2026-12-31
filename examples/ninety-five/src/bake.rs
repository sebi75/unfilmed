//! The stencilled digits on the tiles, as distance fields.
pub const DIGIT: [usize; 2] = [96, 128];

/// Ten layers of signed distance, in cap heights, for a plain engineering stencil.
pub fn digits() -> Vec<f32> {
    type P = [f32; 2];
    let arc = |c: P, rx: f32, ry: f32, a: f32, b: f32| -> Vec<P> { (0..=20).map(|i| {
        let t = (a + (b - a) * i as f32 / 20.).to_radians(); [c[0] + rx * t.cos(), c[1] + ry * t.sin()] }).collect() };
    let s: Vec<Vec<Vec<P>>> = vec![
        vec![arc([0.5, 0.5], 0.24, 0.42, 0., 360.)],
        vec![vec![[0.34, 0.76], [0.54, 0.92], [0.54, 0.08]]],
        vec![[arc([0.5, 0.68], 0.23, 0.24, 160., -30.), vec![[0.27, 0.08], [0.75, 0.08]]].concat()],
        vec![arc([0.49, 0.70], 0.22, 0.22, 150., -80.), arc([0.49, 0.30], 0.24, 0.22, 80., -150.)],
        vec![vec![[0.62, 0.08], [0.62, 0.92], [0.25, 0.32], [0.77, 0.32]]],
        vec![[vec![[0.70, 0.92], [0.32, 0.92], [0.29, 0.52]], arc([0.49, 0.34], 0.24, 0.26, 130., -150.)].concat()],
        vec![arc([0.5, 0.32], 0.24, 0.24, 0., 360.), arc([0.74, 0.40], 0.48, 0.52, 100., 180.)],
        vec![vec![[0.26, 0.92], [0.75, 0.92], [0.42, 0.08]]],
        vec![arc([0.5, 0.71], 0.20, 0.21, 0., 360.), arc([0.5, 0.29], 0.24, 0.21, 0., 360.)],
        vec![arc([0.5, 0.68], 0.24, 0.24, 0., 360.), arc([0.26, 0.60], 0.48, 0.52, -80., 0.)],
    ];
    let mut out = Vec::with_capacity(DIGIT[0] * DIGIT[1] * 10);
    for glyph in &s { for y in 0..DIGIT[1] { for x in 0..DIGIT[0] {
        let p = [(x as f32 + 0.5) / DIGIT[0] as f32, 1. - (y as f32 + 0.5) / DIGIT[1] as f32];
        let mut d = 1f32;
        for path in glyph { for w in path.windows(2) {
            let (a, b) = (w[0], w[1]);
            let q = [(p[0] - a[0]) * 0.72, p[1] - a[1]]; let e = [(b[0] - a[0]) * 0.72, b[1] - a[1]];
            let t = ((q[0] * e[0] + q[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-6)).clamp(0., 1.);
            d = d.min(((q[0] - e[0] * t).powi(2) + (q[1] - e[1] * t).powi(2)).sqrt());
        } }
        out.push(d - 0.052);
    } } }
    out
}
