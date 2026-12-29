//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
        Page::Top => (g::SCREEN, tr("Bar at the top")),
        Page::Arrange => (g::MORE, tr("Arrangement")),
        Page::Quick => (g::SPEED, tr("Quick settings")),
        Page::Windows => (g::WINDOW, tr("Windows and switching")),
        Page::Connect => (g::LINK, tr("Other apps")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    // Everything there is to set is for those who ask for it.
    let advanced = ui.st.cfg.general.advanced;
    let low = nav.cut_bottom(36.0);
    ui.text(tr("Advanced settings"), low.inset(11.0, 0.0), 12.5, 400, c.dim);
    ui.toggle(low, 6.0, 12.0, advanced, tr("Advanced settings"), Act::Set(Rc::new(|c| c.general.advanced ^= true)));
    let pages: Vec<Page> = Page::shown(advanced).collect();
    let each = (nav.h / pages.len() as f32).min(40.0);
    for x in pages {
        let r = nav.cut_top(each).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    // With a place on the bar to wait at, closing is for good and putting away is its own button.
    let away = ui.st.cfg.bar.minimised;
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), if away { Act::Leave } else { Act::Close }).tip = Some(tr("Close").into());
    if away {
        ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::MINIMISE, tr("Minimise"), Act::Close).tip = Some(tr("Minimise").into());
    }
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        // Most of the row at the most. Where there is nothing under the title, all that the title leaves.
        let room = self.a.w - 2.0 * ROW_PAD;
        let most = if sub.is_empty() { (room - self.ui.p.measure(title, 13.5, 400) - 22.0).max(room * 0.62) } else { room * 0.62 };
        let w = (w * items.len() as f32).min(most);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// A row that is dragged up or down among those of its list. `key` says which list and which row, as
    /// `Config::reorder` reads it. At its end a switch, or a button that takes it away, or both.
    fn sortable(&mut self, key: String, title: &str, switch: Option<(bool, Act)>, remove: Option<Act>) {
        let r = self.a.cut_top(46.0).inset(0.0, 3.0);
        if self.dry {
            return;
        }
        let c = self.ui.c;
        let held = self.ui.st.held_row.as_deref() == Some(key.as_str());
        self.ui.p.fill(r, ROW_RADIUS, if held { c.track } else { c.card });
        // Six dots to take it by.
        for (dx, dy) in [(0.0, -5.0), (0.0, 0.0), (0.0, 5.0), (5.0, -5.0), (5.0, 0.0), (5.0, 5.0)] {
            self.ui.p.circle(r.x + ROW_PAD + dx, r.cy() + dy, 1.3, if held { c.text } else { c.faint });
        }
        let mut q = rect(r.x + ROW_PAD + 20.0, r.y, r.w - ROW_PAD * 2.0 - 20.0, r.h);
        let s = self.ui.spot(r, title, ROW_RADIUS, Act::None);
        s.drag = Some(key);
        s.detail = tr("Drag to move").into();
        s.glow = None;
        if let Some((on, act)) = switch {
            self.ui.toggle(rect(r.right() - 74.0, r.y, 74.0, r.h), ROW_PAD, ROW_RADIUS, on, title, act);
            q.cut_right(58.0);
        }
        if let Some(act) = remove {
            self.ui.icon_button(q.cut_right(32.0).center(30.0, 30.0), g::DELETE, tr("Remove"), act).detail = title.into();
        }
        self.ui.text(title, q, 13.5, 400, c.text);
    }
    /// Two fields side by side and a button that makes something of what is in them.
    fn pair(&mut self, a: (Field, &str), b: (Field, &str), label: &str, act: Act) {
        let r = self.a.cut_top(50.0).inset(0.0, 3.0);
        if self.dry {
            return;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let mut q = r.inset(ROW_PAD, 0.0);
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        self.ui.button(q.cut_right(w).center(w, 32.0), None, label, Kind::Normal, act);
        q.cut_right(10.0);
        let first = q.cut_left((q.w - 10.0) * 0.36);
        q.cut_left(10.0);
        for ((f, hint), at) in [(a, first), (b, q)] {
            self.ui.field(rect(at.x, at.cy() - 17.0, at.w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = hint.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

/// What a corner of the screen does.
pub fn corner_name(c: Corner) -> &'static str {
    match c {
        Corner::Nothing => tr("Off"),
        Corner::Desktop => tr("Show desktop"),
        Corner::Windows => tr("All windows"),
        Corner::TaskView => tr("Task View"),
        Corner::Start => tr("Start"),
        Corner::Lock => tr("Lock"),
    }
}

pub fn status_name(i: StatusItem) -> &'static str {
    match i {
        StatusItem::Weather => tr("Weather"),
        StatusItem::Keyboard => tr("Keyboard layout"),
        StatusItem::Network => tr("Network"),
        StatusItem::Sound => tr("Sound"),
        StatusItem::Battery => tr("Battery"),
        StatusItem::Clock => tr("Date and time"),
    }
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
        Island::Folders => tr("Folders"),
        Island::Front => tr("App in front"),
        Island::Scripts => tr("Scripts"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("How much of the desktop"));
            let extent = cfg.extent();
            let set = |e: Extent| Act::Set(Rc::new(move |c: &mut Config| c.set_extent(e)));
            l.choose(
                tr("Smooth is"),
                tr("The bar alone, or the whole desktop"),
                &[
                    (tr("Just the bar").to_string(), extent == Extent::Pills, set(Extent::Pills)),
                    (tr("Everything").to_string(), extent == Extent::All, set(Extent::All)),
                    (tr("Your own mix").to_string(), extent == Extent::Own, set(Extent::Own)),
                ],
            );
            if extent == Extent::Own {
                // The pieces themselves, which are otherwise spread over the pages.
                l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
                l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
                l.toggle(tr("Bar at the top"), tr("The app in front, the tray and the status are up there too, and windows start below"), cfg.bar.top_bar && st.docked(), |c| {
                    if c.bar.top_bar && c.bar.docked() {
                        c.bar.top_bar = false;
                    } else {
                        c.bar.edge = Edge::Bottom;
                        c.bar.pill_on_top = true;
                        c.bar.top_bar = true;
                    }
                });
                l.toggle(tr("Minimised windows"), tr("They wait next to the folders, and a click brings one back"), cfg.bar.minimised, |c| c.bar.set_minimised(!c.bar.minimised));
            }
            l.section(tr("Basics"));
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Seconds in the clock"), "", cfg.general.seconds, |c| c.general.seconds ^= true);
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            l.section(tr("Screen corners"));
            let widest = Corner::ALL.map(|c| l.ui.p.measure(corner_name(c), 13.0, 600)).into_iter().fold(0.0, f32::max);
            for (n, (title, now)) in [tr("Top left"), tr("Top right"), tr("Bottom left"), tr("Bottom right")].into_iter().zip(cfg.general.corners.all()).enumerate() {
                l.select(title, "", corner_name(now), widest, Menu::Corner(n));
            }
            if cfg.general.corners.all().iter().any(|c| *c != Corner::Nothing) {
                if let Some(q) = l.row(tr("Sensitivity"), tr("How long the pointer has to stay in the corner"), 270.0) {
                    let slider = rect(q.right() - 218.0, q.cy() - 14.0, 142.0, 28.0);
                    l.ui.slider(slider, cfg.general.corners.sensitivity(), None, tr("Sensitivity"), Slide::Corners);
                    let color = l.ui.c.text;
                    l.ui.right(&format!("{} ms", cfg.general.corners.wait()), rect(q.right() - 68.0, q.y, 68.0, q.h), 12.5, 400, color);
                }
            }
            l.note(tr("Push the pointer into a corner of the screen and this happens. Not over anything that is full screen."));
            l.toggle(tr("Click the wallpaper to show the desktop"), tr("Another click brings the windows back"), cfg.general.wallpaper_click, |c| c.general.wallpaper_click ^= true);
        }
        Page::Arrange => {
            l.section(tr("Islands on the bar"));
            l.note(tr("Drag a row to where it should be. On the bar itself the islands can be dragged too."));
            for i in cfg.bar.order.iter().copied().filter(|i| *i != Island::Front && (!i.collects() || cfg.bar.shows(*i))) {
                let on = cfg.bar.shows(i);
                let switch = i.can_hide().then(|| (on, Act::Set(Rc::new(move |c: &mut Config| c.bar.show(i, !on)))));
                l.sortable(format!("island:{i:?}"), island_name(i), switch, None);
            }
            let more: Vec<Island> = Island::ALL.iter().copied().filter(|i| i.can_hide() && !cfg.bar.order.contains(i)).collect();
            if !more.is_empty() {
                l.section(tr("More islands"));
                for i in more {
                    l.switch(island_name(i), "", false, Act::Set(Rc::new(move |c| c.bar.show(i, true))));
                }
            }
            if st.ledge() {
                l.section(tr("In the bar at the top"));
                l.note(tr("Small islands can stand up there, next to the tray, instead of in the row."));
                for i in cfg.bar.order.iter().copied().filter(|i| i.can_rise() && cfg.bar.shows(*i) && (!i.collects() || st.on_bar(*i))) {
                    let on = cfg.bar.up.contains(&i);
                    l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| c.bar.rise(i, !on))));
                }
            }
            l.section(tr("Clock and status"));
            for i in cfg.bar.status.iter().copied() {
                let on = cfg.bar.status_shows(i);
                l.sortable(format!("status:{i:?}"), status_name(i), Some((on, Act::Set(Rc::new(move |c: &mut Config| c.bar.status_show(i, !on))))), None);
            }
            l.toggle(tr("Battery in numbers"), tr("How full it is, next to its picture"), cfg.bar.battery_percent, |c| c.bar.battery_percent ^= true);
        }
        Page::Quick => {
            l.section(tr("Buttons"));
            l.note(tr("Drag a row to where it should be. The first twelve that are on are shown."));
            let pal = l.ui.c;
            for (n, t) in cfg.quick.tiles.iter().enumerate() {
                let name = super::quick::tile(st, &pal, t).1;
                let name = if t.kind == TileKind::Theme { tr("Dark or light").to_string() } else { name };
                let on = t.on;
                let own = t.kind == TileKind::Own;
                let switch = Act::Set(Rc::new(move |c: &mut Config| c.quick.tiles.iter_mut().skip(n).take(1).for_each(|t| t.on = !on)));
                let remove = own.then(|| {
                    Act::Set(Rc::new(move |c: &mut Config| {
                        if c.quick.tiles.get(n).is_some_and(|t| t.kind == TileKind::Own) {
                            c.quick.tiles.remove(n);
                        }
                    }))
                });
                l.sortable(format!("tile:{n}"), &name, Some((on, switch)), remove);
            }
            l.section(tr("A button of your own"));
            l.pair((Field::TileName, tr("Name")), (Field::TileRun, tr("Program, file or address")), tr("Add"), Act::AddTile);
            l.note(tr("It opens a program, a file, a folder or an address: notepad.exe, https://example.com"));
        }
        Page::Windows => {
            l.section(tr("Switching with Alt+Tab"));
            if !cfg.general.alt_tab {
                l.note(tr("Windows does the switching now. Smooth takes it over under Shortcuts."));
            }
            l.pick(
                tr("Minimised windows"),
                "",
                picks!(cfg.switcher.minimised, switcher.minimised; tr("Shown") => Minimised::Show, tr("At the end") => Minimised::Last, tr("Left out") => Minimised::Hide),
            );
            l.toggle(tr("Only this screen"), tr("The windows of the screen the pointer is on"), cfg.switcher.this_screen, |c| c.switcher.this_screen ^= true);
            l.toggle(tr("One for each app"), tr("Its window that was used last"), cfg.switcher.per_app, |c| c.switcher.per_app ^= true);
            l.toggle(tr("Key above Tab"), tr("With Alt, through the windows of the app in front"), cfg.switcher.app_key, |c| c.switcher.app_key ^= true);
            l.pick(tr("The windows show"), tr("A quick press only switches"), picks!(cfg.switcher.wait, switcher.wait; tr("At once") => 0, tr("Soon") => 90, tr("Late") => 250));
            l.section(tr("Windows of other programs"));
            l.toggle(tr("No line around windows"), tr("Windows 11 draws a thin one around each"), cfg.windows.borderless, |c| c.windows.borderless ^= true);
            l.pick(
                tr("Corners"),
                "",
                picks!(cfg.windows.corners, windows.corners; "Windows" => CornerLook::Windows, tr("Round") => CornerLook::Round, tr("Small") => CornerLook::Small, tr("Square") => CornerLook::Square),
            );
            l.field(tr("Leave a program alone"), tr("The name of its file, then Enter"), Field::Except, "game.exe");
            for (n, e) in cfg.windows.except.iter().enumerate() {
                let w = l.ui.p.measure(tr("Remove"), 13.0, 600) + 32.0;
                if let Some(q) = l.row(e, "", w) {
                    let act = Act::Set(Rc::new(move |c: &mut Config| {
                        if n < c.windows.except.len() {
                            c.windows.except.remove(n);
                        }
                    }));
                    l.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, tr("Remove"), Kind::Normal, act).detail = e.clone();
                }
            }
            l.note(tr("Programs that run as administrator keep their look. When Smooth ends, every window is as Windows made it."));
        }
        Page::Connect => {
            l.section(tr("In the island"));
            l.toggle(tr("What other programs are doing"), tr("They say it with smooth --activity: a title, how far it is, a countdown"), cfg.connect.activities, |c| c.connect.activities ^= true);
            l.toggle(tr("Downloads"), tr("A file on its way into Downloads, and how much of it is there"), cfg.connect.downloads, |c| c.connect.downloads ^= true);
            l.toggle(tr("Join meetings"), tr("A click on the island joins a meeting that is about to begin"), cfg.connect.join, |c| c.connect.join ^= true);
            l.section(tr("Scripts"));
            l.note(tr("The last line a script writes stands on the bar, and it runs again every minute. How often, and what a click opens, is in the settings file."));
            for (n, s) in cfg.connect.scripts.iter().enumerate() {
                let name = if s.name.is_empty() { s.run.clone() } else { format!("{} · {}", s.name, s.run) };
                let remove = Act::Set(Rc::new(move |c: &mut Config| {
                    if n < c.connect.scripts.len() {
                        c.connect.scripts.remove(n);
                    }
                }));
                l.sortable(format!("script:{n}"), &name, None, Some(remove));
            }
            l.pair((Field::ScriptName, tr("Name")), (Field::ScriptRun, tr("Command")), tr("Add"), Act::AddScript);
            if !cfg.connect.scripts.is_empty() && !cfg.bar.shows(Island::Scripts) {
                l.switch(island_name(Island::Scripts), tr("The island that shows them is off"), false, Act::Set(Rc::new(|c| c.bar.show(Island::Scripts, true))));
            }
        }
        Page::Top => {
            if !st.ledge() {
                l.note(tr("There is no bar at the top yet. Switch it on here, or under Bar."));
                l.toggle(tr("Bar at the top"), tr("The app in front, the tray and the status are up there too, and windows start below"), cfg.bar.top_bar && st.docked(), |c| {
                    c.bar.edge = Edge::Bottom;
                    c.bar.pill_on_top = true;
                    c.bar.top_bar = true;
                });
                return;
            }
            l.section(tr("Look"));
            l.toggle(tr("Black bar"), tr("Black from side to side, not glass"), cfg.bar.top_black, |c| c.bar.top_black ^= true);
            l.toggle(tr("Black island"), tr("Black like the edge of the screen, not glass"), cfg.bar.island_black, |c| c.bar.island_black ^= true);
            l.section(tr("Clock"));
            l.toggle(tr("Clock in the bar"), tr("At its end, and the island in the middle has none"), cfg.bar.top_clock, |c| c.bar.top_clock ^= true);
            let day = smooth_core::date::Date::of(st.now);
            let short = format!("{} {}", smooth_core::i18n::weekday_short(day.weekday()), day.d);
            let long = smooth_core::i18n::long_date(day);
            l.pick(tr("Date"), "", picks!(cfg.bar.top_date, bar.top_date; &short => DateLook::Day, &long => DateLook::Long, tr("Off") => DateLook::Off));
            l.section(tr("Apps"));
            l.toggle(tr("Apps on the screen"), tr("Next to the app in front, as icons. A click brings one to the front"), cfg.bar.top_open, |c| c.bar.top_open ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            l.toggle(tr("Liquid glass"), tr("Clearer, with light at its edges"), cfg.look.liquid, |c| c.look.liquid ^= true);
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Genie when minimising"), tr("Into its place on the bar. Windows does not animate it meanwhile"), cfg.look.genie, |c| c.look.genie ^= true);
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
            if cfg.general.advanced {
                l.section(tr("Icons"));
                let pack = |id: &'static str| Act::Set(Rc::new(move |c: &mut Config| c.look.icon_pack = id.into()));
                let mut sets = vec![(tr("Their own").to_string(), cfg.look.icon_pack.is_empty(), pack(""))];
                sets.extend(smooth_core::iconpack::PACKS.iter().map(|p| (p.name.to_string(), cfg.look.icon_pack == p.id, pack(p.id))));
                l.choose(tr("Icons of apps"), "", &sets);
                l.note(tr("A set gives the apps on the bar icons in one style. The sets are free software made by others. The icon of each app is fetched from GitHub once and kept on this PC; GitHub can see which icons are asked for. An app the set does not know keeps its own icon."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            if cfg.bar.edge == Edge::Bottom {
                l.toggle(tr("Island at the top"), tr("The pill leaves the bar and becomes part of the top edge of the screen"), cfg.bar.pill_on_top, |c| c.bar.pill_on_top ^= true);
                if cfg.bar.pill_on_top {
                    l.toggle(tr("Black island"), tr("Black like the edge of the screen, not glass"), cfg.bar.island_black, |c| c.bar.island_black ^= true);
                    l.toggle(tr("Bar at the top"), tr("The app in front, the tray and the status are up there too, and windows start below"), cfg.bar.top_bar, |c| c.bar.top_bar ^= true);
                    if !cfg.bar.top_bar {
                        l.toggle(tr("Keep space for the island"), tr("Maximised windows start below it"), cfg.bar.island_space, |c| c.bar.island_space ^= true);
                    }
                }
            }
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the screen edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.toggle(tr("Come out over full-screen apps"), tr("When the pointer rests at the edge. Never in games"), cfg.bar.over_full_screen, |c| c.bar.over_full_screen ^= true);
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| i.can_hide()) {
                let on = cfg.bar.shows(i);
                let sub = if i == Island::Pill && !on { tr("The pill still comes out for notifications, codes and the volume.") } else { "" };
                l.switch(island_name(i), sub, on, Act::Set(Rc::new(move |c| c.bar.show(i, !on))));
            }
            if cfg.bar.shows(Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Folders"));
            l.button(tr("Folder on the bar"), tr("Or drop one on the apps"), tr("Choose"), Act::AddFolder);
            if !cfg.bar.folders.iter().any(|f| smooth_core::folder::name(&f.path).eq_ignore_ascii_case("Downloads")) {
                l.button(tr("Downloads"), tr("Newest first"), tr("Add"), Act::AddDownloads);
            }
            l.toggle(tr("Recycle Bin"), tr("Drop files on it to throw them away"), cfg.bar.bin, |c| c.bar.set_bin(!c.bar.bin));
            for f in &cfg.bar.folders {
                let k = f.path.clone();
                l.button(smooth_core::folder::name(&f.path), &f.path, tr("Remove"), Act::Set(Rc::new(move |c| c.bar.remove_folder(&k))));
            }
            l.section(tr("Apps"));
            let waits = |on: bool, look: WaitLook| {
                Act::Set(Rc::new(move |c: &mut Config| {
                    c.bar.set_minimised(on);
                    c.bar.minimised_as = look;
                }))
            };
            let (on, look) = (cfg.bar.minimised, cfg.bar.minimised_as);
            l.choose(
                tr("Minimised windows"),
                tr("They wait next to the folders, and a click brings one back"),
                &[
                    (tr("Off").to_string(), !on, waits(false, look)),
                    (tr("Names").to_string(), on && look == WaitLook::Names, waits(true, WaitLook::Names)),
                    (tr("Pictures").to_string(), on && look == WaitLook::Pictures, waits(true, WaitLook::Pictures)),
                ],
            );
            l.toggle(tr("Keep the last apps"), tr("Three apps that were closed stay at the end"), cfg.bar.recent_apps, |c| c.bar.recent_apps ^= true);
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            if cfg.home.media {
                l.toggle(tr("Music in the pill"), tr("What is playing, next to the clock"), cfg.home.pill_music, |c| c.home.pill_music ^= true);
                l.toggle(tr("Words of the song"), tr("The line that is sung, under the title. Asks lrclib.net with the title and the artist"), cfg.home.lyrics, |c| c.home.lyrics ^= true);
            }
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            // First, because its keys are the one thing here that nobody finds by looking at Start.
            l.section(tr("Command palette"));
            l.pick(
                tr("Opens with"),
                tr("A search in the middle of the screen"),
                picks!(cfg.search.palette, search.palette; tr("Off") => PaletteKey::Off, "Alt + Space" => PaletteKey::AltSpace, "Win + Alt + Space" => PaletteKey::WinAltSpace),
            );
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.toggle(tr("What I open often comes first"), tr("The list of it stays on this computer"), cfg.search.learn, |c| c.search.learn ^= true);
            l.toggle(tr("Convert money"), tr("Asks the European Central Bank for the rates of the day"), cfg.search.money, |c| c.search.money ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Start fills the screen"), tr("Every app as a large icon; typing still searches"), cfg.search.launchpad, |c| c.search.launchpad ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            if cfg.search.launchpad {
                l.pick(
                    tr("Behind Start"),
                    tr("The windows out of focus, or the wallpaper alone. No window is moved"),
                    picks!(cfg.search.behind, search.behind; tr("As it is") => Behind::Off, tr("Blurred") => Behind::Blur, tr("Desktop only") => Behind::Desktop),
                );
            }
            if !cfg.search.names.is_empty() {
                l.section(tr("Short names"));
                for (name, key) in &cfg.search.names {
                    let w = l.ui.p.measure(tr("Remove"), 13.0, 600) + 32.0;
                    // What it stands for, by its name if it is still there.
                    let stands = crate::search::named(st, key, 0).map_or(key.clone(), |h| h.title);
                    if let Some(q) = l.row(name, &stands, w) {
                        let gone = name.clone();
                        let act = Act::Set(Rc::new(move |c: &mut Config| {
                            c.search.names.remove(&gone);
                        }));
                        l.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, tr("Remove"), Kind::Normal, act).detail = name.clone();
                    }
                }
            }
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
            l.note(tr("“10 km in miles” converts. Space shows a file chosen with the arrows. Ctrl + K in the command palette gives a result a short name of your own."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.toggle(tr("Small things"), tr("Charging, a low battery, a Bluetooth device that connected, Caps Lock"), cfg.alerts.hints, |c| c.alerts.hints ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
                (false, _, true) => (Claude::Off, tr("Nothing is read")),
                _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
            };
            let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            ways.retain(|w| w.1 != Claude::App || st.found.claude);
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.shows(Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| c.bar.show(Island::Ai, !on))));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when Smooth closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            if cfg.feeds.clipboard {
                let times = [(tr("Never").to_string(), 0), (plural(1, "hour", "hours"), 1), (plural(1, "day", "days"), 24), (plural(7, "day", "days"), 168), (plural(30, "day", "days"), 720)];
                let items: Vec<_> = times.into_iter().map(|(name, h)| (name, cfg.feeds.forget_hours == h, Act::Set(Rc::new(move |c: &mut Config| c.feeds.forget_hours = h)))).collect();
                l.choose(tr("Forget what I copied"), tr("Pinned ones stay"), &items);
            }
            l.toggle(tr("Battery of AirPods"), tr("Hears what they say about themselves while they are connected. Nothing is sent"), cfg.feeds.pods, |c| c.feeds.pods ^= true);
            if cfg.feeds.pods {
                l.toggle(tr("Pause when one is taken out"), tr("And play on when it is back in the ear"), cfg.feeds.pods_pause, |c| c.feeds.pods_pause ^= true);
            }
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.note(tr("A set of icons, if you choose one, is fetched from GitHub, icon by icon."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| tr("looked at {}").replace("{}", &st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Smooth {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
