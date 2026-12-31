//! Solid shapes, and a small ray marcher that turns them into sprites with light, shade and a cast shadow.
//! Units are tiles: x to the right, y towards the viewer, z up. Height shows as a shift up the screen by `K`.
pub type V = [f32; 3];
pub const K: f32 = 0.72;
pub fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V, k: f32) -> V { [a[0] * k, a[1] * k, a[2] * k] }
pub fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn len(a: V) -> f32 { dot(a, a).sqrt() }
pub fn norm(a: V) -> V { mul(a, 1.0 / len(a).max(1e-6)) }
fn hyp(a: f32, b: f32) -> f32 { (a * a + b * b).sqrt() }

#[derive(Clone, Copy, Debug)]
pub struct Mat { pub c: [f32; 3], pub metal: f32, pub glow: f32, pub dirt: f32 }
pub fn mat(hex: u32, metal: f32) -> Mat { let f = |s: u32| (((hex >> s) & 255) as f32 / 255.0).powf(2.2); Mat { c: [f(16), f(8), f(0)], metal, glow: 0.0, dirt: 0.75 } }
impl Mat { pub fn glow(mut self, g: f32) -> Mat { self.glow = g; self } pub fn clean(mut self) -> Mat { self.dirt = 0.12; self } }

#[derive(Clone, Copy, Debug)]
enum Sh { Box(V, f32), Cyl(f32, f32, f32), Cone(f32, f32, f32), Ell(V), Cap(V, V, f32, f32), Tube(V, V, f32), Tor(f32, f32), Gear(f32, f32, f32, f32), Prism(f32, f32) }
#[derive(Clone, Copy, Debug)]
struct P { s: Sh, o: V, axis: u8, m: Mat, cut: bool, k: f32, r: f32, yaw: (f32, f32) }

#[derive(Clone, Default, Debug)]
pub struct Solid { ps: Vec<P>, turn: Vec<(usize, u8, f32, f32)> }

impl Solid {
    pub fn new() -> Solid { Solid::default() }
    fn push(&mut self, s: Sh, o: V, r: f32, m: Mat) -> &mut Solid { self.ps.push(P { s, o, axis: 2, m, cut: false, k: 0.0, r, yaw: (0.0, 1.0) }); self }
    /// A box from its lowest corner, with rounded edges.
    pub fn bx(&mut self, lo: V, size: V, round: f32, m: Mat) -> &mut Solid { let h = mul(size, 0.5); self.push(Sh::Box(h, round), add(lo, h), len(h), m) }
    /// A standing cylinder.
    pub fn cyl(&mut self, base: V, r: f32, h: f32, round: f32, m: Mat) -> &mut Solid { self.push(Sh::Cyl(r, h / 2.0, round), add(base, [0.0, 0.0, h / 2.0]), hyp(r, h / 2.0), m) }
    pub fn cone(&mut self, base: V, r1: f32, r2: f32, h: f32, m: Mat) -> &mut Solid { self.push(Sh::Cone(r1, r2, h / 2.0), add(base, [0.0, 0.0, h / 2.0]), hyp(r1.max(r2), h / 2.0), m) }
    pub fn ell(&mut self, c: V, r: V, m: Mat) -> &mut Solid { self.push(Sh::Ell(r), c, r[0].max(r[1]).max(r[2]), m) }
    pub fn ball(&mut self, c: V, r: f32, m: Mat) -> &mut Solid { self.ell(c, [r; 3], m) }
    /// A round-ended rod whose thickness may change from one end to the other.
    pub fn rod(&mut self, a: V, b: V, r1: f32, r2: f32, m: Mat) -> &mut Solid { let c = mul(add(a, b), 0.5); self.push(Sh::Cap(sub(a, c), sub(b, c), r1, r2), c, len(sub(a, b)) / 2.0 + r1.max(r2), m) }
    /// A flat-ended pipe between two points.
    pub fn tube(&mut self, a: V, b: V, r: f32, m: Mat) -> &mut Solid { let c = mul(add(a, b), 0.5); self.push(Sh::Tube(sub(a, c), sub(b, c), r), c, hyp(len(sub(a, b)) / 2.0, r), m) }
    pub fn ring(&mut self, c: V, big: f32, small: f32, m: Mat) -> &mut Solid { self.push(Sh::Tor(big, small), c, big + small, m) }
    pub fn gear(&mut self, c: V, r: f32, teeth: u32, thick: f32, turn: f32, m: Mat) -> &mut Solid { self.push(Sh::Gear(r, teeth as f32, thick / 2.0, turn), c, hyp(r * 1.15, thick / 2.0), m) }
    /// An upright prism with `n` sides.
    pub fn hex(&mut self, base: V, r: f32, h: f32, m: Mat) -> &mut Solid { self.push(Sh::Prism(r, h / 2.0), add(base, [0.0, 0.0, h / 2.0]), hyp(r * 1.2, h / 2.0), m) }
    fn last(&mut self) -> &mut P { self.ps.last_mut().unwrap() }
    /// Lay the last shape along x (0) or y (1) instead of standing it up.
    pub fn along(&mut self, axis: u8) -> &mut Solid { self.last().axis = axis; self }
    /// Turn the last shape about its own upright axis.
    pub fn yaw(&mut self, a: f32) -> &mut Solid { self.last().yaw = a.sin_cos(); self }
    /// Carve the last shape out of everything before it.
    pub fn cut(&mut self) -> &mut Solid { self.last().cut = true; self }
    /// Melt the last shape into what came before.
    pub fn melt(&mut self, k: f32) -> &mut Solid { self.last().k = k; self }
    /// Turn everything added from `from` on by `quarter` turns about (cx, cy).
    pub fn mark(&self) -> usize { self.ps.len() }
    /// Copy in another solid, moved by `o`.
    pub fn join(&mut self, s: &Solid, o: V) -> &mut Solid { for p in &s.ps { let mut q = *p; q.o = add(q.o, o); self.ps.push(q); } self }
    /// Turn the whole thing clockwise by quarter turns, inside a `w` by `h` footprint.
    pub fn quarter(&self, w: f32, h: f32, dir: u8) -> Solid {
        let mut out = self.clone();
        let (mut w, mut h) = (w, h);
        for _ in 0..dir { for p in out.ps.iter_mut() {
            p.o = [h - p.o[1], p.o[0], p.o[2]];
            let t = |v: V| [-v[1], v[0], v[2]];
            match &mut p.s { Sh::Cap(a, b, ..) | Sh::Tube(a, b, _) => { *a = t(*a); *b = t(*b); }
                _ => { if p.axis == 0 { p.axis = 1; } else if p.axis == 1 { p.axis = 0; if let Sh::Gear(_, _, _, t) = &mut p.s { *t = -*t; } } else { let (s, c) = p.yaw; p.yaw = (c, -s); } } }
        } std::mem::swap(&mut w, &mut h); }
        out.turn.clear();
        out
    }
    /// The mirror image, left for right, inside a footprint `w` wide.
    pub fn mirror(&self, w: f32) -> Solid {
        let mut out = self.clone();
        for p in out.ps.iter_mut() {
            p.o[0] = w - p.o[0]; p.yaw.0 = -p.yaw.0;
            match &mut p.s { Sh::Cap(a, b, ..) | Sh::Tube(a, b, _) => { a[0] = -a[0]; b[0] = -b[0]; } Sh::Gear(_, _, _, t) if p.axis != 0 => *t = -*t, _ => {} }
        }
        out.turn.clear();
        out
    }
    /// Turn by any angle about a point, for things that face every way. Only rods, balls and upright shapes survive this.
    pub fn spin(&self, cx: f32, cy: f32, a: f32) -> Solid {
        let (s, c) = a.sin_cos();
        let t = |v: V| [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]];
        let mut out = self.clone();
        for p in out.ps.iter_mut() { p.o = add(t(sub(p.o, [cx, cy, 0.0])), [cx, cy, 0.0]); match &mut p.s { Sh::Cap(x, y, ..) | Sh::Tube(x, y, _) => { *x = t(*x); *y = t(*y); } _ => { let (ps, pc) = p.yaw; p.yaw = (ps * c + pc * s, pc * c - ps * s); } } }
        out
    }

    fn one(p: &P, q: V) -> f32 {
        let mut v = q;
        if p.yaw.0 != 0.0 || p.yaw.1 != 1.0 { let (s, c) = p.yaw; v = [v[0] * c + v[1] * s, -v[0] * s + v[1] * c, v[2]]; }
        let v = match p.axis { 0 => [v[1], v[2], v[0]], 1 => [v[0], v[2], v[1]], _ => v };
        match p.s {
            Sh::Box(h, r) => { let h = match p.axis { 0 => [h[1], h[2], h[0]], 1 => [h[0], h[2], h[1]], _ => h }; let d = [v[0].abs() - h[0] + r, v[1].abs() - h[1] + r, v[2].abs() - h[2] + r]; len([d[0].max(0.0), d[1].max(0.0), d[2].max(0.0)]) + d[0].max(d[1]).max(d[2]).min(0.0) - r }
            Sh::Cyl(r, h, e) => { let (a, b) = (hyp(v[0], v[1]) - r + e, v[2].abs() - h + e); hyp(a.max(0.0), b.max(0.0)) + a.max(b).min(0.0) - e }
            Sh::Cone(r1, r2, h) => { let q = (hyp(v[0], v[1]), v[2]); let k1 = (r2, h); let k2 = (r2 - r1, 2.0 * h); let ca = (q.0 - q.0.min(if q.1 < 0.0 { r1 } else { r2 }), q.1.abs() - h); let t = (((k1.0 - q.0) * k2.0 + (k1.1 - q.1) * k2.1) / (k2.0 * k2.0 + k2.1 * k2.1)).clamp(0.0, 1.0); let cb = (q.0 - k1.0 + k2.0 * t, q.1 - k1.1 + k2.1 * t); let s = if cb.0 < 0.0 && ca.1 < 0.0 { -1.0 } else { 1.0 }; s * (ca.0 * ca.0 + ca.1 * ca.1).min(cb.0 * cb.0 + cb.1 * cb.1).sqrt() }
            Sh::Ell(r) => { if r[0] == r[1] && r[1] == r[2] { return len(v) - r[0]; } let k0 = len([v[0] / r[0], v[1] / r[1], v[2] / r[2]]); let k1 = len([v[0] / r[0] / r[0], v[1] / r[1] / r[1], v[2] / r[2] / r[2]]); if k1 < 1e-5 { -r[0].min(r[1]).min(r[2]) } else { k0 * (k0 - 1.0) / k1 } }
            Sh::Cap(a, b, r1, r2) => { let (pa, ba) = (sub(q, a), sub(b, a)); let h = (dot(pa, ba) / dot(ba, ba).max(1e-6)).clamp(0.0, 1.0); len(sub(pa, mul(ba, h))) - r1 - (r2 - r1) * h }
            Sh::Tube(a, b, r) => { let (ba, pa) = (sub(b, a), sub(q, a)); let l = len(ba); let n = mul(ba, 1.0 / l); let t = dot(pa, n); let d = len(sub(pa, mul(n, t))) - r; let e = (t - l / 2.0).abs() - l / 2.0; hyp(d.max(0.0), e.max(0.0)) + d.max(e).min(0.0) }
            Sh::Tor(b, s) => hyp(hyp(v[0], v[1]) - b, v[2]) - s,
            Sh::Gear(r, n, t, a) => { let l = hyp(v[0], v[1]); let w = ((v[1].atan2(v[0]) + a) * n).cos() * 2.2; let rr = r + r * 0.12 * w.clamp(-1.0, 1.0); let d = ((l - rr) * 0.75).max(r * 0.22 - l); let e = v[2].abs() - t; hyp(d.max(0.0), e.max(0.0)) + d.max(e).min(0.0) }
            Sh::Prism(r, h) => { let (x, y) = (v[0].abs(), v[1].abs()); let d = (x * 0.866 + y * 0.5).max(y) - r; let e = v[2].abs() - h; hyp(d.max(0.0), e.max(0.0)) + d.max(e).min(0.0) }
        }
    }
    fn dist(&self, q: V) -> (f32, usize) {
        let (mut d, mut m) = (9.0f32, usize::MAX);
        for (i, p) in self.ps.iter().enumerate() {
            let v = sub(q, p.o);
            let near = len(v) - p.r;
            if p.cut { if near < 0.4 - d.min(0.0) { let c = Solid::one(p, v); if -c > d { d = -c; } } continue; }
            if near - p.k > d { continue; }
            let c = Solid::one(p, v);
            if p.k > 0.0 { let h = (0.5 + 0.5 * (d - c) / p.k).clamp(0.0, 1.0); if c < d { m = i; } d = d + (c - d) * h - p.k * h * (1.0 - h); } else if c < d { d = c; m = i; }
        }
        (d, m)
    }
    fn normal(&self, q: V) -> V {
        let e = 0.006;
        let mut n = [0.0; 3];
        for k in [[1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, 1.0]] { n = add(n, mul(k, self.dist(add(q, mul(k, e))).0)); }
        norm(n)
    }
    /// How much sunlight reaches a point: 0 none, 1 all.
    fn sun(&self, q: V, top: f32) -> f32 {
        let l = norm(SUN);
        let (mut t, mut res) = (0.04, 1.0f32);
        for _ in 0..60 { let p = add(q, mul(l, t)); if p[2] > top || t > 9.0 { break; } let d = self.dist(p).0; if d < 0.003 { return 0.0; } res = res.min(9.0 * d / t.max(0.15)); t += d.clamp(0.025, 0.5); }
        res.clamp(0.0, 1.0)
    }
}
/// Towards the sun: from the upper left, so shadows fall to the right.
pub const SUN: V = [-0.95, -0.30, 1.05];

fn h3(x: i32, y: i32, z: i32) -> f32 { let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ (z as u32).wrapping_mul(0xC2B2AE3D); h ^= h >> 15; h = h.wrapping_mul(0x2C1B3C6D); h ^= h >> 12; h = h.wrapping_mul(0x297A2D39); h ^= h >> 15; (h & 0xffff) as f32 / 65535.0 }
pub fn noise(p: V) -> f32 {
    let f = |a: f32| a.floor() as i32;
    let i = [f(p[0]), f(p[1]), f(p[2])];
    let s = |a: f32| { let t = a - a.floor(); t * t * (3.0 - 2.0 * t) };
    let (x, y, z) = (s(p[0]), s(p[1]), s(p[2]));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let c = |dx, dy, dz| h3(i[0] + dx, i[1] + dy, i[2] + dz);
    l(l(l(c(0, 0, 0), c(1, 0, 0), x), l(c(0, 1, 0), c(1, 1, 0), x), y), l(l(c(0, 0, 1), c(1, 0, 1), x), l(c(0, 1, 1), c(1, 1, 1), x), y), z)
}

pub struct Img { pub w: i32, pub h: i32, pub ox: i32, pub oy: i32, pub px: Vec<[u8; 4]> }
impl Img {
    fn trim(self) -> Img {
        let (mut x0, mut y0, mut x1, mut y1) = (self.w, self.h, 0, 0);
        for y in 0..self.h { for x in 0..self.w { if self.px[(y * self.w + x) as usize][3] > 3 { x0 = x0.min(x); y0 = y0.min(y); x1 = x1.max(x + 1); y1 = y1.max(y + 1); } } }
        if x1 <= x0 { return Img { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0; 4]] }; }
        let mut px = vec![];
        for y in y0..y1 { px.extend_from_slice(&self.px[(y * self.w + x0) as usize..(y * self.w + x1) as usize]); }
        Img { w: x1 - x0, h: y1 - y0, ox: self.ox + x0, oy: self.oy + y0, px }
    }
}

/// Render at `px` pixels a tile, `n` by `n` samples a pixel. Footprint `w` by `h` tiles, no taller than `top`.
/// Returns the picture and its shadow on the ground (at half the resolution, darkness in the alpha channel).
pub fn render(s: &Solid, w: f32, h: f32, top: f32, px: f32, n: i32, shadow: bool) -> (Img, Img) {
    let m = 0.6;
    let (ox, oy) = ((-m * px) as i32, (-(top * K + m) * px) as i32);
    let (iw, ih) = (((w + 2.0 * m) * px) as i32, ((h + top * K + 2.0 * m) * px) as i32);
    let dir = norm([0.0, -K, -1.0]);
    let sun = norm(SUN);
    let mut out = vec![[0u8; 4]; (iw * ih) as usize];
    for y in 0..ih { for x in 0..iw {
        let mut acc = [0f32; 4];
        for j in 0..n { for i in 0..n {
            let u = (ox as f32 + x as f32 + (i as f32 + 0.5) / n as f32) / px;
            let v = (oy as f32 + y as f32 + (j as f32 + 0.5) / n as f32) / px;
            let mut p = [u, v + K * top, top];
            let mut hit = None;
            for _ in 0..90 { let (d, m) = s.dist(p); if d < 0.0025 { hit = Some(m); break; } p = add(p, mul(dir, (d * 0.88).max(0.002))); if p[2] < -0.02 { break; } }
            let Some(id) = hit else { continue };
            if id == usize::MAX || p[2] < -0.01 { continue; }
            let c = shade(s, p, id, dir, sun, top);
            for k in 0..3 { acc[k] += c[k]; }
            acc[3] += 1.0;
        } }
        if acc[3] > 0.0 {
            let a = acc[3];
            let f = |c: f32| ((c / a).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            out[(y * iw + x) as usize] = [f(acc[0]), f(acc[1]), f(acc[2]), (a / (n * n) as f32 * 255.0) as u8];
        }
    } }
    let img = Img { w: iw, h: ih, ox, oy, px: out }.trim();
    if !shadow { return (img, Img { w: 1, h: 1, ox: 0, oy: 0, px: vec![[0; 4]] }); }
    let q = px / 2.0;
    let (sx, sy) = ((-m * q) as i32, (-m * q) as i32);
    let (sw, sh) = (((w + 2.0 * m + top) * q) as i32, ((h + 2.0 * m + top * 0.4) * q) as i32);
    let mut sh_px = vec![[0u8; 4]; (sw * sh) as usize];
    for y in 0..sh { for x in 0..sw {
        let g = [(sx as f32 + x as f32 + 0.5) / q, (sy as f32 + y as f32 + 0.5) / q, 0.004];
        let near = s.dist(g).0;
        let lit = if near < 0.0 { 0.0 } else { s.sun(g, top) };
        let contact = (1.0 - near / 0.18).clamp(0.0, 1.0) * 0.3;
        sh_px[(y * sw + x) as usize] = [0, 0, 0, (((1.0 - lit) * 0.52 + contact).min(0.72) * 255.0) as u8];
    } }
    (img, Img { w: sw, h: sh, ox: sx, oy: sy, px: sh_px }.trim())
}

fn shade(s: &Solid, p: V, id: usize, dir: V, sun: V, top: f32) -> V {
    let m = s.ps[id].m;
    let n = s.normal(p);
    let e = 0.02;
    let mut ao = 1.0;
    for (i, r) in [0.05f32, 0.12, 0.26].iter().enumerate() { ao -= ((r - s.dist(add(p, mul(n, *r))).0) / r).max(0.0) * [0.3, 0.26, 0.2][i]; }
    // Hollows collect dirt and corners are rubbed bright.
    let curve = (s.dist(add(p, mul(n, -e))).0 + e) / e;
    let edge = (curve * 1.6).clamp(0.0, 1.0);
    let fine = noise(mul(p, 26.0)); let coarse = noise(mul(p, 4.3)) * 0.6 + noise(mul(p, 9.7)) * 0.4;
    let streak = noise([p[0] * 17.0, p[1] * 17.0, p[2] * 2.0]);
    let wear = m.dirt;
    let mut alb = m.c;
    let grime = ((coarse - 0.52) * 3.2).clamp(0.0, 1.0) * wear * 0.6 + (streak - 0.6).max(0.0) * wear * (1.0 - n[2].abs()) * 0.9;
    let rust = [0.105, 0.062, 0.038];
    for k in 0..3 { alb[k] = alb[k] * (1.0 - grime) + rust[k] * grime; alb[k] *= 0.86 + 0.28 * fine * wear + 0.1; if m.metal > 0.2 { alb[k] += edge * wear * 0.22 * (0.35 + m.c[k]); } }
    let ao = ao.clamp(0.12, 1.0);
    let lit = if dot(n, sun) > 0.0 { s.sun(add(p, mul(n, 0.012)), top) } else { 0.0 };
    let diff = dot(n, sun).max(0.0) * lit;
    let view = mul(dir, -1.0);
    let half = norm(add(sun, view));
    let gloss = dot(n, half).max(0.0).powf(if m.metal > 0.5 { 38.0 } else { 14.0 }) * lit * (0.04 + m.metal * 0.5);
    let r = sub(mul(n, 2.0 * dot(n, view)), view);
    let env = (r[2] * 0.5 + 0.5).powf(2.0) * m.metal * 0.28 * ao;
    let sky = (0.55 + 0.45 * n[2]) * ao;
    let face = dot(n, view).max(0.0) * ao;
    let mut c = [0.0; 3];
    let (sc, kc) = ([1.32, 1.2, 0.98], [0.32, 0.37, 0.45]);
    for k in 0..3 { c[k] = alb[k] * (diff * sc[k] + sky * kc[k] + face * 0.26) + gloss * sc[k] * 0.6 + env * kc[k] * (0.4 + alb[k]) + m.c[k] * m.glow; }
    // Bright light rolls off instead of clipping.
    for k in 0..3 { if c[k] > 0.6 { c[k] = 0.6 + 0.4 * (1.0 - (-(c[k] - 0.6) / 0.4).exp()); } }
    c
}
