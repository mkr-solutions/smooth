//! The mouse and the keyboard.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::overlay::{stays, Cargo, Panel, Side, Slot};
use crate::state::*;
use crate::surface::{Place, Poke};
use crate::ui::Role;
use crate::uia::Ask;
use crate::views::topic;
use crate::win::{self, Button, Ev};
use smooth_core::config::{Bar, Corner, Island};
use smooth_core::edit::{Move, TextBox};
use smooth_core::i18n::tr;
use smooth_core::layout::drop_index;
use smooth_core::tasks::{folder_id, shift};
use smooth_core::{rect, Rect};
use smooth_platform::{audio, clipboard, keys, taskbar, util, wins};
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

/// What the held mouse button is doing. Screens are given by their input window.
pub enum Grab {
    None,
    /// Pressed on a place; it counts when released on the same one.
    Press {
        win: isize,
        slot: Slot,
        place: Place,
        label: String,
        button: Button,
        x: f32,
        y: f32,
        drag: Option<String>,
        take: Option<Take>,
    },
    /// The slider and its box, and whether it is one of the thick ones.
    Slide(Slide, Rect, bool),
    Text(Field, Slot),
    /// An app or a folder being moved along the bar.
    App(String, isize),
    /// An app being moved inside its folder.
    Inside(String, isize),
    Island(Island),
    /// A row of a list in the settings, on its way to another place in it.
    Row(String),
    /// An app that is pinned in Start, on its way to another place among them.
    Pin(String, Slot),
    /// A window hanging on the pointer by its picture.
    Window,
}

impl Grab {
    pub fn moves_app(&self) -> bool {
        matches!(self, Grab::App(..) | Grab::Inside(..))
    }
}

/// How close to the middle of an app another one has to be held, and for how long, until they come together.
const OVER: f32 = 10.0;
const HOLD: u64 = 220;
/// How long the pointer is at a docked pill before it opens: longer than it takes to pass by.
const OPEN: u64 = 70;
/// How far out of its folder an app has to be dragged to leave it.
const OUT: f32 = 14.0;
/// Pointer travel that turns a click into a drag.
const APP_DRAG: f32 = 5.0;
const ISLAND_DRAG: f32 = 9.0;
const TAKE_DRAG: f32 = 6.0;
/// A click on a preview may be a hurried one.
const WINDOW_DRAG: f32 = 14.0;
/// How far beside its island something has to be to have left it.
const AWAY: f32 = 24.0;
/// How far one notch of the wheel scrolls.
const NOTCH: f32 = 92.0;

impl App {
    fn index(&self, win: isize) -> Option<usize> {
        self.screens.iter().position(|s| s.input == win)
    }

    pub fn input(&mut self, e: Ev) {
        match e {
            Ev::Move(h, x, y) => self.moved(h, x, y),
            Ev::Leave(h) if self.screens.iter().any(|s| s.corners.contains(&Some(h))) => {
                if !self.run.hands_off {
                    self.in_corner();
                }
            }
            Ev::Leave(h) => {
                // Automatic checks only pretend to have a pointer, so Windows says it is not here.
                if matches!(self.grab, Grab::None) && !self.run.hands_off {
                    if let Some(n) = self.index(h) {
                        self.point(n, None);
                    }
                }
            }
            Ev::Press(h, b, x, y) => self.press(h, b, x, y),
            Ev::Release(h, b, x, y) => self.release(h, b, x, y),
            // Letting go ourselves also reports this, perhaps after the next press.
            Ev::Lost if !win::captured() => self.let_go(),
            Ev::Wheel(h, d, x, y) => self.wheel(h, d, x, y),
            Ev::Key(k) => self.key_down(k),
            Ev::Char(c) => self.typed(c),
            Ev::Ime(ime) => self.ime(ime),
            _ => {}
        }
    }

    // The mouse.

    /// The pointer moved on screen `n`; if the bar is away, see whether it is being called.
    fn at_the_edge(&mut self, n: usize) {
        if self.screens[n].side == Side::Here || self.waiting(Tick::Reveal) {
            return;
        }
        // While the bar is away, a panel in the middle of the screen hears the pointer too.
        if !self.at_edge(&self.screens[n]) {
            return;
        }
        let beckon = self.beckon(&self.screens[n]);
        let Some(wait) = beckon.calls() else { return };
        // No light over a film before it is sure that the bar was meant.
        if !beckon.full {
            let x = self.screens[n].point(self.last.0 - self.screens[n].m.x, 0).0;
            self.screens[n].touched(&self.st, self.motion, x);
        }
        self.after(Tick::Reveal, wait);
    }
    /// The corner of a screen the pointer is in, if something happens there.
    fn hot_corner(&self) -> Option<(usize, usize, Corner)> {
        let (x, y) = self.pointer();
        self.screens.iter().enumerate().find_map(|(n, s)| {
            let (i, c) = self.st.cfg.general.corners.at(x - s.m.x, y - s.m.y, s.m.w, s.m.h, s.corner_reach())?;
            Some((n, i, c))
        })
    }
    /// The pointer moved. True if it is in a corner where something happens, which then is all that this means.
    fn in_corner(&mut self) -> bool {
        let Some((n, i, _)) = self.hot_corner() else {
            self.cornered = None;
            self.cancel(Tick::Corner);
            return false;
        };
        let key = (self.screens[n].m.id, i);
        if self.cornered != Some(key) && !self.waiting(Tick::Corner) {
            self.cornered = None;
            if let Some(wait) = self.beckon(&self.screens[n]).corner(self.st.cfg.general.corners.wait()) {
                self.after(Tick::Corner, wait);
            }
        }
        true
    }
    /// It stayed there. Somebody who carries a window to the corner means the window.
    pub fn corner(&mut self) {
        let Some((n, i, c)) = self.hot_corner() else { return };
        let carrying = !self.run.hands_off && [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON].into_iter().any(util::pressed);
        if carrying || self.beckon(&self.screens[n]).corner(0).is_none() {
            return;
        }
        let m = self.screens[n].m.id;
        self.cornered = Some((m, i));
        match c {
            Corner::Nothing => {}
            Corner::Desktop => self.show_desktop(),
            Corner::Windows => self.overview(None),
            Corner::TaskView => {
                self.close(false);
                keys::all_windows();
            }
            Corner::Start if self.panel() == Some(&What::Start) => self.close(true),
            Corner::Start => self.open(What::Start, Some(m), None),
            Corner::Lock => util::session::lock(),
        }
    }
    fn moved(&mut self, h: isize, sx: i32, sy: i32) {
        let pos = (sx, sy);
        if self.screens.iter().any(|s| s.corners.contains(&Some(h))) {
            self.last = pos;
            self.in_corner();
            return;
        }
        let Some(n) = self.index(h) else { return };
        self.last = pos;
        if self.in_corner() {
            return;
        }
        if self.switch_cursor.is_some() && pointer_moved(&mut self.switch_cursor, pos) && matches!(self.hover, Some((_, Slot::Sheet, _))) {
            // Re-evaluate hover if a synthetic move already cached the spot under the still cursor.
            self.hover = None;
        }
        if matches!(self.grab, Grab::Window) {
            return self.haul();
        }
        self.at_the_edge(n);
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        match &self.grab {
            Grab::None => {
                self.point(n, Some((x, y)));
                self.point_clip();
            }
            Grab::Press { slot, place, x: px, y: py, take: Some(what), button: Button::Left, .. } => {
                if (x - px).hypot(y - py) > TAKE_DRAG {
                    let (what, slot, place, scale) = (what.clone(), *slot, *place, self.screens[n].scale);
                    self.grab = Grab::None;
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                    self.point(n, None);
                    self.take_out(what, scale);
                }
            }
            Grab::Press { slot, place, x: px, y: py, drag, button, .. } => {
                let far = (x - px).hypot(y - py);
                if *button != Button::Left {
                    return;
                }
                match (slot, drag.clone()) {
                    // Start may be a panel of its own or what the pill has grown into: the app says what it is.
                    (slot, Some(key)) if far > APP_DRAG && self.panel() == Some(&What::Start) && smooth_core::config::is_start_key(&key) => {
                        let (slot, place) = (*slot, *place);
                        self.hide_tip();
                        self.feel(n, slot, place, None);
                        self.st.held_row = Some(key.clone());
                        self.grab = Grab::Pin(key, slot);
                        self.dirty |= topic::VIEW;
                        self.drag_pin(n, x, y);
                    }
                    (Slot::Bar(i), Some(key)) if far > APP_DRAG => {
                        let (i, place) = (*i, *place);
                        self.hide_tip();
                        self.squeeze(n, Slot::Bar(i), false);
                        self.feel(n, Slot::Bar(i), place, None);
                        self.grab = Grab::App(key, h);
                        self.drag_app(n, x);
                    }
                    (Slot::Sheet, Some(key)) if far > APP_DRAG => {
                        // A row of a list in the settings is taken to another place in it.
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Sheet, place, None);
                        self.st.held_row = Some(key.clone());
                        self.grab = Grab::Row(key);
                        self.dirty |= topic::VIEW;
                        self.drag_row(n, y);
                    }
                    (Slot::Pop, Some(key)) if far > APP_DRAG => {
                        let place = *place;
                        self.hide_tip();
                        self.feel(n, Slot::Pop, place, None);
                        self.set_field(None);
                        self.grab = Grab::Inside(key, h);
                        self.drag_inside(n, x, y);
                    }
                    (Slot::Bar(i), None) if far > ISLAND_DRAG && self.can_arrange(n, *i) => {
                        let i = *i;
                        let place = *place;
                        self.hide_tip();
                        self.squeeze(n, Slot::Bar(i), false);
                        self.feel(n, Slot::Bar(i), place, None);
                        self.grab = Grab::Island(i);
                        self.drag_island(n, i, x);
                    }
                    (Slot::Pop, None) if far > WINDOW_DRAG && matches!(self.panel(), Some(What::Windows(_))) => {
                        let (place, px, py) = (*place, *px, *py);
                        let Some((Act::Window(win), r)) = self.screens[n].spot(Slot::Pop, place).map(|(s, r)| (s.act.clone(), r)) else { return };
                        let home = self.screens[n].nest(&self.st).unwrap_or_default();
                        self.feel(n, Slot::Pop, place, None);
                        self.close(false);
                        self.point(n, None);
                        // An earlier press does not count.
                        util::pressed(VK_ESCAPE);
                        self.grab = Grab::Window;
                        self.shown.cargo = Some(Cargo { win, at: self.last, grip: (px - r.x, py - r.y), home, to: None });
                        self.haul();
                    }
                    _ => {}
                }
            }
            Grab::Slide(s, r, thick) => {
                let (s, r, thick) = (s.clone(), *r, *thick);
                self.slide(&s, r, thick, x);
            }
            Grab::Text(f, slot) => {
                let (f, slot) = (*f, *slot);
                self.place_caret(n, slot, f, x, true);
            }
            // Taken out of its island, a folder brings the others along.
            Grab::App(key, _) if self.holder(key) == Island::Folders && self.beside(n, Island::Folders, x) && self.can_arrange(n, Island::Folders) => {
                self.drop_app(n, &key.clone());
                self.grab = Grab::Island(Island::Folders);
                self.drag_island(n, Island::Folders, x);
            }
            Grab::App(..) => self.drag_app(n, x),
            Grab::Inside(..) => self.drag_inside(n, x, y),
            Grab::Island(i) => {
                let i = *i;
                self.drag_island(n, i, x);
            }
            Grab::Row(_) => self.drag_row(n, y),
            Grab::Pin(..) => self.drag_pin(n, x, y),
            Grab::Window => {}
        }
    }

    /// The tile that is held goes where the pointer is: beyond the middle of another one it takes its place, and those
    /// between move up by one. Held over the middle of another for a moment, an app is marked to join it: let go there,
    /// the two are a folder. Out of an open folder, above its apps, it leaves the folder.
    fn drag_pin(&mut self, n: usize, x: f32, y: f32) {
        use smooth_core::config::{is_start_key, start_tile};
        use smooth_core::layout::{cell_at, over, Over};
        let Grab::Pin(key, slot) = &self.grab else { return };
        let (key, slot) = (key.clone(), *slot);
        let cells: Vec<(String, Rect)> = self.screens[n].rows(slot).into_iter().filter(|c| is_start_key(&c.0)).collect();
        let inside = crate::views::start::opened(&self.st).is_some();
        if inside && cells.iter().map(|c| c.1.y).reduce(f32::min).is_some_and(|top| y < top) {
            self.pin_over(None);
            if let Some(app) = start_tile(&key).map(String::from) {
                self.set(|c| c.bar.start_take_out(&app));
            }
            self.st.start_folder = None;
            self.dirty |= topic::VIEW | topic::APPS;
            return;
        }
        let (Some(from), Some(to)) = (cells.iter().position(|c| c.0 == key), cell_at(&cells, x, y).and_then(|k| cells.iter().position(|c| c.0 == k))) else {
            return self.pin_over(None);
        };
        if from == to {
            return self.pin_over(None);
        }
        let (me, it) = (cells[from].1, cells[to].1);
        // A folder does not go into another one, and within a folder there is nothing to come together.
        let alone = inside || start_tile(&key).is_some_and(|t| folder_id(t).is_some());
        match over(it, x, to > from, (me.y - it.y).abs() < 1.0) {
            Over::Onto if !alone => self.pin_over(Some(cells[to].0.clone())),
            Over::Passing => self.pin_over(None),
            _ => {
                self.pin_over(None);
                let onto = cells[to].0.clone();
                // Until now they may have been the ones of the bar.
                let pins = crate::views::start::pinned(&self.st);
                self.set(|c| {
                    c.bar.start_pins.get_or_insert(pins);
                    c.reorder(&key, &onto);
                });
                self.dirty |= topic::VIEW | topic::APPS;
            }
        }
    }
    /// The tile in Start that the held one is over the middle of. Only after a moment it counts.
    fn pin_over(&mut self, near: Option<String>) {
        if near != self.over {
            self.over = near;
            self.cancel(Tick::Onto);
            if self.over.is_some() {
                self.after(Tick::Onto, HOLD);
            }
            if self.st.onto.take().is_some() {
                self.dirty |= topic::VIEW;
            }
        }
    }
    /// Let go of over another tile, the app joins it.
    fn drop_pin(&mut self, key: &str) {
        self.st.held_row = None;
        self.over = None;
        self.cancel(Tick::Onto);
        self.dirty |= topic::VIEW;
        let (Some(a), Some(onto)) = (smooth_core::config::start_tile(key), self.st.onto.take()) else { return };
        let Some(b) = smooth_core::config::start_tile(&onto) else { return };
        let pins = crate::views::start::pinned(&self.st);
        self.set(|c| {
            c.bar.start_pins.get_or_insert(pins);
            c.bar.start_combine(a, b);
        });
        self.dirty |= topic::APPS;
    }

    /// The row that is held goes where the pointer is: once it is past the middle of another row, it takes its place.
    fn drag_row(&mut self, n: usize, y: f32) {
        let Grab::Row(key) = &self.grab else { return };
        let key = key.clone();
        let Some((list, _)) = key.split_once(':') else { return };
        let rows: Vec<(String, Rect)> = self.screens[n].rows(Slot::Sheet).into_iter().filter(|r| r.0.split_once(':').is_some_and(|k| k.0 == list)).collect();
        let Some(from) = rows.iter().position(|r| r.0 == key) else { return };
        let Some(to) = rows.iter().position(|r| y < r.1.bottom()).or(rows.len().checked_sub(1)) else { return };
        let middle = rows[to].1.cy();
        if to == from || to > from && y < middle || to < from && y > middle {
            return;
        }
        let onto = rows[to].0.clone();
        let mut now = None;
        self.set(|c| now = c.reorder(&key, &onto));
        if let Some(k) = now {
            self.st.held_row = Some(k.clone());
            self.grab = Grab::Row(k);
        }
        self.dirty |= topic::VIEW;
    }
    /// The window on the pointer follows it, and where it would go is marked.
    pub fn haul(&mut self) {
        let Some(mut c) = self.shown.cargo else { return };
        // The keyboard belongs to another program, so nobody tells us about its keys.
        self.later(Tick::Haul, 60);
        if util::pressed(VK_ESCAPE) || !wins::exists(c.win) {
            win::capture(None);
            return self.let_go();
        }
        c.at = self.last;
        let (x, y) = c.at;
        let glass = |s: &crate::overlay::Overlay| {
            let (x, y) = s.point(x - s.m.x, y - s.m.y);
            s.hit(&self.st, x, y).is_some()
        };
        let back = c.home.contains(x as f32, y as f32) || self.screens.iter().any(glass);
        c.to = if back { None } else { wins::landing(c.win, x, y) };
        self.shown.cargo = Some(c);
        if self.dirty == 0 {
            // Nothing else has changed, so there is no need to look at everything.
            self.aside();
            for s in &mut self.screens {
                if s.haul(&self.st, self.motion, Some(&c), 0).is_err() {
                    self.dirty |= topic::VIEW;
                }
            }
        }
    }
    fn drop_window(&mut self) {
        self.dirty |= topic::VIEW;
        let Some((win, to)) = self.shown.cargo.take().and_then(|c| Some((c.win, c.to?))) else { return };
        if wins::move_to(win, &to) {
            if !self.run.hands_off {
                wins::front(win);
            }
            self.after(Tick::Windows, 200);
        } else {
            self.say(tr("This window stays where it is"), tr("It runs as administrator, so Windows does not let others move it."));
        }
    }

    /// The pointer is at a point of screen `n`, or has left it.
    pub fn point(&mut self, n: usize, at: Option<(f32, f32)>) {
        let win = self.screens[n].input;
        let hit = at.and_then(|(x, y)| self.screens[n].hit(&self.st, x, y)).filter(|(s, _)| self.shown.menu.is_none() || *s == Slot::Menu).map(|(s, p)| (win, s, p));
        self.pointer = at.map(|(x, y)| (win, x, y));
        let over_apps = matches!(hit, Some((_, Slot::Bar(Island::Apps), _)));
        if hit == self.hover {
            if let (true, Some((x, _))) = (over_apps, at) {
                self.screens[n].lens_to(x);
            }
            return;
        }
        let was = std::mem::replace(&mut self.hover, hit);
        // Another surface than before: that one loses its highlight.
        if let Some((w, slot, _)) = was.filter(|w| hit.is_none_or(|h| (h.0, h.1) != (w.0, w.1))) {
            if let Some(k) = self.index(w) {
                let _ = self.screens[k].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, None));
                if let Slot::Bar(i) = slot {
                    self.screens[k].lift(&self.st, i, false, self.motion);
                }
                if slot == Slot::Bar(Island::Apps) {
                    self.screens[k].magnify(None, self.motion);
                }
            }
        }
        if let Some((_, slot, place)) = hit {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
            if let (Slot::Bar(i), true) = (slot, was.is_none_or(|w| (w.0, w.1) != (win, slot))) {
                self.screens[n].lift(&self.st, i, true, self.motion);
            }
            if over_apps && !matches!(was, Some((w, Slot::Bar(Island::Apps), _)) if w == win) {
                self.screens[n].magnify(at.map(|a| a.0), self.motion);
            }
        }
        let spot = hit.and_then(|(_, s, p)| self.screens[n].spot(s, p?)).map(|(s, _)| s.clone());
        win::text_cursor(spot.as_ref().is_some_and(|s| s.role == Role::Field));
        // Pointing chooses in the switcher only after the cursor has moved.
        if let (Some(What::Switcher), Some(Act::Window(w))) = (self.panel(), spot.as_ref().map(|s| &s.act)) {
            if self.switch_cursor.is_none() {
                if let Some(i) = self.st.switch.iter().position(|x| x == w).filter(|i| *i != self.st.selected) {
                    self.st.selected = i;
                    self.dirty |= topic::VIEW;
                }
            }
        }
        self.previews(hit, spot.map(|s| (s.act, s.tip)));
    }

    /// Tooltips, and pictures of an app's windows when pointing at it.
    fn previews(&mut self, hit: Option<(isize, Slot, Option<Place>)>, spot: Option<(Act, Option<String>)>) {
        self.hide_tip();
        // Whoever has just called the bar is still looking for something, not pointing at it.
        let calling = self.revealed.is_some() && self.screens.iter().any(|s| self.at_edge(s));
        let rest = if calling { 1000 } else { 450 };
        let windows = match &spot {
            Some((Act::App(id), _)) if matches!(hit, Some((_, Slot::Bar(_), _))) => self.st.tasks.iter().find(|t| t.id == *id).filter(|t| !t.windows.is_empty()).map(|t| t.id.clone()),
            _ => None,
        };
        if self.soft {
            let over_it = matches!(hit, Some((_, s, _)) if s == Slot::Pop || matches!(s, Slot::Bar(i) if self.panel().and_then(crate::overlay::panel_owner) == Some(i)));
            match (&windows, self.panel()) {
                (Some(a), Some(What::Windows(b))) if a == b => self.cancel(Tick::Unhover),
                // From one app to the next without waiting.
                (Some(_), Some(What::Windows(_))) => {
                    self.cancel(Tick::Unhover);
                    self.after(Tick::Tip, 60);
                }
                _ if over_it => self.cancel(Tick::Unhover),
                _ => self.after(Tick::Unhover, 260),
            }
            if windows.is_none() && spot.as_ref().is_some_and(|s| s.1.is_some()) {
                self.after(Tick::Tip, rest);
            }
        } else if self.shown.panel.is_none() && matches!(spot, Some((Act::Open(What::Shot), _))) {
            // Long enough for a pointer that only passes by.
            self.after(Tick::Tip, 140);
        } else if self.shown.panel.is_none() && self.st.docked() && matches!(hit, Some((_, Slot::Bar(Island::Pill), _))) && matches!(spot, Some((Act::Toggle(What::Home), _))) {
            // A docked pill opens under a pointer that stays.
            self.after(Tick::Tip, OPEN);
        } else if windows.is_some() && self.shown.panel.is_none() || windows.is_none() && spot.is_some_and(|s| s.1.is_some()) {
            self.after(Tick::Tip, rest);
        }
    }
    fn hide_tip(&mut self) {
        self.cancel(Tick::Tip);
        if self.shown.tip.take().is_some() {
            self.dirty |= topic::VIEW;
        }
    }
    /// The pointer has rested on something long enough.
    pub fn show_tip(&mut self) {
        let Some((win, slot, Some(place))) = self.hover else { return };
        let Some(n) = self.index(win) else { return };
        if !matches!(self.grab, Grab::None) || self.shown.menu.is_some() {
            return;
        }
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        let mon = self.screens[n].m.id;
        if let (Act::App(id), Slot::Bar(_)) = (&s.act, slot) {
            if self.st.tasks.iter().any(|t| t.id == *id && !t.windows.is_empty()) {
                if self.soft || self.shown.panel.is_none() {
                    self.open_soft(What::Windows(id.clone()), mon, r);
                }
                return;
            }
        }
        // A minimised window that waits on the bar shows itself, with the other windows of its app.
        if let (Act::Window(h), Slot::Bar(Island::Folders)) = (&s.act, slot) {
            if let Some(id) = self.st.owner.get(h).cloned() {
                if self.soft || self.shown.panel.is_none() {
                    self.open_soft(What::Windows(id), mon, r);
                }
                return;
            }
        }
        if self.st.docked() && slot == Slot::Bar(Island::Pill) && matches!(s.act, Act::Toggle(What::Home)) && self.shown.panel.is_none() {
            self.prepare(&What::Home);
            return self.open_soft(What::Home, mon, r);
        }
        if matches!(s.act, Act::Open(What::Shot)) && self.shown.panel.is_none() {
            return self.open_soft(What::Shot, mon, r);
        }
        if let Some(t) = s.tip.filter(|t| !t.is_empty()) {
            // Not for what is on the panel itself.
            let inside = slot == Slot::Pop || matches!(slot, Slot::Bar(i) if self.panel().and_then(crate::overlay::panel_owner) == Some(i));
            if self.soft && !inside {
                self.close(false);
            }
            self.shown.tip = Some(Panel { what: What::Tip(t), monitor: mon, from: r });
            self.dirty |= topic::VIEW;
        }
    }

    fn press(&mut self, h: isize, button: Button, sx: i32, sy: i32) {
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window) {
            // Any other button means "never mind".
            win::capture(None);
            return self.let_go();
        }
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        self.point(n, Some((x, y)));
        self.hide_tip();
        self.show_focus(None);
        let hit = self.screens[n].hit(&self.st, x, y);
        if self.shown.menu.is_some() && !matches!(hit, Some((Slot::Menu, _))) {
            self.close_menu();
            // The menu was in the way of whatever is under it: this click only closed it.
            return;
        }
        let Some((slot, place)) = hit else {
            // Beside the windows to choose from: never mind, as with Escape.
            if self.panel() == Some(&What::Switcher) {
                self.end_switch(true);
            }
            return;
        };
        let Some((spot, r)) = place.and_then(|p| self.screens[n].spot(slot, p)).map(|(s, r)| (s.clone(), r)) else {
            // On an empty part of the bar the right button still means the bar's menu.
            let bar = if let Slot::Bar(i) = slot { self.is_island(n, slot).then_some(i) } else { None };
            if let (Some(i), Button::Right) = (bar, button) {
                self.open_menu(What::Menu(Menu::Island(i)), self.screens[n].m.id, x, y);
            } else {
                self.set_field(self.home_field());
            }
            return;
        };
        let place = place.unwrap();
        // A tray right-click hands focus over on release, after the click is confirmed.
        if button != Button::Right || !matches!(spot.alt, Act::TrayMenu(_)) {
            self.resume_tray_input(h);
        }
        // Using a panel that opened by itself makes it stay, and gives it the keyboard.
        if self.soft && button == Button::Left && matches!(spot.act, Act::Field(_)) {
            self.keep_open(h);
        }
        // Back from another window to one of ours that stayed open.
        if slot == Slot::Sheet && matches!(self.panel(), Some(What::Settings(_) | What::Welcome(_))) && wins::foreground() != h {
            self.keep_open(h);
        }
        win::capture(Some(h));
        self.grab = match (&spot.act, button) {
            (Act::Slide(s), Button::Left) => {
                let thick = spot.r.h > 26.0;
                self.slide(s, r, thick, x);
                Grab::Slide(s.clone(), r, thick)
            }
            (Act::Field(f), Button::Left) => {
                self.set_field(Some(*f));
                self.place_caret(n, slot, *f, x, win::held(VK_SHIFT));
                Grab::Text(*f, slot)
            }
            _ => {
                if button == Button::Left && matches!(slot, Slot::Bar(_)) {
                    self.squeeze(n, slot, true);
                }
                self.feel(n, slot, place, Some((x, y)));
                Grab::Press { win: h, slot, place, label: spot.label.clone(), button, x, y, drag: spot.drag.clone(), take: spot.take.clone() }
            }
        };
    }
    /// What was pressed gives way and lights up at that point; `None` when it is let go.
    fn feel(&mut self, n: usize, slot: Slot, place: Place, at: Option<(f32, f32)>) {
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            s.page.press(cx, place, at.map(|(x, y)| (x - s.rect.x, y - s.rect.y)))?;
            match s.page.spot(place).and_then(|p| p.pic.as_ref()) {
                Some(key) => s.page.poke(cx, key, if at.is_some() { Poke::Down } else { Poke::Up }),
                None => Ok(()),
            }
        });
    }
    /// A panel that has grown out of an island takes its place, but is not the bar.
    fn is_island(&self, n: usize, slot: Slot) -> bool {
        matches!(slot, Slot::Bar(_)) && matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(_)))
    }
    /// The glass gives way a little under the finger.
    fn squeeze(&mut self, n: usize, slot: Slot, down: bool) {
        let on = if down { self.motion.feedback() } else { self.motion.bounce() };
        let island = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(i)) if *i != Island::Apps);
        // Letting go always counts, whatever the island has become since.
        if !down || island && !self.motion.reduced {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |_, s| s.glass.press(down, on));
        }
    }

    fn release(&mut self, h: isize, button: Button, sx: i32, sy: i32) {
        let Some(n) = self.index(h) else { return };
        if matches!(self.grab, Grab::Window) {
            self.moved(h, sx, sy);
        }
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        let monitor = self.screens[n].m.id;
        let grab = std::mem::replace(&mut self.grab, Grab::None);
        win::capture(None);
        match grab {
            Grab::Press { win, slot, place, label, button: b, .. } if win == h && b == button => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
                let hit = self.screens[n].hit(&self.st, x, y);
                let Some((spot, from)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
                // The page may have changed in the meantime; then this is a different button.
                if hit != Some((slot, Some(place))) || spot.label != label {
                    return;
                }
                let at = At { monitor, slot, from, x, y };
                match button {
                    Button::Left => self.act(spot.act, at),
                    Button::Right => {
                        // The menu is about this one, so the card next to the results should be too.
                        if let Act::Result(i) = spot.act {
                            self.st.selected = i;
                            self.dirty |= topic::SEARCH;
                        }
                        let act = match (&spot.alt, slot) {
                            (Act::None, Slot::Bar(i)) if self.is_island(n, slot) => Act::Open(What::Menu(Menu::Island(i))),
                            (Act::TrayMenu(i), _) if win::held(VK_SHIFT) => {
                                let Some(icon) = self.st.tray.get(*i) else { return };
                                let pid = smooth_platform::tray::owner_pid(icon);
                                let end = (pid != 0 && !wins::is_shell(pid)).then_some(pid);
                                Act::Open(What::Menu(Menu::Tray(end, icon.pin_key.clone())))
                            }
                            _ => spot.alt,
                        };
                        self.act(act, at);
                    }
                    Button::Middle => match spot.act {
                        Act::App(id) if slot == Slot::Bar(Island::Apps) && self.st.cfg.bar.middle_click_closes => self.act(Act::CloseApp(id), at),
                        Act::App(id) => self.act(Act::NewWindow(id), at),
                        Act::Window(w) => self.act(Act::CloseWindow(w), at),
                        _ => {}
                    },
                }
            }
            Grab::Press { slot, place, .. } => {
                self.squeeze(n, slot, false);
                self.feel(n, slot, place, None);
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::App(id, _) => {
                if self.st.onto.is_none() {
                    // It was only passing by whatever it is over.
                    self.make_room(n, &id, x, 0.0);
                }
                self.drop_app(n, &id)
            }
            Grab::Inside(..) => self.drop_inside(n),
            Grab::Island(..) => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Row(_) => {
                self.st.held_row = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Pin(key, _) => self.drop_pin(&key),
            Grab::Window => self.drop_window(),
            _ => {}
        }
        // What was pressed may have taken the bar off this screen.
        if let Some(n) = self.screens.iter().position(|s| s.m.id == monitor) {
            self.point(n, Some((x, y)));
        }
    }
    /// The button was released where we could not see it.
    pub fn let_go(&mut self) {
        match std::mem::replace(&mut self.grab, Grab::None) {
            Grab::None => {}
            Grab::Press { win, slot, place, .. } => {
                if let Some(n) = self.index(win) {
                    self.squeeze(n, slot, false);
                    self.feel(n, slot, place, None);
                }
            }
            Grab::Slide(s, ..) => self.slide_end(&s),
            Grab::App(id, win) => {
                self.st.onto = None;
                if let Some(n) = self.index(win) {
                    self.drop_app(n, &id);
                }
            }
            Grab::Inside(_, win) => {
                if let Some(n) = self.index(win) {
                    self.drop_inside(n);
                }
            }
            Grab::Island(..) => {
                self.shown.held = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Row(_) => {
                self.st.held_row = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Pin(..) => {
                // Where it was let go of is not known, so nothing comes together.
                self.st.onto = None;
                self.drop_pin("");
            }
            Grab::Window => {
                self.shown.cargo = None;
                self.dirty |= topic::VIEW;
            }
            Grab::Text(..) => {}
        }
    }

    fn slide(&mut self, s: &Slide, r: Rect, thick: bool, x: f32) {
        let v = if thick { (x - r.x - r.h / 2.0) / (r.w - r.h) } else { (x - r.x) / r.w };
        self.slide_to(s, v.clamp(0.0, 1.0));
    }
    pub fn slide_to(&mut self, s: &Slide, v: f32) {
        match s {
            Slide::Volume => {
                if self.st.sound.muted && v > 0.0 {
                    let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                }
                (self.st.sound.volume, self.st.sound.muted) = (v, false);
                let _ = self.to.audio.send(audio::Cmd::Volume(v));
                self.dirty |= topic::SOUND;
            }
            Slide::App(exe) => {
                for x in self.st.sound.sessions.iter_mut().filter(|x| x.exe == *exe) {
                    x.volume = v;
                }
                let _ = self.to.audio.send(audio::Cmd::Session(exe.clone(), v));
                self.dirty |= topic::SOUND;
            }
            Slide::Brightness(m) => {
                for x in self.st.screens.iter_mut().filter(|x| x.monitor == *m) {
                    x.level = v;
                }
                let _ = self.to.light.send(smooth_platform::power::Cmd::Set(*m, v));
                self.dirty |= topic::SOUND;
            }
            Slide::Seek => {
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (t.duration * v as f64, Instant::now());
                    self.dirty |= topic::MEDIA;
                }
            }
            Slide::Tint => self.set(|c| c.look.tint = 0.3 + 0.65 * v),
            Slide::Corners => self.set(|c| c.general.corners.set_sensitivity(v)),
            Slide::IconSize => self.set(|c| c.bar.icon_size = (Bar::ICON_SIZE_MIN + (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN) * v).round()),
        }
    }
    fn slide_end(&mut self, s: &Slide) {
        // A song is moved once, when the finger lifts.
        if let (Slide::Seek, Some(t)) = (s, &self.st.track) {
            let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(t.position));
        }
    }

    /// The island of what is being moved.
    fn holder(&self, key: &str) -> Island {
        if self.st.cfg.bar.folders.iter().any(|f| f.path == key) {
            Island::Folders
        } else {
            Island::Apps
        }
    }
    /// Whether that is clearly outside an island.
    fn beside(&self, n: usize, i: Island, x: f32) -> bool {
        self.screens[n].island(i).is_some_and(|r| x < r.x - AWAY || x > r.right() + AWAY)
    }
    fn drag_app(&mut self, n: usize, x: f32) {
        let Grab::App(id, _) = &self.grab else { return };
        let id = id.clone();
        let slot = Slot::Bar(self.holder(&id));
        let scale = self.screens[n].scale;
        let _ = self.screens[n].with(&self.st, self.motion, slot, |_, s| {
            s.page.held = Some(id.clone());
            s.page.carry(&id, x - s.rect.x, None, scale)
        });
        // A folder does not go into another one.
        let over = if folder_id(&id).is_some() { 0.0 } else { OVER };
        let near = self.make_room(n, &id, x, over);
        if near != self.over {
            self.over = near;
            self.cancel(Tick::Onto);
            if self.over.is_some() {
                self.after(Tick::Onto, HOLD);
            }
            if self.st.onto.take().is_some() {
                self.dirty |= topic::APPS;
            }
        }
    }
    /// It is not just passing by.
    pub fn held_over(&mut self) {
        if matches!(self.grab, Grab::App(..) | Grab::Pin(..)) {
            self.st.onto = self.over.clone();
            self.dirty |= topic::APPS | topic::VIEW;
        }
    }
    /// The apps a button on the bar stands for.
    fn behind(&self, key: &str) -> Vec<String> {
        match folder_id(key).and_then(|f| self.st.cfg.bar.app_folder(f)) {
            Some(f) => f.apps.clone(),
            None => vec![key.into()],
        }
    }
    /// The others give way to what is dragged. Returns the one it is held over.
    fn make_room(&mut self, n: usize, id: &str, x: f32, over: f32) -> Option<String> {
        let s = self.screens[n].surface(Slot::Bar(Island::Apps))?;
        let centres: Vec<(String, f32)> = s.page.out.spots.iter().filter_map(|p| Some((p.drag.clone()?, p.r.cx() + s.rect.x))).collect();
        let from = centres.iter().position(|c| c.0 == id)?;
        let (to, near) = drop_index(&centres.iter().map(|c| c.1).collect::<Vec<_>>(), from, x, over);
        if to != from {
            let (moved, mates) = (self.behind(id), self.behind(&centres[to].0));
            shift(&mut self.st.order, &moved, &mates, to > from);
            self.windows();
        }
        near.map(|k| centres[k].0.clone())
    }
    fn drop_app(&mut self, n: usize, id: &str) {
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Bar(Island::Apps), |_, s| s.page.held = None);
        self.dirty |= topic::APPS;
        self.over = None;
        self.cancel(Tick::Onto);
        // It may have come out of a folder that is still open.
        if matches!(self.panel(), Some(What::Folder(_))) {
            self.close(true);
        }
        let Some(target) = self.st.onto.take() else { return self.keep_order() };
        let folder = folder_id(&target);
        let new = self.put_in(id, folder, folder.is_none().then_some(target.as_str()));
        if folder.is_none() {
            let monitor = self.screens[n].m.id;
            self.unfold(new, monitor);
        }
    }
    /// The arrangement is kept in the pins.
    pub fn keep_order(&mut self) {
        let pins: Vec<String> = self.st.order.iter().filter(|o| self.st.pins().contains(o)).cloned().collect();
        if pins != self.st.pins() {
            self.set(|c| c.bar.pins = Some(pins));
        }
    }
    fn drag_inside(&mut self, n: usize, x: f32, y: f32) {
        let Grab::Inside(id, win) = &self.grab else { return };
        let (id, win) = (id.clone(), *win);
        let Some(s) = self.screens[n].surface(Slot::Pop) else { return };
        if !s.rect.inset(-OUT, -OUT).contains(x, y) {
            // Out of the folder, and on along the bar.
            let _ = self.screens[n].with(&self.st, self.motion, Slot::Pop, |_, s| s.page.held = None);
            self.grab = Grab::App(id.clone(), win);
            self.take_app_out(&id);
            return self.drag_app(n, x);
        }
        let cells: Vec<(String, Rect)> = s.page.out.spots.iter().filter_map(|p| Some((p.drag.clone()?, p.r.offset(s.rect.x, s.rect.y)))).collect();
        let scale = self.screens[n].scale;
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Pop, |_, s| {
            s.page.held = Some(id.clone());
            s.page.carry(&id, x - s.rect.x, Some(y - s.rect.y), scale)
        });
        let (from, to) = (cells.iter().position(|c| c.0 == id), cells.iter().position(|c| c.1.contains(x, y)));
        if let (Some(from), Some(to)) = (from, to) {
            if from != to {
                shift(&mut self.st.order, &[id], &[cells[to].0.clone()], to > from);
                self.windows();
            }
        }
    }
    fn drop_inside(&mut self, n: usize) {
        let _ = self.screens[n].with(&self.st, self.motion, Slot::Pop, |_, s| s.page.held = None);
        self.dirty |= topic::APPS;
        self.keep_order();
    }
    /// The settings may stay open meanwhile: they say that islands can be dragged.
    fn can_arrange(&self, n: usize, i: Island) -> bool {
        let docked = self.st.aloft(i);
        self.screens[n].side == Side::Here && !docked && self.panel().is_none_or(stays) && self.is_island(n, Slot::Bar(i))
    }
    fn drag_island(&mut self, n: usize, i: Island, x: f32) {
        self.shown.held = Some((i, x));
        self.dirty |= topic::VIEW;
        // The first island to the right of the pointer comes after it.
        let next = self.screens[n].bar.iter().filter(|b| b.0 != i && b.1.rect.cx() > x).min_by(|a, b| a.1.rect.x.total_cmp(&b.1.rect.x)).map(|b| b.0);
        let mut order = self.st.cfg.bar.order.clone();
        order.retain(|o| *o != i);
        let at = next.and_then(|k| order.iter().position(|o| *o == k)).unwrap_or(order.len());
        order.insert(at, i);
        if order != self.st.cfg.bar.order {
            self.set(|c| c.bar.order = order);
        }
    }

    fn wheel(&mut self, h: isize, delta: i32, sx: i32, sy: i32) {
        let Some(n) = self.index(h) else { return };
        let (x, y) = self.screens[n].desktop_point(sx, sy);
        let Some((slot, _)) = self.screens[n].hit(&self.st, x, y) else { return };
        let bar = matches!(self.screens[n].surface(slot).map(|s| &s.what), Some(What::Island(Island::Pill | Island::Status)));
        if self.screens[n].surface(slot).is_some_and(|s| s.what == What::Palette) {
            // Three rows at a time, and the chosen one comes along when it would be left behind.
            self.turned += delta;
            let steps = self.turned / 120;
            let (all, rows) = (self.st.results.len(), crate::views::palette::ROWS);
            if steps != 0 && all > rows {
                self.turned -= steps * 120;
                self.st.first = (self.st.first as i32 - steps * 3).clamp(0, (all - rows) as i32) as usize;
                self.st.selected = self.st.selected.clamp(self.st.first, self.st.first + rows - 1);
                self.dirty |= topic::SEARCH;
            }
            return;
        }
        // Home under a docked pill is pages, and the wheel turns them, except over a list that has more to show.
        let pages = self.st.docked()
            && self.screens[n].surface(slot).is_some_and(|s| {
                let list = s.page.out.body.is_some_and(|(r, total)| total > r.h + 1.0 && r.offset(s.rect.x, s.rect.y).contains(x, y));
                s.what == What::Home && !list
            });
        if pages {
            self.turned += delta;
            let steps = self.turned / 120;
            if steps != 0 {
                self.turned -= steps * 120;
                self.turn_to(self.st.turned(-steps));
            }
            return;
        }
        if bar {
            // Fine wheels send many small steps.
            self.turned += delta;
            let steps = self.turned / 60;
            if steps != 0 {
                self.turned -= steps * 60;
                self.volume(steps);
            }
            return;
        }
        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
            let what = s.what.clone();
            s.page.scroll(cx, &what, -delta as f32 / 120.0 * NOTCH)
        });
        self.hover = None;
        self.point(n, Some((x, y)));
        self.point_clip();
    }
    /// Louder or quieter, and show how much.
    pub fn volume(&mut self, steps: i32) {
        let _ = self.to.audio.send(audio::Cmd::Step(steps));
        self.st.sound.volume = (self.st.sound.volume + steps as f32 / 100.0).clamp(0.0, 1.0);
        if steps > 0 {
            self.st.sound.muted = false;
        }
        self.volume_shown();
    }
    pub fn volume_shown(&mut self) {
        self.st.volume_until = Some(Instant::now() + Duration::from_millis(1500));
        self.dirty |= topic::SOUND | topic::PILL;
    }

    // Text.

    /// The field that has the caret when nothing else does.
    fn home_field(&self) -> Option<Field> {
        match self.panel()? {
            What::Start | What::Palette => Some(Field::Search),
            What::Clips => Some(Field::Clips),
            _ => None,
        }
    }
    fn composing(&self) -> bool {
        self.st.field.and_then(|f| self.st.drafts.get(&f)).is_some_and(TextBox::composing)
    }
    fn cancel_ime(&mut self) {
        if let Some(f) = self.st.field {
            if let Some(t) = self.st.drafts.get_mut(&f) {
                if t.preedit.take().is_some() {
                    self.dirty |= topic::EDIT;
                }
            }
        }
        if let Some((n, _)) = self.front() {
            win::cancel_ime(self.screens[n].input);
        }
    }
    pub fn set_field(&mut self, f: Option<Field>) {
        if self.st.field == f {
            return;
        }
        self.cancel_ime();
        self.commit_field();
        self.st.field = f;
        if let Some(f) = f {
            self.st.drafts.entry(f).or_default();
        }
        self.dirty |= topic::EDIT;
    }
    fn place_caret(&mut self, n: usize, slot: Slot, f: Field, x: f32, select: bool) {
        if self.composing() {
            self.cancel_ime();
        }
        let Some((left, size)) = self.screens[n].surface(slot).and_then(|s| s.page.edit(f).map(|(r, q)| (r.x + s.rect.x, q))) else { return };
        let sh = self.gfx.shared.clone();
        let Some(t) = self.st.drafts.get_mut(&f) else { return };
        let shown = if f == Field::WifiPassword { "•".repeat(t.len()) } else { t.text.clone() };
        t.place(sh.char_at(&shown, size, 400, x - left), select);
        self.dirty |= topic::EDIT;
    }
    /// Typing into a field; `true` when it changed the text.
    fn edit_key(&mut self, f: Field, k: VIRTUAL_KEY, ctrl: bool, shift: bool) -> bool {
        let host = self.link_host();
        let t = self.st.drafts.entry(f).or_default();
        let before = t.text.clone();
        match k {
            VK_LEFT => t.go(if ctrl { Move::WordLeft } else { Move::Left }, shift),
            VK_RIGHT => t.go(if ctrl { Move::WordRight } else { Move::Right }, shift),
            VK_HOME => t.go(Move::Start, shift),
            VK_END => t.go(Move::End, shift),
            VK_BACK => t.delete(if ctrl { Move::WordLeft } else { Move::Left }),
            VK_DELETE => t.delete(if ctrl { Move::WordRight } else { Move::Right }),
            VK_A if ctrl => t.select_all(),
            VK_C | VK_X | VK_INSERT if ctrl => {
                let s = t.selected();
                // A password is never copied out.
                if !s.is_empty() && f != Field::WifiPassword {
                    clipboard::write(host, &clipboard::Clip::Text(s));
                    if k == VK_X {
                        t.insert("");
                    }
                }
            }
            VK_V if ctrl => {
                if let Some(clipboard::Clip::Text(s)) = clipboard::read(host) {
                    t.insert(&s);
                }
            }
            _ => return false,
        }
        self.dirty |= topic::EDIT;
        self.st.drafts[&f].text != before
    }
    pub fn ime(&mut self, ime: win::Ime) {
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        match ime {
            win::Ime::Preedit(s, cursor) => {
                self.st.drafts.entry(f).or_default().set_preedit(&s, cursor);
                self.dirty |= topic::EDIT;
            }
            win::Ime::Commit(s) => {
                let changed = !s.is_empty();
                self.st.drafts.entry(f).or_default().commit_preedit(&s);
                self.dirty |= topic::EDIT;
                if changed {
                    self.edited(f);
                }
            }
            win::Ime::End => {
                if let Some(t) = self.st.drafts.get_mut(&f) {
                    if t.preedit.take().is_some() {
                        self.dirty |= topic::EDIT;
                    }
                }
            }
        }
    }
    pub fn typed(&mut self, c: char) {
        if self.key_used || c.is_control() || win::held(VK_CONTROL) && !win::held(VK_MENU) {
            return;
        }
        if self.shown.menu.is_some() {
            return;
        }
        if self.st.field.is_none() {
            self.set_field(self.home_field());
        }
        let Some(f) = self.st.field else { return };
        self.show_focus(None);
        self.st.drafts.entry(f).or_default().insert(c.encode_utf8(&mut [0; 4]));
        self.dirty |= topic::EDIT;
        self.edited(f);
    }
    /// The text of a field is different now.
    pub fn edited(&mut self, f: Field) {
        match f {
            Field::Search if self.panel() == Some(&What::Palette) => {
                (self.st.peek, self.picked) = (None, false);
                self.relist();
                if self.st.pages.is_empty() {
                    self.later(Tick::Files, 120);
                    self.want_rates();
                }
            }
            Field::Search => {
                (self.st.peek, self.picked) = (None, false);
                (self.st.results, self.st.selected) = (crate::search::results(&self.st, self.st.draft(f)), 0);
                self.later(Tick::Files, 120);
                self.want_rates();
                self.dirty |= topic::SEARCH | topic::VIEW;
            }
            Field::Town => self.later(Tick::Towns, 350),
            Field::Filter => self.filter_switcher(),
            Field::Clips => self.first_clip(),
            _ => {}
        }
    }

    // The keyboard.

    fn key_down(&mut self, k: u16) {
        let k = VIRTUAL_KEY(k);
        self.key_used = false;
        if self.composing() {
            return;
        }
        let (ctrl, shift) = (win::held(VK_CONTROL), win::held(VK_SHIFT));
        if self.shown.panel.is_none() && self.shown.menu.is_none() {
            return;
        }
        // The windows to look at take the keys that they take while Alt is held, and letters look for one of them.
        if self.st.overview && self.panel() == Some(&What::Switcher) && self.shown.menu.is_none() {
            self.key_used = true;
            return match k {
                VK_TAB => self.choose(if shift { -1 } else { 1 }),
                _ => self.switch_key(k),
            };
        }
        let menu = self.shown.menu.is_some();
        let searching = self.panel() == Some(&What::Start) && !self.st.draft(Field::Search).trim().is_empty();
        let palette = self.panel() == Some(&What::Palette) && !menu;
        let typed = !self.st.draft(Field::Search).is_empty();
        match k {
            VK_ESCAPE if menu => return self.close_menu(),
            // Enough seen of the file.
            VK_ESCAPE if self.st.peek.is_some() => {
                self.st.peek = None;
                self.dirty |= topic::SEARCH | topic::VIEW;
                return;
            }
            // Space shows the file that was chosen with the arrows, and puts it away again. Otherwise it is typed.
            VK_SPACE if (searching || palette) && self.focus.is_none() && !ctrl => {
                let file = self.chosen_file();
                if self.st.peek.is_some() || self.picked && file.is_some() {
                    self.key_used = true;
                    self.st.peek = if self.st.peek.is_some() { None } else { file };
                    self.dirty |= topic::SEARCH | topic::VIEW;
                    return;
                }
            }
            // One step back at a time, as Backspace is where there is nothing left to take away.
            VK_ESCAPE if palette && smooth_core::palette::escape(typed, self.st.pages.len()) == smooth_core::palette::Leave::Back => return self.back(),
            VK_BACK if palette && !typed && !self.st.pages.is_empty() => return self.back(),
            VK_K if palette && ctrl => return self.act(Act::More(self.st.selected), self.keyboard()),
            VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT if palette && self.focus.is_none() => {
                let (n, rows) = (self.st.results.len(), crate::views::palette::ROWS);
                if n > 0 {
                    self.st.selected = match k {
                        VK_UP => (self.st.selected + n - 1) % n,
                        VK_DOWN => (self.st.selected + 1) % n,
                        VK_PRIOR => self.st.selected.saturating_sub(rows),
                        _ => (self.st.selected + rows).min(n - 1),
                    };
                    self.st.first = smooth_core::palette::top(self.st.first, self.st.selected, rows, n);
                    self.dirty |= topic::SEARCH;
                    self.picked = true;
                    self.repeek();
                }
                return;
            }
            // Out of a folder first, back to all that is pinned.
            VK_ESCAPE if self.panel() == Some(&What::Start) && crate::views::start::opened(&self.st).is_some() => self.act(Act::StartFolder(None), self.keyboard()),
            VK_ESCAPE => {
                match self.st.field {
                    Some(f) if !self.st.draft(f).is_empty() && matches!(f, Field::Search | Field::Filter | Field::Clips) => {
                        self.st.drafts.insert(f, TextBox::default());
                        self.dirty |= topic::EDIT;
                        self.edited(f);
                    }
                    Some(Field::WifiPassword) => {
                        self.set_field(None);
                        self.forget_password();
                        self.dirty |= topic::VIEW;
                    }
                    _ => self.close(true),
                }
                return;
            }
            _ if self.clips_key(k, ctrl) => return,
            VK_TAB => return self.step(if shift { -1 } else { 1 }),
            VK_UP | VK_DOWN if menu => return self.step(if k == VK_UP { -1 } else { 1 }),
            VK_UP | VK_DOWN if searching && self.focus.is_none() => {
                let n = self.st.results.len().min(crate::views::start::ROWS);
                if n > 0 {
                    self.st.selected = (self.st.selected + if k == VK_UP { n - 1 } else { 1 }) % n;
                    self.dirty |= topic::SEARCH;
                    self.picked = true;
                    self.repeek();
                }
                return;
            }
            VK_RETURN if self.focus.is_none() => {
                if searching || palette {
                    let chosen = self.st.selected;
                    if let Some(h) = self.st.results.get(chosen).cloned() {
                        let admin = h.more.iter().find(|m| ctrl && matches!(m.2, Act::Admin(_) | Act::Profile(_, true))).map(|m| m.2.clone());
                        // The palette has something to do afterwards, which goes with the row and not with what it does.
                        // Start, and what Ctrl asks for, do not go through the row.
                        if !palette || admin.is_some() {
                            self.chose(&h);
                        }
                        let act = if palette { Act::Result(chosen) } else { h.act };
                        self.act(admin.unwrap_or(act), self.keyboard());
                    }
                } else if let Some(f) = self.st.field {
                    self.submit(f);
                } else if let Some(What::Welcome(n)) = self.panel() {
                    let next = if *n < 2 { Act::Open(What::Welcome(n + 1)) } else { Act::Close };
                    self.act(next, self.keyboard());
                }
                return;
            }
            VK_RETURN | VK_SPACE if self.focus.is_some() => {
                self.key_used = true;
                return self.press_focus(false);
            }
            VK_APPS | VK_F10 if (k == VK_APPS || shift) && !menu => return self.press_focus(true),
            _ => {}
        }
        if let (Some(f), None) = (self.st.field, self.focus) {
            if self.edit_key(f, k, ctrl, shift) {
                self.edited(f);
            }
            if !matches!(k, VK_UP | VK_DOWN) {
                return;
            }
        }
        match k {
            VK_LEFT | VK_RIGHT if self.nudge(if k == VK_LEFT { -0.05 } else { 0.05 }) => {}
            VK_LEFT => self.go(-1.0, 0.0),
            VK_RIGHT => self.go(1.0, 0.0),
            VK_UP => self.go(0.0, -1.0),
            VK_DOWN => self.go(0.0, 1.0),
            _ => {}
        }
    }
    /// The file in the row of the search that is chosen, if it is one.
    fn chosen_file(&self) -> Option<String> {
        match self.st.results.get(self.st.selected).map(|h| &h.icon) {
            Some(IconRef::File(p)) => Some(p.clone()),
            _ => None,
        }
    }
    /// With a file on show, the arrows show the next one, as they do in a folder.
    fn repeek(&mut self) {
        if self.st.peek.is_some() {
            self.st.peek = self.chosen_file();
            self.dirty |= topic::VIEW;
        }
    }
    /// An action started from the keyboard happens on the open panel.
    pub fn keyboard(&self) -> At {
        let monitor = self.shown.panel.as_ref().map_or(self.st.monitor, |p| p.monitor);
        let r = self.screens.iter().find(|s| s.m.id == monitor).and_then(|s| s.island(Island::Pill).or_else(|| s.island(Island::Apps))).unwrap_or_default();
        At { monitor, slot: Slot::Pop, from: r, x: r.cx(), y: r.y }
    }
    /// The surface that has the keyboard.
    pub fn front(&self) -> Option<(usize, Slot)> {
        let p = self.shown.menu.as_ref().or(self.shown.panel.as_ref())?;
        let n = self.screens.iter().position(|s| s.m.id == p.monitor)?;
        let slot = [Slot::Menu, Slot::Sheet, Slot::Pop].into_iter().find(|s| self.screens[n].surface(*s).is_some());
        Some((n, slot.or_else(|| crate::overlay::grows_from(&self.st, &p.what).map(Slot::Bar))?))
    }
    /// Move the focus along the reading order.
    fn step(&mut self, by: isize) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all = s.page.order();
        if all.is_empty() {
            return;
        }
        let now = self.focus.filter(|f| f.1 == slot).and_then(|f| all.iter().position(|p| *p == f.2));
        let next = match now {
            Some(i) => (i as isize + by).rem_euclid(all.len() as isize) as usize,
            None if by < 0 => all.len() - 1,
            // From a field to what comes after it.
            None => {
                let field = self.st.field.and_then(|f| all.iter().position(|p| matches!(s.page.spot(*p).map(|s| &s.act), Some(Act::Field(g)) if *g == f)));
                field.map_or(0, |i| (i + 1) % all.len())
            }
        };
        self.focus_on(n, slot, all[next]);
    }
    /// Move the focus to the nearest place in a direction.
    fn go(&mut self, dx: f32, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        let all: Vec<(Place, Rect)> = s.page.order().into_iter().filter_map(|p| Some((p, s.page.place(p)?))).collect();
        let here = match self.focus.filter(|f| f.1 == slot).and_then(|f| s.page.place(f.2)) {
            Some(r) => r,
            None => match self.st.field.and_then(|f| s.page.edit(f)) {
                Some((r, _)) => r,
                None => return self.step(1),
            },
        };
        let best = all
            .into_iter()
            .filter_map(|(p, r)| {
                let (ox, oy) = (r.cx() - here.cx(), r.cy() - here.cy());
                let (along, across) = if dx != 0.0 { (ox * dx, (oy.abs() - (r.h + here.h) / 2.0).max(0.0)) } else { (oy * dy, (ox.abs() - (r.w + here.w) / 2.0).max(0.0)) };
                let edge = if dx != 0.0 { along - (r.w + here.w) / 2.0 } else { along - (r.h + here.h) / 2.0 };
                (edge > -4.0 && along > 1.0).then(|| (p, edge.max(0.0) + across * 3.0 + if dx != 0.0 { oy.abs() } else { ox.abs() } * 0.2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = best {
            self.focus_on(n, slot, p);
        }
    }
    fn focus_on(&mut self, n: usize, slot: Slot, p: Place) {
        let act = self.screens[n].spot(slot, p).map(|s| s.0.act.clone());
        if let Some(Act::Field(f)) = act {
            // A field shows its own caret.
            self.show_focus(None);
            self.set_field(Some(f));
            return;
        }
        if self.st.field.is_some() && self.st.field != self.home_field() {
            self.set_field(None);
        }
        self.show_focus(Some((self.screens[n].input, slot, p)));
    }
    pub fn show_focus(&mut self, f: Option<(isize, Slot, Place)>) {
        if f.is_none() && self.focus.is_none() {
            return;
        }
        if let Some((w, slot, _)) = self.focus.filter(|o| f.is_none_or(|n| (n.0, n.1) != (o.0, o.1))) {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), None));
            }
        }
        self.focus = f;
        if let Some((w, slot, p)) = f {
            if let Some(n) = self.index(w) {
                let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.focus(cx, &s.what.clone(), Some(p)));
                self.focus_name = self.screens[n].spot(slot, p).map(|s| s.0.label.clone()).unwrap_or_default();
            }
        }
        crate::uia::focused(self);
    }
    fn press_focus(&mut self, menu: bool) {
        let Some((w, slot, p)) = self.focus else { return };
        let Some(n) = self.index(w) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, p).map(|(s, r)| (s.clone(), r)) else { return };
        // Shift+F10 opens the normal menu, never the Shift+right click action (End task).
        let act = if menu { s.alt } else { s.act };
        let (x, y) = if matches!(act, Act::Tray(_) | Act::TrayMenu(_)) { r.center_point() } else { (r.x, r.bottom()) };
        self.act(act, At { monitor: self.screens[n].m.id, slot, from: r, x, y });
    }
    /// Arrow keys on a slider change it.
    fn nudge(&mut self, by: f32) -> bool {
        let Some((w, slot, p)) = self.focus else { return false };
        let Some(n) = self.index(w) else { return false };
        let Some((Act::Slide(s), v)) = self.screens[n].spot(slot, p).map(|(s, _)| (s.act.clone(), s.value)) else { return false };
        self.slide_to(&s, (v + by).clamp(0.0, 1.0));
        self.slide_end(&s);
        true
    }
    /// After repainting: places have new numbers or are gone, and pages may be new.
    pub fn check_focus(&mut self) {
        // A list changed under its chrome: a place kept by number would be another control.
        let swapped: Vec<(isize, Slot)> = self.screens.iter_mut().flat_map(|s| s.swapped().into_iter().map(move |slot| (s.input, slot))).collect();
        if let Some((w, slot, p)) = self.focus.filter(|f| swapped.contains(&(f.0, f.1))) {
            // The tab that was pressed is still there, and the keyboard goes on from it.
            let name = self.index(w).and_then(|n| self.screens[n].spot(slot, p)).map(|s| s.0.label.as_str());
            if name != Some(self.focus_name.as_str()) {
                self.show_focus(None);
            }
        }
        if self.hover.is_some_and(|h| swapped.contains(&(h.0, h.1))) {
            self.hover = None;
        }
        if std::mem::take(&mut self.focus_tray) && self.panel() == Some(&What::Quick(Quick::Main)) && self.shown.menu.is_none() {
            if let Some((n, slot)) = self.front() {
                let p = self.screens[n].surface(slot).and_then(|s| first_tray(s.page.order().into_iter().filter_map(|p| Some((p, &s.page.spot(p)?.act)))));
                if let Some(p) = p {
                    self.focus_on(n, slot, p);
                }
            }
        } else if let Some((w, slot, p)) = self.focus {
            let there = self.index(w).is_some_and(|n| self.screens[n].spot(slot, p).is_some());
            self.show_focus(there.then_some((w, slot, p)));
        }
        if let (Some((w, x, y)), Grab::None) = (self.pointer, &self.grab) {
            if let Some(n) = self.index(w) {
                let over = self.hover;
                let hit = self.screens[n].hit(&self.st, x, y).map(|(s, p)| (w, s, p));
                if hit == over {
                    if let Some((_, slot, place)) = over {
                        let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place));
                    }
                } else {
                    self.point(n, Some((x, y)));
                }
            }
        }
        if self.st.field.is_some() {
            if let Some((n, slot)) = self.front() {
                let s = &self.screens[n];
                if let Some(r) = s.surface(slot).and_then(|f| Some(f.page.caret()?.offset(f.rect.x, f.rect.y))) {
                    let r = crate::surface::px(r, s.scale);
                    win::caret(s.input, r.x as i32 - s.input_bounds.0, r.y as i32 - s.input_bounds.1, r.h as i32);
                }
            }
        }
    }

    // Keys pressed anywhere, from the hook.

    pub fn key(&mut self, k: keys::Key) {
        use keys::Key;
        let toggle = |a: &mut App, w: What, any: bool| {
            let here = a.here();
            let open = a.shown.panel.as_ref().filter(|_| !a.soft).map(|p| (&p.what, p.monitor));
            match answer(open, &w, here, any) {
                Answer::Close => a.close(true),
                Answer::Open => a.open(w, Some(here), None),
                Answer::Move => {
                    // The keyboard goes back to the same window as before.
                    let before = a.before;
                    a.close(false);
                    a.before = before;
                    a.open(w, Some(here), None)
                }
            }
        };
        match k {
            Key::Win => toggle(self, What::Start, true),
            Key::Search => toggle(self, What::Start, false),
            Key::Clips => toggle(self, What::Clips, false),
            Key::Palette => toggle(self, What::Palette, false),
            Key::Sound => toggle(self, What::Quick(Quick::Sound), false),
            Key::Quick => toggle(self, What::Quick(Quick::Main), false),
            Key::Notifications => {
                if self.panel() == Some(&What::Home) && !self.st.on_tab(Tab::Notes) {
                    self.set_field(None);
                    self.st.show_tab(Tab::Notes);
                    self.open(What::Home, Some(self.here()), None);
                } else {
                    self.st.show_tab(Tab::Notes);
                    toggle(self, What::Home, false);
                }
            }
            Key::Tray => {
                self.open(What::Quick(Quick::Main), Some(self.here()), None);
                // The icons only have places once Quick settings has been painted.
                self.focus_tray = true;
            }
            Key::App(n, new) => {
                // Counted along the bar of the main screen, whatever the others show.
                let at = At { monitor: self.st.main, ..self.keyboard() };
                if let Some(id) = self.st.buttons_on(at.monitor).get(n).map(|t| t.id.clone()) {
                    if let Some(f) = folder_id(&id) {
                        return toggle(self, What::Folder(f), false);
                    }
                    self.act(if new { Act::NewWindow(id) } else { Act::App(id) }, at);
                }
            }
            Key::Caps(on) => self.hint(crate::ui::g::UP, "Caps Lock", if on { tr("On") } else { tr("Off") }, false),
            Key::VolumeUp => self.volume(2),
            Key::VolumeDown => self.volume(-2),
            Key::Mute => {
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.st.sound.muted ^= true;
                self.volume_shown();
            }
            Key::Switch(back) => self.switch(back, false),
            Key::SwitchApp(back) => self.switch(back, true),
            Key::Native(k, shift) => self.native(VIRTUAL_KEY(k), shift),
            Key::SwitchKey(k) => self.switch_key(VIRTUAL_KEY(k)),
            Key::SwitchDone => {
                let to = self.st.switch.get(self.st.selected).copied();
                self.end_switch(to.is_none());
                if let Some(h) = to {
                    wins::activate(h);
                }
            }
        }
    }
    /// What Windows does with Win and a letter. Only asked for when Windows did not get to see the keys.
    fn native(&mut self, k: VIRTUAL_KEY, shift: bool) {
        let program = match k {
            VK_L => return util::session::lock(),
            VK_UP | VK_DOWN => return wins::resize(wins::foreground(), k == VK_UP),
            VK_S if shift => "ms-screenclip:",
            VK_G => "ms-gamebar:",
            VK_I => "ms-settings:",
            VK_P => "DisplaySwitch.exe",
            VK_E => "explorer.exe",
            VK_R => {
                self.close(false);
                return util::thread("run", || {
                    taskbar::run_dialog();
                });
            }
            VK_D | VK_M => return self.show_desktop(),
            _ => return,
        };
        self.close(false);
        util::thread("open", move || {
            util::run(program, "", false);
        });
    }
    /// One step through the windows; the first one makes the list. `one_app`: only those of the app in front.
    fn switch(&mut self, back: bool, one_app: bool) {
        if self.st.switch.is_empty() {
            self.windows();
            let front = wins::foreground();
            let here = util::monitor_at(self.pointer().0, self.pointer().1);
            let st = &self.st;
            let all: Vec<smooth_core::switch::Entry> = st
                .wins
                .iter()
                .map(|w| smooth_core::switch::Entry { win: w.hwnd, app: st.owner.get(&w.hwnd).cloned().unwrap_or_default(), minimised: w.minimized, here: w.monitor == here, topmost: w.topmost })
                .collect();
            let all = smooth_core::switch::by_use(all, &self.recent);
            let app = st.owner.get(&front).cloned();
            if one_app && app.is_none() {
                return self.clear_switch();
            }
            self.switch_all = smooth_core::switch::list(&all, &st.cfg.switcher, app.as_deref().filter(|_| one_app));
            if self.switch_all.is_empty() {
                return self.clear_switch();
            }
            self.st.switch = self.switch_all.clone();
            self.st.selected = smooth_core::switch::start(&self.st.switch, front, back);
            self.st.drafts.remove(&Field::Filter);
            // A quick press switches at once, without showing anything.
            self.after(Tick::Switcher, self.st.cfg.switcher.wait as u64);
        }
        self.choose(if back { -1 } else { 1 });
    }
    fn choose(&mut self, by: isize) {
        let n = self.st.switch.len();
        if n > 0 {
            self.st.selected = (self.st.selected as isize + by).rem_euclid(n as isize) as usize;
            self.dirty |= topic::VIEW;
        }
    }
    pub fn open_switcher(&mut self) {
        if keys::SWITCHING.load(Relaxed) && !self.switch_all.is_empty() {
            self.open(What::Switcher, Some(self.here()), None);
        }
    }
    fn end_switch(&mut self, back: bool) {
        if self.panel() == Some(&What::Switcher) {
            self.close(back);
        } else {
            self.clear_switch();
        }
    }
    /// Every window side by side, to look at and to choose from: it stays until one is chosen, or is asked for
    /// again. `app`: only the windows of this app.
    pub fn overview(&mut self, app: Option<String>) {
        if self.panel() == Some(&What::Switcher) {
            return self.end_switch(true);
        }
        self.windows();
        // Asked for from a panel of ours, the window in front is the one that was before it.
        let front = Some(wins::foreground()).filter(|f| !self.screens.iter().any(|s| s.input == *f)).unwrap_or(self.before);
        let st = &self.st;
        let all: Vec<smooth_core::switch::Entry> = st
            .wins
            .iter()
            .map(|w| smooth_core::switch::Entry { win: w.hwnd, app: st.owner.get(&w.hwnd).cloned().unwrap_or_default(), minimised: w.minimized, here: true, topmost: w.topmost })
            .collect();
        let list = smooth_core::switch::overview(&smooth_core::switch::by_use(all, &self.recent), app.as_deref());
        if list.is_empty() {
            self.close(false);
            return self.hint(crate::ui::g::WINDOW, tr("No windows"), "", false);
        }
        self.cancel(Tick::Switcher);
        self.st.selected = list.iter().position(|w| *w == front).unwrap_or(0);
        (self.switch_all, self.st.switch) = (list.clone(), list);
        self.st.drafts.remove(&Field::Filter);
        self.st.overview = true;
        self.open(What::Switcher, Some(self.here()), None);
    }
    pub fn clear_switch(&mut self) {
        self.st.overview = false;
        self.cancel(Tick::Switcher);
        keys::SWITCHING.store(false, Relaxed);
        self.st.switch.clear();
        self.switch_all.clear();
    }
    fn switch_key(&mut self, k: VIRTUAL_KEY) {
        let filter = !self.st.draft(Field::Filter).is_empty();
        match k {
            VK_ESCAPE => return self.end_switch(true),
            VK_LEFT => return self.choose(-1),
            VK_RIGHT => return self.choose(1),
            VK_UP | VK_DOWN => return self.go_switcher(if k == VK_UP { -1.0 } else { 1.0 }),
            VK_DELETE => {
                if let Some(h) = self.st.switch.get(self.st.selected).copied() {
                    wins::close(h);
                    self.st.wins.retain(|x| x.hwnd != h);
                    self.st.switch.retain(|x| *x != h);
                    self.switch_all.retain(|x| *x != h);
                    self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                    self.dirty |= topic::ALL;
                }
                return;
            }
            VK_RETURN => return self.key(keys::Key::SwitchDone),
            VIRTUAL_KEY(0x31..=0x39) if !filter => {
                let i = (k.0 - VK_1.0) as usize;
                if i < self.st.switch.len() {
                    self.st.selected = i;
                    self.key(keys::Key::SwitchDone);
                }
                return;
            }
            VK_BACK => self.st.drafts.entry(Field::Filter).or_default().delete(Move::Left),
            _ => {
                let c = unsafe { char::from_u32(MapVirtualKeyW(k.0 as u32, MAPVK_VK_TO_CHAR) & 0xffff) };
                let Some(c) = c.filter(|c| c.is_alphanumeric() || *c == ' ') else { return };
                self.st.drafts.entry(Field::Filter).or_default().insert(&c.to_lowercase().to_string());
            }
        }
        self.filter_switcher();
    }
    /// One row up or down.
    fn go_switcher(&mut self, dy: f32) {
        let Some((n, slot)) = self.front() else { return };
        let Some(s) = self.screens[n].surface(slot) else { return };
        if let Some(i) = crate::views::switcher::row(&s.page.out.spots, &self.st.switch, self.st.selected, dy) {
            self.st.selected = i;
            self.dirty |= topic::VIEW;
        }
    }
    fn filter_switcher(&mut self) {
        let q = self.st.draft(Field::Filter).trim().to_string();
        let st = &self.st;
        let fits = |h: &isize| {
            let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) else { return false };
            let app = st.owner.get(h).map(|o| st.app_name(o)).unwrap_or_default();
            q.is_empty() || smooth_core::search::score(&q, &app).max(smooth_core::search::score(&q, &w.title)).is_some()
        };
        let v: Vec<isize> = self.switch_all.iter().filter(|h| fits(h)).copied().collect();
        self.st.switch = v;
        self.st.selected = 0;
        self.dirty |= topic::VIEW | topic::EDIT;
        if self.waiting(Tick::Switcher) {
            self.later(Tick::Switcher, 0);
        }
    }

    /// Put a panel that opened by itself under the user's control.
    fn keep_open(&mut self, h: isize) {
        self.soft = false;
        self.cancel(Tick::Unhover);
        if !self.run.hands_off {
            let front = wins::foreground();
            if !self.screens.iter().any(|s| s.input == front) {
                self.before = front;
            }
            win::focus(h);
        }
    }

    // Dragging from other programs.

    pub fn dragged(&mut self, h: isize, at: Option<(i32, i32)>) {
        let Some(n) = self.index(h) else { return };
        match at {
            Some((sx, sy)) => {
                self.last = (sx, sy);
                self.at_the_edge(n);
                let (x, y) = self.screens[n].desktop_point(sx, sy);
                let hit = self.screens[n].hit(&self.st, x, y);
                let on_pill = matches!(hit, Some((Slot::Bar(Island::Pill), _)));
                // An app with windows brings one forward when something is held over it, as the taskbar of Windows does.
                let over = hit.and_then(|(slot, place)| match &self.screens[n].spot(slot, place?)?.0.act {
                    Act::App(id) if !self.st.windows_on(id, self.screens[n].m.id).is_empty() => Some(id.clone()),
                    _ => None,
                });
                if over.as_ref() != self.sprung.as_ref().map(|s| &s.0) {
                    self.sprung = over.map(|id| (id, false));
                    match self.sprung {
                        Some(_) => self.later(Tick::Spring, 700),
                        None => self.cancel(Tick::Spring),
                    }
                }
                // The pill is a place to put things down, whether or not the stash is on show: then it is a tray.
                if on_pill && !self.st.bringing && self.panel().is_none_or(|w| *w == What::Home) {
                    self.st.bringing = true;
                    self.st.show_tab(Tab::Stash);
                    self.st.day = self.st.today();
                    self.dirty |= topic::VIEW | topic::LISTS;
                    if let (true, m, Some(r)) = (self.shown.panel.is_none(), self.screens[n].m.id, self.screens[n].island(Island::Pill)) {
                        self.open_soft(What::Home, m, r);
                    }
                }
                self.cancel(Tick::Unhover);
            }
            None => {
                self.sprung = None;
                self.cancel(Tick::Spring);
                self.after(Tick::Unhover, 350)
            }
        }
    }
    pub fn dropped(&mut self, h: isize, files: Vec<String>, text: Option<String>) {
        use smooth_core::stash::StashKind;
        self.sprung = None;
        self.cancel(Tick::Spring);
        let (x, y) = self.last;
        let on = self.index(h).and_then(|n| {
            let (x, y) = self.screens[n].desktop_point(x, y);
            self.screens[n].hit(&self.st, x, y)
        });
        let bin = |a: &Self| {
            let (n, (slot, place)) = (a.index(h)?, on?);
            a.screens[n].spot(slot, place?).map(|(s, _)| s.pic.as_deref().is_some_and(|p| p.starts_with(crate::icons::BIN)))
        };
        // The app it was dropped on, to open it.
        let app = |a: &Self| {
            let (n, (slot, place)) = (a.index(h)?, on?);
            match &a.screens[n].spot(slot, place?)?.0.act {
                Act::App(id) => Some(id.clone()),
                _ => None,
            }
        };
        if !files.is_empty() && bin(self) == Some(true) {
            // Thrown away, and not kept.
            crate::jobs::bin(&self.link, crate::jobs::Bin::Take(files));
            return;
        } else if !files.is_empty() && matches!(on, Some((Slot::Bar(Island::Apps | Island::Folders), _))) {
            crate::jobs::dropped(&self.link, files, app(self));
        } else if !files.is_empty() {
            self.keep_dropped(StashKind::Files(files));
        } else if let Some(t) = text.filter(|t| !t.trim().is_empty()) {
            self.keep_dropped(StashKind::Text(t));
        }
        self.st.show_tab(Tab::Stash);
        self.after(Tick::Unhover, 1200);
    }
    /// Asked for by a screen reader.
    pub fn asked(&mut self, h: isize, id: usize, what: Ask) {
        let Some((slot, place)) = crate::uia::decode(id) else { return };
        let Some(n) = self.index(h) else { return };
        let Some((s, r)) = self.screens[n].spot(slot, place).map(|(s, r)| (s.clone(), r)) else { return };
        match (what, &s.act) {
            (Ask::Focus, _) => self.focus_on(n, slot, place),
            (Ask::Value(v), Act::Slide(x)) => {
                self.slide_to(x, v);
                self.slide_end(x);
            }
            (Ask::Text(t), Act::Field(f)) => {
                self.set_field(Some(*f));
                self.st.drafts.insert(*f, TextBox::new(&t));
                self.dirty |= topic::EDIT;
                self.edited(*f);
            }
            _ => self.act(s.act, At { monitor: self.screens[n].m.id, slot, from: r, x: r.x, y: r.bottom() }),
        }
    }

    /// Beside the pointer, far enough for its shadow not to change the colour being picked.
    pub fn cursor_tip(&mut self, text: String, x: i32, y: i32) {
        let id = util::monitor_at(x, y);
        let Some(s) = self.screens.iter().find(|s| s.m.id == id) else { return };
        let (ux, uy) = s.point(x - s.m.x, y - s.m.y);
        let side = if ux + 180.0 > s.ctx.w { -90.0 } else { 90.0 };
        self.shown.picker = Some(Panel { what: What::Tip(text), monitor: id, from: rect(ux + side - 20.0, uy + 10.0, 40.0, 20.0) });
        self.dirty |= topic::VIEW;
    }
}

fn first_tray<'a>(mut spots: impl Iterator<Item = (Place, &'a Act)>) -> Option<Place> {
    spots.find_map(|(p, a)| matches!(a, Act::Tray(_)).then_some(p))
}

/// What a key for a panel does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Open,
    Close,
    /// What is open is on another screen than the pointer.
    Move,
}
/// `open`: the panel that is open and its screen. `any`: the key closes every panel, not only its own.
fn answer(open: Option<(&What, isize)>, key: &What, here: isize, any: bool) -> Answer {
    match open {
        Some((w, _)) if !any && w != key => Answer::Open,
        Some((_, screen)) if screen == here => Answer::Close,
        Some(_) => Answer::Move,
        None => Answer::Open,
    }
}

fn pointer_moved(origin: &mut Option<(i32, i32)>, at: (i32, i32)) -> bool {
    match *origin {
        Some(start) if (at.0 - start.0).abs().max((at.1 - start.1).abs()) <= 4 => false,
        Some(_) => {
            *origin = None;
            true
        }
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win_b_skips_controls_and_hidden_icons() {
        let controls = [(Place::Chrome(0), &Act::Wifi(true))];
        assert_eq!(first_tray(controls.into_iter()), None);
        let icons = [(Place::Chrome(1), &Act::Tray(3)), (Place::Chrome(2), &Act::Tray(6))];
        assert_eq!(first_tray(controls.into_iter().chain(icons)), Some(Place::Chrome(1)));
    }

    #[test]
    fn a_key_opens_its_panel_where_the_pointer_is() {
        let (start, home, clips) = (What::Start, What::Home, What::Clips);
        assert_eq!(answer(None, &start, 1, true), Answer::Open);
        assert_eq!(answer(Some((&start, 1)), &start, 1, true), Answer::Close);
        assert_eq!(answer(Some((&start, 1)), &start, 2, true), Answer::Move);
        // The Windows key closes whatever is open, but only on its own screen.
        assert_eq!(answer(Some((&home, 1)), &start, 1, true), Answer::Close);
        assert_eq!(answer(Some((&home, 1)), &start, 2, true), Answer::Move);
        assert_eq!(answer(Some((&start, 1)), &clips, 1, false), Answer::Open);
        assert_eq!(answer(Some((&clips, 1)), &clips, 2, false), Answer::Move);
    }

    #[test]
    fn switcher_ignores_still_cursor_until_it_moves() {
        let mut origin = Some((500, 300));
        assert!(!pointer_moved(&mut origin, (500, 300)));
        assert!(!pointer_moved(&mut origin, (504, 297)));
        assert_eq!(origin, Some((500, 300)));
        assert!(pointer_moved(&mut origin, (505, 300)));
        assert_eq!(origin, None);
        assert!(pointer_moved(&mut origin, (500, 300)));
    }
}
