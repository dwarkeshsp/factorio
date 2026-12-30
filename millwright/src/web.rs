//! The browser build: a handful of plain C functions the page calls. Text passes through a shared buffer.
use crate::session::{Event, Session};
use std::cell::RefCell;

thread_local! {
    static S: RefCell<Option<Session>> = const { RefCell::new(None) };
    static BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn with<R: Default>(f: impl FnOnce(&mut Session) -> R) -> R { S.with(|s| s.borrow_mut().as_mut().map(f).unwrap_or_default()) }
fn text() -> String { BUF.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned()) }
fn put(t: String) -> u32 { BUF.with(|b| { *b.borrow_mut() = t.into_bytes(); b.borrow().len() as u32 }) }

/// Makes room for `n` bytes of text and returns where to write them.
#[no_mangle]
pub extern "C" fn buffer(n: u32) -> *mut u8 { BUF.with(|b| { let mut b = b.borrow_mut(); b.clear(); b.resize(n as usize, 0); b.as_mut_ptr() }) }
#[no_mangle]
pub extern "C" fn buffer_at() -> *const u8 { BUF.with(|b| b.borrow().as_ptr()) }

/// Takes one file of the pictures from the buffer: the list first, then every sheet in order, before anything else.
#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn art() { crate::pack::give(BUF.with(|b| std::mem::take(&mut *b.borrow_mut()))); }

/// Starts a game from the rules in the buffer; an empty buffer means the base rules. Returns 1 on success.
#[no_mangle]
pub extern "C" fn start(seed: u32) -> u32 {
    let t = text();
    let rules = if t.is_empty() { include_str!("../data/base.json") } else { &t };
    match Session::new(rules, seed as u64) { Ok(s) => { S.with(|c| *c.borrow_mut() = Some(s)); 1 } Err(e) => { put(e); 0 } }
}
/// Starts a planned game. The buffer holds {"rules": text or null, "plan": text or null}. Returns 1 on success.
#[no_mangle]
pub extern "C" fn start_planned(seed: u32) -> u32 {
    let r = (|| -> Result<Session, String> {
        let v: serde_json::Value = serde_json::from_str(&text()).map_err(|e| e.to_string())?;
        if let Some(save) = v["save"].as_str() { return Session::taken_over(save, v["plan"].as_str().unwrap_or("{}")); }
        Session::planned(v["rules"].as_str().unwrap_or(include_str!("../data/base.json")), seed as u64, v["plan"].as_str().unwrap_or("{}"))
    })();
    match r { Ok(s) => { S.with(|c| *c.borrow_mut() = Some(s)); 1 } Err(e) => { put(e); 0 } }
}
/// Loads the save in the buffer. Returns 1 on success.
#[no_mangle]
pub extern "C" fn load() -> u32 { match Session::load(&text()) { Ok(s) => { S.with(|c| *c.borrow_mut() = Some(s)); 1 } Err(e) => { put(e); 0 } } }
/// Writes a save into the buffer and returns its length.
#[no_mangle]
pub extern "C" fn save() -> u32 { let t = with(|s| s.save()); put(t) }
#[no_mangle]
pub extern "C" fn report() -> u32 { let t = with(|s| s.report().to_string()); put(t) }
/// Applies the JSON list of events in the buffer.
#[no_mangle]
pub extern "C" fn events() -> u32 { let t = text(); match serde_json::from_str::<Vec<Event>>(&t) { Ok(v) => { with(|s| for e in &v { s.event(e) }); 1 } Err(e) => { put(e.to_string()); 0 } } }
#[no_mangle]
pub extern "C" fn run(ticks: u32) { with(|s| s.run(ticks)) }
#[no_mangle]
pub extern "C" fn tick() -> u32 { with(|s| s.now() as u32) }
/// Draws the frame and returns where its 1280 by 720 RGBA pixels are.
#[no_mangle]
pub extern "C" fn frame() -> *const u8 { with(|s| s.frame().as_ptr() as usize) as *const u8 }
