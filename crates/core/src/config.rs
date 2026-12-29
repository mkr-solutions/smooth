//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// What is behind Start while it takes the screen: the windows as they are, the windows out of focus, or the
    /// wallpaper alone, as if they had all been put away. None of them is touched.
    Behind { Off, Blur, Desktop }
);
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
    Folders,
    /// The app in front, by name. Only in the bar at the top.
    Front,
    /// What the user's own scripts say.
    Scripts,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
        Island::Folders,
        Island::Front,
        Island::Scripts,
    ];
    /// What moves to the top edge with the pill, when there is a bar up there.
    pub const TOP: [Island; 4] = [Island::Front, Island::Pill, Island::Tray, Island::Status];
    /// The last to go when the screen is too narrow for all of them.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// Start and the open windows must stay within reach.
    pub fn can_hide(self) -> bool {
        !matches!(self, Island::Apps | Island::Front) && !self.collects()
    }
    /// There only while the user has put something in it.
    pub fn collects(self) -> bool {
        matches!(self, Island::Tray | Island::Folders | Island::Scripts)
    }
    /// Small enough for the bar at the top, and not there by itself.
    pub fn can_rise(self) -> bool {
        matches!(self, Island::Memory | Island::Cpu | Island::Disk | Island::Network | Island::Ai | Island::Github | Island::ScreenTime | Island::Scripts)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub quick: QuickCfg,
    pub switcher: Switcher,
    pub windows: Windows,
    pub connect: Connect,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    /// A click on the wallpaper puts the windows aside, and another one brings them back.
    pub wallpaper_click: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    /// The clock on the bar counts the seconds.
    pub seconds: bool,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// The settings show everything there is to set, not only what most people want.
    pub advanced: bool,
    /// How much of the desktop this is was put together piece by piece.
    pub mix: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    pub corners: Corners,
}

/// What the status island is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatusItem {
    Weather,
    /// Which keyboard is written with, where there is more than one.
    Keyboard,
    Network,
    Sound,
    Battery,
    /// The day and the time.
    Clock,
}
impl StatusItem {
    pub const ALL: [StatusItem; 6] = [StatusItem::Weather, StatusItem::Keyboard, StatusItem::Network, StatusItem::Sound, StatusItem::Battery, StatusItem::Clock];
    /// Those that open the quick settings stand together.
    pub fn quick(self) -> bool {
        matches!(self, StatusItem::Network | StatusItem::Sound | StatusItem::Battery)
    }
}

/// Put `item` where `to` is now; the others move up. For lists whose order is set by dragging.
/// What an app that is pinned in Start is called as something that can be dragged to another place: `Config::reorder`
/// reads it. A folder of them is called by `tasks::folder_key` there.
pub fn start_key(id: &str) -> String {
    format!("start:{id}")
}
pub fn is_start_key(key: &str) -> bool {
    key.starts_with("start:")
}
/// The app or the folder such a name stands for.
pub fn start_tile(key: &str) -> Option<&str> {
    key.strip_prefix("start:")
}
/// An app leaves the folder it is in. A folder that is left with a single app has lost its point, so that one comes
/// out as well.
fn leave(folders: &mut Vec<AppFolder>, app: &str) {
    folders.retain_mut(|f| {
        let n = f.apps.len();
        f.apps.retain(|a| a != app);
        f.apps.len() == n || f.apps.len() > 1
    });
}

pub fn shift<T: PartialEq>(v: &mut Vec<T>, item: &T, to: usize) {
    let Some(from) = v.iter().position(|x| x == item) else { return };
    let x = v.remove(from);
    v.insert(to.min(v.len()), x);
}

/// The small buttons in the quick settings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    /// In this order. Those that are off keep their place.
    pub tiles: Vec<Tile>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tile {
    pub kind: TileKind,
    pub on: bool,
    /// Of the user's own: what it is called, and the program, file or address it opens.
    pub name: String,
    pub run: String,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TileKind {
    Quiet,
    Focus,
    Theme,
    Screenshot,
    Picker,
    NightLight,
    Cast,
    Access,
    Display,
    Hotspot,
    Airplane,
    TaskManager,
    /// One of the user's own.
    #[default]
    Own,
}
impl TileKind {
    /// Those that come with the program, and whether they are there from the start.
    pub const BUILT_IN: [(TileKind, bool); 12] = [
        (TileKind::Quiet, true),
        (TileKind::Focus, true),
        (TileKind::Theme, true),
        (TileKind::Screenshot, true),
        (TileKind::Picker, true),
        (TileKind::NightLight, true),
        (TileKind::Cast, true),
        (TileKind::Access, true),
        (TileKind::Display, false),
        (TileKind::Hotspot, false),
        (TileKind::Airplane, false),
        (TileKind::TaskManager, false),
    ];
}
impl Default for QuickCfg {
    fn default() -> Self {
        Self { tiles: TileKind::BUILT_IN.iter().map(|(kind, on)| Tile { kind: *kind, on: *on, ..Default::default() }).collect() }
    }
}
impl QuickCfg {
    /// The most that fit: three rows of four.
    pub const MOST: usize = 12;
    pub fn shown(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.iter().filter(|t| t.on).take(Self::MOST)
    }
    /// One of the user's own, at the end. Nothing without a name or without something to open.
    pub fn add(&mut self, name: &str, run: &str) -> bool {
        let (name, run) = (name.trim(), run.trim().trim_matches('"'));
        if name.is_empty() || run.is_empty() {
            return false;
        }
        self.tiles.push(Tile { kind: TileKind::Own, on: true, name: name.into(), run: run.into() });
        true
    }
    /// What is written by hand may lack some of ours, have them twice, or have one of the user's own that opens nothing.
    fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.tiles.retain(|t| if t.kind == TileKind::Own { !t.name.trim().is_empty() && !t.run.trim().is_empty() } else { seen.insert(t.kind) });
        for (kind, _) in TileKind::BUILT_IN {
            if seen.insert(kind) {
                self.tiles.push(Tile { kind, on: false, ..Default::default() });
            }
        }
    }
}

/// How Alt+Tab goes through the windows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Switcher {
    pub minimised: Minimised,
    /// Only the windows of the screen the pointer is on.
    pub this_screen: bool,
    /// One for each app: its window that was used last.
    pub per_app: bool,
    /// Alt and the key above Tab go through the windows of the app in front.
    pub app_key: bool,
    /// How long Alt has to be held before anything is shown, in milliseconds. A quick press only switches.
    pub wait: u32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Minimised {
    #[default]
    Show,
    /// After all the others.
    Last,
    Hide,
}
impl Default for Switcher {
    fn default() -> Self {
        Self { minimised: Minimised::Show, this_screen: false, per_app: false, app_key: true, wait: 90 }
    }
}

/// What is done to the windows of other programs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Windows {
    /// No line around them.
    pub borderless: bool,
    pub corners: CornerLook,
    /// Programs that are left alone, by the name of their file: `game.exe`.
    pub except: Vec<String>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CornerLook {
    /// As Windows makes them.
    #[default]
    Windows,
    Round,
    Small,
    Square,
}
impl Windows {
    /// Whether anything is changed at all.
    pub fn any(&self) -> bool {
        self.borderless || self.corners != CornerLook::Windows
    }
    pub fn spares(&self, exe: &str) -> bool {
        self.except.iter().any(|e| e.trim().eq_ignore_ascii_case(exe.trim()))
    }
}

/// What other programs may show here, and what is watched for them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Connect {
    /// Programs may show what they are doing in the island: `smooth --activity`.
    pub activities: bool,
    /// A download that is under way shows there too.
    pub downloads: bool,
    /// A meeting that is about to begin has a button to join it.
    pub join: bool,
    /// The user's own programs, whose last line stands on the bar.
    pub scripts: Vec<Script>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Script {
    pub name: String,
    /// A command line. Its last line is shown.
    pub run: String,
    /// How often it runs, in seconds.
    pub every: u32,
    /// What a click opens. Empty: it runs again.
    pub click: String,
}
impl Script {
    /// Not more often than this, for the sake of the battery.
    pub const LEAST: u32 = 5;
    pub fn pause(&self) -> u32 {
        self.every.clamp(Self::LEAST, 86_400)
    }
}
impl Default for Connect {
    fn default() -> Self {
        Self { activities: true, downloads: false, join: true, scripts: vec![] }
    }
}

impl Config {
    /// A row of a list in the settings was dragged onto another one of the same list: it takes its place. A row is
    /// called by its list and what it is, `island:Cpu`, or where it is, `tile:3`. Returns what it is called now.
    /// The apps pinned in Start are such a list too, though they stand in rows: `start:` and what the app is called.
    pub fn reorder(&mut self, key: &str, onto: &str) -> Option<String> {
        let ((list, a), (other, b)) = (key.split_once(':')?, onto.split_once(':')?);
        if list != other {
            return None;
        }
        let by_place = |len: usize| Some((a.parse::<usize>().ok().filter(|i| *i < len)?, b.parse::<usize>().ok().filter(|i| *i < len)?));
        match list {
            "island" => {
                let find = |n: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}") == n);
                let (a, b) = (find(a)?, find(b)?);
                let to = self.bar.order.iter().position(|i| *i == b)?;
                shift(&mut self.bar.order, &a, to);
                Some(key.to_string())
            }
            "status" => {
                let find = |n: &str| StatusItem::ALL.into_iter().find(|i| format!("{i:?}") == n);
                let (a, b) = (find(a)?, find(b)?);
                let to = self.bar.status.iter().position(|i| *i == b)?;
                shift(&mut self.bar.status, &a, to);
                Some(key.to_string())
            }
            "tile" => {
                let (a, b) = by_place(self.quick.tiles.len())?;
                let t = self.quick.tiles.remove(a);
                self.quick.tiles.insert(b, t);
                Some(format!("tile:{b}"))
            }
            "start" => self.bar.start_move(a, b).map(|_| key.to_string()),
            "script" => {
                let (a, b) = by_place(self.connect.scripts.len())?;
                let s = self.connect.scripts.remove(a);
                self.connect.scripts.insert(b, s);
                Some(format!("script:{b}"))
            }
            _ => None,
        }
    }
}

/// How much of the desktop this program is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    /// The bar and its islands, and nothing else.
    Pills,
    /// Start, the window switcher, the bar at the top, minimised windows: everything.
    All,
    /// Something in between, as the user has set it.
    Own,
}
impl Config {
    pub fn extent(&self) -> Extent {
        let (g, b) = (&self.general, &self.bar);
        let all = [g.win_key, g.alt_tab, b.docked() && b.top_bar, b.minimised];
        match all.iter().filter(|x| **x).count() {
            0 if !g.mix => Extent::Pills,
            4 if !g.mix => Extent::All,
            _ => Extent::Own,
        }
    }
    /// A beginning that can be changed piece by piece afterwards.
    pub fn set_extent(&mut self, r: Extent) {
        // One's own mix begins with what is on now, and stays the choice whatever is switched afterwards.
        self.general.mix = r == Extent::Own;
        let on = match r {
            Extent::Pills => false,
            Extent::All => true,
            Extent::Own => return,
        };
        self.general.win_key = on;
        self.general.alt_tab = on;
        self.bar.top_bar = on;
        self.bar.pill_on_top = on && self.bar.edge == Edge::Bottom;
        self.bar.set_minimised(on);
    }
}

/// How a minimised window waits on the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WaitLook {
    /// The icon of its app and what the window is called: that can be read.
    #[default]
    Names,
    /// A small live picture of it, with the icon in front.
    Pictures,
}

/// How a day is written where there is little room.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DateLook {
    /// `Sun 27`.
    #[default]
    Day,
    /// `Sunday, December 27`.
    Long,
    Off,
}

/// What happens when the pointer is pushed into a corner of the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    #[default]
    Nothing,
    Desktop,
    /// Every window side by side, in pictures of our own.
    Windows,
    /// What Windows shows for Win+Tab, with its desktops.
    TaskView,
    Start,
    Lock,
}
impl Corner {
    pub const ALL: [Corner; 6] = [Corner::Nothing, Corner::Desktop, Corner::Windows, Corner::TaskView, Corner::Start, Corner::Lock];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Corners {
    pub top_left: Corner,
    pub top_right: Corner,
    pub bottom_left: Corner,
    pub bottom_right: Corner,
    /// How long the pointer has to stay in a corner for something to happen, in milliseconds.
    pub wait: u32,
}
impl Default for Corners {
    fn default() -> Self {
        Self { top_left: Corner::Nothing, top_right: Corner::Nothing, bottom_left: Corner::Nothing, bottom_right: Corner::Nothing, wait: 140 }
    }
}
impl Corners {
    /// The shortest and the longest it can be set to.
    pub const WAIT: (u32, u32) = (60, 1500);
    /// The wait in milliseconds, whatever the file says.
    pub fn wait(&self) -> u64 {
        self.wait.clamp(Self::WAIT.0, Self::WAIT.1) as u64
    }
    /// How sensitive the corners are, from 0 to 1, for a slider. Its upper half is for the short waits, where a
    /// little more or less is felt most.
    pub fn sensitivity(&self) -> f32 {
        1.0 - ((self.wait() as u32 - Self::WAIT.0) as f32 / (Self::WAIT.1 - Self::WAIT.0) as f32).sqrt()
    }
    pub fn set_sensitivity(&mut self, v: f32) {
        let slow = 1.0 - v.clamp(0.0, 1.0);
        let wait = Self::WAIT.0 as f32 + (Self::WAIT.1 - Self::WAIT.0) as f32 * slow * slow;
        self.wait = ((wait / 10.0).round() * 10.0) as u32;
    }
    /// Top left, top right, bottom left, bottom right.
    pub fn all(&self) -> [Corner; 4] {
        [self.top_left, self.top_right, self.bottom_left, self.bottom_right]
    }
    pub fn set(&mut self, i: usize, c: Corner) {
        if let Some(x) = [&mut self.top_left, &mut self.top_right, &mut self.bottom_left, &mut self.bottom_right].into_iter().nth(i) {
            *x = c;
        }
    }
    /// Which corner of a screen of this size a point is in, if something happens there. A corner reaches `reach` far.
    pub fn at(&self, x: i32, y: i32, w: i32, h: i32, reach: i32) -> Option<(usize, Corner)> {
        let side = |v: i32, len: i32| match v {
            _ if v < 0 || v >= len => None,
            _ if v < reach => Some(0),
            _ if v >= len - reach => Some(1),
            _ => None,
        };
        let i = side(y, h)? * 2 + side(x, w)?;
        Some((i, self.all()[i])).filter(|c| c.1 != Corner::Nothing)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// Clear, thick glass with light at its edges.
    pub liquid: bool,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    /// A window that is minimised goes into its place on the bar like a genie into its lamp.
    pub genie: bool,
    /// The icons of apps come from a set that is drawn in one style. Empty: their own.
    pub icon_pack: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    /// Those of them that are not shown. They keep their place for when they come back.
    pub hidden: Vec<Island>,
    /// The pointer can call the bar over what is full screen, except for games.
    pub over_full_screen: bool,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    /// The pill is not in the row: it sits at the top edge of the screen, as if it were a part of it.
    pub pill_on_top: bool,
    /// Up there it is black, like the edge of the screen it is a part of, and not glass.
    pub island_black: bool,
    /// Maximised windows begin below a docked pill, as they end above the bar.
    pub island_space: bool,
    /// The Recycle Bin stands with the folders.
    pub bin: bool,
    /// With the pill at the top, the status and the tray are up there too, and the app in front says its name.
    pub top_bar: bool,
    /// The bar at the top is black from side to side, not glass.
    pub top_black: bool,
    /// The clock is at the end of the bar at the top, and the island in its middle has none.
    pub top_clock: bool,
    /// How the bar at the top says the day.
    pub top_date: DateLook,
    /// The apps with a window on the screen stand next to the app in front, as icons.
    pub top_open: bool,
    /// Islands of the row that are in the bar at the top instead.
    pub up: Vec<Island>,
    /// What the status island shows, in this order.
    pub status: Vec<StatusItem>,
    /// Those of them that are not shown. They keep their place.
    pub status_hidden: Vec<StatusItem>,
    /// How full the battery is, in numbers next to its picture.
    pub battery_percent: bool,
    /// Minimised windows wait next to the folders.
    pub minimised: bool,
    /// As what: the icon of the app with the name of the window, or a small picture of the window.
    pub minimised_as: WaitLook,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Several of the apps that are pinned in Start behind one tile. They are folders of their own: those of the bar
    /// are about what is open, these about what is at hand.
    pub start_folders: Vec<AppFolder>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// Several apps behind one icon.
    pub app_folders: Vec<AppFolder>,
    /// They open in a panel of their own.
    pub folders: Vec<Folder>,
    /// The apps that were closed last stay at the end of the others for a while.
    pub recent_apps: bool,
}

/// Where its apps are on the bar, and in which order, is up to the order of all apps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppFolder {
    pub id: u32,
    /// Empty until the user gives it one.
    pub name: String,
    pub apps: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub path: String,
    /// What came last is first, instead of an order by name.
    pub newest: bool,
    /// Only what came or was changed today is shown: the rest is in Explorer.
    pub today: bool,
}

impl Bar {
    pub fn shows(&self, i: Island) -> bool {
        self.order.contains(&i) && !self.hidden.contains(&i)
    }
    pub fn show(&mut self, i: Island, on: bool) {
        self.hidden.retain(|x| *x != i);
        if on && !self.order.contains(&i) {
            self.order.push(i);
        } else if !on && i.can_hide() && self.order.contains(&i) {
            self.hidden.push(i);
        }
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    /// Whether the pill is at the top edge while the bar is at the bottom. A bar at the top has it in its row.
    pub fn docked(&self) -> bool {
        self.pill_on_top && self.edge == Edge::Bottom
    }
    pub fn app_folder(&self, id: u32) -> Option<&AppFolder> {
        self.app_folders.iter().find(|f| f.id == id)
    }
    pub fn folder_of(&self, app: &str) -> Option<&AppFolder> {
        self.app_folders.iter().find(|f| f.apps.iter().any(|a| a == app))
    }
    /// An app is in one folder at most, so it leaves the one it was in. Returns the new one.
    pub fn new_folder(&mut self, apps: &[&str]) -> u32 {
        apps.iter().for_each(|a| self.take_out(a));
        let id = self.app_folders.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        self.app_folders.push(AppFolder { id, name: String::new(), apps: apps.iter().map(|a| a.to_string()).collect() });
        id
    }
    pub fn put_in(&mut self, app: &str, folder: u32) {
        if self.app_folder(folder).is_none() || self.folder_of(app).is_some_and(|f| f.id == folder) {
            return;
        }
        self.take_out(app);
        self.app_folders.iter_mut().filter(|f| f.id == folder).for_each(|f| f.apps.push(app.into()));
    }
    /// A folder that is left with a single app has lost its point, so that one comes out as well.
    pub fn take_out(&mut self, app: &str) {
        leave(&mut self.app_folders, app);
    }
    pub fn start_folder(&self, id: u32) -> Option<&AppFolder> {
        self.start_folders.iter().find(|f| f.id == id)
    }
    pub fn start_folder_of(&self, app: &str) -> Option<&AppFolder> {
        self.start_folders.iter().find(|f| f.apps.iter().any(|a| a == app))
    }
    /// What Start shows of the apps that are pinned there: an app by what it is called, and a folder
    /// (`tasks::folder_key`) where the first of its apps is.
    pub fn start_tiles(&self, pins: &[String]) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        for p in pins {
            let tile = self.start_folder_of(p).map_or(p.clone(), |f| crate::tasks::folder_key(f.id));
            if !out.contains(&tile) {
                out.push(tile);
            }
        }
        out
    }
    /// The apps of a folder in Start that are still pinned there, in the order of the folder.
    pub fn start_apps_in(&self, folder: u32, pins: &[String]) -> Vec<String> {
        self.start_folder(folder).map_or(vec![], |f| f.apps.iter().filter(|a| pins.contains(a)).cloned().collect())
    }
    pub fn start_take_out(&mut self, app: &str) {
        leave(&mut self.start_folders, app);
    }
    /// A tile of Start goes to the place of another, and those between move up by one. Two apps of one folder change
    /// places within it. `a` and `b`: an app, or a folder as `tasks::folder_key` calls it.
    pub fn start_move(&mut self, a: &str, b: &str) -> Option<()> {
        let pins = self.start_pins.clone().filter(|_| a != b)?;
        let both = self.start_folder_of(a).map(|f| f.id).filter(|f| self.start_folder_of(b).is_some_and(|g| g.id == *f));
        if let Some(f) = self.start_folders.iter_mut().find(|f| Some(f.id) == both) {
            let to = f.apps.iter().position(|x| x == b)?;
            shift(&mut f.apps, &a.to_string(), to);
            return Some(());
        }
        let mut tiles = self.start_tiles(&pins);
        let to = tiles.iter().position(|t| t == b)?;
        tiles.iter().position(|t| t == a)?;
        shift(&mut tiles, &a.to_string(), to);
        // A folder is where the first of its apps is, so they are kept together.
        let apps = |t: &String| crate::tasks::folder_id(t).map_or(vec![t.clone()], |f| self.start_apps_in(f, &pins));
        self.start_pins = Some(tiles.iter().flat_map(apps).collect());
        Some(())
    }
    /// An app of Start is let go of on another tile: on an app the two become a folder where that app was, on a folder
    /// it goes into it. A folder does not go into another one. Returns the folder.
    pub fn start_combine(&mut self, a: &str, b: &str) -> Option<u32> {
        let mut pins = self.start_pins.clone().filter(|p| a != b && p.iter().any(|x| x == a) && crate::tasks::folder_id(a).is_none())?;
        let (id, mate) = match crate::tasks::folder_id(b) {
            Some(f) => (f, self.start_apps_in(f, &pins).last()?.clone()),
            None => (self.start_folders.iter().map(|f| f.id).max().unwrap_or(0) + 1, pins.iter().find(|x| *x == b)?.clone()),
        };
        self.start_take_out(a);
        match self.start_folders.iter_mut().find(|f| f.id == id) {
            Some(f) => f.apps.push(a.into()),
            None => {
                self.start_take_out(&mate);
                self.start_folders.push(AppFolder { id, name: String::new(), apps: vec![mate.clone(), a.into()] });
            }
        }
        // Next to the one it joins, so that the folder is where that one was.
        pins.retain(|x| x != a);
        let at = pins.iter().position(|x| *x == mate)? + 1;
        pins.insert(at, a.into());
        self.start_pins = Some(pins);
        Some(id)
    }
    pub fn add_folder(&mut self, f: Folder) {
        if self.folders.iter().any(|x| crate::folder::same(&x.path, &f.path)) {
            return;
        }
        self.folders.push(f);
        if !self.order.contains(&Island::Folders) {
            let at = self.order.iter().position(|i| *i == Island::Apps).map_or(self.order.len(), |i| i + 1);
            self.order.insert(at, Island::Folders);
        }
    }
    /// Whether an island is at the top edge while the bar is at the bottom: the docked pill, and with a bar up there its company.
    pub fn aloft(&self, i: Island) -> bool {
        self.docked() && (i == Island::Pill || self.top_bar && (Island::TOP.contains(&i) || self.up.contains(&i)))
    }
    /// Send an island of the row up into the bar at the top, or back.
    pub fn rise(&mut self, i: Island, on: bool) {
        self.up.retain(|x| *x != i);
        if on && i.can_rise() {
            self.up.push(i);
        }
    }
    pub fn status_shows(&self, i: StatusItem) -> bool {
        self.status.contains(&i) && !self.status_hidden.contains(&i)
    }
    pub fn status_show(&mut self, i: StatusItem, on: bool) {
        self.status_hidden.retain(|x| *x != i);
        if !on {
            self.status_hidden.push(i);
        }
    }
    /// The Recycle Bin is the last of the folders, and brings their island along when there is none yet.
    pub fn set_bin(&mut self, on: bool) {
        self.bin = on;
        self.with_folders(on);
    }
    /// Minimised windows stand there too, before the bin.
    pub fn set_minimised(&mut self, on: bool) {
        self.minimised = on;
        self.with_folders(on);
    }
    fn with_folders(&mut self, on: bool) {
        if on && !self.order.contains(&Island::Folders) {
            let at = self.order.iter().position(|i| *i == Island::Apps).map_or(self.order.len(), |i| i + 1);
            self.order.insert(at, Island::Folders);
        }
    }
    pub fn remove_folder(&mut self, path: &str) {
        self.folders.retain(|f| f.path != path);
        self.icons.remove(path);
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    /// The pill says what is playing. Without it the player is only in the panel.
    pub pill_music: bool,
    /// The line that is being sung, under the title. Asks lrclib.net for the words of each song.
    pub lyrics: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Start takes the screen and shows every app as a large icon.
    pub launchpad: bool,
    /// What the rest of the screen looks like meanwhile.
    pub behind: Behind,
    /// The keys that bring up the command palette, if any.
    pub palette: PaletteKey,
    /// What is opened often comes first. The list of it is kept on this computer.
    pub learn: bool,
    /// Convert money, with the rates of the European Central Bank, which are asked for.
    pub money: bool,
    /// Short names of the user's own, and what each of them stands for.
    pub names: BTreeMap<String, String>,
}
/// Alt+Space is the menu of a window in Windows, and the other one belongs to PowerToys where that is installed: the
/// user says which of them to take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PaletteKey {
    #[default]
    Off,
    AltSpace,
    WinAltSpace,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// The pill says small things in a word or two: charging, a low battery, a device that connected, Caps Lock.
    pub hints: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
    /// After so many hours what was copied is forgotten. 0: only when there is no room left for it.
    pub forget_hours: u32,
    /// Listen to how full AirPods say they are, while some are connected.
    pub pods: bool,
    /// Stop the music when one of them is taken out of the ear, and go on when it is back.
    pub pods_pause: bool,
}
impl Feeds {
    /// The moment before which what was copied is too old to be kept, in seconds like `now`. None: nothing is.
    pub fn forget_before(&self, now: i64) -> Option<i64> {
        (self.forget_hours > 0).then(|| now - i64::from(self.forget_hours) * 3600)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            wallpaper_click: false,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            seconds: false,
            week_starts_monday: true,
            welcomed: false,
            advanced: false,
            mix: false,
            updates: true,
            corners: Corners::default(),
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            liquid: false,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            genie: false,
            icon_pack: String::new(),
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            hidden: vec![],
            over_full_screen: true,
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            pill_on_top: false,
            island_black: false,
            island_space: false,
            bin: false,
            top_bar: false,
            top_black: false,
            top_clock: false,
            top_date: DateLook::Day,
            top_open: false,
            up: vec![],
            status: StatusItem::ALL.to_vec(),
            status_hidden: vec![],
            battery_percent: true,
            minimised: false,
            minimised_as: WaitLook::Names,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            start_folders: vec![],
            tray_pins: vec![],
            app_folders: vec![],
            folders: vec![],
            recent_apps: false,
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, pill_music: true, lyrics: false, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, launchpad: false, behind: Behind::Off, palette: PaletteKey::Off, learn: true, money: false, names: BTreeMap::new() }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, hints: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, forget_hours: 0, pods: true, pods_pause: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            quick: section(&t, "quick"),
            switcher: section(&t, "switcher"),
            windows: section(&t, "windows"),
            connect: section(&t, "connect"),
        };
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        // Written by hand, an app may be in two folders, or two folders may be the same one.
        let (mut ids, mut apps) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        self.bar.app_folders.retain_mut(|f| {
            f.apps.retain(|a| apps.insert(a.clone()));
            !f.apps.is_empty() && ids.insert(f.id)
        });
        // The app in front has its place at the top, and none in the row.
        self.bar.order.retain(|i| *i != Island::Front);
        self.bar.hidden.retain(|i| *i != Island::Front);
        // Written by hand, a folder may be there twice, or without a path.
        for f in std::mem::take(&mut self.bar.folders) {
            if !f.path.trim().is_empty() {
                self.bar.add_folder(f);
            }
        }
        seen.clear();
        self.bar.hidden.retain(|i| i.can_hide() && seen.insert(*i));
        seen.clear();
        self.bar.up.retain(|i| i.can_rise() && seen.insert(*i));
        // All that the status island can show has a place in its order.
        let mut had = std::collections::HashSet::new();
        self.bar.status.retain(|i| had.insert(*i));
        for (k, i) in StatusItem::ALL.into_iter().enumerate() {
            if had.insert(i) {
                // One that was not there follows the one it follows by itself, so that a new one is not behind the clock.
                let before = k.checked_sub(1).and_then(|b| self.bar.status.iter().position(|x| *x == StatusItem::ALL[b]));
                self.bar.status.insert(before.map_or(self.bar.status.len(), |b| b + 1), i);
            }
        }
        had.clear();
        self.bar.status_hidden.retain(|i| had.insert(*i));
        if StatusItem::ALL.iter().all(|i| !self.bar.status_shows(*i)) {
            // An island that shows nothing could not be found again.
            self.bar.status_hidden.clear();
        }
        self.quick.repair();
        self.switcher.wait = self.switcher.wait.min(1000);
        self.windows.except.retain(|e| !e.trim().is_empty());
        self.connect.scripts.retain(|s| !s.run.trim().is_empty());
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dragging_puts_one_where_another_is() {
        let mut v = vec![1, 2, 3, 4];
        shift(&mut v, &4, 0);
        assert_eq!(v, [4, 1, 2, 3]);
        shift(&mut v, &4, 2);
        assert_eq!(v, [1, 2, 4, 3]);
        shift(&mut v, &1, 9);
        assert_eq!(v, [2, 4, 3, 1]);
        shift(&mut v, &7, 0);
        assert_eq!(v, [2, 4, 3, 1]);
    }
    #[test]
    fn what_was_copied_is_forgotten_after_the_hours_that_were_chosen() {
        let mut f = Feeds::default();
        assert_eq!(f.forget_before(100_000), None);
        f.forget_hours = 24;
        assert_eq!(f.forget_before(100_000), Some(100_000 - 86_400));
        // Settings written before there was such a thing forget nothing.
        let old: Config = toml::from_str("[feeds]\nclipboard = true").unwrap();
        assert_eq!(old.feeds.forget_hours, 0);
    }

    #[test]
    fn a_dragged_row_takes_the_place_of_the_one_it_is_dropped_on() {
        let mut c = Config::default();
        c.bar.order = vec![Island::Disk, Island::Cpu, Island::Pill, Island::Apps];
        assert_eq!(c.reorder("island:Apps", "island:Disk").as_deref(), Some("island:Apps"));
        assert_eq!(c.bar.order, [Island::Apps, Island::Disk, Island::Cpu, Island::Pill]);
        assert_eq!(c.reorder("status:Clock", "status:Weather").as_deref(), Some("status:Clock"));
        assert_eq!(c.bar.status[0], StatusItem::Clock);
        let first = c.quick.tiles[0].kind;
        assert_eq!(c.reorder("tile:0", "tile:2").as_deref(), Some("tile:2"));
        assert_eq!(c.quick.tiles[2].kind, first);
        // Not onto another list, and not what is not there.
        let was = c.clone();
        assert_eq!(c.reorder("tile:0", "island:Disk"), None);
        assert_eq!(c.reorder("tile:99", "tile:0"), None);
        assert_eq!(c.reorder("island:Nope", "island:Disk"), None);
        assert_eq!(c.reorder("script:0", "script:0"), None);
        // The apps in Start: the one that is dragged takes the place, and those between move up by one.
        c.bar.start_pins = Some(["a", "b", "C:\\x\\d.exe", "e"].map(String::from).to_vec());
        assert_eq!(c.reorder("start:a", "start:C:\\x\\d.exe").as_deref(), Some("start:a"));
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["b", "C:\\x\\d.exe", "a", "e"]);
        assert_eq!(c.reorder("start:e", "start:b").as_deref(), Some("start:e"));
        assert_eq!(c.bar.start_pins.as_deref().unwrap(), ["e", "b", "C:\\x\\d.exe", "a"]);
        assert_eq!((c.reorder("start:b", "start:b"), c.reorder("start:b", "start:nope"), c.reorder("start:nope", "start:b")), (None, None, None));
        // Nothing of its own is pinned there: nothing to move.
        c.bar.start_pins = None;
        assert_eq!(c.reorder("start:a", "start:b"), None);
        assert_eq!(c, was);
    }

    #[test]
    fn apps_in_start_come_together_in_folders() {
        let pins = |c: &Config| c.bar.start_pins.clone().unwrap().join(" ");
        let tiles = |c: &Config| c.bar.start_tiles(c.bar.start_pins.as_deref().unwrap()).join(" ");
        let mut c = Config::default();
        c.bar.start_pins = Some(["a", "b", "c", "d", "e"].map(String::from).to_vec());
        // One app is let go of on another: a folder where that one was.
        assert_eq!(c.bar.start_combine("a", "c"), Some(1));
        assert_eq!((pins(&c), tiles(&c)), ("b c a d e".into(), "b folder:1 d e".into()));
        assert_eq!(c.bar.start_folders[0].apps, ["c", "a"]);
        // And on a folder: it goes into it.
        assert_eq!(c.bar.start_combine("e", "folder:1"), Some(1));
        assert_eq!((pins(&c), tiles(&c)), ("b c a e d".into(), "b folder:1 d".into()));
        // Not on itself, not a folder into a folder, not what is not there.
        c.bar.start_combine("d", "b");
        assert_eq!((pins(&c), tiles(&c)), ("b d c a e".into(), "folder:2 folder:1".into()));
        assert_eq!([c.bar.start_combine("b", "b"), c.bar.start_combine("folder:2", "folder:1"), c.bar.start_combine("x", "b"), c.bar.start_combine("b", "x")], [None; 4]);
        // A folder goes to another place with all that is in it.
        assert_eq!(c.reorder("start:folder:2", "start:folder:1").as_deref(), Some("start:folder:2"));
        assert_eq!((pins(&c), tiles(&c)), ("c a e b d".into(), "folder:1 folder:2".into()));
        // Within a folder two apps change places, and the folder stays where it is.
        assert_eq!(c.reorder("start:e", "start:c").as_deref(), Some("start:e"));
        assert_eq!((c.bar.start_apps_in(1, c.bar.start_pins.as_deref().unwrap()).join(" "), tiles(&c)), ("e c a".into(), "folder:1 folder:2".into()));
        // An app from one folder goes into another, and the one that is left alone comes out too.
        assert_eq!(c.bar.start_combine("b", "folder:1"), Some(1));
        assert_eq!((c.bar.start_folders.len(), pins(&c), tiles(&c)), (1, "c a b e d".into(), "folder:1 d".into()));
        // Taken out, it is a tile of its own again, where it was among the pins.
        c.bar.start_take_out("c");
        assert_eq!((pins(&c), tiles(&c)), ("c a b e d".into(), "c folder:1 d".into()));
        // An app that is no longer pinned is not in what the folder shows.
        c.bar.start_pins.as_mut().unwrap().retain(|p| p != "e");
        assert_eq!(c.bar.start_apps_in(1, c.bar.start_pins.as_deref().unwrap()), ["a", "b"]);
        // Nor is anything laid behind Start unless it was asked for.
        let old: Config = toml::from_str("[search]\nlaunchpad = true").unwrap();
        assert_eq!(old.search.behind, Behind::Off);
        // Settings from before there were folders in Start have none.
        let old: Config = toml::from_str("[bar]\nstart_pins = [\"a\"]").unwrap();
        assert!(old.bar.start_folders.is_empty());
    }
    #[test]
    fn the_status_island_always_shows_something() {
        let mut c = Config::default();
        c.bar.status = vec![StatusItem::Clock, StatusItem::Clock, StatusItem::Sound];
        c.bar.status_hidden = StatusItem::ALL.to_vec();
        c.repair();
        assert_eq!(c.bar.status[..2], [StatusItem::Clock, StatusItem::Sound]);
        assert_eq!(c.bar.status.len(), StatusItem::ALL.len());
        assert!(c.bar.status_shows(StatusItem::Clock));
        c.bar.status_show(StatusItem::Weather, false);
        c.repair();
        assert!(!c.bar.status_shows(StatusItem::Weather) && c.bar.status_shows(StatusItem::Sound));
    }
    #[test]
    fn a_new_status_item_stands_where_it_would_by_itself() {
        use StatusItem::*;
        // Settings written before the keyboard was one of them, with the clock moved to the front.
        let mut c = Config::parse("[bar]\nstatus = [\"clock\", \"weather\", \"network\", \"sound\", \"battery\"]\n");
        assert_eq!(c.bar.status, [Clock, Weather, Keyboard, Network, Sound, Battery]);
        assert!(c.bar.status_shows(Keyboard));
        c.bar.status = vec![Sound];
        c.repair();
        assert_eq!(c.bar.status, [Sound, Battery, Clock, Weather, Keyboard, Network]);
    }
    #[test]
    fn only_small_islands_go_up_and_only_with_a_bar_there() {
        let mut c = Config::default();
        c.bar.rise(Island::Cpu, true);
        c.bar.rise(Island::Apps, true);
        assert_eq!(c.bar.up, [Island::Cpu]);
        assert!(!c.bar.aloft(Island::Cpu));
        c.bar.pill_on_top = true;
        c.bar.top_bar = true;
        assert!(c.bar.aloft(Island::Cpu) && !c.bar.aloft(Island::Memory));
        c.bar.rise(Island::Cpu, false);
        assert!(!c.bar.aloft(Island::Cpu));
    }
    #[test]
    fn quick_buttons_of_ours_are_all_there_and_the_users_own_open_something() {
        let mut c = Config::default();
        assert_eq!(c.quick.shown().count(), 8);
        assert!(!c.quick.add("  ", "notepad.exe") && !c.quick.add("Notes", ""));
        assert!(c.quick.add("Notes", "\"C:\\notes.txt\""));
        assert_eq!(c.quick.tiles.last().unwrap().run, "C:\\notes.txt");
        c.quick.tiles.retain(|t| t.kind != TileKind::Focus);
        c.quick.tiles.push(Tile { kind: TileKind::Quiet, on: true, ..Default::default() });
        c.quick.tiles.push(Tile::default());
        c.repair();
        assert_eq!(c.quick.tiles.iter().filter(|t| t.kind == TileKind::Quiet).count(), 1);
        assert!(c.quick.tiles.iter().any(|t| t.kind == TileKind::Focus && !t.on));
        assert_eq!(c.quick.tiles.iter().filter(|t| t.kind == TileKind::Own).count(), 1);
        // It survives being written and read.
        let t = toml::to_string(&c).unwrap();
        assert_eq!(toml::from_str::<Config>(&t).unwrap().quick, c.quick);
    }
    #[test]
    fn an_extent_is_a_beginning() {
        let mut c = Config::default();
        c.set_extent(Extent::Pills);
        assert_eq!(c.extent(), Extent::Pills);
        assert!(!c.general.alt_tab && !c.bar.top_bar);
        c.set_extent(Extent::All);
        assert_eq!(c.extent(), Extent::All);
        assert!(c.bar.docked() && c.bar.minimised && c.bar.order.contains(&Island::Folders));
        c.general.alt_tab = false;
        assert_eq!(c.extent(), Extent::Own);
        // A mix of one's own is a choice too, whatever is on when it is made, and it takes nothing away.
        c.set_extent(Extent::All);
        c.set_extent(Extent::Own);
        assert_eq!(c.extent(), Extent::Own);
        assert!(c.general.alt_tab && c.general.win_key && c.bar.top_bar && c.bar.minimised);
        c.set_extent(Extent::Pills);
        assert_eq!(c.extent(), Extent::Pills);
        c.set_extent(Extent::Own);
        assert_eq!(c.extent(), Extent::Own);
        assert!(!c.general.alt_tab && !c.bar.top_bar);
        c.set_extent(Extent::All);
        assert_eq!(c.extent(), Extent::All);
    }

    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn an_app_is_in_one_folder_at_most() {
        let mut c = Config::default();
        let b = &mut c.bar;
        let first = b.new_folder(&["a", "b"]);
        b.put_in("c", first);
        b.put_in("c", first);
        assert_eq!(b.app_folder(first).unwrap().apps, ["a", "b", "c"]);
        let second = b.new_folder(&["d", "a"]);
        assert_ne!(first, second);
        assert_eq!((b.folder_of("a").unwrap().id, b.folder_of("b").unwrap().id, b.folder_of("x")), (second, first, None));
        // To where there is nothing, it does not go.
        b.put_in("b", 99);
        assert_eq!(b.folder_of("b").unwrap().id, first);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Taking out the last but one empties it.
        c.bar.take_out("b");
        assert!(c.bar.app_folder(first).is_none() && c.bar.folder_of("c").is_none());
        // One app may be alone in it, waiting for others.
        let alone = c.bar.new_folder(&["c"]);
        c.bar.take_out("x");
        c.repair();
        assert_eq!(c.bar.app_folder(alone).unwrap().apps, ["c"]);
        let c = Config::parse("[bar]\napp_folders = [{ id = 1, apps = [\"a\", \"b\"] }, { id = 1, apps = [\"c\"] }, { id = 2, apps = [\"a\"] }]");
        assert_eq!(c.bar.app_folders.iter().map(|f| f.apps.len()).collect::<Vec<_>>(), [2]);
    }
    #[test]
    fn a_corner_is_hot_only_where_something_was_chosen() {
        let c = Corners { top_right: Corner::Windows, bottom_left: Corner::Desktop, ..Default::default() };
        let at = |x, y| c.at(x, y, 1920, 1080, 2);
        assert_eq!([at(1919, 0), at(1918, 1), at(0, 1079), at(1, 1078)], [Some((1, Corner::Windows)); 2].into_iter().chain([Some((2, Corner::Desktop)); 2]).collect::<Vec<_>>()[..]);
        // Nothing was chosen for the others, and the edges between them are no corners.
        assert_eq!([at(0, 0), at(1919, 1079), at(1917, 0), at(1919, 2), at(960, 0), at(0, 540)], [None; 6]);
        // Another screen begins there.
        assert_eq!([at(1920, 0), at(-1, 1079)], [None; 2]);
        let mut d = c;
        d.set(3, Corner::Lock);
        d.set(1, Corner::Nothing);
        assert_eq!(d.all(), [Corner::Nothing, Corner::Nothing, Corner::Desktop, Corner::Lock]);
        // Nothing is hot until somebody says so, and it is written as words.
        assert_eq!(Config::default().general.corners.all(), [Corner::Nothing; 4]);
        // How long the pointer has to stay there is set with a slider, which goes from the longest wait to the shortest.
        let mut slow = Corners::default();
        assert_eq!(slow.wait(), 140);
        slow.set_sensitivity(0.0);
        assert_eq!((slow.wait(), slow.sensitivity()), (1500, 0.0));
        slow.set_sensitivity(1.0);
        assert_eq!((slow.wait(), slow.sensitivity()), (60, 1.0));
        for v in [0.1, 0.35, 0.5, 0.8] {
            slow.set_sensitivity(v);
            assert!((slow.sensitivity() - v).abs() < 0.03 && slow.wait() % 10 == 0, "{v}: {}", slow.wait());
        }
        // A file may say anything.
        assert_eq!((Corners { wait: 5, ..slow }.wait(), Corners { wait: 90000, ..slow }.wait()), (60, 1500));
        let text = toml::to_string(&General { corners: c, ..Default::default() }).unwrap();
        assert!(text.contains("top_right = \"windows\"") && text.contains("bottom_left = \"desktop\""), "{text}");
    }
    #[test]
    fn a_bar_at_the_top_takes_the_status_and_the_tray_along() {
        let mut c = Config::default();
        c.bar.top_bar = true;
        // Not without the pill up there.
        assert!(Island::ALL.iter().all(|i| !c.bar.aloft(*i)));
        c.bar.pill_on_top = true;
        let up: Vec<_> = Island::ALL.iter().copied().filter(|i| c.bar.aloft(*i)).collect();
        assert_eq!(up, [Island::Status, Island::Pill, Island::Tray, Island::Front]);
        c.bar.top_bar = false;
        assert_eq!(Island::ALL.iter().copied().filter(|i| c.bar.aloft(*i)).collect::<Vec<_>>(), [Island::Pill]);
        // A bar that is at the top itself has them in its row.
        c.bar.top_bar = true;
        c.bar.edge = Edge::Top;
        assert!(!c.bar.aloft(Island::Status));
        // The app in front is never one of the row, nor one that can be hidden.
        let c = Config::parse("[bar]\norder = [\"front\", \"apps\", \"pill\"]\nhidden = [\"front\"]");
        assert!(!c.bar.order.contains(&Island::Front) && c.bar.hidden.is_empty() && !Island::Front.can_hide());
    }
    #[test]
    fn the_pill_docks_at_the_top_only_away_from_the_bar() {
        let mut c = Config::default();
        assert!(!c.bar.docked());
        c.bar.pill_on_top = true;
        assert!(c.bar.docked());
        assert!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.docked());
        c.bar.edge = Edge::Top;
        assert!(!c.bar.docked());
    }
    #[test]
    fn folders_stand_next_to_the_apps() {
        let folder = |p: &str| Folder { path: p.into(), newest: p.ends_with("Downloads"), today: false };
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\", \"ai\"]");
        assert!(c.bar.folders.is_empty() && !c.bar.order.contains(&Island::Folders));
        for p in ["C:\\Downloads", "D:\\Work", "c:\\downloads\\"] {
            c.bar.add_folder(folder(p));
        }
        assert_eq!(c.bar.folders, [folder("C:\\Downloads"), folder("D:\\Work")]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Apps, Island::Folders]));
        c.bar.icons.insert("D:\\Work".into(), "C:\\x.png".into());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.order.rotate_right(1);
        c.bar.remove_folder("D:\\Work");
        assert!(c.bar.folders.len() == 1 && c.bar.icons.is_empty());
        // Its place on the bar is kept.
        let order = c.bar.order.clone();
        c.bar.add_folder(folder("D:\\Work"));
        assert_eq!(c.bar.order, order);
        // The bin needs no folder beside it, and leaves the island where it is when it goes.
        let mut b = Config::parse("[bar]\norder = [\"status\", \"apps\", \"ai\"]").bar;
        b.set_bin(true);
        assert!(b.bin && b.order.windows(2).any(|pair| pair == [Island::Apps, Island::Folders]));
        b.set_bin(false);
        b.set_minimised(true);
        b.set_bin(true);
        assert_eq!(b.order.iter().filter(|i| **i == Island::Folders).count(), 1);
        // One written by hand needs no more than its path.
        let c = Config::parse("[bar]\nfolders = [{ path = \"C:\\\\a\" }, { path = \"\" }, { path = \"C:\\\\A\" }]");
        assert_eq!(c.bar.folders, [folder("C:\\a")]);
        assert!(c.bar.shows(Island::Folders));
    }
    #[test]
    fn a_hidden_island_comes_back_where_it_was() {
        let mut c = Config::parse("[bar]\norder = [\"cpu\", \"pill\", \"status\", \"apps\"]");
        let order = c.bar.order.clone();
        for i in [Island::Pill, Island::Status, Island::Cpu] {
            c.bar.show(i, false);
            assert!(!c.bar.shows(i));
        }
        assert_eq!(c.bar.order, order);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        for i in [Island::Pill, Island::Status, Island::Cpu] {
            c.bar.show(i, true);
        }
        assert_eq!((c.bar.order.clone(), c.bar.hidden.len()), (order, 0));
        // One that was never there goes to the end.
        c.bar.show(Island::Github, true);
        assert_eq!(c.bar.order.last(), Some(&Island::Github));
        // Without the apps nobody would get to Start, or back to the settings.
        c.bar.show(Island::Apps, false);
        assert!(c.bar.shows(Island::Apps));
        assert!(Config::parse("[bar]\nhidden = [\"apps\", \"cpu\", \"cpu\"]").bar.shows(Island::Apps));
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
