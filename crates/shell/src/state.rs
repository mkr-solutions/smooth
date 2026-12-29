//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, Edge, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::folder::Listing;
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    /// The command palette: a search in the middle of the screen.
    Palette,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// The apps in a folder.
    Folder(u32),
    /// The files in a folder that is on the bar.
    Stack(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    Folder(u32),
    /// The folders an app can go to.
    Into(String),
    StartApp(String),
    /// A folder of pinned apps in Start.
    StartFolder(u32),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    /// A folder of files that is on the bar.
    Stack(String),
    /// The Recycle Bin on the bar.
    Bin,
    Bar,
    /// The same, with a way to hide the island that was clicked.
    Island(Island),
    Power,
    /// The languages to choose from.
    Language,
    /// What a corner of the screen does: top left, top right, bottom left, bottom right.
    Corner(usize),
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

/// A page of Home under a docked pill, which shows one thing at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leaf {
    /// What is playing, or a greeting.
    #[default]
    Now,
    Day,
    Timer,
    Keep(Tab),
}

/// How long the rings of the earphones take to fill up, in milliseconds.
pub const PODS_FILL: u64 = 900;
/// How long the settings know where they were left, in milliseconds. After that they begin at the beginning again.
pub const SETTINGS_KEPT: u64 = 10 * 60 * 1000;
/// The page the settings open on. Asked for with no page in mind, which is their first one, they open where they were
/// left a little while ago. A page that was asked for is that page.
pub fn settings_page(asked: Page, kept: Option<Page>) -> Page {
    match asked {
        Page::General => kept.unwrap_or(asked),
        _ => asked,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    About,
    /// The bar at the top, piece by piece.
    Top,
    /// What is where, and in which order.
    Arrange,
    /// The buttons of the quick settings.
    Quick,
    /// Alt+Tab, and what is done to the windows of other programs.
    Windows,
    /// What other programs may show, and the user's own scripts.
    Connect,
}
impl Page {
    pub const ALL: [Page; 16] = [
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Top,
        Page::Arrange,
        Page::Quick,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Windows,
        Page::Connect,
        Page::Ai,
        Page::Feeds,
        Page::Privacy,
        Page::About,
    ];
    /// Only for those who asked for everything there is to set.
    pub fn advanced(self) -> bool {
        matches!(self, Page::Top | Page::Arrange | Page::Quick | Page::Windows | Page::Connect)
    }
    pub fn shown(advanced: bool) -> impl Iterator<Item = Page> {
        Page::ALL.into_iter().filter(move |p| advanced || !p.advanced())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    Font,
    /// What a folder is called.
    Folder(u32),
    /// And one in Start.
    StartFolder(u32),
    /// A quick button of the user's own: what it is called and what it opens.
    TileName,
    TileRun,
    /// A script of the user's own: what it is called and its command line.
    ScriptName,
    ScriptRun,
    /// A program whose windows are left alone.
    Except,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    IconSize,
    /// How soon a corner of the screen answers.
    Corners,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    Hibernate,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// Which programs of Claude tell its limits. Claude Code has to be connected; the app is read as well then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claude {
    Off,
    App,
    Code,
}

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    /// Close the settings for good: they do not wait on the bar.
    Leave,
    App(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    /// Into a folder, or a new one.
    PutIn(String, Option<u32>),
    TakeOut(String),
    RenameFolder(u32),
    Ungroup(u32),
    /// Open a folder of pinned apps in Start, or go back to all of them.
    StartFolder(Option<u32>),
    StartTakeOut(String),
    StartUngroup(u32),
    StartRename(u32),
    ChooseIcon(String),
    /// Choose one for the bar.
    AddFolder,
    AddDownloads,
    EmptyBin,
    ResetIcon(String),
    CloseApp(String),
    /// Minimise the windows of an app, or those of all the others.
    Away(String),
    Others(String),
    /// An app that was only still there because it was used a while ago leaves the bar.
    Forget(String),
    /// Open files in an app the user chose for them.
    OpenIn(String, Vec<String>),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    Leaf(Leaf),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    /// One of the user's scripts was clicked: open what it names, or run it again.
    Script(usize),
    /// Open a program, a file or an address of the user's own choosing.
    Run(String),
    /// Go into a page of the command palette, or back out of it.
    Sub(Sub),
    Back,
    /// The page of everything that can be done with a result.
    More(usize),
    /// Open a profile of Windows Terminal: what to start it with, and whether as administrator.
    Profile(String, bool),
    /// Every window side by side, or those of one app.
    Overview(Option<String>),
    /// Show a file large, without opening it. No file: enough seen.
    Peek(String),
    /// Give something a short name to find it by, or with nothing to give it to, take that name away.
    SetName(String, String),
    /// Make a quick button, or a script, of what is written in the fields for it.
    AddTile,
    AddScript,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    /// The next keyboard.
    Keyboard,
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    Claude(Claude),
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

/// Something that can be dragged into other programs.
#[derive(Clone, Debug, PartialEq)]
pub enum Take {
    /// From the list of copied things.
    Stash(u64),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

/// A page of the command palette, below the one that finds everything.
#[derive(Clone)]
pub enum Sub {
    Terminal,
    Windows,
    Clips,
    Settings,
    Power,
    /// What else can be done with a result.
    More(Box<Hit>),
    /// A short name for it is typed here.
    Name(Box<Hit>),
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
/// Something small that has just happened, told by the pill in a word or two.
#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    pub glyph: char,
    pub text: String,
    /// Said more quietly, after it.
    pub more: String,
    pub warn: bool,
    pub until: Instant,
    /// It is about the earphones: how full they are is drawn, not written.
    pub pods: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Hint,
    Toast,
    Shot,
    Code,
    Timer,
    /// What another program says it is doing.
    Activity,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    /// Apps whose icon comes from the set the user has chosen: the app, and the file of its drawing.
    pub pack: HashMap<String, String>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    /// How full the AirPods that are connected say they are.
    pub pods: Option<smooth_core::pods::Pods>,
    /// Since when they are heard: what shows them fills up from then.
    pub pods_at: Option<Instant>,
    pub battery: Option<os::power::Battery>,
    /// How many things are in the Recycle Bin, once that is known.
    pub bin: Option<u64>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    /// The row of a list in the settings that is being dragged.
    pub held_row: Option<String>,
    /// The folder of pinned apps that is open in Start.
    pub start_folder: Option<u32>,
    /// The page of the settings that was open a little while ago, while they are put away: they open there again, and
    /// have a place on the bar among the windows that wait there.
    pub settings_kept: Option<Page>,
    /// What other programs say they are doing, the newest first.
    pub activities: Vec<smooth_core::activity::Activity>,
    /// The last line of each of the user's scripts, in their order.
    pub scripts: Vec<String>,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub hint: Option<Hint>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    /// The files an app opened last, for its menu: the app, then name and path of each.
    pub files_of: Option<(String, Vec<(String, String)>)>,
    /// Apps that were closed a while ago and stay on the bar for now, the newest first.
    pub lingering: Vec<String>,
    /// The folder that was looked into last.
    pub folder: Listing,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    /// The page of Home under a docked pill that was chosen.
    pub leaf: Leaf,
    /// Something is being dragged onto the pill from another program.
    pub bringing: bool,
    pub day: Date,
    pub month: bool,
    /// The button that a dragged app would go into if it was let go now.
    pub onto: Option<String>,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// The pages of the command palette that were gone into; the last one is shown.
    pub pages: Vec<Sub>,
    /// The first row of its list that is in view.
    pub first: usize,
    pub profiles: Vec<smooth_core::palette::Profile>,
    /// What was opened from the search, and how often.
    pub habits: smooth_core::habits::Habits,
    /// What money is worth today, where the user wants it converted.
    pub rates: smooth_core::convert::Rates,
    /// The windows to switch between are there to look at: they stay until one is chosen, with no key held.
    pub overview: bool,
    /// The file that is shown large in the search.
    pub peek: Option<String>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    pub autostart: bool,
    /// The keyboard of the window in front, as the bar says it and in full. None where there is only one.
    pub keyboard: Option<(String, String)>,
    /// The words of a song and what the song is called. Without lines while they are on their way or nobody has them.
    pub lyrics: Option<(String, smooth_core::lyrics::Lines)>,
    /// This computer can hibernate, so it is offered next to sleep.
    pub hibernate: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: State::palette(&cfg, true, accent),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            pack: HashMap::new(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            pods: None,
            pods_at: None,
            battery: None,
            bin: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            held_row: None,
            start_folder: None,
            settings_kept: None,
            files_of: None,
            lingering: vec![],
            activities: vec![],
            scripts: vec![],
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            hint: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            folder: Default::default(),
            timer: None,
            tab: Tab::Stash,
            leaf: Leaf::Now,
            bringing: false,
            day: Date::of(now),
            month: false,
            onto: None,
            drafts: Default::default(),
            field: None,
            results: vec![],
            pages: vec![],
            first: 0,
            profiles: vec![],
            habits: Default::default(),
            rates: Default::default(),
            overview: false,
            peek: None,
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            claude_ready: false,
            autostart: false,
            keyboard: None,
            lyrics: None,
            hibernate: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    /// The colours of everything, for a theme and an accent.
    pub fn palette(cfg: &Config, dark: bool, accent: Color) -> Palette {
        let p = Palette::new(dark, accent, cfg.look.tint);
        if cfg.look.liquid {
            p.liquid()
        } else {
            p
        }
    }
    /// Whether this is black and not glass: a docked pill that is to be so, and what it opens. The bar at the top
    /// around it is glass like the bar at the bottom, or black too: that is chosen on its own.
    pub fn black(&self, w: &What) -> bool {
        let owner = match w {
            What::Island(i) => Some(*i),
            What::Start => None,
            w => crate::overlay::panel_owner(w),
        };
        match owner {
            Some(Island::Pill) => self.cfg.bar.island_black && self.docked(),
            Some(i) => self.cfg.bar.top_black && self.ledge() && self.aloft(i),
            None => false,
        }
    }
    /// Whether the docked pill is the clock of the screen. With a bar up there the clock can be at its end instead,
    /// and the pill is only an island.
    pub fn pill_clock(&self) -> bool {
        !(self.ledge() && self.cfg.bar.top_clock)
    }
    /// The apps with a window on this screen that is not minimised, but for the one in front: for the bar at the top.
    pub fn open_on(&self, monitor: isize) -> Vec<Task> {
        let front = self.owner.get(&self.active);
        let shown = |h: &isize| self.wins.iter().any(|w| w.hwnd == *h && !w.minimized);
        self.tasks_on(monitor).into_iter().filter(|t| Some(&t.id) != front && t.windows.iter().any(shown)).take(8).collect()
    }
    pub fn pal_if(&self, black: bool) -> Palette {
        if black {
            Palette::ink(self.pal.accent)
        } else {
            self.pal
        }
    }
    pub fn pal_of(&self, w: &What) -> Palette {
        self.pal_if(self.black(w))
    }
    /// Whether Home lists the whole stash. Without it there is a tray, for what was dropped on the pill.
    pub fn stash_shown(&self) -> bool {
        self.cfg.home.stash
    }
    /// Whether Home has a list of kept things at all: the stash, or a tray with something in it or on its way.
    pub fn keeps(&self) -> bool {
        self.stash_shown() || self.bringing || self.stash.shown(false).next().is_some()
    }
    /// The pages of Home under a docked pill, in their order. The first is always there.
    pub fn leaves(&self) -> Vec<Leaf> {
        let h = &self.cfg.home;
        let all =
            [(true, Leaf::Now), (h.calendar, Leaf::Day), (h.timer, Leaf::Timer), (self.keeps(), Leaf::Keep(Tab::Stash)), (h.todo, Leaf::Keep(Tab::Todo)), (h.notifications, Leaf::Keep(Tab::Notes))];
        all.into_iter().filter(|l| l.0).map(|l| l.1).collect()
    }
    /// The one on show: the chosen one may have been switched off.
    pub fn leaf(&self) -> Leaf {
        Some(self.leaf).filter(|l| self.leaves().contains(l)).unwrap_or_default()
    }
    /// The page `by` pages further on. The row of them has two ends.
    pub fn turned(&self, by: i32) -> Leaf {
        let all = self.leaves();
        let at = all.iter().position(|l| *l == self.leaf()).unwrap_or(0) as i32;
        all[(at + by).clamp(0, all.len() as i32 - 1) as usize]
    }
    /// Have Home show this list, wherever the pill is.
    pub fn show_tab(&mut self, t: Tab) {
        (self.tab, self.leaf) = (t, Leaf::Keep(t));
    }
    pub fn on_tab(&self, t: Tab) -> bool {
        if self.docked() {
            self.leaf() == Leaf::Keep(t)
        } else {
            self.tab == t
        }
    }
    /// Whether the pill is at the top edge of the screen, away from the bar.
    pub fn docked(&self) -> bool {
        self.cfg.bar.docked()
    }
    /// Whether an island is at the top edge, away from the bar.
    pub fn aloft(&self, i: Island) -> bool {
        self.cfg.bar.aloft(i)
    }
    /// Whether the bar at the top is there: one strip from side to side.
    pub fn ledge(&self) -> bool {
        self.cfg.bar.top_bar && self.docked()
    }
    /// Whether an island of this height is within that strip. It casts no shadow then: the strip is the edge of the
    /// screen, and so is the pill in its middle.
    pub fn in_ledge(&self, i: Island, h: f32) -> bool {
        self.ledge() && self.aloft(i) && h <= crate::layout::TOP + 0.5
    }
    /// Whether it lies on that strip, without glass of its own. The pill is an island still, unless it floats.
    pub fn on_ledge(&self, i: Island, h: f32) -> bool {
        self.in_ledge(i, h) && (i != Island::Pill || self.afloat())
    }
    /// Whether the pill up there is black in a black bar. A notch of the colour of what it is cut into is not seen, so
    /// it is an island in the bar instead: round at both ends and a little lighter, and only there while it has
    /// something to show.
    pub fn afloat(&self) -> bool {
        self.ledge() && self.cfg.bar.top_black && self.cfg.bar.island_black
    }
    /// The app whose window is in front, and its name. Nothing while that is the desktop.
    pub fn front(&self) -> Option<(&str, String)> {
        let id = self.owner.get(&self.active)?;
        Some((id, self.app_name(id)))
    }
    /// The edge an island is at, and grows away from.
    pub fn edge_of(&self, i: Island) -> Edge {
        if self.aloft(i) {
            Edge::Top
        } else {
            self.cfg.bar.edge
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        // The one the user chose goes before all others, wherever the app is shown. Then the set of icons, where it
        // has one for this app.
        let key = self.cfg.bar.icons.get(key).or_else(|| self.pack.get(key)).map_or(key, |p| p.as_str());
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows that are minimised, for the pictures on the bar of this screen. No more than there is room for.
    pub fn minimised_on(&self, monitor: isize) -> Vec<&os::wins::Win> {
        if !self.cfg.bar.minimised {
            return vec![];
        }
        let here = !self.own_only(monitor);
        let on_bar = |h: isize| self.tasks.iter().any(|t| t.windows.contains(&h));
        self.wins.iter().filter(|w| w.minimized && (here || w.monitor == monitor) && on_bar(w.hwnd)).take(6).collect()
    }
    /// The same, with folders in place of the apps that are in them.
    pub fn buttons_on(&self, monitor: isize) -> Vec<Task> {
        smooth_core::tasks::fold(self.tasks_on(monitor), &self.cfg.bar.app_folders)
    }
    pub fn apps_in(&self, folder: u32, monitor: isize) -> Vec<Task> {
        let Some(f) = self.cfg.bar.app_folder(folder) else { return vec![] };
        self.tasks_on(monitor).into_iter().filter(|t| f.apps.contains(&t.id)).collect()
    }
    /// How far the rings of the earphones have filled up: all the way a moment after they came.
    pub fn pods_filled(&self) -> f32 {
        self.pods_at.map_or(1.0, |at| smooth_core::pods::filled(at.elapsed().as_millis() as u64, PODS_FILL))
    }
    /// The earphones that speak for themselves, if some are connected and that is wanted: their name.
    pub fn pods_named(&self) -> Option<&str> {
        self.net.devices.iter().find(|d| d.connected && smooth_core::pods::named(&d.name)).filter(|_| self.cfg.feeds.pods).map(|d| d.name.as_str())
    }
    /// What a folder is called, or else what is in it.
    pub fn folder_name(&self, id: u32) -> String {
        self.name_of(self.cfg.bar.app_folder(id))
    }
    /// The same for a folder of pinned apps in Start.
    pub fn start_folder_name(&self, id: u32) -> String {
        self.name_of(self.cfg.bar.start_folder(id))
    }
    fn name_of(&self, f: Option<&smooth_core::config::AppFolder>) -> String {
        match f {
            Some(f) if !f.name.is_empty() => f.name.clone(),
            Some(f) => {
                let names: Vec<_> = f.apps.iter().take(3).map(|a| self.app_name(a)).collect();
                names.join(", ") + if f.apps.len() > 3 { "…" } else { "" }
            }
            None => smooth_core::i18n::tr("Folder").into(),
        }
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    /// What is playing, unless music is switched off. The track itself is kept, so that switching it on shows it at once.
    /// The line of the song that is being sung, if its words are here.
    pub fn sung(&self) -> Option<&str> {
        let t = self.track.as_ref()?;
        let (key, lines) = self.lyrics.as_ref()?;
        (smooth_core::lyrics::key(&t.artist, &t.title).as_ref() == Some(key)).then(|| smooth_core::lyrics::line(lines, t.now())).flatten()
    }
    pub fn visible_track(&self) -> Option<&os::media::Track> {
        self.track.as_ref().filter(|_| self.cfg.home.media)
    }
    /// The time as the bar shows it, and the widest it gets.
    pub fn clock_now(&self) -> String {
        match self.cfg.general.seconds {
            true => smooth_core::date::clock_to_the_second(self.now, self.h24()),
            false => self.clock(smooth_core::date::minutes(self.now)),
        }
    }
    pub fn clock_widest(&self) -> String {
        match self.cfg.general.seconds {
            true => smooth_core::date::clock_to_the_second(20 * 3600, self.h24()),
            false => self.clock(20 * 60),
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let track = self.visible_track().filter(|_| self.cfg.home.pill_music);
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if self.hint.as_ref().is_some_and(|h| h.until > now) {
            Pill::Hint
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if !self.activities.is_empty() {
            Pill::Activity
        } else if track.is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// Where to join the event that is next, if it is a meeting on the net.
    pub fn next_link(&self) -> Option<String> {
        let (start, title) = self.next_event()?;
        self.events.iter().find(|e| e.start == start && e.title == title && !e.link.is_empty()).map(|e| e.link.clone())
    }
    /// Whether an island is on the bar right now. A hidden pill comes out for as long as it has something to say.
    pub fn on_bar(&self, i: Island) -> bool {
        if i == Island::Scripts {
            return self.cfg.bar.shows(i) && self.scripts.iter().any(|l| !l.is_empty());
        }
        if i == Island::Front {
            return self.aloft(i) && (self.front().is_some() || self.cfg.bar.top_open && !self.open_on(self.main).is_empty());
        }
        self.cfg.bar.shows(i) || i == Island::Pill && matches!(self.pill(), Pill::Volume | Pill::Hint | Pill::Toast | Pill::Code | Pill::Shot)
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w))
            || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id || t.apps.contains(&a.id)) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within the hour, own ones included. None if the calendar is switched off.
    fn next_event(&self) -> Option<(i64, &str)> {
        if !self.cfg.home.calendar {
            return None;
        }
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_open_where_they_were_left() {
        // Asked for with no page in mind, as the button in Home and the app in Start do.
        assert_eq!(settings_page(Page::General, Some(Page::Windows)), Page::Windows);
        assert_eq!(settings_page(Page::General, None), Page::General);
        // A page that was asked for is that page, whatever was open before.
        assert_eq!(settings_page(Page::Privacy, Some(Page::Windows)), Page::Privacy);
        assert_eq!(SETTINGS_KEPT, 600_000);
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor, topmost: false });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned, ..Default::default() };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn home_under_a_docked_pill_is_pages() {
        let mut st = State::new(Default::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.cfg.home = smooth_core::config::Home { media: true, calendar: true, timer: false, stash: false, todo: true, notifications: false, ..st.cfg.home.clone() };
        assert_eq!(st.leaves(), [Leaf::Now, Leaf::Day, Leaf::Keep(Tab::Todo)]);
        // Turning stops at both ends.
        assert_eq!([st.turned(-1), st.turned(1), st.turned(5)], [Leaf::Now, Leaf::Day, Leaf::Keep(Tab::Todo)]);
        st.leaf = st.turned(2);
        assert_eq!([st.turned(1), st.turned(-1)], [Leaf::Keep(Tab::Todo), Leaf::Day]);
        // A page that was switched off is not on show, and the first one is.
        st.cfg.home.todo = false;
        assert_eq!((st.leaf(), st.turned(1)), (Leaf::Now, Leaf::Day));
        // Something dropped on the pill gets a page, and that is the one to see then.
        st.stash.drop_in(smooth_core::stash::StashKind::Text("x".into()), 1);
        st.show_tab(Tab::Stash);
        st.cfg.bar.pill_on_top = true;
        assert!(st.leaves().contains(&Leaf::Keep(Tab::Stash)) && st.on_tab(Tab::Stash) && !st.on_tab(Tab::Notes));
    }
    #[test]
    fn a_docked_pill_is_the_clock_and_has_its_own_edge() {
        let look = os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        assert!(!st.docked());
        assert_eq!((st.edge_of(Island::Pill), st.edge_of(Island::Apps)), (Edge::Bottom, Edge::Bottom));
        st.cfg.bar.pill_on_top = true;
        assert_eq!((st.pill(), st.docked()), (Pill::Idle, true));
        assert_eq!((st.edge_of(Island::Pill), st.edge_of(Island::Apps)), (Edge::Top, Edge::Bottom));
        // A bar at the top has the pill in its row, as ever.
        st.cfg.bar.edge = Edge::Top;
        assert!(!st.docked());
        assert_eq!(st.edge_of(Island::Pill), Edge::Top);
        // Liquid glass lets more through.
        let plain = State::palette(&st.cfg, true, st.accent);
        st.cfg.look.liquid = true;
        assert!(State::palette(&st.cfg, true, st.accent).tint.0.a < plain.tint.0.a);
    }
    #[test]
    fn a_folder_is_one_button() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let task = |id: &str, windows: &[isize]| Task { id: id.into(), windows: windows.to_vec(), pinned: true, ..Default::default() };
        st.tasks = vec![task("a", &[1]), task("b", &[]), task("c", &[2, 3]), task("d", &[])];
        let id = st.cfg.bar.new_folder(&["c", "a"]);
        let shown = st.buttons_on(0);
        assert_eq!(shown.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["folder:1", "b", "d"]);
        assert_eq!((shown[0].windows.clone(), shown[0].apps.clone()), (vec![1, 2, 3], vec!["a".to_string(), "c".into()]));
        assert_eq!(st.apps_in(id, 0).iter().map(|t| t.id.as_str()).collect::<String>(), "ac");
        // One of its windows wants something: so does the folder.
        st.attention.insert(3);
        assert!(st.alert(&shown[0]) && !st.alert(&shown[1]));
        // Without a name it is called after what is in it.
        assert_eq!(st.folder_name(id), "c, a");
        st.cfg.bar.app_folders[0].name = "Work".into();
        assert_eq!((st.folder_name(id), st.folder_name(9)), ("Work".into(), "Folder".into()));
    }
    #[test]
    fn music_that_is_switched_off_stays_out_of_the_pill() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let track = |playing| os::media::Track {
            app: "Player".into(),
            title: "Song".into(),
            artist: "Artist".into(),
            cover: None,
            playing,
            position: 0.0,
            duration: 90.0,
            at: Instant::now(),
            can_next: true,
            can_prev: true,
            can_seek: true,
            sources: 1,
        };
        for playing in [true, false] {
            st.track = Some(track(playing));
            st.cfg.home.media = true;
            assert_eq!(st.pill(), Pill::Media);
            st.cfg.home.media = false;
            assert_eq!(st.pill(), Pill::Idle);
            // Music that is only for the panel leaves the pill alone, and is still there to open.
            (st.cfg.home.media, st.cfg.home.pill_music) = (true, false);
            assert_eq!(st.pill(), Pill::Idle);
            assert!(st.visible_track().is_some());
            (st.cfg.home.media, st.cfg.home.pill_music) = (false, true);
        }
        // What the song was hiding comes out.
        st.track = Some(track(true));
        st.events = vec![Event { title: "Call".into(), place: String::new(), link: String::new(), start: st.now + 600, end: st.now + 1200, all_day: false }];
        assert_eq!(st.pill(), Pill::Next(st.now + 600, "Call".into()));
        st.cfg.home.media = true;
        assert_eq!(st.pill(), Pill::Media);
    }
    #[test]
    fn a_hidden_pill_comes_out_only_with_news() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        assert!(st.on_bar(Island::Pill));
        st.cfg.bar.show(Island::Pill, false);
        st.events = vec![Event { title: "Call".into(), place: String::new(), link: String::new(), start: st.now + 600, end: st.now + 1200, all_day: false }];
        assert!(!st.on_bar(Island::Pill));
        st.volume_until = Some(Instant::now() + std::time::Duration::from_secs(60));
        assert!(st.on_bar(Island::Pill));
        st.volume_until = None;
        assert!(!st.on_bar(Island::Pill));
        // No other island has anything to say.
        st.cfg.bar.show(Island::Status, false);
        assert!(!st.on_bar(Island::Status));
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), link: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), link: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // Who has switched the calendar off does not want it in the pill either.
        st.cfg.home.calendar = false;
        assert_eq!(st.pill(), Pill::Idle);
        st.cfg.home.calendar = true;
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
