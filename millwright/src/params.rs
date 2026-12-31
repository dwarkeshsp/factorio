//! What a blueprint can ask for each time it is placed: every item, signal and number its buildings are set to, and the pictures in their texts.
use crate::circuits::{Cond, Op, Part, Select, Sig, Value, VIRTUAL};
use crate::plans::{Asked, Param, Print, Settings};
use crate::proto::*;
use std::collections::BTreeMap;

/// Goes over the settings of a building: each is shown to `f`, with a word on where it stands, and becomes what `f` gives back. Those that say whether something is left answer no when it became nothing.
struct Walk<'a> { p: &'a Protos, f: &'a mut dyn FnMut(Asked, &'static str) -> Asked }
impl Walk<'_> {
    fn item(&mut self, i: &mut Id, at: &'static str) -> bool { match (self.f)(Asked::Item(*i), at) { Asked::Item(j) => *i = j, Asked::Nothing => return false, _ => {} } true }
    fn sig(&mut self, s: &mut Sig, at: &'static str) -> bool {
        if s.logic() { return true; }
        match (self.f)(match *s { Sig::Item(i) => Asked::Item(i), Sig::Virt(v) => Asked::Virt(v) }, at) { Asked::Item(i) => *s = Sig::Item(i), Asked::Virt(v) => *s = Sig::Virt(v), Asked::Nothing => return false, _ => {} }
        true
    }
    fn sigs<'b>(&mut self, l: impl IntoIterator<Item = &'b mut Option<Sig>>, at: &'static str) { for o in l { if let Some(s) = o { if !self.sig(s, at) { *o = None; } } } }
    fn num(&mut self, n: i64, most: i64, at: &'static str) -> i64 { if let Asked::Count(m) = (self.f)(Asked::Count(n), at) { m.clamp(if most > i32::MAX as i64 { 0 } else { -most - 1 }, most) } else { n } }
    fn whole(&mut self, n: &mut i32, at: &'static str) { *n = self.num(*n as i64, i32::MAX as i64, at) as i32; }
    fn count(&mut self, n: &mut u32, at: &'static str) { *n = self.num(*n as i64, u32::MAX as i64, at) as u32; }
    fn value(&mut self, v: &mut Value, at: &'static str) { match v { Value::Sig(s) => if !self.sig(s, at) { *v = Value::Num(0); }, Value::Num(n) => self.whole(n, at) } }
    fn cond(&mut self, c: &mut Cond, at: &'static str) { if let Some(s) = &mut c.left { let left = self.sig(s, at); self.value(&mut c.right, at); if !left { c.left = None; } } }
    /// The pictures in a text.
    fn text(&mut self, t: &mut String, at: &'static str) {
        if !t.contains('[') { return; }
        let l = crate::train_ui::bits(self.p, t);
        if !l.iter().any(|b| matches!(b, crate::train_ui::Bit::Sign(_))) { return; }
        *t = l.into_iter().map(|b| match b { crate::train_ui::Bit::Text(t) => t, crate::train_ui::Bit::Sign(mut s) => if self.sig(&mut s, at) { crate::train_ui::token(self.p, s) } else { String::new() } }).collect();
    }
    /// A vehicle's filters and requests.
    fn car(&mut self, t: &mut crate::motorpool::Trim) {
        t.only.retain(|_, i| self.item(i, "a filter"));
        for s in &mut t.asks { self.requests(&mut s.asks); }
    }
    fn requests(&mut self, l: &mut Vec<crate::personal::Ask>) { l.retain_mut(|a| { let left = self.item(&mut a.item, "a request"); self.count(&mut a.min, "a request"); if let Some(m) = &mut a.max { self.count(m, "the most of a request"); } left }); once(l, |a| a.item, |a, b| { a.min = a.min.max(b.min); a.max = a.max.zip(b.max).map(|m| m.0.max(m.1)); }); }
    /// The filters of a wagon, the fuel of a locomotive and the stations and conditions of its schedule.
    fn coach(&mut self, c: &mut crate::train_plans::CoachPlan) {
        use crate::dispatch::{Place, What};
        for o in &mut c.set.sieve { if let Some(i) = o { if !self.item(i, "a filter") { *o = None; } } }
        c.fuel.retain_mut(|f| { let left = self.item(&mut f.0, "the fuel of a train"); self.count(&mut f.1, "the fuel of a train"); left });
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
            if !self.item(&mut to, "a recipe") { set.recipe = None; }
            else if to != was { set.recipe = (0..self.p.recipes.len()).find(|k| self.p.recipes[*k].item == to && self.p.makes(ent, *k)).map(|k| k as u16); }
        }
        let s = &mut set.setup;
        s.filters.retain_mut(|i| self.item(i, "a filter"));
        s.asks.retain_mut(|a| { let left = self.item(&mut a.0, "a request"); self.count(&mut a.1, "a request"); left });
        s.caps.retain_mut(|c| { let left = self.item(&mut c.0, "a request"); self.count(&mut c.1, "the most of a request"); left });
        // A request without a most has none after joining either.
        let free: Vec<Id> = s.asks.iter().map(|a| a.0).filter(|i| s.asks.iter().filter(|a| a.0 == *i).count() > s.caps.iter().filter(|c| c.0 == *i).count()).collect(); s.caps.retain(|c| !free.contains(&c.0));
        once(&mut s.filters, |i| *i, |_, _| {}); once(&mut s.asks, |a| a.0, |a, b| a.1 = a.1.max(b.1)); once(&mut s.caps, |c| c.0, |a, b| a.1 = a.1.max(b.1));
        for l in &mut s.groups { self.requests(&mut l.asks); }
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
                for o in d.then.iter_mut().chain(&mut d.other) { if let Some(s) = &mut o.sig { let left = self.sig(s, "the output of a combinator"); if !o.count { self.whole(&mut o.value, "the output of a combinator"); } if !left { o.sig = None; } } }
            }
            Part::Constant { groups, .. } => for o in groups.iter_mut().flat_map(|g| g.rows.iter_mut()) { if let Some((s, n)) = o { let left = self.sig(s, "a constant combinator"); self.whole(n, "a constant combinator"); if !left { *o = None; } } },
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
/// Two parameters answered alike leave one row, with the larger number: they are not added up.
fn once<A: Clone>(l: &mut Vec<A>, of: impl Fn(&A) -> Id, join: impl Fn(&mut A, &A)) {
    let mut k = 0;
    while k < l.len() { match (0..k).find(|j| of(&l[*j]) == of(&l[k])) { Some(j) => { let b = l.remove(k); join(&mut l[j], &b); } None => k += 1 } }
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
    /// What a machine could be told to make in place of an item: whatever all the machines set to it can make. None if no recipe is asked for.
    pub fn makeable(&self, p: &Protos, i: Id) -> Option<Vec<Id>> {
        let on: std::collections::BTreeSet<Id> = self.parts.iter().filter(|g| g.set.recipe.map_or(false, |r| p.recipes[r as usize].item == i)).map(|g| g.p).collect();
        (!on.is_empty()).then(|| (0..p.items.len() as Id).filter(|j| on.iter().all(|e| (0..p.recipes.len()).any(|r| p.recipes[r].item == *j && p.makes(*e, r)))).collect())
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
        d.icons.retain_mut(|i| Walk { p, f: &mut f }.sig(i, ""));
        d
    }
}
/// The questions in a new order: `to` says where each goes, or that it is gone. What follows from another goes on following it, if that still comes first.
pub fn renumber(l: &mut Vec<Param>, to: &dyn Fn(usize) -> Option<usize>) {
    let old = std::mem::take(l);
    let mut new: Vec<(usize, Param)> = old.into_iter().enumerate().filter_map(|(k, q)| to(k).map(|t| (t, q))).collect();
    new.sort_by_key(|x| x.0);
    for (k, mut q) in new {
        q.of = q.of.and_then(|(o, n)| to(o).filter(|t| *t < k).map(|t| (t, n)));
        // The stack size of a question's item goes by its number.
        let mut out = String::new(); let mut word = String::new();
        for c in q.formula.chars().map(Some).chain([None]) {
            if let Some(c) = c.filter(|c| c.is_alphanumeric() || *c == '_') { word.push(c); continue; }
            match word.to_lowercase().strip_prefix('p').and_then(|w| w.strip_suffix("_s")).and_then(|w| w.parse::<usize>().ok()) { Some(o) => out += &to(o).map_or("p_s".to_string(), |t| format!("p{t}_s")), None => out += &word }
            word.clear(); out.extend(c);
        }
        q.formula = out;
        l.push(q);
    }
}
impl Asked {
    pub fn sig(&self) -> Option<Sig> { match *self { Asked::Item(i) => Some(Sig::Item(i)), Asked::Virt(v) => Some(Sig::Virt(v)), _ => None } }
    /// A signal by the name the strings use.
    pub fn sign_name(&self) -> Option<&'static str> { if let Asked::Virt(v) = self { VIRTUAL.get(*v as usize).map(|s| s.0) } else { None } }
}
