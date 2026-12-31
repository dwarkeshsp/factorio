//! A game over standard input and output. Each line in is one JSON command; each answer is one JSON line,
//! followed by raw pixels when a frame was asked for.
use millwright::session::{Event, Session, H, W};
use serde::Deserialize;
use std::io::{BufRead, Write};

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Cmd { New { seed: u64, #[serde(default)] rules: Option<String>, #[serde(default)] plan: Option<String>, #[serde(default)] save: Option<String> }, Events { events: Vec<Event> }, /** What the menu may do. */ Allow(millwright::menu::Host), Frame, Report, Census, Save { path: String }, Load { path: String } }

fn main() {
    let (stdin, stdout) = (std::io::stdin(), std::io::stdout());
    let mut out = stdout.lock();
    let mut s: Option<Session> = None;
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let mut pixels = None;
        let r: Result<serde_json::Value, String> = (|| {
            let c: Cmd = serde_json::from_str(&line).map_err(|e| e.to_string())?;
            match c {
                Cmd::New { plan: Some(f), save: Some(b), .. } => s = Some(Session::taken_over(&std::fs::read_to_string(b).map_err(|e| e.to_string())?, &std::fs::read_to_string(f).map_err(|e| e.to_string())?)?),
                Cmd::New { seed, rules, plan, .. } => { let r = match rules { Some(p) => std::fs::read_to_string(p).map_err(|e| e.to_string())?, None => include_str!("../data/base.json").to_string() }; s = Some(match plan { Some(f) => Session::planned(&r, seed, &std::fs::read_to_string(f).map_err(|e| e.to_string())?)?, None => Session::new(&r, seed)? }); }
                Cmd::Load { path } => s = Some(Session::load(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?),
                c => {
                    let s = s.as_mut().ok_or("no game yet")?;
                    match c {
                        Cmd::Events { events } => for e in &events { s.event(e); },
                        Cmd::Allow(h) => s.allow(h),
                        Cmd::Frame => pixels = Some(s.frame().to_vec()),
                        Cmd::Report => return Ok(s.report()),
                        Cmd::Census => return Ok(millwright::scenario::census(s)),
                        Cmd::Save { path } => std::fs::write(path, s.save()).map_err(|e| e.to_string())?,
                        _ => unreachable!(),
                    }
                }
            }
            Ok(serde_json::json!({ "ok": true, "tick": s.as_ref().map(|s| s.now()), "width": W, "height": H }))
        })();
        let v = r.unwrap_or_else(|e| serde_json::json!({ "error": e }));
        writeln!(out, "{v}").unwrap();
        if let Some(p) = pixels { out.write_all(&p).unwrap(); }
        out.flush().unwrap();
    }
}
