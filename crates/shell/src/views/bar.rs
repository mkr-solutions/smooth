//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Count, Detail, DiskShows, Island};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, span, tr, weekday_short};
use smooth_core::{rect, Rect};

pub const H: f32 = 40.0;
pub const PILL_H: f32 = 46.0;
pub const SLOT: f32 = 42.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Pill { pill_height(st) } else { H };
    let mut f = Flow { ui: None, sh, c: st.pal_of(&What::Island(i)), x: 0.0, h };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
pub fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast => 62.0,
        // A docked pill is a small thing at the top of the screen, unless it has something to say.
        p if st.docked() && (quiet(&p) || p == Pill::Hint) => 32.0,
        _ => PILL_H,
    }
}
/// What a docked pill shows for as long as it likes: the clock, and something small next to it. The rest is news,
/// and comes out as large as anywhere.
fn quiet(p: &Pill) -> bool {
    matches!(p, Pill::Idle | Pill::Media | Pill::Timer | Pill::Next(..) | Pill::Agents | Pill::Activity)
}
pub fn draw(ui: &mut Ui, i: Island) {
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(Menu::Island(i)));
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| Take::Stash(s.id)).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Without words on it, it says them when pointed at.
        s.tip = match i {
            Island::Ai if st.cfg.ai.detail == Detail::Rings => Some(s.detail.clone()),
            Island::ShowDesktop => Some(s.label.clone()),
            _ => None,
        };
    }
    if i == Island::Pill && st.on_ledge(i, h) && !bare(st) {
        // The island itself, in the bar it floats in.
        let a = ui.p.area().inset(0.0, FLOAT);
        ui.p.fill(a, a.h / 2.0, c.track);
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}
/// How far an island that floats in the bar at the top stays from the edges of the bar.
const FLOAT: f32 = 4.0;
/// Whether a docked pill has nothing at all on it: the clock is elsewhere, nothing plays, nothing was dropped on it.
fn bare(st: &State) -> bool {
    st.pill() == Pill::Idle && !st.pill_clock() && st.stash.shown(false).count() == 0
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Disk => s.disks.first().map_or(String::new(), |d| match st.cfg.bar.disk {
            DiskShows::Free => format!("{}: {}", d.letter, tr("{} free").replace("{}", &bytes(d.free))),
            DiskShows::Activity => format!("{}: {}", d.letter, tr("{} active").replace("{}", &percent(d.busy))),
        }),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect();
            let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::Update => Act::Open(What::Update),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Activity => {
                let a = st.activities.first()?;
                (format!("{}. {}", a.title, activity_says(st, a)), if a.open.is_empty() { Act::Toggle(What::Home) } else { Act::Url(a.open.clone()) })
            }
            // A meeting on the net that is about to begin: the click joins it.
            Pill::Next(start, title) if st.cfg.connect.join && start - st.now <= 300 && st.next_link().is_some() => (format!("{}: {title}", tr("Join")), Act::Url(st.next_link()?)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::ShowDesktop => Some((super::settings::island_name(i).into(), Act::ShowDesktop)),
        Island::Front => st.front().map(|(id, name)| (name, Act::Open(What::Menu(Menu::App(id.to_string()))))),
        Island::Status | Island::Apps | Island::Tray | Island::Folders | Island::Scripts => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    smooth_core::i18n::percent((v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}{}", bytes(v as u64), tr("/s"))
}

fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    let s = &st.sound;
    match (s.volume * 100.0) as u32 {
        _ if s.muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

fn pinned_tray(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.tray_pins.iter().filter_map(|key| st.tray.iter().position(|t| t.available() && t.pin_key == *key))
}

fn tray(f: &mut Flow, st: &State, ctx: Ctx) {
    let pins: Vec<_> = pinned_tray(st).collect();
    if pins.is_empty() {
        return;
    }
    let slots = ((ctx.w * 0.18 / 32.0) as usize).max(2);
    let visible = if pins.len() > slots { slots - 1 } else { pins.len() };
    f.gap(5.0);
    for &i in &pins[..visible] {
        f.add(32.0, |ui, r| super::quick::tray_icon(ui, i, r.center(32.0, 32.0)));
    }
    if visible < pins.len() {
        f.add(36.0, |ui, r| {
            let q = r.center(36.0, 32.0);
            ui.center(&format!("+{}", pins.len() - visible), q, 12.0, 600, ui.c.dim);
            ui.spot(q, tr("In the background"), 11.0, Act::Open(What::Quick(Quick::Main)));
        });
    }
    f.gap(5.0);
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return tray(f, st, ctx),
        Island::Folders => return folders(f, st, ctx),
        Island::Front => {
            f.gap(12.0);
            if let Some((id, name)) = st.front() {
                f.add(17.0, |ui, r| {
                    let draw = match ui.st.icon(id) {
                        Some(b) => Drawn::Icon(b, 1.0),
                        None => Drawn::Letter(name.clone()),
                    };
                    ui.out.sprites.push(Sprite { key: format!("front:{id}"), r: r.center(17.0, 17.0), draw, magnify: false });
                });
                f.gap(8.0);
                // A name however long does not push the pill aside.
                let w = f.sh.measure(&name, 13.0, 600, None).0.min(200.0).ceil() + 1.0;
                f.add(w, |ui, r| ui.text(&name, r, 13.0, 600, c.text));
                f.gap(13.0);
            }
            if st.cfg.bar.top_open {
                // What else is on the screen: a click brings it to the front.
                let open = st.open_on(ctx.monitor);
                if !open.is_empty() && st.front().is_some() {
                    f.add(1.0, |ui, r| ui.p.fill(r.center(1.0, 14.0), 0.0, c.line));
                    f.gap(9.0);
                }
                for t in &open {
                    f.add(26.0, |ui, r| {
                        let Face { name, act, menu, draw } = face(st, t);
                        let s = ui.spot(r.inset(1.0, 5.0), &name, 8.0, act);
                        s.alt = Act::Open(What::Menu(menu));
                        s.tip = Some(name);
                        ui.out.sprites.push(Sprite { key: format!("open:{}", t.id), r: r.center(17.0, 17.0), draw, magnify: false });
                    });
                }
                if !open.is_empty() {
                    f.gap(7.0);
                }
            }
            return;
        }
        Island::ShowDesktop => return f.add(H, |ui, r| ui.p.icon(g::SCREEN, r, 18.0, c.text)),
        Island::Status => {
            f.gap(6.0);
            let chunk = |f: &mut Flow, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(9.0);
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Island(Island::Status)));
                    s.detail = detail;
                }
            };
            use smooth_core::config::StatusItem as S;
            let shown: Vec<S> = st.cfg.bar.status.iter().copied().filter(|i| st.cfg.bar.status_shows(*i)).collect();
            let mut at = 0;
            while at < shown.len() {
                match shown[at] {
                    S::Weather => {
                        if let Some(w) = &st.weather {
                            chunk(f, tr("Weather"), degrees(st, w.temp), Act::Toggle(What::Weather), &mut |f| {
                                f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
                                f.gap(5.0);
                                f.text(&degrees(st, w.temp), 13.0, 600, c.text);
                            });
                        }
                    }
                    S::Keyboard => {
                        if let Some((code, name)) = &st.keyboard {
                            chunk(f, tr("Keyboard layout"), name.clone(), Act::Keyboard, &mut |f| f.text(code, 12.5, 600, c.text));
                        }
                    }
                    S::Clock => {
                        let now = smooth_core::i18n::long_date(day) + ", " + &st.clock(minutes(st.now));
                        chunk(f, tr("Home"), now, Act::Toggle(What::Home), &mut |f| {
                            // A docked pill has the time, so here is the day alone, unless the clock is to be here.
                            let clock = !st.docked() || !st.pill_clock();
                            let date = match st.cfg.bar.top_date {
                                _ if !st.ledge() => Some(format!("{} {}", weekday_short(day.weekday()), day.d)),
                                smooth_core::config::DateLook::Day => Some(format!("{} {}", weekday_short(day.weekday()), day.d)),
                                smooth_core::config::DateLook::Long => Some(smooth_core::i18n::long_date(day)),
                                smooth_core::config::DateLook::Off => None,
                            };
                            match &date {
                                Some(d) => f.text(d, 13.0, 400, if clock { c.dim } else { c.text }),
                                // Something has to be there to open Home with.
                                None if !clock => f.icon(g::CALENDAR, 14.0, c.text),
                                None => {}
                            }
                            if clock {
                                if date.is_some() {
                                    f.gap(7.0);
                                }
                                f.sized(&st.clock_now(), &st.clock_widest(), 13.5, 600, c.text);
                            }
                        });
                    }
                    _ => {
                        // Those that open the quick settings stand together, as far as they follow each other.
                        let n = shown[at..].iter().take_while(|i| i.quick()).count();
                        let group = &shown[at..at + n];
                        at += n - 1;
                        let now = format!("{}, {}", if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name }, percent(st.sound.volume));
                        chunk(f, tr("Quick settings"), now, Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                            let mut first = true;
                            let mut gap = |f: &mut Flow, w: f32| {
                                if !std::mem::take(&mut first) {
                                    f.gap(w);
                                }
                            };
                            if !st.in_use.microphone.is_empty() {
                                gap(f, 7.0);
                                f.icon(g::MIC, 13.0, c.warn);
                            }
                            if !st.in_use.camera.is_empty() {
                                gap(f, 7.0);
                                f.icon(g::CAMERA, 13.0, c.good);
                            }
                            for i in group {
                                match i {
                                    S::Network => {
                                        gap(f, 8.0);
                                        f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim });
                                    }
                                    S::Sound => {
                                        gap(f, 8.0);
                                        f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text });
                                    }
                                    _ => {
                                        let Some(b) = &st.battery else { continue };
                                        gap(f, 8.0);
                                        f.icon(battery_glyph(b), 17.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
                                        if st.cfg.bar.battery_percent {
                                            f.gap(3.0);
                                            f.sized(&smooth_core::i18n::percent(b.percent), "88%", 12.5, 400, c.dim);
                                        }
                                    }
                                }
                            }
                            if first {
                                // A desktop without a battery, and nothing else was asked for.
                                f.icon(g::SETTINGS, 14.0, c.text);
                            }
                        });
                    }
                }
                at += 1;
            }
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    if i == Island::Scripts {
        // What the user's own scripts say: each its last line, and a click opens what it names or runs it again.
        f.gap(6.0);
        for (n, s) in st.cfg.connect.scripts.iter().enumerate() {
            let Some(line) = st.scripts.get(n).filter(|l| !l.is_empty()) else { continue };
            let (line, w) = shortened(f.sh, line, 13.0, 600, 220.0);
            // Its name before it, so that a bare number says what it counts.
            let (label, lw) = if s.name.is_empty() { (String::new(), 0.0) } else { shortened(f.sh, &s.name, 12.5, 400, 90.0) };
            let lead = if lw > 0.0 { lw + 6.0 } else { 0.0 };
            f.add(lead + w + 18.0, |ui, r| {
                if lw > 0.0 {
                    ui.text(&label, rect(r.x + 9.0, r.y, lw, r.h), 12.5, 400, c.dim);
                }
                ui.text(&line, rect(r.x + 9.0 + lead, r.y, w, r.h), 13.0, 600, c.text);
                let name = if s.name.is_empty() { tr("Script") } else { &s.name };
                let sp = ui.spot(rect(r.x, 4.0, r.w, r.h - 8.0), name, 16.0, Act::Script(n));
                sp.detail = line.clone();
                sp.tip = Some(name.into());
                sp.alt = Act::Open(What::Menu(Menu::Island(Island::Scripts)));
            });
        }
        f.gap(6.0);
        return;
    }
    f.gap(10.0);
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY);
            f.gap(8.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(6.0);
            f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            f.icon(g::CPU, 15.0, c.dim);
            f.gap(7.0);
            f.sized(&percent(v), "88%", 13.0, 600, c.text);
            f.gap(8.0);
            f.add(52.0, |ui, r| {
                let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                while h.len() < 30 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(rect(r.x, 11.0, r.w, r.h - 22.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
            });
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => {
                    let v = if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 };
                    gauge(f, v, g::DISK);
                    f.gap(8.0);
                    f.text(&bytes(d.free), 13.0, 600, c.text);
                    f.gap(5.0);
                    f.text(tr("free"), 12.5, 400, c.dim);
                }
                DiskShows::Activity => {
                    gauge(f, d.busy, g::DISK);
                    f.gap(8.0);
                    f.sized(&percent(d.busy), "88%", 13.0, 600, c.text);
                }
            }
        }
        Island::Network => {
            for (glyph, v) in [('↓', st.stats.down), ('↑', st.stats.up)] {
                f.text(&glyph.to_string(), 13.0, 600, c.accent);
                f.gap(4.0);
                f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                f.gap(if glyph == '↓' { 8.0 } else { 0.0 });
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = w.used / 100.0;
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

/// What a button for apps looks like and does, wherever it is.
pub struct Face {
    pub name: String,
    pub act: Act,
    pub menu: Menu,
    pub draw: Drawn,
}
pub fn face(st: &State, t: &smooth_core::tasks::Task) -> Face {
    let picture = |id: &String| match st.icon(st.cfg.bar.icons.get(id).unwrap_or(id)) {
        Some(b) => Drawn::Icon(b, 1.0),
        None => Drawn::Letter(st.app_name(id)),
    };
    match smooth_core::tasks::folder_id(&t.id) {
        Some(id) => Face { name: st.folder_name(id), act: Act::Toggle(What::Folder(id)), menu: Menu::Folder(id), draw: Drawn::Folder(t.apps.iter().take(4).map(picture).collect()) },
        None => Face { name: st.app_name(&t.id), act: Act::App(t.id.clone()), menu: Menu::App(t.id.clone()), draw: picture(&t.id) },
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let icon = st.cfg.bar.icon_size;
    f.gap(5.0);
    f.add(SLOT, |ui, r| {
        let a = r.center(36.0, 32.0);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Power));
        s.pic = Some(START.into());
    });
    let tasks = st.buttons_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(SLOT, |ui, r| {
            let Face { name, act, menu, draw } = face(st, t);
            if st.onto.as_ref() == Some(&t.id) {
                // Let go here, the two come together.
                ui.p.fill(r.center(SLOT, SLOT), 13.0, c.accent.alpha(0.45));
            }
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows")) };
            let s = ui.spot(r.center(38.0, 34.0), &format!("{name}{open}"), 11.0, act);
            s.alt = Act::Open(What::Menu(menu));
            s.tip = Some(name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            let icon = rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - 1.0, icon, icon);
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let w = if on {
                    16.0
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: rect(r.cx() - w / 2.0, r.bottom() - 6.0, w, 3.4), draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(SLOT, |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.gap(5.0);
}

/// How wide a minimised window is on the bar, and how large its picture is at most.
const SHELF: f32 = 54.0;
const SHOT: (f32, f32) = (46.0, 30.0);
/// As much of a text as fits into a width, with an ellipsis for the rest, and how wide that is.
fn shortened(sh: &Shared, s: &str, size: f32, weight: u16, most: f32) -> (String, f32) {
    let wide = |t: &str| sh.measure(t, size, weight, None).0.ceil() + 1.0;
    if wide(s) <= most {
        return (s.to_string(), wide(s));
    }
    let all: Vec<char> = s.chars().collect();
    let cut = |n: usize| all[..n].iter().collect::<String>().trim_end().to_string() + "…";
    // The longest beginning that fits.
    let (mut lo, mut hi) = (1, all.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        match wide(&cut(mid)) <= most {
            true => lo = mid,
            false => hi = mid - 1,
        }
    }
    let t = cut(lo);
    let w = wide(&t);
    (t, w)
}

/// How wide the name of a minimised window is at most.
const NAME: f32 = 96.0;
/// How large the icon of its app is in front of such a picture.
const BADGE: f32 = 20.0;

fn folders(f: &mut Flow, st: &State, ctx: Ctx) {
    let all = &st.cfg.bar.folders;
    let waiting = st.minimised_on(ctx.monitor);
    // The settings wait here like a window that was minimised, for as long as they know where they were.
    let settings = st.settings_kept.filter(|_| st.cfg.bar.minimised);
    if all.is_empty() && !st.cfg.bar.bin && waiting.is_empty() && settings.is_none() {
        return;
    }
    let icon = st.cfg.bar.icon_size;
    let c = f.c;
    f.gap(5.0);
    for x in all {
        f.add(SLOT, |ui, r| {
            let name = smooth_core::folder::name(&x.path);
            let s = ui.spot(r.center(38.0, 34.0), name, 11.0, Act::Toggle(What::Stack(x.path.clone())));
            s.alt = Act::Open(What::Menu(Menu::Stack(x.path.clone())));
            s.tip = Some(name.into());
            s.pic = Some(x.path.clone());
            // A single one has nowhere to go within its island, so it takes the island along.
            s.drag = s.pic.clone().filter(|_| all.len() > 1);
            let draw = match ui.st.icon(st.cfg.bar.icons.get(&x.path).unwrap_or(&x.path)) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Drawn::Letter(name.into()),
            };
            ui.out.sprites.push(Sprite { key: x.path.clone(), r: r.center(icon, icon), draw, magnify: false });
        });
    }
    let names = st.cfg.bar.minimised_as == smooth_core::config::WaitLook::Names;
    for w in waiting.iter().filter(|_| names) {
        // The icon of its app and what it is called. Its picture comes when the pointer stays, large enough to see.
        let app = st.owner.get(&w.hwnd);
        let name = smooth_core::tasks::short_title(&w.title, &app.map(|id| st.app_name(id)).unwrap_or_default());
        let (name, wide) = shortened(f.sh, &name, 12.5, 400, NAME);
        f.add(8.0 + 20.0 + 6.0 + wide + 9.0, |ui, r| {
            let s = ui.spot(r.inset(1.0, 4.0), &w.title, 10.0, Act::Window(w.hwnd));
            s.tip = Some(w.title.clone());
            if let Some(id) = app {
                s.alt = Act::Open(What::Menu(Menu::App(id.clone())));
                ui.picture(&IconRef::App(id.clone()), rect(r.x + 8.0, r.cy() - 10.0, 20.0, 20.0));
            }
            ui.text(&name, rect(r.x + 34.0, r.y, wide, r.h), 12.5, 400, c.dim);
        });
    }
    for w in waiting.iter().filter(|_| !names) {
        f.add(SHELF, |ui, r| {
            let s = ui.spot(r.center(SHELF - 4.0, 34.0), &w.title, 9.0, Act::Window(w.hwnd));
            s.tip = Some(w.title.clone());
            // A little up and to the left, for the icon of its app to stand out at the other corner.
            let shot = r.center(SHOT.0, SHOT.1).offset(-2.0, -2.0);
            if let Some(id) = st.owner.get(&w.hwnd) {
                s.alt = Act::Open(What::Menu(Menu::App(id.clone())));
                // Whose window it is, in front of its picture. All there is to see while the picture is on its way.
                let icon = rect(shot.right() - 15.0, shot.bottom() - 15.0, BADGE, BADGE);
                // Pictures of windows lie above everything that is drawn here, so the icon is drawn once more above them.
                // An app without an icon has a letter, of which only a corner would be seen behind the picture.
                if let Some(b) = ui.st.icon(id) {
                    ui.p.image_fit(&b, icon, 1.0);
                    ui.out.badges.push((w.hwnd, shot, b, icon));
                }
            }
            ui.out.thumbs.push((w.hwnd, shot));
        });
    }
    if let Some(page) = settings {
        let name = tr("Settings");
        let back = Act::Open(What::Settings(page));
        if names {
            let (short, wide) = shortened(f.sh, name, 12.5, 400, NAME);
            f.add(8.0 + 20.0 + 6.0 + wide + 9.0, |ui, r| {
                ui.spot(r.inset(1.0, 4.0), name, 10.0, back.clone());
                ui.p.icon(g::SETTINGS, rect(r.x + 8.0, r.cy() - 10.0, 20.0, 20.0), 15.0, c.dim);
                ui.text(&short, rect(r.x + 34.0, r.y, wide, r.h), 12.5, 400, c.dim);
            });
        } else {
            f.add(SHELF, |ui, r| {
                ui.spot(r.center(SHELF - 4.0, 34.0), name, 9.0, back.clone()).tip = Some(name.into());
                ui.p.icon(g::SETTINGS, r.center(24.0, 24.0), 18.0, c.dim);
            });
        }
    }
    if st.cfg.bar.bin {
        f.add(SLOT, |ui, r| {
            let name = tr("Recycle Bin");
            // Another picture once there is something in it.
            let key = format!("{}{}", crate::icons::BIN, if st.bin.is_some_and(|n| n > 0) { "full" } else { "empty" });
            let s = ui.spot(r.center(38.0, 34.0), name, 11.0, Act::Url(format!("shell:{}", smooth_platform::files::BIN)));
            s.alt = Act::Open(What::Menu(Menu::Bin));
            s.tip = Some(name.into());
            s.pic = Some(key.clone());
            let draw = match ui.st.icon(&key) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Drawn::Letter(name.into()),
            };
            ui.out.sprites.push(Sprite { key, r: r.center(icon, icon), draw, magnify: false });
        });
    }
    f.gap(5.0);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(SHOT_GAP, (PILL_H - SHOT_H) / 2.0, w, SHOT_H))
}

fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    // With the clock at the end of the bar up there, the middle of the island is empty like a notch.
    let clock = |f: &mut Flow| match st.pill_clock() {
        true => f.sized(&st.clock_now(), &st.clock_widest(), 13.5, 600, c.text),
        false => f.gap(18.0),
    };
    // Up there it is the clock of the screen. One small thing may stand on either side of it, both sides as wide, so that
    // the clock stays in the middle.
    match st.pill() {
        Pill::Media if st.docked() => {
            let Some(t) = &st.track else { return };
            f.gap(9.0);
            f.add(20.0, |ui, r| {
                let r = r.center(20.0, 20.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 6.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(13.0);
            clock(f);
            f.gap(13.0);
            f.add(20.0, |ui, r| ui.out.wave = Some((r.center(18.0, 14.0), music_color(st))));
            f.gap(9.0);
        }
        Pill::Timer if st.docked() => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            let w = f.sh.measure(&countdown(t.total), 12.5, 600, None).0.ceil() + 2.0;
            f.gap(11.0);
            f.add(w, |ui, r| ui.p.ring(r.cx(), r.cy(), 7.5, 2.4, left / t.total.max(1) as f32, c.accent, c.track));
            f.gap(10.0);
            clock(f);
            f.gap(10.0);
            f.add(w, |ui, r| ui.center(&countdown(left.ceil() as i64), r, 12.5, 600, if t.paused.is_some() { c.dim } else { c.text }));
            f.gap(11.0);
        }
        Pill::Next(start, _) if st.docked() => {
            let min = (start - st.now + 59) / 60;
            let join = st.cfg.connect.join && start - st.now <= 300 && st.next_link().is_some();
            let when = if join {
                tr("Join").to_string()
            } else if min > 0 {
                format!("{min} {}", tr("min"))
            } else {
                tr("now").to_string()
            };
            let w = f.sh.measure(&when, 12.0, 600, None).0.ceil() + 2.0;
            f.gap(11.0);
            f.add(w, |ui, r| ui.p.icon(g::CALENDAR, r, 13.0, c.accent));
            f.gap(10.0);
            clock(f);
            f.gap(10.0);
            f.add(w, |ui, r| ui.center(&when, r, 12.0, 600, if join { c.accent } else { c.dim }));
            f.gap(11.0);
        }
        Pill::Activity if st.docked() => {
            // What another program is doing: its picture or how far it is on one side, what it says on the other.
            let Some(a) = st.activities.first() else { return };
            let said = activity_says(st, a);
            let (said, w) = shortened(f.sh, &said, 12.0, 600, 86.0);
            let w = w.max(20.0);
            f.gap(11.0);
            f.add(w, |ui, r| activity_mark(ui, a, r));
            f.gap(10.0);
            clock(f);
            f.gap(10.0);
            f.add(w, |ui, r| ui.center(&said, r, 12.0, 600, c.dim));
            f.gap(11.0);
        }
        Pill::Activity => {
            let Some(a) = st.activities.first() else { return };
            f.gap(14.0);
            f.add(20.0, |ui, r| activity_mark(ui, a, r));
            f.gap(10.0);
            let (title, w) = shortened(f.sh, &a.title, 13.0, 600, 200.0);
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            let said = activity_says(st, a);
            if !said.is_empty() {
                f.gap(8.0);
                let (said, w) = shortened(f.sh, &said, 12.5, 400, 140.0);
                f.add(w, |ui, r| ui.text(&said, r, 12.5, 400, c.dim));
            }
            f.gap(18.0);
        }
        Pill::Agents if st.docked() => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let col = if a.phase.waits() { c.warn } else { c.dim };
            f.gap(9.0);
            f.add(20.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(18.0, 18.0)),
                None => ui.p.icon(g::CODE, r, 13.0, c.dim),
            });
            f.gap(13.0);
            clock(f);
            f.gap(13.0);
            f.add(20.0, |ui, r| match list.len() {
                1 => ui.p.circle(r.cx(), r.cy(), 3.5, col),
                n => ui.center(&n.to_string(), r, 12.0, 600, col),
            });
            f.gap(9.0);
        }
        Pill::Idle if st.docked() => {
            f.gap(30.0);
            clock(f);
            // What was dropped on it is still there.
            let held = st.stash.shown(false).count();
            if held > 0 {
                f.gap(9.0);
                f.icon(g::STASH, 12.0, c.dim);
                f.gap(3.0);
                f.text(&held.to_string(), 12.0, 600, c.dim);
                f.gap(18.0);
            } else {
                f.gap(30.0);
            }
        }
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            f.text(&greeting(st), 13.5, 600, c.text);
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you"),
                _ => plural(n, "agent at work", "agents at work"),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&t.title, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (rect(r.x, 6.0, r.w, 18.0), Some(rect(r.x, 23.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            f.gap(16.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(16.0);
            f.add(32.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.5, 600, None).0.max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, rect(r.x, 11.0, r.w, 20.0), 13.5, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, 31.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Hint => {
            let Some(h) = &st.hint else { return };
            let (size, side) = if st.docked() { (12.5, 14.0) } else { (13.5, 18.0) };
            f.gap(side);
            f.icon(h.glyph, size + 1.0, if h.warn { c.warn } else { c.accent });
            f.gap(9.0);
            let w = f.sh.measure(&h.text, size, 600, None).0.min(220.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&h.text, r, size, 600, c.text));
            if let Some(p) = st.pods.filter(|_| h.pods) {
                // The earphones: a ring for the left one, the right one and the case, which fill up as they come.
                let grow = st.pods_filled();
                for (i, v) in [p.left, p.right, p.case].into_iter().enumerate() {
                    let Some(v) = v else { continue };
                    let col = if p.charging[i] {
                        c.good
                    } else if v <= 10 {
                        c.warn
                    } else {
                        c.accent
                    };
                    f.gap(if i == 2 { 13.0 } else { 10.0 });
                    f.add(16.0, |ui, r| {
                        ui.p.ring(r.cx(), r.cy(), 6.5, 2.4, f32::from(v) / 100.0 * grow, col, c.track);
                        if i == 2 {
                            ui.p.fill(rect(r.cx() - 2.5, r.cy() - 2.5, 5.0, 5.0), 1.6, c.dim);
                        }
                    });
                    f.gap(5.0);
                    let shown = smooth_core::i18n::percent((f32::from(v) * grow).round() as u8);
                    f.sized(&shown, &smooth_core::i18n::percent(100), size - 1.5, 600, c.dim);
                }
            } else if !h.more.is_empty() {
                f.gap(7.0);
                f.text(&h.more, size, 400, c.dim);
            }
            f.gap(side);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { tr("in {}").replace("{}", &format!("{min} {}", tr("min"))) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// What an activity says next to its title: how long is left, or its text, or how far it is.
fn activity_says(st: &State, a: &smooth_core::activity::Activity) -> String {
    match (a.until, a.progress) {
        (Some(t), _) => countdown((t - st.now).max(0)),
        (None, _) if !a.text.is_empty() => a.text.clone(),
        (None, Some(p)) => percent(p),
        (None, None) => String::new(),
    }
}
/// Its picture, or how far it is as a ring.
fn activity_mark(ui: &mut Ui, a: &smooth_core::activity::Activity, r: Rect) {
    let c = ui.c;
    match (a.progress, a.icon.is_empty()) {
        (Some(p), _) => ui.p.ring(r.cx(), r.cy(), 7.5, 2.4, p, c.accent, c.track),
        (None, false) => ui.picture(&IconRef::App(a.icon.clone()), r.center(18.0, 18.0)),
        (None, true) => ui.p.circle(r.cx(), r.cy(), 3.5, c.accent),
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&tr("Code from {}").replace("{}", &k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn show_desktop_is_a_button_without_a_panel() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let st = State::new(Default::default(), look);
        assert!(matches!(whole(&st, Island::ShowDesktop), Some((_, Act::ShowDesktop))));
    }

    #[test]
    fn settings_that_were_put_away_wait_among_the_minimised_windows() {
        use super::*;
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        let _queue = unsafe { CreateDispatcherQueueController(queue) };
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        (st.cfg.bar.bin, st.cfg.bar.minimised) = (true, true);
        let gfx = smooth_compose::Gfx::new().unwrap();
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        // How wide the island is, and the pages that its buttons open.
        let island = |st: &State| {
            let (w, h) = size(st, &smooth_compose::Gfx::fonts().unwrap(), ctx, Island::Folders);
            let mut pages = vec![];
            gfx.offscreen(w.ceil().max(1.0) as u32, h.ceil() as u32, 1.0, |p| {
                p.inner(rect(0.0, 0.0, w, h), |p| {
                    let mut ui = Ui::new(p, st, ctx);
                    draw(&mut ui, Island::Folders);
                    pages = ui.out.spots.iter().filter_map(|s| if let Act::Open(What::Settings(page)) = s.act { Some(page) } else { None }).collect();
                })
            })
            .unwrap();
            (w, pages)
        };
        let alone = island(&st);
        assert!(alone.1.is_empty());
        for names in [smooth_core::config::WaitLook::Names, smooth_core::config::WaitLook::Pictures] {
            st.cfg.bar.minimised_as = names;
            st.settings_kept = Some(Page::Look);
            let with = island(&st);
            assert!(with.0 > alone.0 + 30.0 && with.1 == [Page::Look], "{names:?}: {with:?}");
        }
        // Who wants no windows waiting on the bar has no settings waiting there either. They still know their page.
        st.cfg.bar.minimised = false;
        assert_eq!(island(&st), alone);
    }

    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
