//! The window of the logistic networks (L): what each has, how busy its robots are, and what is still asked for.
use crate::proto::*;
use crate::sim::Game;
use crate::ui::*;
use crate::windows::*;
use crate::world::*;
use std::collections::BTreeMap;

const ROLES: [(Role, &str); 5] = [(Role::Passive, "passive provider"), (Role::Active, "active provider"), (Role::Storage, "storage"), (Role::Buffer, "buffer"), (Role::Requester, "requester")];

impl Game {
    /// What chests of a network ask for and do not have, with the least first by item.
    pub fn robot_wants(&self, net: usize) -> Vec<(Id, u32)> {
        let mut m: BTreeMap<Id, u32> = BTreeMap::new();
        for (id, _) in self.layout.robots.chests.iter().filter(|c| c.1 == net) {
            let e = self.s.world.get(*id).unwrap();
            if !self.p.ents[e.p as usize].role.map_or(false, |r| r.asks()) { continue; }
            let mut least: BTreeMap<Id, u32> = BTreeMap::new();
            for a in e.setup.wanted() { *least.entry(a.item).or_insert(0) += a.min; }
            for (i, n) in least { let have: u32 = e.slots.iter().filter(|s| s.n > 0 && s.item == i).map(|s| s.n).sum(); if n > have { *m.entry(i).or_insert(0) += n - have; } }
        }
        let mut v: Vec<_> = m.into_iter().collect(); v.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0)); v
    }
}
impl Ui {
    /// The network the window shows: the chosen one, or the one the character stands in.
    pub fn net_shown(&self, g: &Game) -> usize { self.more.net.or(g.my_net()).unwrap_or(0).min(g.layout.robots.n.saturating_sub(1)) }
    pub fn networks(&self, g: &Game, v: &mut Vec<Elem>) {
        let (x, y) = self.place(820, 520);
        panel(v, R::new(x, y, 820, 520), "Logistic networks");
        v.push(close(x + 816, y));
        let l = &g.layout.robots;
        if l.n == 0 { label(v, x + 16, y + 50, 13, false, SOFT, "There is no roboport yet. A roboport makes a network, and roboports whose orange areas touch share one."); return; }
        let at = self.net_shown(g);
        let my = g.my_net();
        // As many as fit, with the chosen one among them.
        let from = at.saturating_sub(12).min(l.n.saturating_sub(14));
        for (k, n) in (from..l.n).take(14).enumerate() {
            let ports = l.ports.iter().filter(|o| o.net == n).count();
            v.push(Elem::Tab { r: R::new(x + 12, y + 44 + k as i32 * 32, 210, 28), text: format!("Network {}: {} roboport{}{}", n + 1, ports, if ports == 1 { "" } else { "s" }, if my == Some(n) { ", here" } else { "" }), act: Act::Net(n), on: n == at });
        }
        let cx = x + 238;
        let [b, c] = g.robot_count(at);
        label(v, cx, y + 46, 13, true, TEXT, format!("Construction robots: {} of {} free", b.0, b.1));
        label(v, cx, y + 66, 13, true, TEXT, format!("Logistic robots: {} of {} free", c.0, c.1));
        let mut n = [0; 5];
        for (id, _) in l.chests.iter().filter(|q| q.1 == at) { let r = g.p.ents[g.s.world.get(*id).unwrap().p as usize].role; if let Some(k) = ROLES.iter().position(|q| Some(q.0) == r) { n[k] += 1; } }
        let list: Vec<String> = ROLES.iter().zip(n).filter(|q| q.1 > 0).map(|(r, n)| format!("{n} {}", r.1)).collect();
        label(v, cx, y + 88, 12, false, SOFT, if list.is_empty() { "No logistic chests".into() } else { format!("Chests: {}", list.join(", ")) });
        v.push(Elem::Button { r: R::new(x + 664, y + 44, 140, 28), text: "Show on the map".into(), act: Act::NetShow, on: true });
        let grid = |v: &mut Vec<Elem>, y0: i32, rows: usize, name: &str, none: &str, list: Vec<(Id, u32)>| {
            label(v, cx, y0, 12, true, SOFT, if list.len() > rows * 14 { format!("{name} (the {} largest of {})", rows * 14, list.len()) } else { name.into() });
            if list.is_empty() { label(v, cx, y0 + 22, 12, false, SOFT, none); }
            for (k, (i, n)) in list.into_iter().take(rows * 14).enumerate() { v.push(Elem::Slot { r: R::new(cx + k as i32 % 14 * (S + 1), y0 + 20 + k as i32 / 14 * (S + 1), S, S), item: Some(i), n, act: Act::Panel, dim: false, mark: false }); }
        };
        grid(v, y + 114, 5, "In the chests, for robots to take", "Nothing", g.robot_stock(at));
        grid(v, y + 352, 3, "Asked for and not there yet", "Everything asked for is there", g.robot_wants(at));
    }
    /// Go and look at the open network's first roboport.
    pub fn net_go(&mut self, g: &Game) { let n = self.net_shown(g); if let Some(o) = g.layout.robots.ports.iter().find(|o| o.net == n) { self.look_at(g, o.cx * T / 2, o.cy * T / 2); } }
}
