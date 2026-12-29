//! A small software canvas: rectangles, lines, text and cached drawings. No graphics card, the same pixels everywhere.
use std::collections::HashMap;

pub type C = [u8; 4];
pub const fn rgb(v: u32) -> C { [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255] }
pub const fn a(c: C, alpha: u8) -> C { [c[0], c[1], c[2], alpha] }
pub fn mix(x: C, y: C, t: i32) -> C { let f = |i: usize| (x[i] as i32 + (y[i] as i32 - x[i] as i32) * t / 100).clamp(0, 255) as u8; [f(0), f(1), f(2), x[3]] }

pub struct Sprite { pub w: i32, pub h: i32, pub px: Vec<C> }

struct Glyph { w: i32, h: i32, dx: i32, dy: i32, adv: f32, cov: Vec<u8> }

pub struct Canvas { pub w: i32, pub h: i32, pub px: Vec<u8>, fonts: [fontdue::Font; 2], glyphs: HashMap<(char, u8, bool), Glyph>, pub clip: (i32, i32, i32, i32) }

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        let f = |b: &[u8]| fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).expect("font");
        Canvas { w, h, px: vec![255; (w * h * 4) as usize], fonts: [f(include_bytes!("../assets/DejaVuSans.ttf")), f(include_bytes!("../assets/DejaVuSans-Bold.ttf"))], glyphs: HashMap::new(), clip: (0, 0, w, h) }
    }
    #[inline]
    fn blend(&mut self, x: i32, y: i32, c: C) {
        let i = ((y * self.w + x) * 4) as usize;
        if c[3] == 255 { self.px[i..i + 3].copy_from_slice(&c[..3]); return; }
        let k = c[3] as u32;
        for j in 0..3 { self.px[i + j] = ((self.px[i + j] as u32 * (255 - k) + c[j] as u32 * k + 127) / 255) as u8; }
    }
    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, c: C) { if x >= self.clip.0 && y >= self.clip.1 && x < self.clip.2 && y < self.clip.3 { self.blend(x, y, c); } }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        let (x0, y0, x1, y1) = (x.max(self.clip.0), y.max(self.clip.1), (x + w).min(self.clip.2), (y + h).min(self.clip.3));
        if x0 >= x1 { return; }
        for yy in y0..y1 {
            if c[3] == 255 { let s = ((yy * self.w + x0) * 4) as usize; let e = ((yy * self.w + x1) * 4) as usize; for p in self.px[s..e].chunks_exact_mut(4) { p[0] = c[0]; p[1] = c[1]; p[2] = c[2]; } }
            else { for xx in x0..x1 { self.blend(xx, yy, c); } }
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, c: C) { self.rect(x, y, w, t, c); self.rect(x, y + h - t, w, t, c); self.rect(x, y + t, t, h - 2 * t, c); self.rect(x + w - t, y + t, t, h - 2 * t, c); }
    /// A smooth line `width` pixels wide.
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: C) {
        let r = width / 2.0 + 1.0;
        let (lx, hx) = ((x0.min(x1) - r) as i32, (x0.max(x1) + r) as i32 + 1);
        let (ly, hy) = ((y0.min(y1) - r) as i32, (y0.max(y1) + r) as i32 + 1);
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l2 = (dx * dx + dy * dy).max(0.0001);
        for y in ly.max(self.clip.1)..hy.min(self.clip.3) { for x in lx.max(self.clip.0)..hx.min(self.clip.2) {
            let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0);
            let t = ((px * dx + py * dy) / l2).clamp(0.0, 1.0);
            let (qx, qy) = (px - t * dx, py - t * dy);
            let k = (width / 2.0 + 0.5 - (qx * qx + qy * qy).sqrt()).clamp(0.0, 1.0);
            if k > 0.0 { self.blend(x, y, a(c, (c[3] as f32 * k) as u8)); }
        } }
    }
    pub fn blit(&mut self, s: &Sprite, x: i32, y: i32) { self.blit_a(s, x, y, 255, None); }
    /// Draw a sprite, faded and optionally tinted.
    pub fn blit_a(&mut self, s: &Sprite, x: i32, y: i32, alpha: u32, tint: Option<C>) {
        for yy in y.max(self.clip.1)..(y + s.h).min(self.clip.3) { for xx in x.max(self.clip.0)..(x + s.w).min(self.clip.2) {
            let mut c = s.px[((yy - y) * s.w + xx - x) as usize];
            if c[3] == 0 { continue; }
            if let Some(t) = tint { let k = c[3]; c = mix(c, t, 45); c[3] = k; }
            if alpha < 255 { c[3] = (c[3] as u32 * alpha / 255) as u8; }
            self.blend(xx, yy, c);
        } }
    }
    fn glyph(&mut self, ch: char, size: u8, bold: bool) -> &Glyph {
        let fonts = &self.fonts;
        self.glyphs.entry((ch, size, bold)).or_insert_with(|| { let (m, cov) = fonts[bold as usize].rasterize(ch, size as f32); Glyph { w: m.width as i32, h: m.height as i32, dx: m.xmin, dy: -(m.ymin + m.height as i32), adv: m.advance_width, cov } })
    }
    pub fn text_width(&mut self, s: &str, size: u8, bold: bool) -> i32 { let mut x = 0.0; for ch in s.chars() { x += self.glyph(ch, size, bold).adv; } x.ceil() as i32 }
    /// Text with its top-left corner near (x, y). Returns the width.
    pub fn text(&mut self, x: i32, y: i32, s: &str, size: u8, bold: bool, c: C) -> i32 {
        let base = y + size as i32;
        let mut fx = x as f32;
        for ch in s.chars() {
            let g = self.glyph(ch, size, bold);
            let (gw, gh, gx, gy, adv) = (g.w, g.h, fx.round() as i32 + g.dx, base + g.dy, g.adv);
            let cov = std::mem::take(&mut self.glyphs.get_mut(&(ch, size, bold)).unwrap().cov);
            for yy in 0..gh { for xx in 0..gw { let k = cov[(yy * gw + xx) as usize]; if k > 0 { self.dot(gx + xx, gy + yy, a(c, (c[3] as u32 * k as u32 / 255) as u8)); } } }
            self.glyphs.get_mut(&(ch, size, bold)).unwrap().cov = cov;
            fx += adv;
        }
        fx.ceil() as i32 - x
    }
    /// Text with a dark edge, for reading over the world or an icon.
    pub fn text_o(&mut self, x: i32, y: i32, s: &str, size: u8, c: C) { for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1)] { self.text(x + dx, y + dy, s, size, true, [0, 0, 0, 200]); } self.text(x, y, s, size, true, c); }
}

/// Shapes in tile units, turned into a sprite at a given scale.
pub enum Shape { Poly(Vec<(f32, f32)>), Disc(f32, f32, f32) }
#[derive(Default)]
pub struct Art { pub v: Vec<(Shape, C)>, pub dir: u8, pub w: f32, pub h: f32 }
impl Art {
    /// `w` by `h` is the size before turning; everything added is turned with `dir`.
    pub fn new(w: f32, h: f32, dir: u8) -> Art { Art { v: vec![], dir, w, h } }
    fn r(&self, x: f32, y: f32) -> (f32, f32) { match self.dir { 0 => (x, y), 1 => (self.h - y, x), 2 => (self.w - x, self.h - y), _ => (y, self.w - x) } }
    pub fn poly(&mut self, pts: &[(f32, f32)], c: C) -> &mut Art { let p = pts.iter().map(|q| self.r(q.0, q.1)).collect(); self.v.push((Shape::Poly(p), c)); self }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: C) -> &mut Art { self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], c) }
    /// A rectangle with cut corners.
    pub fn cut(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32, c: C) -> &mut Art { self.poly(&[(x + k, y), (x + w - k, y), (x + w, y + k), (x + w, y + h - k), (x + w - k, y + h), (x + k, y + h), (x, y + h - k), (x, y + k)], c) }
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: C) -> &mut Art { let p = self.r(x, y); self.v.push((Shape::Disc(p.0, p.1, r), c)); self }
    pub fn gear(&mut self, x: f32, y: f32, r: f32, turn: f32, c: C, hole: C) -> &mut Art {
        let mut pts = vec![];
        for i in 0..32 { let t = i as f32 / 32.0 * std::f32::consts::TAU + turn; let q = if i % 4 < 2 { r } else { r * 0.76 }; pts.push((x + t.cos() * q, y + t.sin() * q)); }
        self.poly(&pts, c).disc(x, y, r * 0.32, hole)
    }
    pub fn render(&self, px: f32) -> Sprite {
        let (tw, th) = if self.dir % 2 == 1 { (self.h, self.w) } else { (self.w, self.h) };
        let (w, h) = ((tw * px).ceil() as i32, (th * px).ceil() as i32);
        let n = 3;
        let mut acc = vec![[0f32; 4]; (w * h * n * n) as usize];
        let sw = w * n;
        for (s, c) in &self.v {
            let (x0, y0, x1, y1) = match s { Shape::Disc(x, y, r) => (x - r, y - r, x + r, y + r), Shape::Poly(p) => p.iter().fold((9e9f32, 9e9f32, -9e9f32, -9e9f32), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1))) };
            let k = px * n as f32;
            for y in ((y0 * k) as i32).max(0)..((y1 * k) as i32 + 1).min(h * n) { for x in ((x0 * k) as i32).max(0)..((x1 * k) as i32 + 1).min(sw) {
                let (fx, fy) = ((x as f32 + 0.5) / k, (y as f32 + 0.5) / k);
                let inside = match s {
                    Shape::Disc(cx, cy, r) => (fx - cx).powi(2) + (fy - cy).powi(2) <= r * r,
                    Shape::Poly(p) => { let mut t = false; let mut j = p.len() - 1; for i in 0..p.len() { if (p[i].1 > fy) != (p[j].1 > fy) && fx < (p[j].0 - p[i].0) * (fy - p[i].1) / (p[j].1 - p[i].1) + p[i].0 { t = !t; } j = i; } t }
                };
                if inside { let q = &mut acc[(y * sw + x) as usize]; let al = c[3] as f32 / 255.0; for i in 0..3 { q[i] = q[i] * (1.0 - al) + c[i] as f32 * al; } q[3] = q[3] + (1.0 - q[3]) * al; }
            } }
        }
        let mut out = Vec::with_capacity((w * h) as usize);
        for y in 0..h { for x in 0..w {
            let mut s = [0f32; 4];
            for j in 0..n { for i in 0..n { let q = acc[((y * n + j) * sw + x * n + i) as usize]; s[3] += q[3]; for m in 0..3 { s[m] += q[m] * if q[3] > 0.0 { 1.0 } else { 0.0 }; } } }
            let cnt = (0..n * n).filter(|i| acc[((y * n + i / n) * sw + x * n + i % n) as usize][3] > 0.0).count().max(1) as f32;
            out.push([(s[0] / cnt) as u8, (s[1] / cnt) as u8, (s[2] / cnt) as u8, (s[3] / (n * n) as f32 * 255.0) as u8]);
        } }
        Sprite { w, h, px: out }
    }
}
