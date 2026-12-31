//! Prints a fingerprint of the save and the frame every ten minutes of a prepared factory. `node web/same.mjs PLAN MINUTES`
//! prints the same for the browser build, and the two must match line by line:
//!     cargo run --release --example same -- blue-1-shifts60 60
use millwright::session::*;
fn fnv(b: &[u8]) -> String { let mut h = 0xcbf29ce484222325u64; for x in b { h = (h ^ *x as u64).wrapping_mul(0x100000001b3); } format!("{h:016x}") }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let plan = std::fs::read_to_string(format!("data/plans/{}.json", a[0])).unwrap();
    let mut s = Session::planned(include_str!("../data/base.json"), 1, &plan).unwrap();
    for m in 1..=a[1].parse::<u32>().unwrap() { s.run(3600); if m % 10 == 0 { println!("{m} {} {}", fnv(s.save().as_bytes()), fnv(s.frame())); } }
}
