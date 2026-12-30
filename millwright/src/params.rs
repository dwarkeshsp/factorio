//! What a blueprint can ask for each time it is placed: every item, signal and number its buildings are set to, and the pictures in their texts.
use crate::circuits::{Cond, Op, Part, Select, Sig, Value, VIRTUAL};
use crate::plans::{Asked, Print, Settings};
use crate::proto::*;
use std::collections::BTreeMap;

/// Goes over the settings of a building: each is shown to `f`, with a word on where it stands, and becomes what `f` gives back.
struct Walk<'a> { p: &'a Protos, f: &'a mut dyn FnMut(Asked, &'static str) -> Asked }
impl Walk<'_> {
    fn item(&mut self, i: &mut Id, at: &'static str) { if let Asked::Item(j) = (self.f)(Asked::Item(*i), at) { *i = j; } }
    fn sig(&mut self, s: &mut Sig, at: &'static str) {
        if s.logic() { return; }
        match (self.f)(match *s { Sig::Item(i) => Asked::Item(i), Sig::Virt(v) => Asked::Virt(v) }, at) { Asked::Item(i) => *s = Sig::Item(i), Asked::Virt(v) => *s = Sig::Virt(v), _ => {} }
    }
    fn sigs<'b>(&mut self, l: impl IntoIterator<Item = &'b mut Option<Sig>>, at: &'static str) { for s in l.into_iter().flatten() { self.sig(s, at); } }
    fn num(&mut self, n: i64, most: i64, at: &'static str) -> i64 { if let Asked::Count(m) = (self.f)(Asked::Count(n), at) { m.clamp(if most > i32::MAX as i64 { 0 } else { -most - 1 }, most) } else { n } }
    fn whole(&mut self, n: &mut i32, at: &'static str) { *n = self.num(*n as i64, i32::MAX as i64, at) as i32; }
    fn count(&mut self, n: &mut u32, at: &'static str) { *n = self.num(*n as i64, u32::MAX as i64, at) as u32; }
    fn value(&mut self, v: &mut Value, at: &'static str) { match v { Value::Sig(s) => self.sig(s, at), Value::Num(n) => self.whole(n, at) } }
    fn cond(&mut self, c: &mut Cond, at: &'static str) { if let Some(s) = &mut c.left { self.sig(s, at); self.value(&mut c.right, at); } }
    /// The pictures in a text.
    fn text(&mut self, t: &mut String, at: &'static str) {
        if !t.contains('[') { return; }
        let l = crate::train_ui::bits(self.p, t);
        if !l.iter().any(|b| matches!(b, crate::train_ui::Bit::Sign(_))) { return; }
        *t = l.into_iter().map(|b| match b { crate::train_ui::Bit::Text(t) => t, crate::train_ui::Bit::Sign(mut s) => { self.sig(&mut s, at); crate::train_ui::token(self.p, s) } }).collect();
    }
    /// A vehicle's filters and requests.
    fn car(&mut self, t: &mut crate::motorpool::Trim) {
        for i in t.only.values_mut() { self.item(i, "a filter"); }
        for a in t.asks.iter_mut().flat_map(|s| &mut s.asks) { self.item(&mut a.item, "a request"); self.count(&mut a.min, "a request"); if let Some(m) = &mut a.max { self.count(m, "the most of a request"); } }
    }
    /// The filters of a wagon, the fuel of a locomotive and the stations and conditions of its schedule.
    fn coach(&mut self, c: &mut crate::train_plans::CoachPlan) {
        use crate::dispatch::{Place, What};
        for i in c.set.sieve.iter_mut().flatten() { self.item(i, "a filter"); }
        for f in &mut c.fuel { self.item(&mut f.0, "the fuel of a train"); self.count(&mut f.1, "the fuel of a train"); }
        for o in &mut c.set.plan.orders {
            if let Place::Named(n) = &mut o.to { self.text(n, "a station of a schedule"); }
            for t in &mut o.waits { match &mut t.what {
                What::Items(k) | What::Fluid(k) | What::AnyFuel(k) | What::AllFuel(k) | What::Circuit(k) => self.cond(k, "a condition of a schedule"),
                What::StopFull(n) | What::StopFree(n) | What::At(n) | What::NotAt(n) => self.text(n, "a station of a schedule"),
                _ => {}
            } }
        }
    }
    fn building(&mut self, ent: Id, set: &mut Settings) {
        if let Some(r) = set.recipe {
            let was = self.p.recipes[r as usize].item; let mut to = was;
            self.item(&mut to, "a recipe");
            if to != was { set.recipe = (0..self.p.recipes.len()).find(|k| self.p.recipes[*k].item == to && self.p.makes(ent, *k)).map(|k| k as u16); }
        }
        let s = &mut set.setup;
        for i in &mut s.filters { self.item(i, "a filter"); }
        for a in &mut s.asks { self.item(&mut a.0, "a request"); self.count(&mut a.1, "a request"); }
        for c in &mut s.caps { self.item(&mut c.0, "a request"); self.count(&mut c.1, "the most of a request"); }
        for l in &mut s.groups { for a in &mut l.asks { self.item(&mut a.item, "a request"); self.count(&mut a.min, "a request"); if let Some(m) = &mut a.max { self.count(m, "the most of a request"); } } }
        if s.hand > 0 { s.hand = self.num(s.hand as i64, i32::MAX as i64, "the hand of an inserter").clamp(1, 255) as u8; }
        if let Some(l) = &mut s.limit { *l = self.num(*l as i64, u32::MAX as i64, "the limit of a chest").min(u16::MAX as i64) as u16; }
        if let Some(h) = &mut s.stop {
            self.text(&mut h.name, "the name of a stop");
            if let Some(l) = &mut h.limit { self.count(l, "the most trains of a stop"); }
            if h.priority != 50 { h.priority = self.num(h.priority as i64, u32::MAX as i64, "the priority of a stop").min(255) as u8; }
        }
        let Some(c) = &mut s.circuit else { return };
        if c.enable || c.ops.iter().any(|o| o.0 == Op::SetResearch) { self.cond(&mut c.cond, "a condition"); }
        if c.robots { self.cond(&mut c.stock, "a condition on the robots' network"); }
        self.sigs(c.ops.iter_mut().map(|o| &mut o.1), "a circuit setting");
        for k in &mut c.sides { self.cond(k, "a condition of a splitter"); }
        self.text(&mut c.note, "a description");
        match &mut c.part {
            Part::None | Part::Switch { .. } => {}
            Part::Arith(a) => { self.value(&mut a.a, "an arithmetic combinator"); self.value(&mut a.b, "an arithmetic combinator"); self.sigs([&mut a.out], "the output of a combinator"); }
            Part::Decide(d) => {
                for k in &mut d.when { self.cond(&mut k.cond, "a decider's condition"); }
                for o in d.then.iter_mut().chain(&mut d.other) { if let Some(s) = &mut o.sig { self.sig(s, "the output of a combinator"); if !o.count { self.whole(&mut o.value, "the output of a combinator"); } } }
            }
            Part::Constant { groups, .. } => for (s, n) in groups.iter_mut().flat_map(|g| g.rows.iter_mut().flatten()) { self.sig(s, "a constant combinator"); self.whole(n, "a constant combinator"); },
            Part::Selector(q) => match q.mode {
                Select::Input => self.value(&mut q.index, "a selector"), Select::Count => self.sigs([&mut q.count], "a selector"), Select::Random => self.whole(&mut q.every, "a selector"),
                Select::Time => self.sigs(&mut q.time, "a selector"), Select::Stack => {}
            },
            Part::Lamp(l) => if l.colors { self.sigs(&mut l.parts, "a lamp"); self.sigs([&mut l.packed], "a lamp"); },
            Part::Speaker(q) => { self.sigs([&mut q.volume_sig, &mut q.icon], "a speaker"); self.text(&mut q.text, "a speaker"); }
            Part::Panel(q) => {
                self.sigs([&mut q.icon], "a display panel"); self.text(&mut q.text, "a display panel");
                for m in &mut q.list { self.cond(&mut m.cond, "a display panel"); self.sigs([&mut m.icon], "a display panel"); self.text(&mut m.text, "a display panel"); }
            }
        }
    }
}
impl Print {
    /// The items, signals and numbers this print is set to, each once, with where it was found first and how often it stands anywhere.
    pub fn asks(&self, p: &Protos) -> BTreeMap<Asked, (&'static str, u32)> {
        let mut m = BTreeMap::new();
        let mut f = |a: Asked, at: &'static str| { m.entry(a).or_insert((at, 0)).1 += 1; a };
        for g in &self.parts { Walk { p, f: &mut f }.building(g.p, &mut g.set.clone()); }
        for c in &self.cars { Walk { p, f: &mut f }.car(&mut c.trim.clone()); }
        for c in &self.coaches { Walk { p, f: &mut f }.coach(&mut c.clone()); }
        m
    }
    pub fn askable(&self, p: &Protos) -> Vec<Asked> { self.asks(p).into_keys().collect() }
    /// The same print with its questions answered.
    pub fn answered(&self, p: &Protos, said: &[Asked]) -> Print {
        let mut d = self.clone(); d.params.clear();
        let to: BTreeMap<Asked, Asked> = self.params.iter().zip(said).map(|(q, a)| (q.what, *a)).collect();
        let mut f = |a: Asked, _: &'static str| to.get(&a).copied().unwrap_or(a);
        for g in &mut d.parts { Walk { p, f: &mut f }.building(g.p, &mut g.set); }
        for c in &mut d.cars { Walk { p, f: &mut f }.car(&mut c.trim); }
        for c in &mut d.coaches { Walk { p, f: &mut f }.coach(c); }
        for i in &mut d.icons { Walk { p, f: &mut f }.item(i, ""); }
        d
    }
}
impl Asked {
    pub fn sig(&self) -> Option<Sig> { match *self { Asked::Item(i) => Some(Sig::Item(i)), Asked::Virt(v) => Some(Sig::Virt(v)), _ => None } }
    /// A signal by the name the strings use.
    pub fn sign_name(&self) -> Option<&'static str> { if let Asked::Virt(v) = self { VIRTUAL.get(*v as usize).map(|s| s.0) } else { None } }
}
