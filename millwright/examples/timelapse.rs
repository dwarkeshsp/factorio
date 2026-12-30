//! Film a finished game with a camera of its own.
//!   timelapse snap OUT_OF_RUN DIR EVERY [FROM:TO:EVERY ...] [--after TICKS]   replay the game exactly and keep a picture of its state every so many ticks
//!   timelapse shoot DIR SHOTS.json W H PART PARTS                             draw one part of the shots, raw RGB on standard output
use millwright::{gfx::Canvas, proto::Protos, session::{Event, Session}, sim::{Game, State}, ui::Ui, view::{self, Sprites}, world::T};
use std::io::Write;
use std::sync::{mpsc, Arc, Mutex};

fn read(p: &str) -> String { std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}")) }

fn snap(a: &[String]) {
    let (run, dir, every) = (&a[0], a[1].clone(), a[2].parse::<u64>().unwrap());
    let mut more: Vec<(u64, u64, u64)> = vec![]; let mut after = 0;
    let mut i = 3; while i < a.len() { if a[i] == "--after" { after = a[i + 1].parse().unwrap(); i += 2; } else { let v: Vec<u64> = a[i].split(':').map(|x| x.parse().unwrap()).collect(); more.push((v[0], v[1], v[2])); i += 1; } }
    std::fs::create_dir_all(&dir).unwrap();
    let rules = include_str!("../data/base.json");
    std::fs::write(format!("{dir}/rules.json"), rules).unwrap();
    let cfg: serde_json::Value = serde_json::from_str(&read(&format!("{run}/config.json"))).unwrap();
    let mut s = Session::planned(rules, cfg["seed"].as_u64().unwrap(), &read(&format!("{run}/plan.json"))).unwrap();
    let (tx, rx) = mpsc::sync_channel::<State>(6); let rx = Arc::new(Mutex::new(rx));
    let hands: Vec<_> = (0..3).map(|_| { let (rx, dir) = (rx.clone(), dir.clone()); std::thread::spawn(move || loop { let r = rx.lock().unwrap().recv(); let Ok(st) = r else { break };
        let z = miniz_oxide::deflate::compress_to_vec(&serde_json::to_vec(&st).unwrap(), 1); std::fs::write(format!("{dir}/{:07}.z", st.world.tick), z).unwrap(); }) }).collect();
    let track = Arc::new(Mutex::new(std::io::BufWriter::new(std::fs::File::create(format!("{dir}/track.jsonl")).unwrap())));
    { let (tx, track) = (tx.clone(), track.clone()); let more = more.clone();
      s.tap = Some(Box::new(move |g: &Game| { let t = g.s.world.tick;
        if (every > 0 && t % every == 0) || more.iter().any(|m| t >= m.0 && t < m.1 && (t - m.0) % m.2 == 0) { tx.send(g.s.clone()).unwrap(); }
        if t % 60 == 0 { let p = &g.s.player; writeln!(track.lock().unwrap(), "[{t},{},{},{},{}]", p.x as f64 / T as f64, p.y as f64 / T as f64, g.s.world.built.len(), g.s.stats.built.len()).unwrap(); } })); }
    for l in read(&format!("{run}/log.jsonl")).lines() { let mut v: serde_json::Value = serde_json::from_str(l).unwrap(); if v["events"].is_array() { let ev: Vec<Event> = serde_json::from_value(v["events"].take()).unwrap(); for e in &ev { s.event(e); } } }
    // Does the replay end where the recorded game ended?
    let old: serde_json::Value = serde_json::from_str(&read(&format!("{run}/summary.json"))).unwrap();
    println!("tick {}: report equals the recorded one: {}", s.g.s.world.tick, serde_json::from_str::<serde_json::Value>(&s.report().to_string()).unwrap() == old["report"]);
    // Then let the rocket fly, with nobody at the controls.
    s.run(after);
    s.tap = None; drop(tx); for h in hands { h.join().unwrap(); }
    // The same picture of the whole state that the recorded game saved.
    std::fs::write(format!("{dir}/end.json"), s.save()).unwrap();
}

/// From the drawn canvas to the picture: every target pixel is the average of the area it covers.
fn shrink(src: &[u8], sw: usize, sh: usize, ox: f64, oy: f64, k: f64, w: usize, h: usize) -> Vec<u8> {
    let span = |n: usize, o: f64, m: usize| -> Vec<Vec<(usize, f32)>> { (0..n).map(|i| { let (a, b) = (o + i as f64 * k, o + (i + 1) as f64 * k); (a.floor() as i64..b.ceil() as i64).map(|s| (s.clamp(0, m as i64 - 1) as usize, ((b.min(s as f64 + 1.0) - a.max(s as f64)) / k) as f32)).collect() }).collect() };
    let (xs, ys) = (span(w, ox, sw), span(h, oy, sh));
    let mut out = vec![0u8; w * h * 3]; let mut acc = vec![0f32; w * 3];
    let mut row = vec![0f32; sw * 3];
    for (y, l) in ys.iter().enumerate() {
        row.iter_mut().for_each(|v| *v = 0.0);
        for (s, f) in l { for (d, c) in row.chunks_exact_mut(3).zip(src[s * sw * 4..(s + 1) * sw * 4].chunks_exact(4)) { d[0] += c[0] as f32 * f; d[1] += c[1] as f32 * f; d[2] += c[2] as f32 * f; } }
        acc.iter_mut().for_each(|v| *v = 0.0);
        for (x, l) in xs.iter().enumerate() { for (s, f) in l { for c in 0..3 { acc[x * 3 + c] += row[s * 3 + c] * f; } } }
        for (o, v) in out[y * w * 3..].iter_mut().zip(&acc) { *o = (v + 0.5) as u8; }
    }
    out
}

fn shoot(a: &[String]) {
    let dir = &a[0];
    // One shot is [tick, middle x, middle y (tiles), pixels a tile, night in percent].
    let shots: Vec<[f64; 5]> = serde_json::from_str(&read(&a[1])).unwrap();
    let (w, h, part, parts) = (a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap(), a[4].parse::<usize>().unwrap(), a[5].parse::<usize>().unwrap());
    let rules = read(&format!("{dir}/rules.json"));
    let mut sp = Sprites::default(); let mut cv = Canvas::new(8, 8); let mut have: Option<(u64, Game)> = None;
    let mut out = std::io::stdout().lock();
    for s in &shots[shots.len() * part / parts..shots.len() * (part + 1) / parts] {
        let tick = s[0] as u64;
        if have.as_ref().map_or(true, |x| x.0 != tick) {
            let z = miniz_oxide::inflate::decompress_to_vec(&std::fs::read(format!("{dir}/{tick:07}.z")).unwrap()).unwrap();
            let mut st: State = serde_json::from_slice(&z).unwrap();
            st.world.charted.iter_mut().for_each(|c| *c = true);
            let mut g = Game::from_state(Protos::parse(&rules).unwrap(), st); g.refresh(); have = Some((tick, g));
        }
        let g = &have.as_ref().unwrap().1;
        // Drawn at one of a few sizes at least as fine as asked for, then shrunk, so that a slow zoom is smooth.
        let z = *[16, 24, 32, 48, 64].iter().find(|z| **z as f64 >= s[3]).unwrap_or(&64);
        let k = z as f64 / s[3];
        let (cw, ch) = ((((w as f64 * k) as i32 + 2 * z) + 7) / 8 * 8, (((h as f64 * k) as i32 + 2 * z) + 7) / 8 * 8);
        if (cv.w, cv.h) != (cw, ch) { cv = Canvas::new(cw, ch); }
        // The canvas lies on whole pixels of the world; the rest of the way is taken when shrinking.
        let step = T / z; let snap = |v: f64| (v * T as f64 / step as f64).floor() as i32 * step;
        let (mx, my) = if T % z == 0 { (snap(s[1]), snap(s[2])) } else { ((s[1] / 1.0).floor() as i32 * T, s[2].floor() as i32 * T) };
        let (rx, ry) = ((s[1] * T as f64 - mx as f64) * z as f64 / T as f64, (s[2] * T as f64 - my as f64) * z as f64 / T as f64);
        let mut ui = Ui::new(cw + 2 * z, ch + 2 * z); ui.w = cw; ui.h = ch; ui.eye = Some((mx, my, z, s[4] as u32));
        view::world(&mut cv, &mut sp, g, &ui);
        out.write_all(&shrink(&cv.px, cw as usize, ch as usize, cw as f64 / 2.0 + rx - w as f64 * k / 2.0, ch as f64 / 2.0 + ry - h as f64 * k / 2.0, k, w, h)).unwrap();
    }
}
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); if a[0] == "snap" { snap(&a[1..]) } else { shoot(&a[1..]) } }
