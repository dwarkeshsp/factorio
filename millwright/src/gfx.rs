//! A small software canvas: rectangles, lines, text and cached drawings. No graphics card, the same pixels everywhere.
use std::collections::HashMap;

pub type C = [u8; 4];
pub const fn rgb(v: u32) -> C { [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255] }
pub const fn a(c: C, alpha: u8) -> C { [c[0], c[1], c[2], alpha] }
pub fn mix(x: C, y: C, t: i32) -> C { let f = |i: usize| (x[i] as i32 + (y[i] as i32 - x[i] as i32) * t / 100).clamp(0, 255) as u8; [f(0), f(1), f(2), x[3]] }

/// A picture and how far its corner sits from the point it is drawn at.
pub struct Sprite { pub w: i32, pub h: i32, pub ox: i32, pub oy: i32, pub px: Vec<C> }

struct Glyph { w: i32, h: i32, dx: i32, dy: i32, adv: f32, cov: Vec<u8> }

pub struct Canvas { pub w: i32, pub h: i32, pub px: Vec<u8>, fonts: [fontdue::Font; 2], glyphs: HashMap<(char, u8, bool), Glyph>, pub clip: (i32, i32, i32, i32), shade: Vec<u8> }

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        let f = |b: &[u8]| fontdue::Font::from_bytes(b, fontdue::FontSettings::default()).expect("font");
        Canvas { w, h, px: vec![255; (w * h * 4) as usize], fonts: [f(include_bytes!("../assets/DejaVuSans.ttf")), f(include_bytes!("../assets/DejaVuSans-Bold.ttf"))], glyphs: HashMap::new(), clip: (0, 0, w, h), shade: vec![0; (w * h) as usize] }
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
    pub fn blit(&mut self, s: &Sprite, x: i32, y: i32) {
        let (x, y) = (x + s.ox, y + s.oy);
        let (x0, x1) = (x.max(self.clip.0), (x + s.w).min(self.clip.2));
        if x0 >= x1 { return; }
        for yy in y.max(self.clip.1)..(y + s.h).min(self.clip.3) {
            let src = &s.px[((yy - y) * s.w + x0 - x) as usize..((yy - y) * s.w + x1 - x) as usize];
            let dst = &mut self.px[((yy * self.w + x0) * 4) as usize..((yy * self.w + x1) * 4) as usize];
            for (c, d) in src.iter().zip(dst.chunks_exact_mut(4)) {
                if c[3] == 0 { continue; }
                if c[3] == 255 { d.copy_from_slice(c); continue; }
                let k = c[3] as u32;
                for i in 0..3 { d[i] = ((d[i] as u32 * (255 - k) + c[i] as u32 * k + 127) / 255) as u8; }
            }
        }
    }
    /// Draw a sprite, faded and optionally tinted.
    pub fn blit_a(&mut self, s: &Sprite, x: i32, y: i32, alpha: u32, tint: Option<C>) {
        let (x, y) = (x + s.ox, y + s.oy);
        for yy in y.max(self.clip.1)..(y + s.h).min(self.clip.3) { for xx in x.max(self.clip.0)..(x + s.w).min(self.clip.2) {
            let mut c = s.px[((yy - y) * s.w + xx - x) as usize];
            if c[3] == 0 { continue; }
            if let Some(t) = tint { let k = c[3]; c = mix(c, t, 45); c[3] = k; }
            if alpha < 255 { c[3] = (c[3] as u32 * alpha / 255) as u8; }
            self.blend(xx, yy, c);
        } }
    }
    /// Lay a shadow down. Shadows gather in a layer of their own, so two that overlap are no darker than one.
    pub fn cast(&mut self, s: &crate::pack::Shade, x: i32, y: i32) {
        let (x, y) = (x + s.ox, y + s.oy);
        let (x0, x1) = (x.max(0), (x + s.w).min(self.w));
        if x0 >= x1 { return; }
        for yy in y.max(0)..(y + s.h).min(self.h) {
            let src = &s.px[((yy - y) * s.w + x0 - x) as usize..((yy - y) * s.w + x1 - x) as usize];
            for (c, d) in src.iter().zip(&mut self.shade[(yy * self.w + x0) as usize..(yy * self.w + x1) as usize]) { *d = (*d).max(*c); }
        }
    }
    pub fn cast_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, k: u8) {
        let r = width / 2.0 + 1.0; let (dx, dy) = (x1 - x0, y1 - y0); let l2 = (dx * dx + dy * dy).max(0.0001);
        for y in ((y0.min(y1) - r) as i32).max(0)..((y0.max(y1) + r) as i32 + 1).min(self.h) { for x in ((x0.min(x1) - r) as i32).max(0)..((x0.max(x1) + r) as i32 + 1).min(self.w) {
            let (px, py) = (x as f32 + 0.5 - x0, y as f32 + 0.5 - y0); let t = ((px * dx + py * dy) / l2).clamp(0.0, 1.0); let (qx, qy) = (px - t * dx, py - t * dy);
            let v = (width / 2.0 + 0.5 - (qx * qx + qy * qy).sqrt()).clamp(0.0, 1.0) * k as f32; let d = &mut self.shade[(y * self.w + x) as usize]; *d = (*d).max(v as u8);
        } }
    }
    /// A soft round shadow.
    pub fn disc_shade(&mut self, x: f32, y: f32, r: f32, k: u8) { self.cast_line(x - r * 0.4, y, x + r * 0.4, y, r * 1.3, k); }
    /// Darken the frame by the gathered shadows and start a new layer.
    pub fn settle(&mut self) {
        for (s, d) in self.shade.iter_mut().zip(self.px.chunks_exact_mut(4)) { if *s > 0 { let k = 255 - *s as u32; for i in 0..3 { d[i] = (d[i] as u32 * k / 255) as u8; } *s = 0; } }
    }
    /// Night: `dark` of 255 is the darkest hour. Each light is (x, y, reach in pixels, strength 0 to 1).
    pub fn night(&mut self, dark: u32, lights: &[(f32, f32, f32, f32)]) {
        const S: i32 = 8;
        let (gw, gh) = ((self.w / S + 2) as usize, (self.h / S + 2) as usize);
        let mut g = vec![0f32; gw * gh];
        for &(x, y, r, k) in lights {
            let at = |v: f32| (v / S as f32).floor() as i32;
            for j in at(y - r).max(0)..(at(y + r) + 2).min(gh as i32) { for i in at(x - r).max(0)..(at(x + r) + 2).min(gw as i32) {
                let d = (((i * S) as f32 - x).powi(2) + ((j * S) as f32 - y).powi(2)).sqrt() / r; if d < 1.0 { let q = &mut g[j as usize * gw + i as usize]; *q += (1.0 - d * d).powi(2) * k; }
            } }
        }
        let g: Vec<i32> = g.iter().map(|v| ((1.0 - v.min(1.0)) * dark as f32) as i32).collect();
        for y in 0..self.h { let (j, fy) = ((y / S) as usize, y % S); for i in 0..(self.w / S) as usize {
            let e = |k: usize| g[j * gw + i + k] * (S - fy) + g[(j + 1) * gw + i + k] * fy; let (a, b) = (e(0), e(1));
            if a == 0 && b == 0 { continue; }
            for fx in 0..S { let d = (a * (S - fx) + b * fx) as u32 / (S * S) as u32; let p = ((y * self.w + i as i32 * S + fx) * 4) as usize; for (c, m) in [(0, 190), (1, 172), (2, 128)] { self.px[p + c] = (self.px[p + c] as u32 * (65025 - d * m) / 65025) as u8; } }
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
