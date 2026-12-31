//! The list of all controls, on three pages.
use crate::ui::*;
use crate::windows::*;

type Row = (&'static str, &'static str);
const PAGES: [&str; 3] = ["Moving and building", "Windows and items", "Plans, map and fighting"];
const WORLD: [Row; 27] = [("W A S D", "Walk, or drive; at a fork in the track A and D choose the way"), ("Enter", "Get into the vehicle or train next to you, or out"), ("Left click", "Open a building, or build what is in your hand; hold and drag for a row"), ("Right click (hold)", "Mine ore, trees, rocks and buildings"),
    ("Q", "Empty your hand, or take one like what is under the pointer"), ("R, Shift+R", "Turn what is in your hand or under the pointer"), ("H, V", "Flip it sideways, or top to bottom"), ("F (hold)", "Pick up things on the ground and belts near you"), ("Z", "Drop one from your hand: on the ground, a belt, into a machine"), ("Mouse wheel", "Zoom; all the way out is the map"), ("Alt", "Show or hide what machines make"), ("- and =", "With floor or landfill in hand: size of the patch"),
    ("", ""), ("Ctrl+click", "On a building: put in what you hold, or take what it made"), ("Ctrl+right click", "The same with half of it"), ("Ctrl+drag", "The same for every building you pass over"), ("Shift+right click", "Copy the settings of a building or vehicle"), ("Shift+left click", "Paste them on another; on a pole, take its wires off"),
    ("", ""), ("Click a pole", "Power of its network"), ("Alt+C, Alt+R, Alt+G", "Copper, red and green wire: click one thing, then the next"),
    ("", ""), ("Drag from a rail", "With rails in hand: lay track along the way, turns as well"), ("J, K", "Couple a train to the one next to it; take the car you point at off its train"), ("O", "All trains"), ("", ""), ("Esc", "Close a window; with none open, the menu")];
const WINDOWS: [Row; 27] = [("E", "Inventory and crafting; closes any window"), ("F1, F2, F3", "The character's requests, abilities, crafting"), ("T", "Technologies.  Double-click or Shift+click one: queue it.  Ctrl+Shift+click: put it first"), ("P", "Graphs of what is made and used, power, kills and pollution"), ("L", "Logistic networks"), ("Alt+click", "Read all about the thing under the pointer, in the world or in a slot"), ("Alt+left, Alt+right", "Back to the window before, and forward again"), ("Ctrl+F", "Search in a window, or on the map"),
    ("", ""), ("Click a slot", "Take the stack, or put it down.  Right-click: half, or put one"), ("Shift+click a slot", "Move the stack to the other side.  Right-click: half"), ("Ctrl+click a slot", "Move all of that item; on an empty slot, everything.  Right-click: half"), ("Middle click a slot", "Keep it for one kind of thing.  Shift+right, Shift+left click: copy that"), ("Right-click armor", "In the inventory or worn: its equipment grid"), ("Click a recipe", "Make one.  Right-click: five.  Shift+click: all you can"),
    ("", ""), ("1 to 0", "Take the item on the top quickbar.  With Ctrl: on the second one"), ("Shift+1 to 0", "Choose which of ten quickbars is on top"), ("X", "Swap the quickbars"), ("Click a slot there", "Empty: set it to what you hold, or choose an item"), ("Middle click there", "Clear it"), ("The three dots", "Beside the shortcut bar: which buttons it shows, and in what order"),
    ("", ""), ("The bell", "Which alerts to show.  Click an alert to look there"), ("Shift+Alt+wheel", "On the small map: closer or wider"), ("Esc, then Settings", "Other keys, one to four quickbars and other preferences"), ("", "")];
const PLANS: [Row; 27] = [("Ctrl+C, Ctrl+X", "Copy or cut: drag over an area"), ("Ctrl+V", "Paste as ghosts.  Shift: build around obstacles.  Shift+wheel: earlier copies"), ("Alt+B, B", "New blueprint (Shift+drag: no window); the library.  Sheets fit in any slot"), ("Alt+D, Alt+U", "Mark for removal, for upgrade.  Shift+drag: unmark.  Right-drag: turned round"), ("Ctrl+Z, Ctrl+Y", "Undo, redo"), ("Shift+left click", "With a building in hand: place a ghost of it"), ("Ctrl+Shift+click", "The same, marking what is in the way for removal"),
    ("Ghosts", "Plans: robots build them, or build on them yourself"), ("Red crosses", "Marked for removal: robots take them away, or mine them yourself"), ("Yellow arrows", "Marked for upgrade: robots do it, or build the better one on top"), ("Alt+F, Alt+L", "Personal roboport, personal logistics on or off"),
    ("", ""), ("M or Tab", "Map.  Drag or W A S D: move.  Wheel in: the world itself, from afar"), ("Right click there", "Name the place with a tag.  Drag a tag to move it"), ("Alt+right click", "Pin a building or place to the edge of the screen, or take the pin off"),
    ("", ""), ("Space", "Shoot the enemy nearest the pointer.  With Shift: only what is under it"), ("C", "Next gun.  Shift+click a gun or magazine to load it"), ("Right click", "Throw the grenade or capsule in your hand, or eat the fish"), ("Alt+T, Alt+Y", "Artillery remote: click a target.  Discharge remote: right-click"), ("Alt+A", "Spidertron remote: drag over them, right-click a place.  A quickbar slot keeps it"), ("Alt+E", "Exoskeletons on or off"), ("", ""), ("", ""), ("", ""), ("", ""), ("", "")];

impl Ui {
    pub fn help(&self, v: &mut Vec<Elem>) {
        let (w, h) = (700, 612);
        // Right of the messages.
        let (x, y) = ((self.w - w) / 2 + 56, 6);
        panel(v, R::new(x, y, w, h), "Controls");
        v.push(close(x + w - 4, y));
        for (k, t) in PAGES.iter().enumerate() { v.push(Elem::Tab { r: R::new(x + 12 + k as i32 * 226, y + 40, 222, 28), text: (*t).into(), act: Act::HelpPage(k as u8), on: self.more.help as usize == k }); }
        let mut yy = y + 78;
        for (k, t) in [&WORLD, &WINDOWS, &PLANS][self.more.help as usize % 3] { if k.is_empty() { yy += 8; continue; } label(v, x + 16, yy, 12, true, TEXT, self.more.bound.named(k)); label(v, x + 170, yy, 12, false, SOFT, self.more.bound.hint(t)); yy += 21; }
    }
}
