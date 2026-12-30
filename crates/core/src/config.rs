//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::agents::Maker;
use crate::color::Color;
use crate::feeds::Town;
use crate::stash::Stash;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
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

choice!(
    /// Where on the screen the bar is. At the left and the right it stands upright.
    Edge { Bottom, Top, Left, Right }
);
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
    /// An app with several windows: a click goes to the next one, shows all to choose from, or each has its own icon.
    Several { Next, Show, Apart }
);
choice!(
    /// Which apps show their windows while somebody points at them.
    Previews { Always, Several, Never }
);
choice!(
    /// What is under the icon of an open app. Without marks there is still one when the app wants attention.
    Marks { Dots, Lines, None }
);
choice!(
    /// What the wheel does over an app of the bar: nothing, go through its windows, or change how loud it is.
    Wheel { Nothing, Windows, Volume }
);
choice!(
    /// Where on the bar an island is: in the row in the middle of the screen, or in one of those at its ends.
    Zone { Middle, Left, Right }
);
choice!(
    /// Ready-made places for the islands: all in the middle, or Start and the apps on the left and the clock on the right.
    Layout { Middle, Windows }
);
choice!(
    /// Whether the bar lies on one strip of glass from side to side: never, while a window fills the screen, or always.
    Backing { Off, Filled, Always }
);
choice!(
    /// Where Alt+Tab opens.
    SwitcherAt { Middle, Bar }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which screens tell about something new: all with a bar, the main one, or the one that is worked on.
    TellOn { All, Main, Used }
);
choice!(
    /// The corner of the screen where notifications have a card of their own, if any.
    Corner { Off, TopLeft, TopRight, BottomLeft, BottomRight }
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
    /// How much of the AI limits the bar shows: only rings, one inside the other or side by side, or also numbers, with symbols or names.
    Detail { Rings, Apart, Numbers, Marks, Names }
);
choice!(
    /// Which news of the agents in a program the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Showing { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// What the island of the graphics card tells.
    GpuShows { Load, Memory, Temperature }
);
choice!(
    /// How much the meters say: all, a ring with one number, or only the number.
    Meters { Full, Compact, Number }
);
choice!(
    /// What the pill shows while nothing is going on. `Weather` is the date until there is a forecast. `Nothing`: the pill is not on
    /// the bar until there is something to say.
    AtRest { Greeting, Date, Weather, Words, Dot, Nothing }
);
choice!(
    /// How the virtual desktops look on their island.
    Desks { Dots, Numbers }
);
choice!(
    /// What the wheel does over the bar: change the volume, over the pill and the status, or go to another virtual desktop.
    Scrolling { Volume, Desktops }
);
choice!(
    /// When the status island names the language of the keyboard. `Auto`: when there is something to choose from.
    Shows { Auto, Always, Never }
);
choice!(
    /// What the status island shows, unless it is hidden. The microphone and the camera only while they are in use.
    Symbol { Clock, Weather, Network, Sound, Battery, Microphone, Camera }
);
choice!(
    /// When the battery has its percentage next to it.
    Percentage { Always, Low, Never }
);
choice!(
    /// The date on the bar: `Thu 14`, the short one of Windows, or that one with the day of the week in front.
    DateShows { Day, Windows, Full, Off }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(
    /// The thin line around the glass.
    Border { Normal, Clear, Off }
);
choice!(Theme { Dark, Light, Auto });
choice!(
    /// Whether things move: as Windows is told to, in any case, or not at all.
    Animations { Windows, On, Off }
);
choice!(MotionStyle { Springy, Calm });
choice!(
    /// Whether to go easy on the battery: while Windows does, in any case, or never.
    Saving { Windows, Always, Never }
);
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(
    /// The day a week begins with. `Auto`: the one Windows has for the region.
    Week { Auto, Monday, Saturday, Sunday }
);
choice!(
    /// The calendars a day can be shown in. `Off` is only for the second one.
    Calendar { Off, Gregorian, Persian, Islamic, Hebrew, Chinese, Vietnamese, Korean }
);
impl Calendar {
    /// Those whose months can be the ones on show.
    pub const MAIN: [Self; 4] = [Self::Gregorian, Self::Persian, Self::Islamic, Self::Hebrew];
}
choice!(Units { Celsius, Fahrenheit });
choice!(
    /// How Start shows all apps: as tiles, or as a list under letters.
    AppsAs { Grid, List }
);
choice!(
    /// Where Start opens: out of the pill, in the middle of the screen, or at its button.
    StartAt { Pill, Middle, Button }
);
choice!(
    /// What the Start button looks like. `Picture`: the one chosen for it under `icons`.
    StartButton { Smooth, Squares, Picture, Hidden }
);
choice!(StartSize { Small, Normal, Large });
choice!(Engine { Google, DuckDuckGo, Bing, Brave, Qwant, Startpage, Ecosia, Kagi, Own });

impl Engine {
    /// Those with an address of their own.
    pub const KNOWN: [(Engine, &str, &str); 8] = [
        (Engine::Google, "Google", "https://www.google.com/search?q=%s"),
        (Engine::DuckDuckGo, "DuckDuckGo", "https://duckduckgo.com/?q=%s"),
        (Engine::Bing, "Bing", "https://www.bing.com/search?q=%s"),
        (Engine::Brave, "Brave", "https://search.brave.com/search?q=%s"),
        (Engine::Qwant, "Qwant", "https://www.qwant.com/?q=%s"),
        (Engine::Startpage, "Startpage", "https://www.startpage.com/do/search?q=%s"),
        (Engine::Ecosia, "Ecosia", "https://www.ecosia.org/search?q=%s"),
        (Engine::Kagi, "Kagi", "https://kagi.com/search?q=%s"),
    ];
}

/// The site of an address to search with, which has `%s` where the words go.
pub fn site(address: &str) -> Option<&str> {
    let rest = address.strip_prefix("https://").or_else(|| address.strip_prefix("http://"))?;
    let (host, path) = rest.split_at(rest.find(['/', '?', '#'])?);
    let plain = |s: &str| !s.contains(|c: char| c.is_whitespace() || c.is_control());
    (!host.is_empty() && !host.contains(['%', '@']) && path.contains("%s") && plain(rest)).then(|| host.strip_prefix("www.").unwrap_or(host))
}

impl SearchCfg {
    /// What searches the web, and its address for `q`. Without a usable address of one's own it is the first of the known ones.
    pub fn web(&self, q: &str) -> (&str, String) {
        let known = Engine::KNOWN.iter().find(|k| k.0 == self.engine).map(|k| (k.1, k.2));
        let own = || site(&self.own).map(|name| (name, self.own.as_str()));
        let (name, address) = known.or_else(own).unwrap_or((Engine::KNOWN[0].1, Engine::KNOWN[0].2));
        (name, address.replace("%s", &crate::search::encode(q)))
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
    Gpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    Desktops,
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
        Island::Gpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::Desktops,
        Island::ShowDesktop,
        Island::Folders,
        Island::Front,
        Island::Scripts,
    ];
    /// What moves to the top edge with the pill, when there is a bar up there.
    pub const TOP: [Island; 4] = [Island::Front, Island::Pill, Island::Tray, Island::Status];
    /// Those that measure the computer.
    pub fn meter(self) -> bool {
        matches!(self, Island::Memory | Island::Cpu | Island::Gpu | Island::Disk | Island::Network)
    }
    /// The pill, the apps and the clock are the bar itself; the rest can be switched off.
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

/// A tile of quick settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tile {
    Network,
    Bluetooth,
    Sound,
    Power,
    Vpn,
    Quiet,
    Focus,
    Theme,
    Screenshot,
    ColourPicker,
    NightLight,
    DarkMode,
    Airplane,
    Hotspot,
    BatterySaver,
    Microphones,
    Cast,
    Project,
    Accessibility,
}

impl Tile {
    pub const ALL: &'static [Tile] = &[
        Tile::Network,
        Tile::Bluetooth,
        Tile::Sound,
        Tile::Power,
        Tile::Vpn,
        Tile::Quiet,
        Tile::Focus,
        Tile::Theme,
        Tile::Screenshot,
        Tile::ColourPicker,
        Tile::NightLight,
        Tile::DarkMode,
        Tile::Airplane,
        Tile::Hotspot,
        Tile::BatterySaver,
        Tile::Microphones,
        Tile::Cast,
        Tile::Project,
        Tile::Accessibility,
    ];
    /// The wide ones come first, and also say how things stand.
    pub fn wide(self) -> bool {
        matches!(self, Tile::Network | Tile::Bluetooth | Tile::Sound | Tile::Power | Tile::Vpn)
    }
}

/// A list without the names that this version does not know. They come from a newer one, or are typos.
fn known<'a, D: Deserializer<'a>, T: DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<toml::Value>::deserialize(d)?.into_iter().filter_map(|v| v.try_into().ok()).collect())
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub switcher: Switcher,
    pub quick: QuickCfg,
    pub status: Status,
    pub pill: PillCfg,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub windows: Windows,
    pub connect: Connect,
    pub tools: Tools,
}

/// Something of Windows another program can stand in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    TaskManager,
    Files,
    Settings,
}
/// Those programs. Empty is the one of Windows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tools {
    pub task_manager: String,
    pub file_manager: String,
    /// Gets the address of the page, such as `ms-settings:display`.
    pub settings: String,
}
impl Tools {
    pub fn slot(&mut self, t: Tool) -> &mut String {
        match t {
            Tool::TaskManager => &mut self.task_manager,
            Tool::Files => &mut self.file_manager,
            Tool::Settings => &mut self.settings,
        }
    }
    /// The path of the program that was chosen. "Copy as path" puts quotes around it.
    pub fn chosen(&self, t: Tool) -> Option<&str> {
        let p = match t {
            Tool::TaskManager => &self.task_manager,
            Tool::Files => &self.file_manager,
            Tool::Settings => &self.settings,
        };
        Some(p.trim().trim_matches('"').trim()).filter(|p| !p.is_empty())
    }
}
impl Tool {
    /// Whose work it is to open this, and the words the program gets for it.
    pub fn of(target: &str, folder: bool) -> Option<(Tool, String)> {
        let low = target.to_lowercase();
        if low.starts_with("ms-settings:") {
            return Some((Tool::Settings, target.to_owned()));
        }
        match low.rsplit('\\').next() {
            Some("taskmgr.exe") => Some((Tool::TaskManager, String::new())),
            Some("explorer.exe") => Some((Tool::Files, String::new())),
            // After a single backslash the quote would belong to the path, as in "D:\".
            _ if folder => Some((Tool::Files, format!("\"{target}{}\"", if target.ends_with('\\') { "\\" } else { "" }))),
            _ => None,
        }
    }
}

/// Up to 0.6 there were four sizes, and they had names.
fn percent<'a, D: serde::Deserializer<'a>>(d: D) -> Result<f32, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Size {
        Number(f32),
        Name(String),
    }
    Ok(match Size::deserialize(d)? {
        Size::Number(n) => n,
        Size::Name(n) if n == "small" => 88.0,
        Size::Name(n) if n == "large" => 114.0,
        Size::Name(n) if n == "larger" => 130.0,
        Size::Name(_) => 100.0,
    })
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    /// Of everything Smooth shows, in per cent.
    #[serde(deserialize_with = "percent")]
    pub size: f32,
    pub replace_taskbar: bool,
    /// A click on the wallpaper puts the windows aside, and another one brings them back.
    pub wallpaper_click: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Win+S opens our search, not that of Windows.
    pub search_key: bool,
    pub clock: Clock,
    pub week: Week,
    /// What months, days and years are counted by.
    pub calendar: Calendar,
    /// Another one, whose days stand below those of the month.
    pub second_calendar: Calendar,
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

/// An app leaves the folder it is in. A folder that is left with a single app has lost its point, so that one comes
/// out as well.
fn leave(folders: &mut Vec<AppFolder>, app: &str) {
    folders.retain_mut(|f| {
        let n = f.apps.len();
        f.apps.retain(|a| a != app);
        f.apps.len() == n || f.apps.len() > 1
    });
}

/// Put `item` where `to` is now; the others move up. For lists whose order is set by dragging.
pub fn shift<T: PartialEq>(v: &mut Vec<T>, item: &T, to: usize) {
    let Some(from) = v.iter().position(|x| x == item) else { return };
    let x = v.remove(from);
    v.insert(to.min(v.len()), x);
}

/// A button in the quick settings that is the user's own: what it is called, and the program, file or address it opens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OwnTile {
    pub name: String,
    pub run: String,
    /// One that is off keeps its place.
    pub on: bool,
}
impl Default for OwnTile {
    fn default() -> Self {
        Self { name: String::new(), run: String::new(), on: true }
    }
}

/// What Alt+Tab does with windows that are minimised.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Minimised {
    #[default]
    Show,
    /// After all the others.
    Last,
    Hide,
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
                let (from, to) = (self.bar.zone(a)?, self.bar.zone(b)?);
                if from != to {
                    // Onto one in another row: it goes there.
                    self.bar.row_mut(from).retain(|i| *i != a);
                }
                let row = self.bar.row_mut(to);
                let at = row.iter().position(|i| *i == b)?;
                if from == to {
                    shift(row, &a, at);
                } else {
                    row.insert(at, a);
                }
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
pub enum HotCorner {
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
impl HotCorner {
    pub const ALL: [HotCorner; 6] = [HotCorner::Nothing, HotCorner::Desktop, HotCorner::Windows, HotCorner::TaskView, HotCorner::Start, HotCorner::Lock];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Corners {
    pub top_left: HotCorner,
    pub top_right: HotCorner,
    pub bottom_left: HotCorner,
    pub bottom_right: HotCorner,
    /// How long the pointer has to stay in a corner for something to happen, in milliseconds.
    pub wait: u32,
}
impl Default for Corners {
    fn default() -> Self {
        Self { top_left: HotCorner::Nothing, top_right: HotCorner::Nothing, bottom_left: HotCorner::Nothing, bottom_right: HotCorner::Nothing, wait: 140 }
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
    pub fn all(&self) -> [HotCorner; 4] {
        [self.top_left, self.top_right, self.bottom_left, self.bottom_right]
    }
    pub fn set(&mut self, i: usize, c: HotCorner) {
        if let Some(x) = [&mut self.top_left, &mut self.top_right, &mut self.bottom_left, &mut self.bottom_right].into_iter().nth(i) {
            *x = c;
        }
    }
    /// Which corner of a screen of this size a point is in, if something happens there. A corner reaches `reach` far.
    pub fn at(&self, x: i32, y: i32, w: i32, h: i32, reach: i32) -> Option<(usize, HotCorner)> {
        let side = |v: i32, len: i32| match v {
            _ if v < 0 || v >= len => None,
            _ if v < reach => Some(0),
            _ if v >= len - reach => Some(1),
            _ => None,
        };
        let i = side(y, h)? * 2 + side(x, w)?;
        Some((i, self.all()[i])).filter(|c| c.1 != HotCorner::Nothing)
    }
}

/// Alt+Tab, unless it is left to Windows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Switcher {
    pub place: SwitcherAt,
    /// Pointing at a window does not choose it.
    pub by_click: bool,
    /// Leave out the windows on other screens.
    pub this_screen: bool,
    /// Alt and the key above Tab goes through the windows of the app in front. Our own build called it `app_key`.
    #[serde(alias = "app_key")]
    pub same_app: bool,
    pub minimised: Minimised,
    /// One for each app: its window that was used last.
    pub per_app: bool,
    /// How long Alt has to be held before anything is shown, in milliseconds. A quick press only switches.
    pub wait: u32,
}
impl Default for Switcher {
    fn default() -> Self {
        Self { place: SwitcherAt::Middle, by_click: false, this_screen: false, same_app: false, minimised: Minimised::Show, per_app: false, wait: 90 }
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
    /// How dark the shadows are, in per cent. At 0 there are none.
    pub shadows: f32,
    /// How round the corners of islands and panels are, in per cent. At 0 they are square.
    pub corners: f32,
    pub border: Border,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub animations: Animations,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub saving: Saving,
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
    /// The islands in the middle, and those at the two ends of the screen, each from left to right. None is there twice.
    pub order: Vec<Island>,
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    /// Neither islands nor apps can be dragged to another place.
    pub locked: bool,
    /// Those of them that are not shown. They keep their place for when they come back.
    pub hidden: Vec<Island>,
    /// The pointer can call the bar over what is full screen, except for games.
    pub over_full_screen: bool,
    pub all_screens: bool,
    /// What is different on single screens, by a name that stays the same when the computer starts again.
    pub screens: BTreeMap<String, OnScreen>,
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
    /// Minimised windows wait next to the folders.
    pub minimised: bool,
    /// As what: the icon of the app with the name of the window, or a small picture of the window.
    pub minimised_as: WaitLook,
    pub hide: Hide,
    /// The edge lights up under the pointer that calls the bar.
    pub edge_glow: bool,
    /// A thin line stays at the edge while the bar is hidden.
    pub line: bool,
    /// It comes out while a program wants the user.
    pub on_alert: bool,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// How far the bar is from the edge of the screen, in units of the interface.
    pub distance: f32,
    pub backing: Backing,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    /// How many times its size an icon has under the pointer.
    pub growth: f32,
    /// Icons hop on a click, while an app starts and when it wants attention.
    pub hop: bool,
    /// Icons that are full squares, such as those of many games, get round corners.
    pub round_icons: bool,
    /// Behind the apps.
    pub recycle_bin: bool,
    pub middle_click_closes: bool,
    pub several: Several,
    pub wheel: Wheel,
    pub marks: Marks,
    /// So many apps that were used lately stay at the end.
    pub recent: u8,
    /// Their titles next to the icons, when each window has its own.
    pub titles: bool,
    pub labels: bool,
    /// The menu of an app has what the app offers there: recent folders, things to do.
    pub jumps: bool,
    /// The numbers and small pictures programs put on their icons, such as unread messages.
    pub badges: bool,
    pub previews: Previews,
    /// Show a window whole while pointing at its preview.
    pub peek: bool,
    pub meters: Meters,
    pub disk: DiskShows,
    /// Which drive the disk island is about, by its letter. Empty is the first one, `all` all of them together.
    pub drive: String,
    /// The id of the network adapter to measure. Empty is the one that leads to the internet.
    pub adapter: String,
    /// Speeds as those who sell connections tell them, in bits.
    pub bits: bool,
    pub desktops: Desks,
    pub scrolling: Scrolling,
    pub gpu: GpuShows,
    /// The name of the graphics card to measure. Empty is the busiest one.
    pub card: String,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    /// Apps whose windows are shown even if they ask to be left out.
    pub always_show: Vec<String>,
    pub icons: BTreeMap<String, String>,
    /// The profiles of browsers among the pins and `hidden_apps`, for when they have no window to ask.
    pub profiles: BTreeMap<String, Profile>,
    /// Start follows the bar until its first edit.
    pub start_button: StartButton,
    pub start_pins: Option<crate::start::StartPins>,
    /// Persistent notification icon identities, in the order they were pinned: `guid:…`, or what `tray_key` says.
    pub tray_pins: Vec<String>,
    /// The others the way somebody has put them. New ones come last.
    pub tray_order: Vec<String>,
    /// Apps that are brought back by their icon in the notification area while they have no window. Starting them again would
    /// give a second one.
    pub by_tray: Vec<String>,
    /// Those that nobody wants to see.
    pub tray_hidden: Vec<String>,
    /// An arrow next to the pinned ones opens the others, instead of the quick settings.
    pub tray_arrow: bool,
    /// Several apps behind one icon.
    pub app_folders: Vec<AppFolder>,
    /// They open in a panel of their own.
    pub folders: Vec<Folder>,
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

/// Where a screen differs from the others. What is not said here follows the settings for all of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnScreen {
    /// There is no bar on it.
    pub off: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hide: Option<Hide>,
    /// Islands that are left out there.
    pub without: Vec<Island>,
}

impl Bar {
    pub const ALL_DRIVES: &'static str = "all";
    /// The drives the disk island is about. One that is not there may come back; until then it is the first.
    pub fn drives<'a, T>(&self, all: &'a [T], letter: impl Fn(&T) -> char) -> &'a [T] {
        let one = |d: &T| self.drive.len() == 1 && self.drive.starts_with(letter(d));
        match all.iter().find(|d| one(d)) {
            Some(d) => std::slice::from_ref(d),
            None if self.drive == Self::ALL_DRIVES => all,
            None => &all[..all.len().min(1)],
        }
    }
    /// Which of the screens have a bar, by their place in the list; the main one comes first in it. There is always a
    /// bar, for without any nobody could get to the settings, and which screens are connected changes.
    pub fn bars(&self, all: &[&str]) -> Vec<usize> {
        let on = |k: &str| self.all_screens && self.screens.get(k).is_none_or(|s| !s.off);
        let v: Vec<usize> = (0..all.len()).filter(|n| on(all[*n])).collect();
        if v.is_empty() {
            (0..all.len().min(1)).collect()
        } else {
            v
        }
    }
    /// Give a screen a bar or take it away. The last one stays.
    pub fn toggle_screen(&mut self, screen: &str, all: &[&str]) {
        let on = self.bars(all);
        // One that only stood in for the others has a bar of its own from here on.
        for n in &on {
            self.on_screen(all[*n], |s| s.off = false);
        }
        let has = on.iter().any(|n| all[*n] == screen);
        self.on_screen(screen, |s| s.off = has && on.len() > 1);
    }
    /// Change what is different on one screen. Nothing is kept of a screen that is like all the others.
    pub fn on_screen(&mut self, screen: &str, f: impl FnOnce(&mut OnScreen)) {
        let mut s = self.screens.remove(screen).unwrap_or_default();
        f(&mut s);
        if s != OnScreen::default() {
            self.screens.insert(screen.to_owned(), s);
        }
    }
    pub fn hide_on(&self, screen: &str) -> Hide {
        self.screens.get(screen).and_then(|s| s.hide).unwrap_or(self.hide)
    }
    /// Whether an island that is on the bar is on that of this screen too.
    pub fn is_on(&self, i: Island, screen: &str) -> bool {
        self.screens.get(screen).is_none_or(|s| !s.without.contains(&i))
    }
    /// The rows of the bar, in the order in which they are on the screen.
    pub const ZONES: [Zone; 3] = [Zone::Left, Zone::Middle, Zone::Right];
    pub fn row(&self, z: Zone) -> &Vec<Island> {
        match z {
            Zone::Left => &self.left,
            Zone::Middle => &self.order,
            Zone::Right => &self.right,
        }
    }
    fn row_mut(&mut self, z: Zone) -> &mut Vec<Island> {
        match z {
            Zone::Left => &mut self.left,
            Zone::Middle => &mut self.order,
            Zone::Right => &mut self.right,
        }
    }
    /// Every island that is switched on, from left to right.
    pub fn islands(&self) -> impl Iterator<Item = Island> + '_ {
        Self::ZONES.into_iter().flat_map(|z| self.row(z).iter().copied())
    }
    /// Which row an island is in, if it is on the bar at all.
    pub fn zone(&self, i: Island) -> Option<Zone> {
        Self::ZONES.into_iter().find(|z| self.row(*z).contains(&i))
    }
    /// Show an island in that row, or take it off the bar. A new one joins on the side of the middle, so that
    /// whatever is in the corner stays there. Only the button for the desktop belongs into the corner itself.
    pub fn put(&mut self, i: Island, to: Option<Zone>) {
        if self.zone(i) == to {
            return;
        }
        for z in Self::ZONES {
            self.row_mut(z).retain(|x| *x != i);
        }
        let Some(z) = to else { return };
        let row = self.row_mut(z);
        row.insert(if z == Zone::Right && i != Island::ShowDesktop { 0 } else { row.len() }, i);
    }
    /// Move an island into a row, behind another one there, or to its beginning.
    pub fn move_to(&mut self, i: Island, to: Zone, after: Option<Island>) {
        for z in Self::ZONES {
            self.row_mut(z).retain(|x| *x != i);
        }
        let row = self.row_mut(to);
        let at = after.and_then(|a| row.iter().position(|x| *x == a)).map_or(0, |n| n + 1);
        row.insert(at, i);
    }
    /// Which of the ready-made layouts this is, in whatever order the islands are.
    pub fn layout(&self) -> Option<Layout> {
        if self.left.is_empty() && self.right.iter().all(|i| *i == Island::ShowDesktop) {
            return Some(Layout::Middle);
        }
        let at = [Island::Apps, Island::Pill, Island::Status].map(|i| self.zone(i));
        (at == [Some(Zone::Left), Some(Zone::Middle), Some(Zone::Right)]).then_some(Layout::Windows)
    }
    /// Put the islands that are there into the places of a ready-made layout. Nothing changes if it is this one already.
    pub fn arrange(&mut self, to: Layout) {
        if self.layout() == Some(to) {
            return;
        }
        use Island::*;
        let is = |i: &Island| self.zone(*i).is_some();
        let widgets = || self.islands().filter(|i| !i.fixed() && !matches!(i, Tray | ShowDesktop));
        let status = [Tray, Status].into_iter().filter(is);
        (self.left, self.order, self.right) = match to {
            Layout::Middle => {
                // As at the beginning: the limits come after the apps, all the others before the clock.
                let row = widgets().filter(|i| *i != Ai).chain(status).chain([Pill, Apps]).chain(widgets().filter(|i| *i == Ai));
                (vec![], row.collect(), [ShowDesktop].into_iter().filter(is).collect())
            }
            Layout::Windows => (vec![Apps], vec![Pill], widgets().chain(status).chain([ShowDesktop]).collect()),
        };
    }
    /// The islands of the beginning in their places. What was pinned to the bar stays pinned.
    pub fn reset_layout(&mut self) {
        let new = Bar::default();
        (self.left, self.order, self.right) = (new.left, new.order, new.right);
        self.hidden.clear();
        self.place_tray();
        // So does what stands with the folders.
        self.with_folders(self.bin || self.minimised || !self.folders.is_empty());
        for s in self.screens.values_mut() {
            s.without.clear();
        }
    }
    /// Whether there is something for the island of the tray.
    pub fn has_tray(&self) -> bool {
        self.tray_arrow || !self.tray_pins.is_empty()
    }
    /// What is pinned needs an island. It starts next to the clock, wherever that is.
    pub fn place_tray(&mut self) {
        if self.zone(Island::Tray).is_none() && self.has_tray() {
            let row = self.row_mut(self.zone(Island::Status).unwrap_or_default());
            let at = row.iter().position(|i| *i == Island::Status).unwrap_or(0);
            row.insert(at, Island::Tray);
        }
    }
    /// Whether an island is on the bar and in sight.
    pub fn shows(&self, i: Island) -> bool {
        self.zone(i).is_some() && !self.hidden.contains(&i)
    }
    /// One that is hidden keeps its place for when it comes back. One that was never there joins the middle.
    pub fn show(&mut self, i: Island, on: bool) {
        self.hidden.retain(|x| *x != i);
        if on && self.zone(i).is_none() {
            self.order.push(i);
        } else if !on && i.can_hide() && self.zone(i).is_some() {
            self.hidden.push(i);
        }
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.drop_tray(key, &TrayDrop::Pin(None));
        }
    }
    pub fn toggle_tray_hidden(&mut self, key: &str) {
        if self.tray_hidden.iter().any(|k| k == key) {
            self.tray_hidden.retain(|k| k != key);
        } else {
            self.tray_pins.retain(|k| k != key);
            self.tray_hidden.push(key.to_owned());
        }
    }
    /// What letting go of a dragged tray icon does to the pins. The order in the panels is up to `tray_order`.
    pub fn drop_tray(&mut self, key: &str, to: &TrayDrop) {
        match to {
            TrayDrop::Keep | TrayDrop::Among(_) => return,
            TrayDrop::Pin(Some(before)) if before == key => return,
            _ => self.tray_pins.retain(|k| k != key),
        }
        if let TrayDrop::Pin(before) = to {
            let at = before.as_ref().and_then(|b| self.tray_pins.iter().position(|k| k == b)).unwrap_or(self.tray_pins.len());
            self.tray_pins.insert(at, key.to_owned());
            self.tray_hidden.retain(|k| k != key);
            self.place_tray();
        }
    }
    fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        // Who puts an island at one end by hand need not take it out of the middle.
        for z in [Zone::Left, Zone::Right, Zone::Middle] {
            self.row_mut(z).retain(|i| seen.insert(*i));
        }
        for (must, at) in [(Island::Pill, self.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !seen.contains(&must) {
                self.order.insert(at.min(self.order.len()), must);
            }
        }
        for s in self.screens.values_mut() {
            // The pill is what comes out when the rest of the bar is hidden.
            s.without.retain(|i| *i != Island::Pill);
        }
        self.screens.retain(|_, s| *s != OnScreen::default());
        let (pins, hidden, start) = (&self.pins, &self.hidden_apps, &self.start_pins);
        self.profiles.retain(|id, _| pins.iter().flatten().chain(hidden).any(|p| p == id) || start.as_ref().is_some_and(|s| s.contains(id)));
        for keys in [&mut self.tray_pins, &mut self.tray_order, &mut self.tray_hidden] {
            let mut seen = std::collections::HashSet::new();
            *keys = keys.iter().map(|k| lasting(k)).filter(|k| seen.insert(k.clone())).collect();
        }
        self.tray_hidden.retain(|k| !self.tray_pins.contains(k));
        self.distance = if self.distance.is_finite() { self.distance.clamp(0.0, Bar::DISTANCE_MAX).round() } else { 8.0 };
        self.growth = if self.growth.is_finite() { self.growth.clamp(Bar::GROWTH_MIN, Bar::GROWTH_MAX) } else { 1.4 };
        self.recent = self.recent.min(Bar::RECENT_MAX);
        self.icon_size = if self.icon_size.is_finite() { self.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
    }
}

/// How a tray icon without a GUID is remembered: by its owner, such as `app:chat`, and the number it has there. Some programs take
/// the handle of a window or an address in memory for that number, and have another one after every start. Nobody counts that
/// far, so a large number is left out.
pub fn tray_key(owner: &str, number: u32) -> String {
    if number > 0xFFFF {
        format!("{owner}:any")
    } else {
        format!("{owner}:{number}")
    }
}
/// The same for one that was written down with such a number.
fn lasting(key: &str) -> String {
    let named = !key.starts_with("guid:");
    key.rsplit_once(':').filter(|_| named).and_then(|(owner, n)| Some(tray_key(owner, n.parse().ok()?))).unwrap_or_else(|| key.into())
}

/// Where a tray icon on the pointer would go.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TrayDrop {
    /// Letting go changes nothing.
    #[default]
    Keep,
    /// Onto the bar, before that pin or last.
    Pin(Option<String>),
    /// Off the bar.
    Out,
    /// In a panel, to the place of that one.
    Among(String),
}

/// A browser as one of its profiles, in the words of the windows of that profile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    /// The browser.
    pub app: String,
    pub name: String,
    /// The file of its icon, if it has one.
    pub icon: String,
    /// The command line that opens a window of this profile.
    pub command: String,
}

impl Profile {
    /// The program that opens it, and what to tell it.
    pub fn start(&self) -> (String, String) {
        crate::removal::split(&self.command, |p| Path::new(p).is_file())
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
    pub fn add_folder(&mut self, f: Folder) {
        if self.folders.iter().any(|x| crate::folder::same(&x.path, &f.path)) {
            return;
        }
        self.folders.push(f);
        self.with_folders(true);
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
    /// Their island stands behind the apps, in whichever row those are.
    fn with_folders(&mut self, on: bool) {
        if on && self.zone(Island::Folders).is_none() {
            let row = self.row_mut(self.zone(Island::Apps).unwrap_or_default());
            let at = row.iter().position(|i| *i == Island::Apps).map_or(row.len(), |i| i + 1);
            row.insert(at, Island::Folders);
        }
    }
    pub fn remove_folder(&mut self, path: &str) {
        self.folders.retain(|f| f.path != path);
        self.icons.remove(path);
    }
}

impl Bar {
    pub const DISTANCE_MAX: f32 = 24.0;
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const GROWTH_MIN: f32 = 1.1;
    pub const GROWTH_MAX: f32 = 1.8;
    pub const RECENT_MAX: u8 = 5;

    /// Whether panels open beside the bar and leave the islands where they are. Next to an upright one they always do: most
    /// are so high that hardly an island would keep its place.
    pub fn floats(&self) -> bool {
        self.floating_panels || self.edge.upright()
    }
    /// How far an icon really grows: big ones have less room before they lie on their neighbours.
    pub fn grows(&self) -> f32 {
        self.growth.min(47.0 / self.icon_size)
    }
}

/// What the island with the clock shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Status {
    pub seconds: bool,
    pub date: DateShows,
    /// The date goes below the time.
    pub two_lines: bool,
    /// A click on the clock opens the calendar, and not all that the pill has.
    pub calendar: bool,
    pub hidden: Vec<Symbol>,
    pub battery_percent: Percentage,
    /// A ring for the battery of each Bluetooth device that is connected.
    pub devices: bool,
    pub keyboard: Shows,
    /// The pill names the new language when it changes.
    pub keyboard_pill: bool,
}
impl Status {
    /// With so much left a battery is low.
    pub const LOW: u8 = 20;
    pub fn shows(&self, s: Symbol) -> bool {
        !self.hidden.contains(&s)
    }
    pub fn show(&mut self, s: Symbol, on: bool) {
        self.hidden.retain(|x| *x != s);
        if !on {
            self.hidden.push(s);
        }
    }
    /// Is the language of the keyboard worth a place, with these layouts to choose from? One that writes in two ways is
    /// enough.
    pub fn names_keyboard(&self, layouts: &[isize]) -> bool {
        match self.keyboard {
            Shows::Auto => layouts.len() > 1 || layouts.iter().any(|l| crate::keyboard::writes_two_ways(*l)),
            Shows::Always => true,
            Shows::Never => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PillCfg {
    pub at_rest: AtRest,
    /// For `AtRest::Words`. Empty: the greeting.
    pub words: String,
    /// Show the brightness, and not the bubble of Windows.
    pub brightness: bool,
    /// Caps Lock, Num Lock and another sound output show for a moment.
    pub changes: bool,
    pub music: bool,
    /// Players whose music it leaves out, by the names Windows has for them.
    pub quiet: Vec<String>,
    /// Keys for the music while it is pointed at.
    pub keys: bool,
    /// A line that shows how far the song is.
    pub progress: bool,
    /// A click on the music opens the player alone, not all of Home.
    pub player: bool,
    /// The words of the song, line by line. They come from the internet.
    pub lyrics: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuickCfg {
    /// Those that are shown, in their order.
    #[serde(deserialize_with = "known")]
    pub tiles: Vec<Tile>,
    /// Write on the sliders how far they are.
    pub percent: bool,
    /// The brightness slider sets every screen, and not only the one it is on.
    pub all_screens: bool,
    /// Play the sound of Windows when the volume slider is let go.
    pub chime: bool,
    /// What can be pulled out, while there is something.
    pub drives: bool,
    /// Buttons of the user's own, after the others.
    pub own: Vec<OwnTile>,
}

impl QuickCfg {
    /// One of the user's own, at the end. Nothing without a name or without something to open.
    pub fn add(&mut self, name: &str, run: &str) -> bool {
        let (name, run) = (name.trim(), run.trim().trim_matches('"'));
        if name.is_empty() || run.is_empty() {
            return false;
        }
        self.own.push(OwnTile { name: name.into(), run: run.into(), on: true });
        true
    }
    pub fn toggle(&mut self, t: Tile) {
        if self.tiles.contains(&t) {
            self.tiles.retain(|x| *x != t);
        } else {
            self.tiles.push(t);
        }
    }
    /// Change places with the one before or after it. Wide ones and small ones stand apart.
    pub fn step(&mut self, t: Tile, back: bool) {
        let alike: Vec<usize> = (0..self.tiles.len()).filter(|i| self.tiles[*i].wide() == t.wide()).collect();
        let Some(n) = alike.iter().position(|i| self.tiles[*i] == t) else { return };
        if let Some(to) = if back { n.checked_sub(1) } else { Some(n + 1) }.and_then(|m| alike.get(m)) {
            self.tiles.swap(alike[n], *to);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    /// The pill shows a new song for a moment, whatever else it has to say.
    pub new_songs: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
    /// The break that starts by itself afterwards; 0 for none.
    pub break_minutes: i64,
    /// Minutes on the two buttons for a timer.
    pub timers: [i64; 2],
    /// So many minutes before an event the pill tells; 0 for never.
    pub remind_minutes: i64,
    /// Ring when a timer ends, instead of a short sound.
    pub ring: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
    /// How clean the air is, too.
    pub air: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    /// The address of a search of one's own, with `%s` in it.
    pub own: String,
    pub files: bool,
    /// Ask the program Everything for them while it is running.
    pub everything: bool,
    /// The Windows key and the button open the Start menu of Windows.
    pub windows_start: bool,
    pub start_at: StartAt,
    pub start_size: StartSize,
    pub pinned: bool,
    pub recent: bool,
    /// Buttons for the user's own folders at the bottom of Start.
    pub places: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    pub apps_as: AppsAs,
    /// The list has the folders of the Start menu of Windows.
    pub folders: bool,
    /// App ids that are not among them; the search still finds those.
    pub hidden: Vec<String>,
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
    /// Quiet while others can see the screen.
    pub quiet_shared: bool,
    /// New ones show by themselves.
    pub in_pill: bool,
    /// On a card there instead of in the pill.
    pub card: Corner,
    /// Keep the banners of Windows off the screen meanwhile.
    pub only_ours: bool,
    /// Tell about a window that flashes, too.
    pub flashing: bool,
    /// Where, while the bar is on every screen.
    pub screen: TellOn,
    pub codes: bool,
    /// Also over a video or a game.
    pub over_full: bool,
    pub seconds: u32,
    /// Those of T3 Code.
    pub agents: Agents,
    /// The sessions of GitHub Copilot, and those of OpenCode.
    pub copilot: Agents,
    pub opencode: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// The pill says small things in a word or two: charging, a low battery, a device that connected, Caps Lock.
    pub hints: bool,
    /// So do files that were downloaded.
    pub downloads: bool,
    pub muted: Vec<String>,
    /// Apps whose flashing means nothing. Their notifications still count.
    pub no_flash: Vec<String>,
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
    /// Leave out what looks like a key, a token or a private key.
    pub skip_secrets: bool,
    /// Days after which it is forgotten, except for what is kept; 0 for never.
    pub forget_days: u32,
    /// How many texts and files are remembered; pictures are fewer, see `Stash::pictures`.
    pub remember: usize,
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
    /// Ask Claude Code itself, which starts it for a moment. The same for Codex.
    pub ask_claude: bool,
    pub ask_codex: bool,
    /// Read what Orca writes down.
    pub orca: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    /// The session and the week next to each other, whatever `number` says.
    pub both: bool,
    pub count: Count,
    pub detail: Detail,
    /// In the panel one card for each service, with its accounts in short lines.
    pub grouped: bool,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Showing>,
}

impl General {
    pub const SIZE_MIN: f32 = 70.0;
    pub const SIZE_MAX: f32 = 150.0;
    /// The size for a place on the slider. It moves in steps, so that a whole number is easy to hit.
    pub fn size_at(v: f32) -> f32 {
        ((Self::SIZE_MIN + (Self::SIZE_MAX - Self::SIZE_MIN) * v) / 5.0).round() * 5.0
    }
}
impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: 100.0,
            replace_taskbar: true,
            wallpaper_click: false,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            search_key: true,
            clock: Clock::Auto,
            week: Week::Auto,
            calendar: Calendar::Gregorian,
            second_calendar: Calendar::Off,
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
            shadows: 100.0,
            corners: 100.0,
            border: Border::Normal,
            accent: String::new(),
            font: String::new(),
            animations: Animations::Windows,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            saving: Saving::Windows,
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
            left: vec![],
            right: vec![],
            locked: false,
            hidden: vec![],
            over_full_screen: true,
            all_screens: true,
            screens: BTreeMap::new(),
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
            minimised: false,
            minimised_as: WaitLook::Names,
            hide: Hide::Never,
            edge_glow: true,
            line: false,
            on_alert: false,
            reserve_space: true,
            distance: 8.0,
            backing: Backing::Off,
            icon_size: 26.0,
            magnify: true,
            growth: 1.4,
            hop: true,
            round_icons: false,
            recycle_bin: false,
            middle_click_closes: false,
            several: Several::Next,
            wheel: Wheel::Nothing,
            marks: Marks::Dots,
            recent: 0,
            titles: false,
            labels: true,
            jumps: true,
            badges: true,
            previews: Previews::Always,
            peek: false,
            meters: Meters::Full,
            disk: DiskShows::Free,
            drive: String::new(),
            adapter: String::new(),
            bits: false,
            desktops: Desks::Dots,
            scrolling: Scrolling::Volume,
            gpu: GpuShows::Load,
            card: String::new(),
            pins: None,
            hidden_apps: vec![],
            always_show: vec![],
            icons: BTreeMap::new(),
            start_button: StartButton::Smooth,
            profiles: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            app_folders: vec![],
            folders: vec![],
            tray_order: vec![],
            by_tray: vec![],
            tray_hidden: vec![],
            tray_arrow: false,
        }
    }
}
impl Default for QuickCfg {
    fn default() -> Self {
        use Tile::*;
        Self {
            tiles: vec![Network, Bluetooth, Sound, Power, Quiet, Focus, Theme, Screenshot, ColourPicker, NightLight, Cast, Accessibility],
            percent: false,
            all_screens: false,
            chime: false,
            drives: true,
            own: vec![],
        }
    }
}
impl Default for Status {
    fn default() -> Self {
        Self {
            seconds: false,
            date: DateShows::Day,
            two_lines: false,
            calendar: false,
            hidden: vec![],
            battery_percent: Percentage::Always,
            devices: false,
            keyboard: Shows::Auto,
            keyboard_pill: true,
        }
    }
}
impl Default for PillCfg {
    fn default() -> Self {
        Self { at_rest: AtRest::Greeting, words: String::new(), brightness: true, changes: false, music: true, quiet: vec![], keys: true, progress: false, player: false, lyrics: false }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self {
            media: true,
            new_songs: false,
            timer: true,
            stash: true,
            todo: true,
            notifications: true,
            calendar: true,
            focus_minutes: 25,
            break_minutes: 0,
            timers: [5, 15],
            remind_minutes: 0,
            ring: false,
        }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius, air: false }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self {
            engine: Engine::Google,
            own: String::new(),
            files: true,
            everything: false,
            windows_start: false,
            start_at: StartAt::Pill,
            start_size: StartSize::Normal,
            pinned: true,
            recent: true,
            places: false,
            all_apps: true,
            apps_as: AppsAs::Grid,
            folders: false,
            hidden: vec![],
            launchpad: false,
            behind: Behind::Off,
            palette: PaletteKey::Off,
            learn: true,
            money: false,
            names: BTreeMap::new(),
        }
    }
}
impl Alerts {
    pub fn of(&self, by: Maker) -> Agents {
        match by {
            Maker::T3 => self.agents,
            Maker::Copilot => self.copilot,
            Maker::OpenCode => self.opencode,
        }
    }
    pub fn any_agents(&self) -> bool {
        Maker::ALL.iter().any(|m| self.of(*m) != Agents::Off)
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self {
            do_not_disturb: false,
            quiet_shared: true,
            in_pill: true,
            card: Corner::Off,
            only_ours: false,
            flashing: false,
            screen: TellOn::All,
            codes: true,
            over_full: false,
            seconds: 6,
            agents: Agents::Off,
            copilot: Agents::Off,
            opencode: Agents::Off,
            shots: true,
            hints: true,
            downloads: false,
            muted: vec![],
            no_flash: vec![],
        }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true, skip_secrets: true, forget_days: 0, remember: Stash::OTHERS, forget_hours: 0, pods: true, pods_pause: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            t3: true,
            claude: true,
            codex: true,
            ask_claude: false,
            ask_codex: false,
            orca: false,
            sources: vec![],
            number: Number::Fullest,
            both: false,
            count: Count::Left,
            detail: Detail::Rings,
            grouped: false,
            warn: true,
            accounts: BTreeMap::new(),
        }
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
        let Ok(mut t) = text.parse::<toml::Table>() else { return Config::default() };
        old_tiles(&mut t);
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest. A list only loses the entries that do not.
            let one = |k: &str, v: &toml::Value| toml::Value::Table(toml::Table::from_iter([(k.to_string(), v.clone())]));
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let fits = |v: &toml::Value| one(key, v).try_into::<T>().is_ok();
                let mut val = val.clone();
                if !fits(&val) {
                    match &mut val {
                        toml::Value::Array(a) => a.retain(|x| fits(&toml::Value::Array(vec![x.clone()]))),
                        toml::Value::Table(t) => t.retain(|k, x| fits(&one(k, x))),
                        _ => continue,
                    }
                    // With nothing left it says nothing.
                    if val.as_array().is_some_and(|a| a.is_empty()) || !fits(&val) {
                        continue;
                    }
                }
                good.insert(key.clone(), val);
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            switcher: section(&t, "switcher"),
            quick: section(&t, "quick"),
            status: section(&t, "status"),
            pill: section(&t, "pill"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            windows: section(&t, "windows"),
            connect: section(&t, "connect"),
            tools: section(&t, "tools"),
        };
        // Up to 0.6 there was one row, and at its end the button for the desktop went to the corner by itself.
        if t.get("bar").is_some_and(|b| b.get("right").is_none()) && c.bar.order.last() == Some(&Island::ShowDesktop) {
            c.bar.put(Island::ShowDesktop, Some(Zone::Right));
        }
        // Up to 0.6 a week began on Monday or on Sunday, whatever Windows said.
        if let Some(monday) = t.get("general").filter(|g| g.get("week").is_none()).and_then(|g| g.get("week_starts_monday")?.as_bool()) {
            c.general.week = if monday { Week::Monday } else { Week::Sunday };
        }
        // Our own build had these before upstream did, in other places. What was said since in the new place counts.
        let old = |section: &str, key: &str, new: (&str, &str)| {
            let said = t.get(new.0).is_some_and(|s| s.get(new.1).is_some());
            t.get(section).and_then(|s| s.get(key)?.as_bool()).filter(|_| !said)
        };
        if let Some(on) = old("general", "seconds", ("status", "seconds")) {
            c.status.seconds = on;
        }
        if let Some(on) = old("bar", "battery_percent", ("status", "battery_percent")) {
            c.status.battery_percent = if on { Percentage::Always } else { Percentage::Never };
        }
        if let Some(on) = old("home", "pill_music", ("pill", "music")) {
            c.pill.music = on;
        }
        if let Some(on) = old("home", "lyrics", ("pill", "lyrics")) {
            c.pill.lyrics = on;
        }
        if old("bar", "recent_apps", ("bar", "recent")) == Some(true) {
            c.bar.recent = 3;
        }
        if let (Some(pins), Some(folders)) = (&mut c.bar.start_pins, t.get("bar").and_then(|b| b.get("start_folders")?.as_array())) {
            old_start_folders(pins, folders);
        }
        c.repair();
        c
    }
    /// Without ours, those of Windows are all there is.
    pub fn hides_banners(&self) -> bool {
        self.alerts.in_pill && self.alerts.only_ours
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
        if !Calendar::MAIN.contains(&self.general.calendar) {
            self.general.calendar = Calendar::Gregorian;
        }
        let size = &mut self.general.size;
        *size = if size.is_finite() { size.clamp(General::SIZE_MIN, General::SIZE_MAX).round() } else { 100.0 };
        self.bar.repair();
        let mut seen = std::collections::HashSet::new();
        self.quick.tiles.retain(|t| seen.insert(*t));
        if let Some(pins) = &mut self.bar.start_pins {
            pins.repair();
        }
        // Written by hand, an app may be in two folders, or two folders may be the same one.
        let (mut ids, mut apps) = (std::collections::HashSet::new(), std::collections::HashSet::new());
        self.bar.app_folders.retain_mut(|f| {
            f.apps.retain(|a| apps.insert(a.clone()));
            !f.apps.is_empty() && ids.insert(f.id)
        });
        // The app in front has its place at the top, and none in the row.
        for z in Bar::ZONES {
            self.bar.row_mut(z).retain(|i| *i != Island::Front);
        }
        self.bar.hidden.retain(|i| *i != Island::Front);
        // Written by hand, a folder may be there twice, or without a path.
        for f in std::mem::take(&mut self.bar.folders) {
            if !f.path.trim().is_empty() {
                self.bar.add_folder(f);
            }
        }
        let mut once = std::collections::HashSet::new();
        self.bar.hidden.retain(|i| i.can_hide() && once.insert(*i));
        once.clear();
        self.bar.up.retain(|i| i.can_rise() && once.insert(*i));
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
        // One of the user's own that opens nothing, as it may be written by hand.
        self.quick.own.retain(|t| !t.name.trim().is_empty() && !t.run.trim().is_empty());
        self.switcher.wait = self.switcher.wait.min(1000);
        self.windows.except.retain(|e| !e.trim().is_empty());
        self.connect.scripts.retain(|s| !s.run.trim().is_empty());
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        for part in [&mut self.look.shadows, &mut self.look.corners] {
            *part = if part.is_finite() { part.clamp(0.0, 100.0).round() } else { 100.0 };
        }
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.home.break_minutes = self.home.break_minutes.clamp(0, 60);
        self.home.remind_minutes = self.home.remind_minutes.clamp(0, 24 * 60);
        self.home.timers = self.home.timers.map(|m| m.clamp(1, 180));
        self.feeds.remember = self.feeds.remember.clamp(10, 1000);
    }
    /// The settings after somebody else changed the file. `None` while it is not whole: an editor may be halfway through, and a slip
    /// must not throw away what is in use.
    pub fn changed(text: &str) -> Option<Config> {
        let t = text.trim_start_matches('\u{feff}');
        (!t.trim().is_empty() && t.parse::<toml::Table>().is_ok()).then(|| Config::parse(t))
    }
    /// Settings from a file that the user picked. `None` if there are none in it, so that a wrong file does not reset everything.
    pub fn given(text: &str) -> Option<Config> {
        let t: toml::Table = text.trim_start_matches('\u{feff}').parse().ok()?;
        let ours = toml::Table::try_from(Config::default()).ok()?;
        t.iter().any(|(k, v)| v.is_table() && ours.contains_key(k)).then(|| Config::parse(text.trim_start_matches('\u{feff}')))
    }
    /// The same with one thing changed, written like `status.date="full"`.
    pub fn with(&self, change: &str) -> Option<Config> {
        let mut t = toml::Table::try_from(self).ok()?;
        let new = change.parse::<toml::Table>().ok()?;
        for (section, keys) in new {
            t.get_mut(&section)?.as_table_mut()?.extend(keys.try_into::<toml::Table>().ok()?);
        }
        Some(Config::parse(&t.to_string()))
    }
    /// The same with these keys as they are at first. They are written like `bar.hide`.
    pub fn reset(&self, keys: &[&str]) -> Config {
        let (Ok(mut t), Ok(first)) = (toml::Table::try_from(self), toml::Table::try_from(Config::default())) else { return self.clone() };
        for (section, key) in keys.iter().filter_map(|k| k.split_once('.')) {
            let Some(part) = t.get_mut(section).and_then(|s| s.as_table_mut()) else { continue };
            match first.get(section).and_then(|s| s.get(key)) {
                Some(v) => part.insert(key.into(), v.clone()),
                None => part.remove(key),
            };
        }
        let mut c = Config::parse(&t.to_string());
        if keys.contains(&"bar.order") {
            // What is pinned stays, and has to be somewhere.
            c.bar.place_tray();
        }
        c
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    /// What the settings file says.
    pub fn text(&self) -> std::io::Result<String> {
        toml::to_string_pretty(self).map_err(std::io::Error::other)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        crate::store::write_atomic(path, self.text()?.as_bytes())
    }
}

/// The quick settings of our own build had every button as a table, with those that were off among them, and the
/// user's own buttons in the same list. Here the list has the names of those that are shown.
fn old_tiles(t: &mut toml::Table) {
    let Some(quick) = t.get_mut("quick").and_then(|q| q.as_table_mut()) else { return };
    let Some(tiles) = quick.get("tiles").and_then(|v| v.as_array()).filter(|a| a.iter().any(|x| x.is_table())).cloned() else { return };
    let text = |x: &toml::Value, k: &str| x.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
    let own = |name: String, run: String, on: bool| toml::Value::Table(toml::Table::from_iter([("name".to_string(), name.into()), ("run".to_string(), run.into()), ("on".to_string(), on.into())]));
    // The wide ones were always there then, and had no button to switch them off.
    let mut shown: Vec<toml::Value> = ["network", "bluetooth", "sound", "power"].map(toml::Value::from).to_vec();
    let mut owns = vec![];
    for x in &tiles {
        let on = x.get("on").and_then(|v| v.as_bool()).unwrap_or(false);
        match text(x, "kind").as_str() {
            _ if !x.is_table() => shown.push(x.clone()),
            "own" | "" => owns.push(own(text(x, "name"), text(x, "run"), on)),
            _ if !on => {}
            "task-manager" => owns.push(own("Task Manager".into(), "taskmgr.exe".into(), true)),
            "picker" => shown.push("colour-picker".into()),
            "access" => shown.push("accessibility".into()),
            "display" => shown.push("project".into()),
            kind => shown.push(kind.into()),
        }
    }
    quick.insert("tiles".into(), toml::Value::Array(shown));
    if !quick.contains_key("own") {
        quick.insert("own".into(), toml::Value::Array(owns));
    }
}

/// The folders of Start of our own build were a list beside the pins: `{ id, name, apps }`. A folder was where the
/// first of its apps is among the pins, and an app that is no longer pinned was not in it.
fn old_start_folders(pins: &mut crate::start::StartPins, folders: &[toml::Value]) {
    use crate::start::{Folder as Group, Pin};
    for f in folders {
        let apps = f.get("apps").and_then(|a| a.as_array()).into_iter().flatten().filter_map(|a| a.as_str());
        let inside: Vec<String> = apps.filter(|a| pins.0.iter().any(|p| matches!(p, Pin::App(x) if x == a))).map(str::to_string).collect();
        let Some(at) = pins.0.iter().position(|p| matches!(p, Pin::App(x) if inside.contains(x))) else { continue };
        pins.0.retain(|p| !matches!(p, Pin::App(x) if inside.contains(x)));
        let id = f.get("id").and_then(|i| i.as_integer()).and_then(|i| u32::try_from(i).ok()).unwrap_or(0);
        let name = f.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
        pins.0.insert(at, Pin::Folder(Group { id, name, apps: inside }));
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
        // Onto one in another row: it goes there, to its place.
        c.bar.put(Island::Github, Some(Zone::Right));
        assert_eq!(c.reorder("island:Cpu", "island:Github").as_deref(), Some("island:Cpu"));
        assert_eq!((&c.bar.order[..], &c.bar.right[..]), (&[Island::Apps, Island::Disk, Island::Pill][..], &[Island::Cpu, Island::Github][..]));
        c.bar.put(Island::Github, None);
        c.bar.move_to(Island::Cpu, Zone::Middle, Some(Island::Disk));
        assert_eq!(c.reorder("status:Clock", "status:Weather").as_deref(), Some("status:Clock"));
        assert_eq!(c.bar.status[0], StatusItem::Clock);
        let first = c.quick.tiles[0];
        assert_eq!(c.reorder("tile:0", "tile:2").as_deref(), Some("tile:2"));
        assert_eq!(c.quick.tiles[2], first);
        // Not onto another list, and not what is not there.
        let was = c.clone();
        assert_eq!(c.reorder("tile:0", "island:Disk"), None);
        assert_eq!(c.reorder("tile:99", "tile:0"), None);
        assert_eq!(c.reorder("island:Nope", "island:Disk"), None);
        assert_eq!(c.reorder("script:0", "script:0"), None);
        assert_eq!(c.reorder("start:a", "start:b"), None, "the pins of Start are dragged with `start::Drag`");
        assert_eq!(c, was);
    }

    #[test]
    fn folders_of_start_from_before_they_were_pins() {
        use crate::start::Pin;
        // Our own build had them in a list beside the pins. A folder was where the first of its apps is.
        let old = Config::parse("[bar]\nstart_pins = [\"b\", \"c\", \"a\", \"d\"]\nstart_folders = [{ id = 4, name = \"Work\", apps = [\"c\", \"a\", \"gone\"] }]");
        let pins = old.bar.start_pins.unwrap();
        assert_eq!(pins.0.len(), 3);
        assert_eq!((&pins.0[0], &pins.0[2]), (&Pin::App("b".into()), &Pin::App("d".into())));
        assert!(matches!(&pins.0[1], Pin::Folder(f) if f.name == "Work" && f.apps == ["c", "a"]));
        // Nothing is laid behind Start unless it was asked for.
        let old: Config = toml::from_str("[search]\nlaunchpad = true").unwrap();
        assert_eq!(old.search.behind, Behind::Off);
    }
    #[test]
    fn what_upstream_has_since_is_read_from_where_we_had_it() {
        let old = Config::parse("[general]\nseconds = true\n[bar]\nbattery_percent = false\nrecent_apps = true\n[home]\npill_music = false\nlyrics = true\n[switcher]\napp_key = true");
        assert!(old.status.seconds && old.status.battery_percent == Percentage::Never && old.bar.recent == 3);
        assert!(!old.pill.music && old.pill.lyrics && old.switcher.same_app);
        // What was said since in the new place counts.
        let new = Config::parse("[general]\nseconds = true\n[status]\nseconds = false\n[bar]\nrecent_apps = true\nrecent = 5");
        assert!(!new.status.seconds && new.bar.recent == 5);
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
    fn the_users_own_buttons_open_something() {
        let mut c = Config::default();
        assert!(!c.quick.add("  ", "notepad.exe") && !c.quick.add("Notes", ""));
        assert!(c.quick.add("Notes", "\"C:\\notes.txt\""));
        assert_eq!(c.quick.own.last().unwrap().run, "C:\\notes.txt");
        c.quick.own.push(OwnTile::default());
        c.repair();
        assert_eq!(c.quick.own.len(), 1);
        // It survives being written and read.
        let t = toml::to_string(&c).unwrap();
        assert_eq!(toml::from_str::<Config>(&t).unwrap().quick, c.quick);
        // What our own build wrote before: every button a table, with those that were off among them.
        let old = Config::parse(
            "[quick]\ntiles = [{ kind = \"quiet\", on = true }, { kind = \"picker\", on = true }, { kind = \"focus\", on = false }, { kind = \"task-manager\", on = true }, { kind = \"own\", on = false, name = \"Notes\", run = \"notepad.exe\" }]",
        );
        assert_eq!(old.quick.tiles, [Tile::Network, Tile::Bluetooth, Tile::Sound, Tile::Power, Tile::Quiet, Tile::ColourPicker]);
        assert_eq!(old.quick.own.iter().map(|t| (t.name.as_str(), t.on)).collect::<Vec<_>>(), [("Task Manager", true), ("Notes", false)]);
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
    fn a_reset_touches_only_what_it_names() {
        let mut c = Config::default();
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.tray_pins = vec!["vpn".into()];
        (c.bar.hide, c.bar.icon_size, c.look.tint) = (Hide::Always, 30.0, 0.9);
        let new = c.reset(&["bar.hide", "look.tint"]);
        assert_eq!(new, Config { look: Look { tint: Look::default().tint, ..c.look.clone() }, bar: Bar { hide: Bar::default().hide, ..c.bar.clone() }, ..c.clone() });
        assert_eq!(c.reset(&["bar.pins", "bar.none", "none.at_all"]).bar.pins, None);
        assert_eq!((c.bar.zone(Island::Tray), c.reset(&["bar.order"]).bar.zone(Island::Tray)), (None, Some(Zone::Middle)));
    }
    #[test]
    fn timers_of_ones_own_stay_sensible() {
        let c = Config::parse("[home]\nbreak_minutes = 999\ntimers = [0, 45]\n");
        assert_eq!((c.home.break_minutes, c.home.timers, c.home.focus_minutes), (60, [1, 45], 25));
    }
    #[test]
    fn tiles_from_another_version_do_not_take_the_others_along() {
        use Tile::*;
        let c = Config::parse("[quick]\ntiles = [\"sound\", \"teleport\", \"night-light\", 7, \"sound\"]");
        assert_eq!(c.quick.tiles, [Sound, NightLight]);
        assert_eq!(Config::parse("[quick]\ntiles = []").quick.tiles, []);
        assert_eq!(Config::parse("[quick]\ntiles = 3").quick, QuickCfg::default());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn a_tile_changes_places_only_with_its_like() {
        use Tile::*;
        let mut q = QuickCfg { tiles: vec![Network, Quiet, Sound, Focus], ..Default::default() };
        q.step(Sound, true);
        assert_eq!(q.tiles, [Sound, Quiet, Network, Focus]);
        q.step(Quiet, false);
        assert_eq!(q.tiles, [Sound, Focus, Network, Quiet]);
        // The first and the last have nobody there, and one that is not shown has no place.
        for (t, back) in [(Sound, true), (Network, false), (Quiet, false), (Cast, true)] {
            q.step(t, back);
            assert_eq!(q.tiles, [Sound, Focus, Network, Quiet]);
        }
        q.toggle(Focus);
        q.toggle(Cast);
        assert_eq!(q.tiles, [Sound, Network, Quiet, Cast]);
    }
    #[test]
    fn a_drive_that_is_gone_can_come_back() {
        let shown = |bar: &str, all: &'static str| {
            let bar = Config::parse(&format!("[bar]\ndrive = '{bar}'")).bar;
            bar.drives(&all.chars().collect::<Vec<_>>(), |d| *d).iter().collect::<String>()
        };
        assert_eq!([shown("", "ACD"), shown("D", "ACD"), shown("all", "ACD")], ["A", "D", "ACD"]);
        assert_eq!([shown("X", "ACD"), shown("Data", "CD"), shown("D", ""), shown("", "")], ["A", "C", "", ""]);
    }
    #[test]
    fn a_program_stands_in_for_one_of_windows() {
        let all = [Tool::TaskManager, Tool::Files, Tool::Settings];
        assert!(all.iter().all(|t| Config::default().tools.chosen(*t).is_none()));
        let mut c = Config::parse("[tools]\ntask_manager = ' \"C:\\Tools\\Tasks.exe\" '\nfile_manager = '\"\"'\nsettings = 5");
        assert_eq!(all.map(|t| c.tools.chosen(t)), [Some(r"C:\Tools\Tasks.exe"), None, None]);
        *c.tools.slot(Tool::Settings) = r"D:\Set.exe".into();
        assert_eq!(c.tools.chosen(Tool::Settings), Some(r"D:\Set.exe"));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn knows_what_a_program_can_stand_in_for() {
        let of = |t, folder| Tool::of(t, folder).unzip();
        assert_eq!(of("ms-settings:display", false), (Some(Tool::Settings), Some("ms-settings:display".into())));
        assert_eq!(of(r"C:\Windows\System32\Taskmgr.exe", false), (Some(Tool::TaskManager), Some(String::new())));
        assert_eq!(of(r"C:\Windows\explorer.exe", false), (Some(Tool::Files), Some(String::new())));
        assert_eq!(of(r"C:\My things", true).1.as_deref(), Some(r#""C:\My things""#));
        assert_eq!(of(r"D:\", true).1.as_deref(), Some(r#""D:\\""#));
        for other in ["https://example.org/explorer.exe?", "ms-settings-connectabledevices:devicediscovery", r"C:\a.txt", "ms-gamebar:"] {
            assert_eq!(Tool::of(other, false), None, "{other}");
        }
    }
    #[test]
    fn one_thing_is_changed_and_the_rest_stays() {
        let c = Config::default().with("status.date = \"full\"").unwrap();
        assert_eq!(c.status, Status { date: DateShows::Full, ..Default::default() });
        assert_eq!((c.bar, c.general), Default::default());
        assert!(Config::default().with("nothing.date = 1").is_none() && Config::default().with("full").is_none());
    }
    #[test]
    fn symbols_stay_until_they_are_hidden() {
        let mut c = Config::parse("[status]\nseconds = true");
        assert!(Symbol::ALL.iter().all(|s| c.status.shows(*s)));
        c.status.show(Symbol::Sound, false);
        c.status.show(Symbol::Clock, false);
        c.status.show(Symbol::Clock, true);
        let c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.status.hidden, c.status.seconds), (vec![Symbol::Sound], true));
        assert_eq!(Config::parse("[status]\nhidden = [\"toaster\"]\nseconds = true").status, Status { seconds: true, ..Default::default() });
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
    fn a_file_that_is_not_whole_changes_nothing() {
        for t in ["", " \n", "[bar", "[bar]\nhide = "] {
            assert_eq!(Config::changed(t), None, "{t:?}");
        }
        assert_eq!(Config::changed("\u{feff}[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
        let c = Config::default();
        assert_eq!(Config::changed(&toml::to_string_pretty(&c).unwrap()), Some(c));
    }

    #[test]
    fn a_week_begins_as_before() {
        let week = |t: &str| Config::parse(t).general.week;
        assert_eq!([week(""), week("[general]\nweek_starts_monday = true"), week("[general]\nweek_starts_monday = false")], [Week::Auto, Week::Monday, Week::Sunday]);
        assert_eq!(week("[general]\nweek_starts_monday = true\nweek = \"saturday\""), Week::Saturday, "what was chosen since counts");
    }
    #[test]
    fn not_every_calendar_can_be_the_main_one() {
        let of = |main: &str| Config::parse(&format!("[general]\ncalendar = \"{main}\"\nsecond_calendar = \"chinese\"")).general;
        let read = ["persian", "chinese", "off", "maya"].map(|c| (of(c).calendar, of(c).second_calendar));
        assert_eq!(read, [Calendar::Persian, Calendar::Gregorian, Calendar::Gregorian, Calendar::Gregorian].map(|c| (c, Calendar::Chinese)));
    }
    #[test]
    fn a_file_of_another_program_holds_no_settings() {
        for t in ["", "[package]\nname = \"smooth\"", "bar = 3", "[bar"] {
            assert_eq!(Config::given(t), None, "{t:?}");
        }
        assert_eq!(Config::given("[bar]\nhide = \"always\"").unwrap().bar.hide, Hide::Always);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.always_show.push("chat".into());
        c.bar.profiles.insert("a".into(), Profile { name: "Work".into(), command: "\"C:\\b.exe\" --profile=2".into(), ..Default::default() });
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.pins = Some(vec![]);
        assert!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bar.profiles.is_empty(), "nobody needs it any more");
    }

    #[test]
    fn the_pill_greets_unless_told_otherwise() {
        assert_eq!(Config::parse("[pill]\nat_rest = \"fireworks\"").pill.at_rest, AtRest::Greeting);
        let mut c = Config::default();
        (c.pill.at_rest, c.pill.words) = (AtRest::Words, "Back at two".into());
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn tray_icons_stay_where_they_are_dropped() {
        let mut b = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]").bar;
        let before = |k: &str| TrayDrop::Pin(Some(k.into()));
        b.drop_tray("a", &TrayDrop::Pin(None));
        assert!(b.tray_pins == ["a"] && b.zone(Island::Tray).is_some());
        b.drop_tray("b", &before("a"));
        b.drop_tray("c", &before("a"));
        b.drop_tray("a", &before("b"));
        assert_eq!(b.tray_pins, ["a", "b", "c"], "a pin moves");
        for nothing in [TrayDrop::Keep, before("c"), TrayDrop::Among("a".into())] {
            b.drop_tray("c", &nothing);
        }
        b.drop_tray("x", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["a", "b", "c"]);
        b.drop_tray("a", &TrayDrop::Out);
        assert_eq!(b.tray_pins, ["b", "c"]);
    }
    #[test]
    fn a_tray_icon_is_pinned_or_hidden() {
        let mut b = Config::default().bar;
        b.toggle_tray_pin("a");
        b.toggle_tray_pin("b");
        b.toggle_tray_hidden("a");
        assert!(b.tray_pins == ["b"] && b.tray_hidden == ["a"]);
        b.toggle_tray_pin("a");
        assert!(b.tray_pins == ["b", "a"] && b.tray_hidden.is_empty(), "whoever pins it wants to see it");
    }
    #[test]
    fn a_tray_icon_is_known_again_after_a_restart() {
        assert_eq!(tray_key("app:chat", 1), "app:chat:1");
        assert_eq!(tray_key("app:chat", 0xFFFF), "app:chat:65535");
        assert_eq!(tray_key("app:synth", 0x000A_04D2), tray_key("app:synth", 0x0021_0B3C), "the handle of a window");
        // What earlier versions have written down, with a number for every start.
        let c = Config::parse(
            r#"[bar]
            tray_pins = ["app:synth:656594", "app:chat:1", "guid:00000000000000000000000000656594", "app:synth:2165564"]
            tray_order = ["app:chat:2", "class:Some:Window:7340038"]
            tray_hidden = ["app:synth:99999", "app:chat:2", "app:old:88888"]"#,
        );
        assert_eq!(c.bar.tray_pins, ["app:synth:any", "app:chat:1", "guid:00000000000000000000000000656594"]);
        assert_eq!(c.bar.tray_order, ["app:chat:2", "class:Some:Window:any"]);
        assert_eq!(c.bar.tray_hidden, ["app:chat:2", "app:old:any"], "what is pinned is not hidden");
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
        let c = Corners { top_right: HotCorner::Windows, bottom_left: HotCorner::Desktop, ..Default::default() };
        let at = |x, y| c.at(x, y, 1920, 1080, 2);
        assert_eq!([at(1919, 0), at(1918, 1), at(0, 1079), at(1, 1078)], [Some((1, HotCorner::Windows)); 2].into_iter().chain([Some((2, HotCorner::Desktop)); 2]).collect::<Vec<_>>()[..]);
        // Nothing was chosen for the others, and the edges between them are no corners.
        assert_eq!([at(0, 0), at(1919, 1079), at(1917, 0), at(1919, 2), at(960, 0), at(0, 540)], [None; 6]);
        // Another screen begins there.
        assert_eq!([at(1920, 0), at(-1, 1079)], [None; 2]);
        let mut d = c;
        d.set(3, HotCorner::Lock);
        d.set(1, HotCorner::Nothing);
        assert_eq!(d.all(), [HotCorner::Nothing, HotCorner::Nothing, HotCorner::Desktop, HotCorner::Lock]);
        // Nothing is hot until somebody says so, and it is written as words.
        assert_eq!(Config::default().general.corners.all(), [HotCorner::Nothing; 4]);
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
    fn an_island_is_in_one_row_only() {
        use Island::*;
        let mut c = Config::parse("[bar]\nleft = ['disk', 'disk', 'tray']\nright = ['tray', 'status']\norder = ['disk', 'pill', 'status', 'apps', 'cpu']").bar;
        assert_eq!((&c.left[..], &c.order[..], &c.right[..]), (&[Disk, Tray][..], &[Pill, Apps, Cpu][..], &[Status][..]));
        assert_eq!(c.islands().collect::<Vec<_>>(), [Disk, Tray, Pill, Apps, Cpu, Status]);
        c.put(Github, Some(Zone::Right));
        c.put(ShowDesktop, Some(Zone::Right));
        c.put(Memory, Some(Zone::Right));
        assert_eq!(c.right, [Memory, Github, Status, ShowDesktop], "the corner keeps what is in it");
        c.put(Disk, Some(Zone::Middle));
        c.put(Disk, Some(Zone::Middle));
        c.put(Cpu, None);
        assert_eq!((&c.left[..], &c.order[..], c.zone(Cpu)), (&[Tray][..], &[Pill, Apps, Disk][..], None));
        c.move_to(Pill, Zone::Left, None);
        c.move_to(Apps, Zone::Left, Some(Tray));
        assert_eq!((&c.left[..], &c.order[..]), (&[Pill, Tray, Apps][..], &[Disk][..]));
        // What the bar cannot do without comes back into the middle.
        c.left.clear();
        c.repair();
        assert_eq!(c.order, [Pill, Disk, Apps]);
        let all = Config { bar: c, ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&all).unwrap()), all);
    }
    #[test]
    fn the_button_for_the_desktop_keeps_its_corner() {
        use Island::*;
        let old = Config::parse("[bar]\norder = ['status', 'pill', 'apps', 'show-desktop']").bar;
        assert_eq!((&old.order[..], &old.right[..]), (&[Status, Pill, Apps][..], &[ShowDesktop][..]));
        // Elsewhere it was one of the row, and so it is wherever somebody has put it since.
        let old = Config::parse("[bar]\norder = ['show-desktop', 'status', 'pill', 'apps']").bar;
        assert_eq!((old.order[0], old.right.len()), (ShowDesktop, 0));
        assert_eq!(Config::parse("[bar]\nright = []\norder = ['status', 'pill', 'apps', 'show-desktop']").bar.order[3], ShowDesktop);
    }
    #[test]
    fn a_ready_made_layout_moves_what_is_there() {
        use Island::*;
        let mut b = Bar::default();
        assert_eq!(b.layout(), Some(Layout::Middle));
        b.put(Github, Some(Zone::Middle));
        b.toggle_tray_pin("app:chat:1");
        b.arrange(Layout::Windows);
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[Apps][..], &[Pill][..], &[Disk, Memory, Cpu, Ai, Github, Tray, Status, ShowDesktop][..]));
        // Choosing it again leaves alone what was moved since.
        b.right.swap(0, 1);
        b.arrange(Layout::Windows);
        assert_eq!((b.layout(), b.right[0]), (Some(Layout::Windows), Memory));
        b.arrange(Layout::Middle);
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[][..], &[Memory, Disk, Cpu, Github, Tray, Status, Pill, Apps, Ai][..], &[ShowDesktop][..]));
        b.put(Status, Some(Zone::Right));
        assert_eq!(b.layout(), None);
        b.reset_layout();
        assert_eq!((&b.left[..], &b.order[..], &b.right[..]), (&[][..], &[Disk, Memory, Cpu, Tray, Status, Pill, Apps, Ai][..], &[][..]));
    }
    #[test]
    fn a_bar_on_some_screens() {
        let all = ["main", "left", "strip"];
        let mut b = Config::parse("[bar]\nmagnify = false").bar;
        assert_eq!(b.bars(&all), [0, 1, 2], "as before there was a choice");
        b.toggle_screen("strip", &all);
        assert_eq!((b.bars(&all), b.bars(&["main", "strip", "new"])), (vec![0, 1], vec![0, 2]));
        b.toggle_screen("main", &all);
        b.toggle_screen("left", &all);
        assert_eq!(b.bars(&all), [1], "the last one stays");
        // The only one with a bar is unplugged, so the main one stands in, until another is chosen beside it.
        assert_eq!(b.bars(&["main", "strip"]), [0]);
        b.toggle_screen("strip", &["main", "strip"]);
        assert_eq!((b.bars(&["main", "strip"]), b.screens.len()), (vec![0, 1], 0));
        b.all_screens = false;
        assert_eq!(b.bars(&all), [0]);
        assert!(b.bars(&[]).is_empty());
    }
    #[test]
    fn a_screen_differs_only_where_it_was_told_to() {
        let mut c = Config::parse("[bar]\nhide = 'covered'");
        c.bar.on_screen("tv", |s| s.hide = Some(Hide::Always));
        c.bar.on_screen("desk", |s| s.without = vec![Island::Disk, Island::Pill]);
        c.repair();
        let mut c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        c.bar.hide = Hide::Never;
        assert_eq!((c.bar.hide_on("tv"), c.bar.hide_on("desk"), c.bar.hide_on("new")), (Hide::Always, Hide::Never, Hide::Never));
        assert_eq!((c.bar.is_on(Island::Disk, "desk"), c.bar.is_on(Island::Pill, "desk"), c.bar.is_on(Island::Disk, "tv")), (false, true, true));
        c.bar.on_screen("tv", |s| s.hide = None);
        assert!(!c.bar.screens.contains_key("tv"));
        c.bar.reset_layout();
        c.repair();
        assert!(c.bar.screens.is_empty());
        // One value of a newer version does not lose the others.
        assert!(Config::parse("[bar]\nedge = 'top'\n[bar.screens.tv]\nhide = 'later'").bar.edge == Edge::Top);
    }
    #[test]
    fn a_size_with_a_name_is_understood() {
        for (raw, is) in
            [("'small'", 88.0), ("'normal'", 100.0), ("'large'", 114.0), ("'larger'", 130.0), ("'huge'", 100.0), ("85", 85.0), ("92.4", 92.0), ("7", 70.0), ("900", 150.0), ("true", 100.0)]
        {
            assert_eq!(Config::parse(&format!("[general]\nsize = {raw}")).general.size, is, "size = {raw}");
        }
        assert_eq!([0.0, 0.374, 0.38, 1.0].map(General::size_at), [70.0, 100.0, 100.0, 150.0]);
    }
    #[test]
    fn the_distance_stays_sane() {
        for (raw, is) in [("20", 20.0), ("-4.0", 0.0), ("90.0", 24.0), ("7.6", 8.0), ("nan", 8.0), ("'lots'", 8.0)] {
            assert_eq!(Config::parse(&format!("[bar]\ndistance = {raw}")).bar.distance, is, "distance = {raw}");
        }
    }
    #[test]
    fn the_tray_starts_next_to_the_clock() {
        use Island::*;
        let mut b = Config::parse("[bar]\nright = ['cpu', 'status', 'show-desktop']").bar;
        b.toggle_tray_pin("app:chat:1");
        assert_eq!(b.right, [Cpu, Tray, Status, ShowDesktop]);
        b.put(Tray, Some(Zone::Left));
        b.toggle_tray_pin("app:mail:1");
        assert_eq!(b.zone(Tray), Some(Zone::Left), "moved away later, it stays there");
    }
    #[test]
    fn the_language_of_the_keyboard_is_named_when_there_is_a_choice() {
        let status = |s: &str| Config::parse(s).status;
        let (pl, en, zh) = (0x0415_0415, 0x0409_0409, 0x0804_0804);
        let auto = status("");
        assert_eq!([auto.names_keyboard(&[pl]), auto.names_keyboard(&[pl, en]), auto.names_keyboard(&[zh])], [false, true, true]);
        assert!(status("[status]\nkeyboard = \"always\"").names_keyboard(&[pl]));
        let never = status("[status]\nkeyboard = \"never\"\nkeyboard_pill = 7");
        assert!(!never.names_keyboard(&[pl, en]) && never.keyboard_pill);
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
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", 100.0));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn one_unknown_entry_does_not_cost_the_list() {
        // An island of a newer version, after going back to this one.
        let c = Config::parse("[bar]\norder = [\"tray\", \"status\", \"from-tomorrow\", \"apps\", \"pill\"]\npins = [\"a\", 7, \"b\"]\n");
        assert_eq!(c.bar.order, [Island::Tray, Island::Status, Island::Apps, Island::Pill]);
        assert_eq!(c.bar.pins, Some(vec!["a".into(), "b".into()]));
        let c = Config::parse("[ai.accounts]\nclaude = \"hidden\"\ncodex = \"somewhere\"\n");
        assert_eq!(c.ai.accounts, BTreeMap::from([("claude".into(), Showing::Hidden)]));
        // Nothing in it makes sense, or it is only whole with all its parts.
        assert_eq!(Config::parse("[bar]\norder = [\"x\", 1]\n").bar.order, Bar::default().order);
        assert_eq!(Config::parse("[weather.town]\nname = \"Rome\"\nregion = \"\"\nlat = \"x\"\nlon = 1.0\n").weather.town, None);
    }
    #[test]
    fn no_program_is_asked_unless_somebody_wants_it() {
        let ai = |s: &str| Config::parse(s).ai;
        assert!(!ai("[ai]\ncodex = false\n").ask_claude && !ai("").ask_codex && !ai("").orca && ai("[ai]\nask_codex = true\n").ask_codex);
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
    fn the_web_is_searched_with_what_was_chosen() {
        assert_eq!(SearchCfg::default().web("a b"), ("Google", "https://www.google.com/search?q=a%20b".into()));
        let own = |address: &str| SearchCfg { engine: Engine::Own, own: address.into(), ..Default::default() };
        assert_eq!(own("https://www.find.example/s?q=%s&l=en").web("50%s"), ("find.example", "https://www.find.example/s?q=50%25s&l=en".into()));
        for wrong in ["", "find.example/?q=%s", "https://find.example/", "https://%s/", "javascript:alert('%s')", "file:///c:/%s", "https://find.example/? %s", "https://me@find.example/?%s"] {
            assert_eq!(own(wrong).web("x").0, "Google", "{wrong}");
        }
        assert!(Engine::KNOWN.iter().all(|k| site(k.2).is_some()));
        assert_eq!(Engine::KNOWN.len() + 1, Engine::ALL.len());
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        for (key, part) in [("shadows", (|l| l.shadows) as fn(&Look) -> f32), ("corners", |l| l.corners)] {
            let of = |v: &str| part(&Config::parse(&format!("[look]\n{key} = {v}")).look);
            assert_eq!(["0", "35.4", "-3", "1000.0", "nan", "\"dark\""].map(of), [0.0, 35.0, 0.0, 100.0, 100.0, 100.0]);
        }
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
