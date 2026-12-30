//! How long a minute of game takes with many combinators, wires and reading buildings.
//!     cargo run --release --example circuit_speed -- COMBINATORS
use millwright::{circuits::*, proto::*, sim::*, world::*};
fn main() {
    let n: i32 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1000);
    for ties in [false, true] {
        let mut g = Game::new(Protos::base(), 1);
        let c = (SIZE * SIZE) as usize; let v = g.s.world.version;
        g.s.world.ents = vec![None]; g.s.world.built.clear(); g.s.world.free.clear(); g.s.world.grid = vec![0; c]; g.s.world.water = vec![false; c]; g.s.world.ore = vec![Ore::default(); c]; g.s.world.version = v + 1;
        let p = g.p.clone(); let mut last: Option<u32> = None;
        // Rows of a chest that tells 20 things, an arithmetic and a decider combinator, and an inserter that heeds them.
        for k in 0..n / 2 {
            let (x, y) = (20 + k % 40 * 8, 20 + k / 40 * 5);
            let put = |g: &mut Game, e: &str, x: i32, y: i32, d: u8| g.s.world.place_raw(&p, p.ent(e), x, y, d);
            if k % 4 == 0 && k / 40 % 2 == 0 { put(&mut g, "substation", x + 3, y + 3, 0); }
            let (ch, a, d, i) = (put(&mut g, "steel-chest", x, y, 0), put(&mut g, "arithmetic-combinator", x + 1, y, 1), put(&mut g, "decider-combinator", x + 3, y, 1), put(&mut g, "inserter", x + 5, y, 1));
            if !ties { continue; }
            for i in 0..20 { g.insert(ch, i, 10, true); }
            let mut tie = |a: (u32, u8), b: (u32, u8), h: Hue| { let f = |g: &Game, a: (u32, u8)| { let e = g.s.world.get(a.0).unwrap(); (e.x, e.y, a.1) }; let (a, b) = (f(&g, a), f(&g, b)); g.set_wire(a, b, h, true); };
            tie((ch, 0), (a, 0), Hue::Red); tie((a, 1), (d, 0), Hue::Green); tie((d, 1), (i, 0), Hue::Red);
            if let Some(l) = last { if k % 8 != 0 { tie((l, 0), (ch, 0), Hue::Red); } } last = Some(ch);
            let set = |g: &mut Game, id: u32, f: &dyn Fn(&mut Circuit)| { let mut c = g.circuit(g.s.world.get(id).unwrap()); f(&mut c); g.s.world.get_mut(id).unwrap().setup.circuit = Some(Box::new(c)); };
            let each = Sig::virt("each");
            set(&mut g, ch, &|c| c.set(Op::Contents, true, None));
            set(&mut g, a, &|c| c.part = Part::Arith(Arith { a: Value::Sig(each), sum: Sum::Times, b: Value::Num(3), out: Some(each), ..Default::default() }));
            set(&mut g, d, &|c| c.part = Part::Decide(Decide { when: vec![Clause { cond: Cond::new(each, Cmp::More, Value::Num(5)), ..Default::default() }], then: vec![Send { sig: Some(each), ..Default::default() }], other: vec![] }));
            set(&mut g, i, &|c| { c.enable = true; c.cond = Cond::new(Sig::Item(1), Cmp::More, Value::Num(100)); });
        }
        g.s.world.version += 1; g.refresh();
        let t = std::time::Instant::now(); for _ in 0..3600 { g.tick(); }
        println!("{}: {:.2}s for a minute, {} buildings, {} networks", if ties { "wired" } else { "not wired" }, t.elapsed().as_secs_f32(), g.s.world.built.len(), g.layout.web.n);
    }
}
