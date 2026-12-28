//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::config::start_key;
use smooth_core::i18n::tr;
use smooth_core::tasks::folder_id;
use smooth_core::{rect, Rect};

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// What stands where the pinned apps are: an app, or a folder of them where the first of its apps would be.
pub fn tiles(st: &State) -> Vec<String> {
    st.cfg.bar.start_tiles(&pinned(st))
}
/// The folder that is open, and the pinned apps in it. Typing makes it the search like everything else.
pub fn opened(st: &State) -> Option<(u32, Vec<String>)> {
    let id = st.start_folder.filter(|_| !searching(st))?;
    let apps = st.cfg.bar.start_apps_in(id, &pinned(st));
    (!apps.is_empty()).then_some((id, apps))
}
/// How high the line above an open folder is: the way back and its name.
const HEAD: f32 = 46.0;
/// The apps listed below the pins.
fn listed(st: &State) -> &[smooth_platform::apps::App] {
    if st.cfg.search.all_apps {
        &st.apps
    } else {
        &[]
    }
}
/// One app in Start when it takes the screen, and how large its icon is.
const BIG: (f32, f32) = (132.0, 126.0);
pub const BIG_ICON: f32 = 60.0;
/// Start as a grid of every app, across the screen. Typing still makes it the search.
fn wide(st: &State) -> bool {
    st.cfg.search.launchpad && !searching(st)
}
fn columns(w: f32) -> usize {
    ((w / BIG.0).floor() as usize).max(4)
}
/// The pinned ones first, as apps and folders, then all the others, if they are wanted.
fn every(st: &State) -> Vec<String> {
    let pins = pinned(st);
    let rest: Vec<String> = listed(st).iter().map(|a| a.id.clone()).filter(|id| !pins.contains(id)).collect();
    tiles(st).into_iter().chain(rest).collect()
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        // A file on show wants room.
        let list = if st.peek.is_some() { list.max(400.0) } else { list };
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    if wide(st) {
        // From below a pill at the top to above the bar, and not so wide that the eye has to travel.
        let top = if st.docked() { 44.0 } else { 16.0 };
        let (w, h) = ((ctx.w - 96.0).clamp(640.0, 1560.0).min(ctx.w - 24.0), (ctx.h - crate::layout::STRIP - 20.0 - top).max(420.0));
        if !st.cfg.search.all_apps {
            // The pinned ones alone do not need the screen: as large as they ask for, like a folder that was opened.
            let n = every(st).len().max(1);
            let cols = n.clamp(5, columns(w - 2.0 * PAD));
            let rows = n.div_ceil(cols) as f32;
            return ((cols as f32 * BIG.0 + 2.0 * PAD).min(w), (PAD + 48.0 + 12.0 + rows * BIG.1 + 8.0 + 10.0 + 40.0 + PAD).min(h));
        }
        return (w, h);
    }
    let pins = tiles(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if listed(st).is_empty() { 0.0 } else { 34.0 + 2.4 * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    let top = if wide(st) { top.center(top.w.min(440.0), top.h) } else { top };
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let list = if let Some((_, apps)) = opened(st) {
        let (cols, tall) = if wide(st) { (columns(a.w), BIG.1) } else { (COLS, TILE) };
        HEAD + apps.len().div_ceil(cols) as f32 * tall + 8.0
    } else if wide(st) {
        every(st).len().div_ceil(columns(a.w)) as f32 * BIG.1 + 8.0
    } else {
        30.0 + tiles(st).len().div_ceil(COLS).max(1) as f32 * TILE
            + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 }
            + if listed(st).is_empty() { 0.0 } else { 34.0 + listed(st).len().div_ceil(COLS) as f32 * TILE }
    };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

/// The place of an app or of a folder. One that is pinned can be taken to another place: it is darker while it is
/// held, and lit while another is held over it that would join it if it was let go.
fn place(ui: &mut Ui, q: Rect, radius: f32, tile: &str, name: &str, pinned: bool, (act, menu): (Act, Menu)) {
    let key = start_key(tile);
    if pinned && ui.st.onto.as_deref() == Some(key.as_str()) {
        ui.p.fill(q, radius, ui.c.accent.alpha(0.45));
    } else if pinned && ui.st.held_row.as_deref() == Some(key.as_str()) {
        ui.p.fill(q, radius, ui.c.track);
    }
    let s = ui.spot(q, name, radius, act);
    s.alt = Act::Open(What::Menu(menu));
    s.drag = pinned.then_some(key);
}
/// How large a tile is drawn: the whole of it, its icon and its name.
struct Look {
    inset: (f32, f32),
    radius: f32,
    icon: f32,
    top: f32,
    name: (f32, f32),
}
const SMALL: Look = Look { inset: (4.0, 3.0), radius: 16.0, icon: 40.0, top: 12.0, name: (28.0, 12.0) };
const LARGE: Look = Look { inset: (5.0, 4.0), radius: 20.0, icon: BIG_ICON, top: 14.0, name: (32.0, 12.5) };

/// An app, or a folder of pinned ones if `id` is called like one and `pinned` says it stands among them.
fn tile(ui: &mut Ui, r: Rect, id: &str, pinned: bool, look: &Look) {
    let st = ui.st;
    let q = r.inset(look.inset.0, look.inset.1);
    let icon = rect(q.cx() - look.icon / 2.0, q.y + look.top, look.icon, look.icon);
    let name = match folder_id(id).filter(|_| pinned) {
        Some(f) => {
            let name = st.start_folder_name(f);
            place(ui, q, look.radius, id, &name, true, (Act::StartFolder(Some(f)), Menu::StartFolder(f)));
            if ui.p.sees(icon) {
                let picture = |a: &String| match st.icon(a) {
                    Some(b) => Drawn::Icon(b, 1.0),
                    None => Drawn::Letter(st.app_name(a)),
                };
                let inside: Vec<Drawn> = st.cfg.bar.start_apps_in(f, &self::pinned(st)).iter().take(4).map(picture).collect();
                draw_sprite(ui.p, &ui.c, &Drawn::Folder(inside), icon);
            }
            name
        }
        None => {
            let name = st.app_name(id);
            place(ui, q, look.radius, id, &name, pinned, (Act::Launch(id.into()), Menu::StartApp(id.into())));
            ui.picture(&IconRef::App(id.into()), icon);
            name
        }
    };
    ui.center(&name, rect(q.x + 5.0, q.bottom() - look.name.0, q.w - 10.0, 20.0), look.name.1, 400, ui.c.text);
}

/// A folder that was opened: the way back, what it is called, and the apps in it.
fn folder(ui: &mut Ui, mut a: Rect, id: u32, apps: &[String]) {
    let mut head = a.cut_top(HEAD);
    head.cut_bottom(8.0);
    ui.icon_button(head.cut_left(38.0).center(34.0, 34.0), g::LEFT, tr("Back"), Act::StartFolder(None));
    head.cut_left(6.0);
    ui.field(head.cut_left(head.w.min(320.0)), Field::StartFolder(id), tr("Name of the folder"), None, 13.5);
    let (cols, tall, look) = if wide(ui.st) { (columns(a.w), BIG.1, &LARGE) } else { (COLS, TILE, &SMALL) };
    for row in apps.chunks(cols) {
        for (app, r) in row.iter().zip(a.cut_top(tall).columns(cols, 0.0)) {
            tile(ui, r, app, true, look);
        }
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    if let Some((id, apps)) = opened(st) {
        return folder(ui, a, id, &apps);
    }
    if wide(st) {
        let (cols, pins) = (columns(a.w), tiles(st).len());
        for (n, row) in every(st).chunks(cols).enumerate() {
            for (i, (id, r)) in row.iter().zip(a.cut_top(BIG.1).columns(cols, 0.0)).enumerate() {
                tile(ui, r, id, n * cols + i < pins, &LARGE);
            }
        }
        return;
    }
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = tiles(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, id, true, &SMALL);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    if !listed(st).is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in listed(st).chunks(COLS) {
        for (app, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, &app.id, false, &SMALL);
        }
    }
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    if let Some(p) = &st.peek {
        return super::palette::peek(ui, a, p);
    }
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_platform::apps::App;

    #[test]
    fn without_all_apps_the_whole_screen_shows_the_pinned_ones_alone() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.search.launchpad = true;
        st.cfg.bar.start_pins = Some(vec!["b".into()]);
        st.apps = ["a", "b", "c"].iter().map(|id| App { id: id.to_string(), name: id.to_string(), ..Default::default() }).collect();
        assert_eq!(every(&st), ["b", "a", "c"]);
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let all = size(&st, ctx);
        st.cfg.search.all_apps = false;
        assert_eq!(every(&st), ["b"]);
        // And it is no larger than what is in it asks for.
        let few = size(&st, ctx);
        assert!(few.0 < all.0 && few.1 < all.1, "{few:?} {all:?}");
    }

    #[test]
    fn what_is_pinned_can_be_taken_to_another_place_and_nothing_else() {
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) };
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.bar.start_pins = Some(vec!["b".into(), "c".into()]);
        st.apps = ["a", "b", "c", "d"].iter().map(|id| App { id: id.to_string(), name: id.to_string(), ..Default::default() }).collect();
        let gfx = smooth_compose::Gfx::new().unwrap();
        // The small Start and the one that takes the screen.
        for wide in [false, true] {
            st.cfg.search.launchpad = wide;
            let mut taken = vec![];
            gfx.offscreen(900, 900, 1.0, |p| {
                p.inner(rect(0.0, 0.0, 900.0, 900.0), |p| {
                    let mut ui = Ui::new(p, &st, Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 });
                    body(&mut ui);
                    taken = ui.out.spots.iter().map(|s| (s.label.clone(), s.drag.clone())).collect();
                })
            })
            .unwrap();
            let held: Vec<(&str, bool)> = taken.iter().map(|(name, key)| (name.as_str(), *key == Some(smooth_core::config::start_key(name)))).collect();
            assert!(taken.iter().all(|(name, key)| key.is_none() || *key == Some(smooth_core::config::start_key(name))));
            // The small one lists every app once more below the pinned ones; the wide one only the others.
            let rest: &[(&str, bool)] = if wide { &[("a", false), ("d", false)] } else { &[("a", false), ("b", false), ("c", false), ("d", false)] };
            assert_eq!(held, [&[("b", true), ("c", true)], rest].concat(), "wide: {wide}");
        }
    }

    #[test]
    fn pinned_apps_in_a_folder_are_one_tile_that_opens() {
        use windows::Win32::System::WinRT::*;
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) };
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.search.all_apps = false;
        st.cfg.bar.start_pins = Some(["a", "b", "c", "d"].map(String::from).to_vec());
        st.apps = ["a", "b", "c", "d"].iter().map(|id| App { id: id.to_string(), name: id.to_string(), ..Default::default() }).collect();
        let id = st.cfg.bar.start_combine("c", "b").unwrap();
        let gfx = smooth_compose::Gfx::new().unwrap();
        let shown = |st: &State| {
            let mut spots = vec![];
            gfx.offscreen(900, 900, 1.0, |p| {
                p.inner(rect(0.0, 0.0, 900.0, 900.0), |p| {
                    let mut ui = Ui::new(p, st, Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 });
                    body(&mut ui);
                    spots = ui.out.spots.iter().map(|s| (s.label.clone(), s.act.clone(), s.drag.clone())).collect();
                })
            })
            .unwrap();
            spots
        };
        for wide in [false, true] {
            st.cfg.search.launchpad = wide;
            st.start_folder = None;
            // The folder is where the first of its apps was, is called after them, and can be dragged like an app.
            let all = shown(&st);
            let names: Vec<&str> = all.iter().map(|s| s.0.as_str()).collect();
            assert_eq!(names, ["a", "b, c", "d"], "wide: {wide}");
            assert!(matches!(all[1].1, Act::StartFolder(Some(f)) if f == id));
            assert_eq!(all[1].2, Some(start_key(&smooth_core::tasks::folder_key(id))));
            // Opened, it shows the way back, its name and what is in it.
            st.start_folder = Some(id);
            let inside = shown(&st);
            assert!(matches!(inside[0].1, Act::StartFolder(None)));
            let apps: Vec<&str> = inside.iter().filter(|s| s.2.is_some()).map(|s| s.0.as_str()).collect();
            assert_eq!(apps, ["b", "c"], "wide: {wide}");
            // Typing is the search, whatever was open.
            st.drafts.insert(Field::Search, smooth_core::edit::TextBox::new("x"));
            assert_eq!(opened(&st), None);
            st.drafts.clear();
        }
        // A folder that is no longer there shows all that is pinned.
        st.start_folder = Some(99);
        assert_eq!(opened(&st), None);
    }
}
