//! Blueprints, books and planners as things in the inventory, in chests and on belts.
mod common;
use common::*;
use millwright::{library::Lib, papers::*, plans::*, session::*, ui::*, world::*};

fn lib(s: &mut Session, l: Lib) { press(s, |a| a == Act::Lib(l), false); }
/// A blueprint of a chest, in the player's library and in the hand.
fn print(s: &mut Session) -> usize {
    put(s, "iron-chest", -6, 3, 0);
    key(s, "alt+b"); drag(s, &["shift"], "left", &[(-7, 2), (-5, 4)]);
    let Tool::Print(i) = s.g.s.player.tool else { panic!("no blueprint") }; i
}
fn free(s: &Session) -> usize { s.g.s.player.inv.iter().position(|k| k.n == 0).unwrap() }
fn papers(s: &Session) -> Vec<Stack> { s.g.s.player.inv.iter().copied().filter(|k| k.n > 0 && s.g.p.paper(k.item).is_some()).collect() }
fn slot(s: &Session, i: Stack) -> usize { s.g.s.player.inv.iter().position(|k| *k == i).unwrap() }

#[test]
fn a_blueprint_is_copied_into_the_inventory_and_used_from_there() {
    let mut s = field();
    let own = print(&mut s);
    key(&mut s, "e"); let i = free(&s); press(&mut s, |a| a == Act::Inv(i), false);
    let t = papers(&s); assert!(t.len() == 1 && s.g.s.player.tool == Tool::None && s.g.s.player.plans.shelf.contains_key(&own), "a copy, and the library keeps its own");
    show(&mut s, "papers");
    // Taken in the hand it is planned with like any other; Q puts it back.
    let i = slot(&s, t[0]); press(&mut s, |a| a == Act::Inv(i), false);
    assert!(papers(&s).is_empty() && s.g.held_print().is_some());
    key(&mut s, "escape"); show(&mut s, "paper-hand"); click(&mut s, &[], "left", 3, 3); assert!(ghost(&s, 3, 3).is_some());
    key(&mut s, "q"); assert_eq!((papers(&s).len(), s.g.s.player.tool), (1, Tool::None));
    // The library's own can be thrown away without harm to it.
    s.g.s.player.plans.throw(own); key(&mut s, "e"); let i = slot(&s, t[0]); press(&mut s, |a| a == Act::Inv(i), true);
    assert_eq!((s.ui.open, s.ui.draft_of), (Open::Draft, s.g.p.paper(t[0].item)));
}
#[test]
fn it_lies_in_chests_and_goes_along_on_belts_with_inserters() {
    let mut s = field();
    print(&mut s);
    let a = put(&mut s, "iron-chest", 2, 0, 0); let b = put(&mut s, "iron-chest", 6, 0, 0);
    put(&mut s, "burner-inserter", 3, 0, 1); put(&mut s, "transport-belt", 4, 0, 1); put(&mut s, "burner-inserter", 5, 0, 1);
    for (x, _) in [(3, 0), (5, 0)] { let id = s.g.s.world.id_at(s.g.s.player.tile().0 + x, s.g.s.player.tile().1); let c = s.g.p.item("coal"); s.g.insert(id, c, 5, true); }
    s.ui.show(Open::Entity(a));
    press(&mut s, |a| a == Act::Ent(SlotRef::Slot(4)), false);
    let t = Stack { n: 1, ..s.g.s.world.get(a).unwrap().slots[4] }; assert!(s.g.p.paper(t.item).is_some());
    key(&mut s, "escape");
    s.run(900);
    assert!(s.g.s.world.get(b).unwrap().slots.contains(&t), "the same sheet on the other side");
    let i = s.g.p.paper(t.item).unwrap(); assert_eq!(s.g.s.player.plans.shelf[&i].kind(), 0);
    // It survives a save.
    let l = Session::load(&s.save()).unwrap(); assert!(l.g.s.world.get(b).unwrap().slots.contains(&t) && l.g.s.player.plans.shelf.contains_key(&i));
    // When the chest goes, so does the sheet.
    s.g.s.world.remove(b); s.g.forget_papers(); assert!(!s.g.s.player.plans.shelf.contains_key(&i));
}
#[test]
fn a_thing_goes_into_books_and_libraries() {
    let mut s = field();
    let own = print(&mut s);
    key(&mut s, "e"); let i = free(&s); press(&mut s, |a| a == Act::Inv(i), false); let t = papers(&s)[0];
    // A book out of the library, laid into the inventory too.
    key(&mut s, "b"); lib(&mut s, Lib::NewBook); lib(&mut s, Lib::Into(None));
    let book = *s.g.s.player.plans.shelf.iter().find(|k| k.1.kind() == 3).unwrap().0;
    press(&mut s, |a| a == Act::Take(book), false); key(&mut s, "e"); let i = free(&s); press(&mut s, |a| a == Act::Inv(i), false);
    let b = *papers(&s).iter().find(|k| **k != t).unwrap(); let bi = s.g.p.paper(b.item).unwrap();
    // The blueprint onto the book: it is in there now, and the thing is gone.
    let i = slot(&s, t); press(&mut s, |a| a == Act::Inv(i), false); let i = slot(&s, b); press(&mut s, |a| a == Act::Inv(i), false);
    assert_eq!(papers(&s), [b]);
    let l = &s.g.s.player.plans; let inside = l.sheets_in(Some(bi)); assert!(inside.len() == 1 && inside[0] >= INSIDE && l.shelf.contains_key(&own));
    // The book in the hand, put down in the library with all that is in it.
    let i = slot(&s, b); press(&mut s, |a| a == Act::Inv(i), false); key(&mut s, "b"); lib(&mut s, Lib::Here); show(&mut s, "paper-library");
    assert!(papers(&s).is_empty() && s.g.s.player.hand.n == 0 && s.g.s.player.tool == Tool::None);
    let l = &s.g.s.player.plans; assert!(l.shelf.keys().all(|k| region(*k) == 1)); assert_eq!(l.shelf.len(), 4);
}
#[test]
fn throwing_a_thing_away_in_its_window_empties_its_slot() {
    let mut s = field();
    print(&mut s);
    key(&mut s, "e"); let i = free(&s); press(&mut s, |a| a == Act::Inv(i), false); let t = papers(&s)[0];
    let i = slot(&s, t); press(&mut s, |a| a == Act::Inv(i), true); press(&mut s, |a| a == Act::DropDraft, false);
    assert!(papers(&s).is_empty());
}
#[test]
fn there_is_room_for_forty_of_a_kind() {
    let mut s = field();
    let own = print(&mut s);
    for _ in 0..EACH { let t = s.g.as_thing(own).unwrap(); let p = s.g.p.clone(); assert_eq!(s.g.s.player.stow(&p, t), 1); }
    assert!(s.g.as_thing(own).is_none());
    s.g.s.player.inv.iter_mut().find(|k| s.g.p.paper(k.item).is_some()).unwrap().n = 0;
    assert!(s.g.as_thing(own).is_some(), "one that is gone makes room");
}
