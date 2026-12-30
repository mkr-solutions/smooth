//! Everything the interface can show, and everything it can ask for.
use crate::ui::Badge;
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Maker, Phase};
use smooth_core::calendars::{self, Day};
use smooth_core::color::{Color, Contrast, Palette};
use smooth_core::config::{Agents, Animations, AppsOn, AtRest, Border, Calendar, Config, Corner, DateShows, Edge, Hide, Island, Previews, Profile, Saving, Several, Tool, TrayDrop};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::folder::Listing;
use smooth_core::habits::Habits;
use smooth_core::i18n::{self, tr};
use smooth_core::ics::Event;
use smooth_core::jumps::Group;
use smooth_core::lyrics::{self, Line};
use smooth_core::release::{Release, Version};
use smooth_core::start::{Folder, StartPins, Tile};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::{Aside, Task};
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    /// The music card of Home on its own.
    Player,
    /// The whole month, which the clock can open.
    Calendar,
    Start,
    StartFolder(u32),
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
    /// A notification on a card in a corner of the screen.
    Note,
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Vpn,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    Folder(u32),
    /// The folders an app can go to.
    Into(String),
    /// An app with an icon for each window, and this one.
    One(String, isize),
    StartApp(String),
    /// A folder of pinned apps in Start.
    StartFolder(u32),
    /// The letters all apps begin with.
    Letters,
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
    /// The tools of Windows, as under Win+X.
    System,
    Power,
    /// The languages to choose from.
    Language,
    /// What a corner of the screen does: top left, top right, bottom left, bottom right.
    Corner(usize),
    /// The calendars to choose from, for the months and as the second one.
    Calendar,
    SecondCalendar,
    /// The typefaces to choose from.
    Fonts,
    /// The screens to change the settings for.
    Screens,
    /// The ways to show the date.
    Date,
    /// The layouts of the keyboard to choose from.
    Keyboard,
    /// What the pill can show at rest.
    AtRest,
    /// What the web is searched with.
    Engine,
    /// The drives the disk island can be about.
    Drive,
    /// The network adapters to measure.
    Adapter,
    /// The graphics cards.
    Card,
    RecycleBin,
    /// The question before a page of the settings starts over, or with About all of them.
    Reset(Page),
    /// How much of the limits is on the bar.
    Limits,
    Stash(u64),
    /// Whoever sent a notification, or only flashed.
    Sender(String, bool),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
    /// The virtual desktops.
    Desktops,
    /// One from the list of those that take the most, and the question before it is ended. The list may look different by then.
    Program(os::stats::Process),
    End(os::stats::Process),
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
    /// What the islands are and show.
    Islands,
    /// Their icons on the bar, their windows and the switching between them.
    Apps,
    Home,
    Quick,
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
    /// Alt+Tab, and what is done to the windows of other programs.
    Windows,
    /// What other programs may show, and the user's own scripts.
    Connect,
}
impl Page {
    pub const ALL: [Page; 18] = [
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Top,
        Page::Arrange,
        Page::Islands,
        Page::Apps,
        Page::Home,
        Page::Quick,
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
        matches!(self, Page::Top | Page::Arrange | Page::Windows | Page::Connect)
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
    /// The words of the song.
    Lyrics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    FolderName,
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
    /// What a folder is called.
    Folder(u32),
    /// A quick button of the user's own: what it is called and what it opens.
    TileName,
    TileRun,
    /// A script of the user's own: what it is called and its command line.
    ScriptName,
    ScriptRun,
    /// A program whose windows are left alone.
    Except,
    /// What the pill says at rest.
    Words,
    /// The address of a search engine of one's own.
    Engine,
    Filter,
    /// The search in what was copied.
    Clips,
    /// The search in the settings.
    Find,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    Shadows,
    Corners,
    IconSize,
    /// How soon a corner of the screen answers.
    CornerWait,
    Growth,
    Recent,
    Distance,
    Size,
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

impl Act {
    /// The app that an icon stands for.
    pub fn app(&self) -> Option<&String> {
        match self {
            Act::App(id) | Act::One(id, _) => Some(id),
            _ => None,
        }
    }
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
    /// Go to that second of the song.
    Seek(f64),
    /// The window of that app with the song that plays.
    Playing(String),
    /// One window of an app that has an icon for each.
    One(String, isize),
    Launch(String),
    Admin(String),
    /// Something the app itself offers in its menu: a program and what it is given.
    Jump(String, String),
    /// A file, to be opened by the app whose menu it was in.
    Document(String, String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    StartTile(Tile),
    EditFolder(u32),
    Ungroup(u32),
    /// Put an app into a folder, or into a new one together with another.
    Group(String, Tile),
    /// Take over what is pinned in the Start menu of Windows.
    TakePins,
    /// Open or close a folder in the list of all apps.
    AppFolder(String),
    /// Go to a letter in all apps.
    Letter(char),
    MoveOut(u32, String),
    Uninstall(String),
    HideApp(String),
    /// Into a folder, or a new one.
    PutIn(String, Option<u32>),
    TakeOut(String),
    RenameFolder(u32),
    /// Take all apps out of a folder on the bar.
    EmptyFolder(u32),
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
    OffBar(String),
    /// Open files in an app the user chose for them.
    OpenIn(String, Vec<String>),
    EndTask(String),
    EndProcess(u32),
    EndProgram(os::stats::Process),
    Window(isize),
    ShowDesktop,
    /// Go to that virtual desktop, or look at the windows of all of them when it is on show already.
    Desktop(usize),
    NewDesktop,
    CloseDesktop,
    TaskView,
    EmptyRecycleBin,
    /// Say nothing more about that app, or only not when it flashes; or do it again.
    Hush(String, bool),
    /// Let go of the drive with that number, so that it can be pulled out.
    Eject(u32),
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Stopwatch,
    /// Go on for five more minutes with what is over.
    Snooze,
    /// Go to a video call.
    Join(String),
    Tab(Tab),
    Leaf(Leaf),
    /// Change the settings for this screen, or for all.
    Only(Option<String>),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    /// Copy the words in a picture.
    Words(String),
    /// Look at what is selected in the list with all the room there is, or go back to the list.
    Peek,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesDismiss(Vec<u32>),
    /// Show all notifications of a sender, or only the newest again.
    Unfold(String),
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
    PeekFile(String),
    /// Give something a short name to find it by, or with nothing to give it to, take that name away.
    SetName(String, String),
    /// Make a quick button, or a script, of what is written in the fields for it.
    AddTile,
    AddScript,
    Day(Date),
    Forecast(usize),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Airplane(bool),
    Hotspot(bool),
    /// Connect a VPN, or let it go.
    Vpn(String, bool),
    Night(bool),
    /// Windows and the apps, not our own theme.
    AllDark(bool),
    /// Connect a paired device, or let it go.
    Device(u128, bool),
    Connect(String, bool),
    /// Shows what can be done with the network in use, or hides it.
    Network(String),
    Disconnect,
    /// Shows the password that is being typed, or hides it again.
    ShowPassword,
    /// Asks whether to forget this network, or stops asking.
    AskForget(Option<String>),
    Forget(String),
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    /// Mute all microphones, or none.
    Quiet(bool),
    /// Type with this layout.
    Keyboard(isize),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    RunDialog,
    /// As administrator?
    Terminal(bool),
    Url(String),
    Reveal(String),
    /// Take a file off the list of those opened last. The file itself stays.
    Unlist(String),
    Copy(String),
    Town(Town),
    /// The weather is to be that of where the computer is.
    Here,
    Set(Change),
    Autostart(bool),
    /// Copy this program to the user's programs and go on from there.
    Install,
    /// Write the settings into a file of the user's choice, or take them from one.
    ChooseTool(Tool),
    KeepSettings,
    LoadSettings,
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
    /// In seconds; 0 for a stopwatch.
    pub total: i64,
    /// When it ends, or for a stopwatch when it began.
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn new(secs: i64, focus: bool) -> Timer {
        Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus }
    }
    /// A stopwatch that has been going for so long.
    pub fn up(gone: Duration) -> Timer {
        let now = Instant::now();
        Timer { total: 0, ends: now.checked_sub(gone).unwrap_or(now), paused: None, focus: false }
    }
    pub fn counts_up(&self) -> bool {
        self.total == 0
    }
    /// What is left, or what has passed on a stopwatch.
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| if self.counts_up() { self.ends.elapsed() } else { self.ends.saturating_duration_since(Instant::now()) })
    }
    pub fn over(&self) -> bool {
        !self.counts_up() && self.paused.is_none() && self.left().is_zero()
    }
    /// The time to show, and how much of the ring is full.
    pub fn shown(&self) -> (String, f32) {
        let left = self.left().as_secs_f32();
        if self.counts_up() {
            (countdown(left as i64), left % 60.0 / 60.0)
        } else {
            (countdown(left.ceil() as i64), left / self.total as f32)
        }
    }
    pub fn go_on(&mut self) {
        if let Some(t) = self.paused.take() {
            self.ends = if self.counts_up() { Timer::up(t).ends } else { Instant::now() + t };
        }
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
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// The same, but it only flashed.
    Flash,
    /// A thread of T3 Code.
    Thread(String),
    /// A file that was downloaded.
    File(String),
    Update,
    /// A timer that is over; whether it was one to focus.
    Timer(bool),
    /// Something in the calendar, with the address if it is a video call.
    Event(Option<String>),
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

/// The pill of one screen is pointed at while it shows music, and has keys for it. On an upright bar it lies down for the
/// pointer whatever it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keys {
    pub monitor: isize,
    /// How wide it was. It stays that way, or the keys would run away from the pointer with the next song.
    pub width: f32,
    /// Paused with them: the music stays, whatever else there is to show, so that it can go on.
    pub hold: bool,
}

/// Something small that has just changed: a sign, what it is, and how it is now.
#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    pub glyph: char,
    pub what: String,
    pub how: &'static str,
    pub until: Instant,
    /// Said more quietly, after it, where `how` cannot say it: a number, a name.
    pub more: String,
    pub warn: bool,
    /// It is about the earphones: how full they are is drawn, not written.
    pub pods: bool,
}

/// How long paused music stays in the pill, where one can go on with it.
const SILENCE: Duration = Duration::from_secs(300);

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    /// The language the keyboard has changed to.
    Keyboard,
    Light,
    /// Something small that has just changed.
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

/// Start, end, title, place, number of an own event, address of its video call.
pub type Entry = (i64, i64, String, String, Option<usize>, Option<String>);

/// A tray icon on the pointer. The settings change when it is let go.
pub struct TrayDrag {
    pub key: String,
    /// Taken from the bar, not from a panel.
    pub pinned: bool,
    pub to: TrayDrop,
}
impl TrayDrag {
    /// The pins after letting go. From the bar into a panel is off the bar as well.
    pub fn pins(&self, bar: &mut smooth_core::config::Bar) {
        let off = self.pinned && matches!(self.to, TrayDrop::Among(_));
        bar.drop_tray(&self.key, if off { &TrayDrop::Out } else { &self.to });
    }
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    /// The language is read from right to left, and so everything is laid out.
    pub rtl: bool,
    /// The day a week begins with in the region of Windows: 0 = Monday … 6 = Sunday.
    pub week: usize,
    /// While a contrast theme is on in Windows, its colours are the ones to use.
    pub contrast: Option<Contrast>,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,
    /// The typefaces there are, as of when the list was opened.
    pub fonts: Vec<String>,
    /// The file of the picture of the account.
    pub user_picture: Option<String>,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Those of them on other virtual desktops, if Windows is set to show them in Alt+Tab only and not on the bar.
    pub away: Vec<isize>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    /// Apps with windows that ask to be left out, and why. Those that are shown all the same are among them.
    pub left_out: Vec<(String, Aside)>,
    pub names: HashMap<String, String>,
    /// The profiles of browsers that have had a window, by the id of their button.
    pub profiles: HashMap<String, Profile>,
    pub active: isize,
    pub attention: HashSet<isize>,
    /// Apps whose icon in the notification area blinks, with that icon.
    pub blinking: HashMap<String, os::tray::Icon>,
    /// Apps that were closed, the last one first.
    pub closed: Vec<String>,
    /// The windows in the order they came.
    pub opened: Vec<isize>,
    /// What programs put on their taskbar buttons, by window.
    pub badges: HashMap<isize, Rc<Bitmap>>,
    /// How far programs are with something, by window.
    pub progress: HashMap<isize, os::tray::Progress>,
    /// The numbers of apps from the Store.
    pub numbers: os::badges::Numbers,
    pub tasks: Vec<Task>,
    /// What the app whose menu is open offers in it.
    pub jumps: Vec<Group>,
    /// It runs without a window, but with an icon in the notification area.
    pub in_tray: bool,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    /// Apps whose icon comes from the set the user has chosen: the app, and the file of its drawing.
    pub pack: HashMap<String, String>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    /// Since when it has been silent.
    pub silent: Option<Instant>,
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
    /// Not 0 while Windows saves energy, see `Ev::Saver`.
    pub saver: u8,
    pub can_hibernate: bool,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    /// Whether Windows and the apps are dark.
    pub all_dark: bool,
    /// Whether night light is on, if we can tell.
    pub night: Option<bool>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,
    /// The row of a list in the settings that is being dragged.
    pub held_row: Option<String>,
    /// The page of the settings that was open a little while ago, while they are put away: they open there again, and
    /// have a place on the bar among the windows that wait there.
    pub settings_kept: Option<Page>,
    /// What other programs say they are doing, the newest first.
    pub activities: Vec<smooth_core::activity::Activity>,
    /// The last line of each of the user's scripts, in their order.
    pub scripts: Vec<String>,
    /// The drives that can be pulled out, and the numbers of those that somebody wants to.
    pub drives: Vec<os::drives::Drive>,
    pub ejecting: Vec<u32>,
    /// What the keyboard types; without any layouts while nobody wants to know.
    pub keyboard: os::keyboard::Now,
    pub keyboard_until: Option<Instant>,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    /// The load of the graphics card that is shown.
    pub gpu: smooth_core::gpu::Past,
    pub traffic: VecDeque<(f32, f32)>,
    /// Those to choose from, as they were when somebody last wanted to.
    pub adapters: Vec<os::stats::Adapter>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    /// The sender whose notifications are all listed.
    pub unfolded: Option<String>,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    /// The app whose volume the pill shows, and how loud it is, if it is not that of everything.
    pub louder: Option<(String, f32)>,
    /// A new song, or one that was stopped or went on, is shown until then.
    pub song_until: Option<Instant>,
    /// Until then the pill of an upright bar lies down for what has begun, see `pill_news`.
    pub told_until: Option<Instant>,
    /// The screen where a panel is open in the place an upright pill would lie down in.
    pub no_place: Cell<Option<isize>>,
    /// The words of the song that plays. None of them can be known, too; `None` means nobody has said yet.
    pub lyrics: Option<Arc<[Line]>>,
    /// The brightness, 0–1, after its keys were pressed, and until when the pill shows it.
    pub light: Option<(f32, Instant)>,
    pub hint: Option<Hint>,
    pub keys: Option<Keys>,
    /// How bright the panel is in percent, if Windows tells.
    pub bright: Option<u8>,
    pub tray: Vec<os::tray::Icon>,
    pub tray_drag: Option<TrayDrag>,

    pub weather: Option<Weather>,
    /// The day whose hours the weather shows.
    pub forecast: usize,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub habits: Habits,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    /// A small picture of the desktop of each screen.
    pub desktops: std::collections::HashMap<isize, Rc<Bitmap>>,
    /// The virtual desktops, known while the bar has something to do with them.
    pub desks: os::desks::Desks,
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
    /// The profiles of Windows Terminal.
    pub terminals: Vec<smooth_core::palette::Profile>,
    /// What money is worth today, where the user wants it converted.
    pub rates: smooth_core::convert::Rates,
    /// The windows to switch between are there to look at: they stay until one is chosen, with no key held.
    pub overview: bool,
    /// The file that is shown large in the search.
    pub peek_file: Option<String>,
    pub start_folder: Option<u32>,
    /// The folders that are open in the list of all apps.
    pub open_folders: std::collections::BTreeSet<String>,
    pub pin_drag: Option<smooth_core::start::Drag>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    /// What is selected in that list has all the room.
    pub peek: bool,
    /// Whether Windows can read words in pictures; asked when it first matters.
    pub reads: Option<bool>,
    pub screen_day: i64,
    /// The network whose password is asked for.
    pub wifi_ask: Option<String>,
    /// Whether that password can be read while it is typed.
    pub wifi_show: bool,
    /// The network in use, when it was clicked.
    pub wifi_open: Option<String>,
    /// The network that is forgotten if somebody says yes.
    pub wifi_forget: Option<String>,
    pub switch: Vec<isize>,
    /// The window under the pointer in the switcher.
    pub pointed: Option<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    /// All screens with a bar.
    pub bars: Vec<isize>,
    /// All that are connected, the main one first, with a bar or without.
    pub displays: Vec<Display>,
    /// The one the settings are changed for, if not for all of them.
    pub only: Option<String>,
    /// Where the slider for the size is, until everything is that large.
    pub size: Option<f32>,
    /// The only screen that tells about the newest notification or code; none if all of them do.
    pub told_on: Option<isize>,
    pub claude_ready: bool,
    pub autostart: bool,
    /// This is the copy that `--install` made.
    pub installed: bool,
    /// How far the settings were moved from the middle of the screen.
    pub settings_at: (f32, f32),
}

/// A screen, as the settings list it.
#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    pub monitor: isize,
    /// Stays the same when the computer or the screen starts again.
    pub key: String,
    pub name: String,
}
impl Display {
    /// Two of the same make get a number, from left to right.
    pub fn list(all: &[os::util::Monitor], names: &HashMap<String, os::util::MonitorName>) -> Vec<Display> {
        let name = |m: &os::util::Monitor| match names.get(&m.name) {
            Some(n) if !n.label.is_empty() => n.label.clone(),
            _ => tr("Screen {}").replace("{}", m.name.trim_start_matches(|c: char| !c.is_ascii_digit())),
        };
        let path = |m: &os::util::Monitor| names.get(&m.name).map(|n| &n.path);
        let display = |m: &os::util::Monitor| {
            let label = name(m);
            let same = || all.iter().filter(|o| name(o) == label);
            let before = same().filter(|o| (o.x, o.y) < (m.x, m.y)).count();
            Display {
                monitor: m.id,
                // Some virtual screens share one path. Their names in Windows are different.
                key: path(m).filter(|p| all.iter().filter(|o| path(o) == Some(*p)).count() == 1).unwrap_or(&m.name).clone(),
                name: if same().count() > 1 { format!("{label} ({})", before + 1) } else { label },
            }
        };
        all.iter().map(display).collect()
    }
}

/// A row in the list of notifications.
pub struct NoteRow {
    /// Which one it is.
    pub i: usize,
    /// The older ones of the same sender.
    pub behind: Vec<u32>,
    /// What unfolds them, on the newest one.
    pub group: Option<String>,
    /// All of that sender are listed.
    pub open: bool,
}
impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: State::palette(&cfg, true, accent),
            cfg,
            look,
            rtl: false,
            week: 0,
            contrast: None,
            accent,
            now,
            user: String::new(),
            fonts: vec![],
            user_picture: None,
            apps: vec![],
            wins: vec![],
            away: vec![],
            owner: Default::default(),
            left_out: vec![],
            names: Default::default(),
            profiles: Default::default(),
            active: 0,
            attention: Default::default(),
            blinking: Default::default(),
            closed: vec![],
            opened: vec![],
            badges: Default::default(),
            progress: Default::default(),
            numbers: Default::default(),
            agents: None,
            tasks: vec![],
            jumps: vec![],
            in_tray: false,
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            pack: HashMap::new(),
            wanted: Default::default(),
            track: None,
            silent: None,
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
            saver: 0,
            can_hibernate: false,
            screens: vec![],
            mode: None,
            all_dark: false,
            night: None,
            plans: vec![],
            drives: vec![],
            ejecting: vec![],
            in_use: Default::default(),
            held_row: None,
            settings_kept: None,
            files_of: None,
            lingering: vec![],
            activities: vec![],
            scripts: vec![],
            keyboard: Default::default(),
            keyboard_until: None,
            stats: Default::default(),
            cpu: Default::default(),
            gpu: Default::default(),
            traffic: Default::default(),
            adapters: vec![],
            top: vec![],
            notes: vec![],
            notes_denied: false,
            unfolded: None,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            louder: None,
            song_until: None,
            told_until: None,
            no_place: Cell::new(None),
            lyrics: None,
            light: None,
            hint: None,
            keys: None,
            bright: None,
            tray: vec![],
            tray_drag: None,
            weather: None,
            forecast: 0,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            habits: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            desktops: Default::default(),
            desks: Default::default(),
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
            terminals: vec![],
            rates: Default::default(),
            overview: false,
            peek_file: None,
            start_folder: None,
            open_folders: Default::default(),
            pin_drag: None,
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            peek: false,
            reads: None,
            screen_day: 0,
            wifi_ask: None,
            wifi_show: false,
            wifi_open: None,
            wifi_forget: None,
            switch: vec![],
            pointed: None,
            monitor: 0,
            main: 0,
            bars: vec![],
            displays: vec![],
            only: None,
            size: None,
            told_on: None,
            claude_ready: false,
            autostart: false,
            installed: false,
            settings_at: (0.0, 0.0),
        }
    }
    /// Whether things move, or are where they belong at once.
    pub fn moves(&self) -> bool {
        match self.cfg.look.animations {
            Animations::Windows => self.look.animations,
            Animations::On => true,
            Animations::Off => false,
        }
    }
    /// Whether to go easy on the battery: calm, with the wallpaper as glass, and nothing that keeps moving.
    pub fn saving(&self) -> bool {
        match self.cfg.look.saving {
            Saving::Windows => self.saver != 0,
            Saving::Always => true,
            Saving::Never => false,
        }
    }
    /// The colours for everything.
    pub fn colour(&mut self, dark: bool, accent: Color) {
        if let Some(c) = self.contrast {
            self.pal = Palette::contrast(c);
            return;
        }
        let look = &self.cfg.look;
        self.pal = State::palette(&self.cfg, dark, accent);
        let line = match look.border {
            Border::Normal => return,
            Border::Clear if dark => Color::WHITE.alpha(0.45),
            Border::Clear => Color::BLACK.alpha(0.30),
            Border::Off => Color::WHITE.alpha(0.0),
        };
        self.pal.rim = (line, line.alpha(line.a * 0.6));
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
    pub fn this_leaf(&self) -> Leaf {
        Some(self.leaf).filter(|l| self.leaves().contains(l)).unwrap_or_default()
    }
    /// The page `by` pages further on. The row of them has two ends.
    pub fn turned(&self, by: i32) -> Leaf {
        let all = self.leaves();
        let at = all.iter().position(|l| *l == self.this_leaf()).unwrap_or(0) as i32;
        all[(at + by).clamp(0, all.len() as i32 - 1) as usize]
    }
    /// Have Home show this list, wherever the pill is.
    pub fn show_tab(&mut self, t: Tab) {
        (self.tab, self.leaf) = (t, Leaf::Keep(t));
    }
    pub fn on_tab(&self, t: Tab) -> bool {
        if self.docked() {
            self.this_leaf() == Leaf::Keep(t)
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
    /// The day weeks begin with: 0 = Monday … 6 = Sunday.
    pub fn first_day(&self) -> usize {
        use smooth_core::config::Week;
        match self.cfg.general.week {
            Week::Auto => self.week,
            Week::Monday => 0,
            Week::Saturday => 5,
            Week::Sunday => 6,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    /// Whether dots stand for what is typed here.
    pub fn masked(&self, f: Field) -> bool {
        f == Field::WifiPassword && !self.wifi_show
    }
    /// The time at `secs` as the bar shows it.
    pub fn bar_clock(&self, secs: i64) -> String {
        if self.cfg.status.seconds {
            smooth_core::date::clock_seconds(secs, self.h24())
        } else {
            self.clock(smooth_core::date::minutes(secs))
        }
    }
    /// A day in the calendar that months go by. `None` for the Gregorian one, about which nobody needs to be asked.
    fn dated(&self, day: Date) -> Option<Rc<Day>> {
        let of = self.cfg.general.calendar;
        (of != Calendar::Gregorian).then(|| os::calendars::day(of, day))?
    }
    /// And in the second one, if there is one.
    pub fn second(&self, day: Date) -> Option<Rc<Day>> {
        let of = self.cfg.general.second_calendar;
        (of != self.cfg.general.calendar).then(|| os::calendars::day(of, day))?
    }
    /// `24`, `Thursday, December 24` and `December 2026`, in the calendar in use.
    pub fn day_number(&self, day: Date) -> String {
        self.dated(day).map_or_else(|| day.d.to_string(), |d| d.number.clone())
    }
    pub fn long_date(&self, day: Date) -> String {
        self.dated(day).map_or_else(|| i18n::long_date(day), |d| i18n::weekday_and_day(day.weekday(), &d.number, &d.month))
    }
    pub fn month_year(&self, day: Date) -> String {
        self.dated(day).map_or_else(|| i18n::month_year(day), |d| i18n::month_and_year(&d.title, &d.year))
    }
    /// The first day of the month a day is in, and how many days that has.
    pub fn month_of(&self, day: Date) -> (Date, i64) {
        calendars::month(day, |d| self.dated(d)?.number.parse().ok()).unwrap_or((Date::new(day.y, day.m, 1), day.month_len() as i64))
    }
    /// Today as the bar would show it.
    pub fn bar_date(&self, how: DateShows) -> String {
        let (day, d) = (self.today(), smooth_core::i18n::weekday_alone(self.today().weekday()));
        // Windows writes a date in the calendar of the region, which may be another one.
        let short = || self.dated(day).map_or_else(|| os::util::short_date(day), |d| d.digits.clone());
        match how {
            DateShows::Day => format!("{d} {}", self.day_number(day)),
            DateShows::Windows => short(),
            DateShows::Full => format!("{d} {}", short()),
            DateShows::Off => String::new(),
        }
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
        // has one for this app. A profile of a browser has its own picture, or that of the browser.
        // The app keeps its own picture for as long as the chosen one is not there.
        if let Some(p) = self.cfg.bar.icons.get(key) {
            match self.icons.borrow().get(p) {
                Some(Some(i)) => return Some(i.clone()),
                Some(None) => {}
                None => drop(self.wanted.borrow_mut().insert(p.clone())),
            }
        }
        let chosen = |k: &str| self.pack.get(k).map(|p| p.as_str());
        let key = match (chosen(key), self.profile(key)) {
            (Some(p), _) => p,
            (None, Some(p)) if !p.icon.is_empty() => &p.icon,
            (None, Some(p)) => chosen(&p.app).unwrap_or(&p.app),
            (None, None) => key,
        };
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The picture for an app: the one chosen for it, or its own as long as that one is not there.
    pub fn app_icon(&self, id: &str) -> Option<Rc<Bitmap>> {
        self.cfg.bar.icons.get(id).and_then(|p| self.icon(p)).or_else(|| self.icon(id))
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        self.sender_of(&n.aumid, &n.app)
    }
    /// Is nothing to be said about it?
    pub fn mutes(&self, n: &os::notify::Note) -> bool {
        let muted = &self.cfg.alerts.muted;
        muted.contains(&n.aumid) || !muted.is_empty() && muted.contains(&self.sender(n))
    }
    pub fn sender_of(&self, id: &str, name: &str) -> String {
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).to_string()
    }
    /// The list of notifications: the newest of each sender with the others behind it. With one sender there is nothing
    /// to keep apart.
    pub fn note_rows(&self) -> Vec<NoteRow> {
        let from: Vec<_> = self.notes.iter().map(|n| format!("{}\n{}\n{}", self.sender(n), n.app, n.source.as_deref().unwrap_or(""))).collect();
        let groups = smooth_core::toast::groups(&from);
        let row = |i| NoteRow { i, behind: vec![], group: None, open: false };
        if groups.len() < 2 {
            return (0..from.len()).map(row).collect();
        }
        let mut out = vec![];
        for g in groups {
            let key = &from[g[0]];
            let open = self.unfolded.as_ref() == Some(key);
            let behind = g[1..].iter().map(|i| self.notes[*i].id).collect();
            out.push(NoteRow { behind, group: (g.len() > 1).then(|| key.clone()), open, ..row(g[0]) });
            if open {
                out.extend(g[1..].iter().map(|i| NoteRow { open, ..row(*i) }));
            }
        }
        out
    }
    /// Is `filed` what Windows made of `balloon`, a message that came with a tray icon? Another app with the same words
    /// is not meant; a sender that is no app has no name to borrow.
    pub fn same_message(&self, balloon: &os::notify::Note, filed: &os::notify::Note) -> bool {
        let from = self.sender(filed);
        (&balloon.title, &balloon.body) == (&filed.title, &filed.body) && (balloon.at - filed.at).abs() <= 5 && (from == self.sender(balloon) || self.app(&from).is_none())
    }
    /// The app a program is part of, or else the program itself.
    pub fn app_of(&self, exe: String) -> String {
        let apps: Vec<(&str, &str)> = self.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
        smooth_core::tasks::match_app("", &exe, &apps).map_or(exe, |i| self.apps[i].id.clone())
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        if let Some(p) = self.profile(id) {
            return p.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    /// The profile of a browser that a button stands for, if it is one without a shortcut on the taskbar.
    pub fn profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.get(id).or_else(|| self.cfg.bar.profiles.get(id))
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    pub fn start_pins(&self) -> StartPins {
        self.cfg.bar.start_pins.clone().unwrap_or_else(|| StartPins::from_bar(self.pins()))
    }
    pub fn start_folder(&self) -> Option<&Folder> {
        self.cfg.bar.start_pins.as_ref()?.folder(self.start_folder?)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let on = self.cfg.bar.apps_on;
        self.bars.len() > 1 && (on == AppsOn::Own || on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// Whether a window counts as being on a screen. Those on a screen without a bar are with the main one, or no bar had them.
    fn belongs(&self, w: &os::wins::Win, monitor: isize) -> bool {
        w.monitor == monitor || monitor == self.main && !self.bars.contains(&w.monitor)
    }
    /// The screens that can differ from each other. One alone follows the settings for all of them.
    pub fn choice(&self) -> &[Display] {
        if self.cfg.bar.all_screens && self.displays.len() > 1 {
            &self.displays
        } else {
            &[]
        }
    }
    pub fn only(&self) -> Option<&Display> {
        self.choice().iter().find(|d| Some(&d.key) == self.only.as_ref())
    }
    /// What the settings call a screen.
    fn key(&self, monitor: isize) -> &str {
        self.choice().iter().find(|d| d.monitor == monitor).map_or("", |d| &d.key)
    }
    pub fn hide_on(&self, monitor: isize) -> Hide {
        self.cfg.bar.hide_on(self.key(monitor))
    }
    /// The islands of a screen, from left to right.
    pub fn islands_on(&self, monitor: isize) -> impl Iterator<Item = Island> + '_ {
        let key = self.key(monitor);
        self.cfg.bar.islands().filter(move |i| self.cfg.bar.is_on(*i, key))
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        let all = self.apps_on(monitor);
        if self.cfg.bar.several == Several::Apart {
            smooth_core::tasks::apart(all, &self.opened)
        } else {
            all
        }
    }
    /// The window that a button stands for, if each has its own.
    pub fn one(&self, t: &Task) -> Option<&os::wins::Win> {
        let w = t.windows.first().filter(|_| self.cfg.bar.several == Several::Apart)?;
        self.wins.iter().find(|x| x.hwnd == *w)
    }
    /// The picture on the bar that a window of an app has: that of the app, or one of its own.
    pub fn icon_of(&self, id: &str, window: isize) -> String {
        if self.cfg.bar.several == Several::Apart {
            format!("{id}#{window}")
        } else {
            id.to_string()
        }
    }
    /// The pinned tray icons, as they would be if the one on the pointer were let go now.
    pub fn tray_pins(&self) -> Vec<usize> {
        let mut bar = std::borrow::Cow::Borrowed(&self.cfg.bar);
        if let Some(d) = self.tray_drag.as_ref().filter(|d| d.to != TrayDrop::Keep) {
            d.pins(bar.to_mut());
        }
        let of = |key: &String| (0..self.tray.len()).filter(|i| self.tray[*i].available() && self.tray[*i].pin_key == *key).collect::<Vec<_>>();
        bar.tray_pins.iter().flat_map(of).collect()
    }
    /// The names of the graphics cards. Two of the same model cannot be told apart.
    pub fn cards(&self) -> Vec<&str> {
        let mut all: Vec<&str> = self.stats.gpus.iter().map(|g| g.name.as_str()).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    /// All tray icons somebody wants to see, in their order for the panels.
    pub fn tray_icons(&self) -> Vec<usize> {
        let bar = &self.cfg.bar;
        let mut all: Vec<usize> = (0..self.tray.len()).filter(|i| self.tray[*i].available() && !bar.tray_hidden.contains(&self.tray[*i].pin_key)).collect();
        all.sort_by_key(|i| bar.tray_order.iter().position(|k| *k == self.tray[*i].pin_key).unwrap_or(usize::MAX));
        if let Some(TrayDrag { key, to: TrayDrop::Among(there), .. }) = &self.tray_drag {
            let at = |k: &String| all.iter().position(|i| self.tray[*i].pin_key == *k);
            if let (Some(from), Some(to)) = (at(key), at(there)) {
                smooth_core::layout::move_item(&mut all, from, to);
            }
        }
        all
    }
    /// The apps of one screen.
    pub fn apps_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && self.belongs(w, monitor)))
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
    /// Whether somebody who points at this app gets to see its windows.
    pub fn previewed(&self, id: &str, monitor: isize) -> bool {
        let n = self.windows_on(id, monitor).len();
        match self.cfg.bar.previews {
            Previews::Always => n > 0,
            Previews::Several => n > 1,
            Previews::Never => false,
        }
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id) && !self.away.contains(&w.hwnd)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| self.belongs(w, monitor)).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    /// The line of the song that is being sung, if its words are here.
    pub fn sung(&self) -> Option<&str> {
        let i = self.line()?;
        self.lyrics.as_ref()?.get(i).map(|l| l.text.as_str()).filter(|l| !l.is_empty())
    }
    /// What is playing, unless music is switched off. The track itself is kept, so that switching it on shows it at once.
    pub fn visible_track(&self) -> Option<&os::media::Track> {
        self.track.as_ref().filter(|_| self.cfg.home.media)
    }
    /// Of the small things that change the pill says only the last one.
    pub fn hush(&mut self) {
        (self.volume_until, self.light, self.hint, self.keyboard_until) = (None, None, None, None);
    }
    /// The music, if the pill is to show it.
    pub fn music(&self) -> Option<&os::media::Track> {
        self.track.as_ref().filter(|t| self.heard(t))
    }
    fn heard(&self, t: &os::media::Track) -> bool {
        self.cfg.pill.music && !self.cfg.pill.quiet.contains(&t.app)
    }
    /// The number of the line that is being sung.
    pub fn line(&self) -> Option<usize> {
        lyrics::line_at(self.lyrics.as_ref()?, self.music()?.now())
    }
    /// Is this a screen that tells about what is new?
    pub fn tells(&self, monitor: isize) -> bool {
        self.told_on.is_none_or(|m| m == monitor)
    }
    /// The corner of that screen that has a card for the newest notification now.
    pub fn card(&self, monitor: isize) -> Option<Corner> {
        let there = self.tells(monitor) && self.toast.as_ref().is_some_and(|t| t.until > Instant::now());
        Some(self.cfg.alerts.card).filter(|c| there && *c != Corner::Off)
    }
    /// What the pill of that screen shows.
    pub fn pill(&self, monitor: isize) -> Pill {
        let now = Instant::now();
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if self.light.is_some_and(|l| l.1 > now) {
            Pill::Light
        } else if self.keyboard_until.is_some_and(|t| t > now) && self.keyboard.layout().is_some() {
            Pill::Keyboard
        } else if self.hint.as_ref().is_some_and(|h| h.until > now) {
            Pill::Hint
        } else {
            self.pill_below(monitor)
        }
    }
    /// What it shows when that moment is over.
    pub fn pill_below(&self, monitor: isize) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now && self.tells(monitor) && self.cfg.alerts.card == Corner::Off);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.tells(monitor) && self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.music().is_some() && self.song_until.is_some_and(|t| t > now) {
            Pill::Media
        } else {
            self.pill_rest()
        }
    }
    /// What it shows when nothing has just happened. That can last for hours.
    pub fn pill_rest(&self) -> Pill {
        if self.timer.is_some() {
            Pill::Timer
        } else if !self.activities.is_empty() {
            Pill::Activity
        } else if self.music().is_some_and(|t| t.playing || self.keys.is_some_and(|k| k.hold)) {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if self.music().is_some() && self.gives_way().is_none_or(|t| t > Instant::now()) {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// Whether an island is on the bar right now. A pill that was taken off it comes out for as long as it has
    /// something to say.
    pub fn on_bar(&self, i: Island) -> bool {
        if i == Island::Scripts {
            return self.cfg.bar.zone(i).is_some() && self.scripts.iter().any(|l| !l.is_empty());
        }
        if i == Island::Front {
            return self.aloft(i) && (self.front().is_some() || self.cfg.bar.top_open && !self.open_on(self.main).is_empty());
        }
        let news = || matches!(self.pill(self.main), Pill::Volume | Pill::Light | Pill::Keyboard | Pill::Hint | Pill::Toast | Pill::Code | Pill::Shot);
        self.cfg.bar.zone(i).is_some() || i == Island::Pill && news()
    }
    /// Between two songs Windows reports a pause, or nothing at all, for a moment. Whether that is worth waiting for: the
    /// pill would show something else in between. `open`: somebody is looking at the button, which must answer at once.
    pub fn between_songs(&self, next: Option<&os::media::Track>, open: bool) -> bool {
        let Some(now) = &self.track else { return false };
        let Some(next) = next else { return true };
        !open && now.playing && !next.playing && now.app == next.app && (self.next_event().is_some() || !self.busy_agents().is_empty())
    }
    /// How long the pill shows what has become of the music, if that is news.
    pub fn song_news(&self, next: Option<&os::media::Track>) -> Option<Duration> {
        let (was, is) = (self.track.as_ref()?, next.filter(|t| self.cfg.home.new_songs && self.heard(t))?);
        if (&was.title, &was.artist, &was.app) != (&is.title, &is.artist, &is.app) {
            is.playing.then_some(Duration::from_millis(2500))
        } else {
            (was.playing != is.playing).then_some(Duration::from_millis(1500))
        }
    }
    /// When silent music leaves the pill to what the user has chosen to see there. The greeting has always waited for its end.
    pub fn gives_way(&self) -> Option<Instant> {
        self.silent.filter(|_| self.cfg.pill.at_rest != AtRest::Greeting).map(|t| t + SILENCE)
    }
    /// What the pill of an upright bar tells in full once, and then in short. `None`: nothing, or something that says so itself.
    pub fn pill_news(&self) -> Option<String> {
        match self.pill_rest() {
            Pill::Timer => self.timer.as_ref().map(|t| format!("timer{}{}", t.focus, t.total)),
            Pill::Agents => self.busy_agents().first().map(|a| format!("{}{}", a.id, a.phase.waits())),
            Pill::Next(start, title) => Some(format!("{start}{title}")),
            Pill::Media => Some("music".into()),
            _ => None,
        }
    }
    /// Whether the pill of an upright bar lies down over the windows to say all it has to say. What goes on for longer has
    /// done so when it was new, and does it again while it is pointed at.
    pub fn pill_lies(&self, monitor: isize) -> bool {
        let (what, now) = (self.pill(monitor), Instant::now());
        let news = [self.told_until, self.song_until.filter(|_| what == Pill::Media)].into_iter().flatten().any(|t| t > now);
        let more = what != self.pill_rest() || news || self.keys.is_some_and(|k| k.monitor == monitor);
        self.cfg.bar.edge.upright() && what != Pill::Idle && more && self.no_place.get() != Some(monitor)
    }
    /// Whether the pill stays off the bar, as it has nothing to say.
    pub fn pill_away(&self, monitor: isize) -> bool {
        self.cfg.pill.at_rest == AtRest::Nothing && self.pill(monitor) == Pill::Idle
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.app_by(Maker::T3)
    }
    /// The app agents of this kind belong to. One that is a command in a terminal has none.
    pub fn app_by(&self, by: Maker) -> Option<&os::apps::App> {
        by.apps().iter().find_map(|n| self.apps.iter().find(|a| a.name.starts_with(n)))
    }
    /// The window an agent works in, if it is known which processes run it: an app of its own, or the terminal.
    pub fn window(&self, a: &Agent) -> Option<&os::wins::Win> {
        a.within.iter().find_map(|p| self.wins.iter().find(|w| w.pid == *p))
    }
    /// The app that stands for an agent.
    pub fn program(&self, a: &Agent) -> Option<&os::apps::App> {
        self.app_by(a.by).or_else(|| self.app(self.owner.get(&self.window(a)?.hwnd)?))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() {
            all().filter(|a| a.phase == Phase::Working && self.cfg.alerts.of(a.by) == Agents::All).collect()
        } else {
            waiting
        }
    }
    /// What an app wears on its icon: the picture of its first window that has one, or else its number.
    pub fn badge(&self, t: &Task) -> Option<Badge> {
        if !self.cfg.bar.badges {
            return None;
        }
        let number = |id: &str| self.numbers.get(&id.to_lowercase()).cloned();
        let of_window = || self.wins.iter().filter(|w| t.windows.contains(&w.hwnd)).find_map(|w| number(&w.aumid));
        let picture = t.windows.iter().find_map(|w| self.badges.get(w)).cloned();
        picture.map(Badge::Picture).or_else(|| number(&t.id).or_else(of_window).map(Badge::Number))
    }
    /// How far an app is with something; of several windows the one that will take longest.
    pub fn progress(&self, t: &Task) -> Option<os::tray::Progress> {
        t.windows.iter().filter_map(|w| self.progress.get(w)).filter(|_| self.cfg.bar.badges).min_by_key(|p| p.percent).copied()
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        // An app in a folder is spoken for by the folder.
        let is = |id: &str| id == t.id || t.apps.iter().any(|a| a == id);
        let here = |a: &Agent| match a.within[..] {
            [] => !t.windows.is_empty() && self.app_by(a.by).is_some_and(|p| is(&p.id)),
            _ => self.window(a).is_some_and(|w| t.windows.contains(&w.hwnd)),
        };
        let blinks = self.blinking.contains_key(&t.id) || t.apps.iter().any(|a| self.blinking.contains_key(a));
        blinks || t.windows.iter().any(|w| self.attention.contains(w)) || self.agents.iter().flatten().any(|a| a.phase.waits() && here(a))
    }
    /// Does any of those on the bar there, or one that only has an icon in the notification area?
    pub fn alerts(&self, monitor: isize) -> bool {
        !self.blinking.is_empty() || self.tasks_on(monitor).iter().any(|t| self.alert(t))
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
    /// The address of the video call that starts then, once it is time to go there.
    pub fn call(&self, start: i64) -> Option<&String> {
        self.events.iter().filter(|e| e.start == start && start - self.now <= 600).find_map(|e| e.link.as_ref())
    }
    /// What there is on one day: events of the calendars, and own ones with their numbers.
    fn planned(&self, day: Date) -> (impl Iterator<Item = &Event>, impl Iterator<Item = (usize, &OwnEvent)>) {
        let (a, b) = (day.at(0), day.add(1).at(0));
        (self.events.iter().filter(move |e| e.start < b && e.end.max(e.start + 1) > a), self.own.iter().enumerate().filter(move |(_, e)| e.start >= a && e.start < b))
    }
    /// How many that are, for the dots under a day. More than `most` are not counted.
    pub fn count(&self, day: Date, most: usize) -> usize {
        let (events, own) = self.planned(day);
        events.map(drop).chain(own.map(drop)).take(most).count()
    }
    /// Events of one day, own ones included, in order.
    pub fn agenda(&self, day: Date) -> Vec<Entry> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let (events, own) = self.planned(day);
        let mut v: Vec<_> = events.map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None, e.link.clone())).collect();
        v.extend(own.map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i), None)));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    /// The day so many leaves of the calendar further: months when a `whole` one is open, otherwise weeks.
    pub fn leaf(&self, n: i64, whole: bool) -> Date {
        if whole {
            calendars::further(self.day, n, |d| self.dated(d)?.number.parse().ok()).unwrap_or_else(|| self.day.add_months(n as i32))
        } else {
            self.day.add(n * 7)
        }
    }
    /// The one on show first: it may know about a tray icon.
    pub fn note(&self, id: u32) -> Option<&os::notify::Note> {
        self.toast.iter().map(|t| &t.note).chain(&self.notes).find(|n| n.id == id)
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
pub mod tests {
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
    fn with(apps: Vec<os::apps::App>) -> State {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.apps = apps;
        st
    }
    #[test]
    fn movement_and_saving_follow_windows_unless_told_otherwise() {
        let mut st = with(vec![]);
        for windows in [true, false] {
            (st.look.animations, st.saver) = (windows, if windows { 2 } else { 0 });
            let mut now = |a, s| {
                (st.cfg.look.animations, st.cfg.look.saving) = (a, s);
                (st.moves(), st.saving())
            };
            assert_eq!(now(Animations::Windows, Saving::Windows), (windows, windows));
            assert_eq!(now(Animations::On, Saving::Always), (true, true));
            assert_eq!(now(Animations::Off, Saving::Never), (false, false));
        }
    }
    #[test]
    fn an_app_keeps_its_own_icon_until_the_chosen_one_is_there() {
        let mut st = with(vec![]);
        st.cfg.bar.icons.insert("app".into(), "chosen.png".into());
        let (own, chosen) = (Bitmap::new(1, 1, vec![0; 4]), Bitmap::new(1, 1, vec![255; 4]));
        st.icons.borrow_mut().insert("app".into(), Some(own.clone()));
        assert!(Rc::ptr_eq(&st.app_icon("app").unwrap(), &own));
        assert!(st.wanted.borrow().contains("chosen.png"));
        for (file, seen) in [(None, &own), (Some(chosen.clone()), &chosen)] {
            st.icons.borrow_mut().insert("chosen.png".into(), file);
            assert!(Rc::ptr_eq(&st.app_icon("app").unwrap(), seen));
        }
    }
    #[test]
    fn a_program_is_not_taken_for_an_app_without_one() {
        let app = |id: &str, target: &str| os::apps::App { id: id.into(), target: target.into(), ..Default::default() };
        let st = with(vec![app("Store!App", ""), app("Maker.Game", r"C:\Game\GameLauncher.exe")]);
        for (exe, id) in [("", ""), (r"C:\Game\Bin\Game.exe", "Maker.Game"), (r"C:\Other\o.exe", r"C:\Other\o.exe")] {
            assert_eq!(st.app_of(exe.into()), id);
        }
    }
    #[test]
    fn a_message_is_known_again_by_its_words_and_its_sender() {
        let mut st = with(["Mail", "Chat"].map(|id| os::apps::App { id: id.into(), name: id.into(), ..Default::default() }).into());
        let note = |id, aumid: &str, body: &str, at| os::notify::Note {
            id,
            app: String::new(),
            aumid: aumid.into(),
            title: "Hi".into(),
            body: body.into(),
            at,
            face: None,
            click: None,
            source: None,
            asks: false,
            tray: None,
        };
        let balloon = note(0, "Mail", "there", 100);
        let filed = [note(1, "Mail", "there", 101), note(2, "Some.Program", "there", 100), note(3, "Chat", "there", 100), note(4, "Mail", "you", 100), note(5, "Mail", "there", 90)];
        assert_eq!(filed.map(|n| st.same_message(&balloon, &n)), [true, true, false, false, false]);
        // An app is quiet with all of its senders, and one that is in no list goes by its own name.
        st.cfg.alerts.muted = vec!["Mail".into(), "Some.Program".into()];
        assert_eq!(["Mail", "Mail.Work", "Some.Program", "Chat"].map(|a| st.mutes(&note(1, a, "", 0))), [true, true, true, false]);
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        (st.main, st.bars) = (1, vec![1, 2]);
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
        // Nor may a window on a screen without a bar go missing.
        st.wins.push(os::wins::Win { hwnd: 13, title: "x".into(), aumid: "c".into(), exe: String::new(), pid: 1, minimized: false, monitor: 3, topmost: false });
        st.owner.insert(13, "c".into());
        st.tasks.push(task("c", &[13], false));
        assert_eq!((shown(&st, 1), shown(&st, 2), windows(&st, "c", 1)), ("pin0 a1 b1 c1".into(), "a1".into(), vec![13]));
        // With a single bar nothing is left out.
        st.bars = vec![1];
        assert_eq!(shown(&st, 1), "pin0 a2 b1 c1");
        st.cfg.bar.several = Several::Apart;
        st.opened = vec![11, 10];
        assert_eq!(shown(&st, 1), "pin0 a1 a1 b1 c1");
        assert_eq!(st.tasks_on(1).iter().filter_map(|t| st.one(t)).map(|w| w.hwnd).collect::<Vec<_>>(), [11, 10, 12, 13]);
    }
    #[test]
    fn screens_are_told_apart() {
        let m = |id, n: u8, x| os::util::Monitor { id, name: format!(r"\\.\DISPLAY{n}"), x, y: 0, w: 1920, h: 1080, scale: 1.0, primary: id == 1 };
        let all = [m(1, 1, 0), m(2, 2, -1920), m(3, 3, 1920), m(4, 4, 3840), m(5, 5, 5760)];
        let name = |n: u8, path: &str, label: &str| (format!(r"\\.\DISPLAY{n}"), os::util::MonitorName { path: path.into(), label: label.into() });
        let names = HashMap::from([name(1, "p1", "Desk"), name(2, "p2", "Desk"), name(3, "p3", ""), name(4, "twin", "Glasses"), name(5, "twin", "Remote")]);
        let v = Display::list(&all, &names);
        assert_eq!(v.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Desk (2)", "Desk (1)", "Screen 3", "Glasses", "Remote"]);
        assert_eq!(v.iter().map(|d| d.key.as_str()).collect::<Vec<_>>(), ["p1", "p2", "p3", r"\\.\DISPLAY4", r"\\.\DISPLAY5"]);
    }
    #[test]
    fn what_is_said_of_one_screen_counts_beside_others() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let display = |monitor, key: &str| Display { monitor, key: key.into(), name: key.into() };
        st.displays = vec![display(1, "desk"), display(2, "tv")];
        st.cfg.bar.on_screen("tv", |s| (s.hide, s.without) = (Some(Hide::Always), vec![Island::Status]));
        st.only = Some("tv".into());
        assert_eq!((st.hide_on(1), st.hide_on(2), st.only().map(|d| d.monitor)), (Hide::Never, Hide::Always, Some(2)));
        assert_eq!((st.islands_on(1).count(), st.islands_on(2).count()), (7, 6));
        // Alone, a screen without a clock would be the only one there is.
        st.displays.remove(0);
        assert_eq!((st.hide_on(2), st.islands_on(2).count(), st.only()), (Hide::Never, 7, None));
    }
    #[test]
    fn the_calendar_turns_by_what_it_shows() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.day = Date::new(2026, 1, 31);
        assert_eq!(st.leaf(-1, false), Date::new(2026, 1, 24));
        assert_eq!([st.leaf(1, true), st.leaf(-2, true)], [Date::new(2026, 2, 28), Date::new(2025, 11, 30)]);
        assert_eq!(st.month_of(st.day), (Date::new(2026, 1, 1), 31));
        // The months of Iran begin between ours: this is 31 Ordibehesht, and Mehr has only 30 days.
        st.cfg.general.calendar = Calendar::Persian;
        st.day = Date::new(2026, 5, 21);
        assert_eq!((st.month_of(st.day), st.day_number(st.day).as_str()), ((Date::new(2026, 4, 21), 31), "31"));
        assert_eq!([st.leaf(1, true), st.leaf(5, true), st.leaf(1, false)], [Date::new(2026, 6, 21), Date::new(2026, 10, 22), Date::new(2026, 5, 28)]);
        // The same one twice says nothing.
        st.cfg.general.second_calendar = Calendar::Persian;
        assert_eq!(st.second(st.day), None);
    }
    #[test]
    fn a_stale_notification_click_cannot_open_a_different_toast() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let note =
            |id| os::notify::Note { id, app: String::new(), aumid: String::new(), title: String::new(), body: String::new(), at: 0, face: None, click: None, source: None, tray: None, asks: false };
        st.notes.push(note(1));
        st.toast = Some(Toast { note: note(2), until: Instant::now(), to: To::Sender });
        assert_eq!(st.note(1), Some(&note(1)));
        assert_eq!(st.note(2), Some(&note(2)));
        st.notes.clear();
        assert_eq!(st.note(1), None);
    }
    #[test]
    fn news_is_told_on_one_screen_or_on_all() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let until = Instant::now() + Duration::from_secs(60);
        st.code = Some(Code { digits: "482913".into(), from: "Bank".into(), copied: false, until });
        assert_eq!([st.pill(1), st.pill(2)], [Pill::Code, Pill::Code]);
        st.told_on = Some(2);
        assert_eq!([st.pill(1), st.pill(2)], [Pill::Idle, Pill::Code]);
        // The volume belongs to whoever turns it, wherever they look.
        st.volume_until = Some(until);
        assert_eq!([st.pill(1), st.pill(2)], [Pill::Volume, Pill::Volume]);
    }
    #[test]
    fn a_stopwatch_counts_up_and_never_ends() {
        let mut t = Timer::up(Duration::from_secs(75));
        assert_eq!((t.shown().0.as_str(), t.over()), ("1:15", false));
        t.paused = Some(Duration::from_secs(90));
        t.go_on();
        assert_eq!((t.shown().0.as_str(), t.paused), ("1:30", None));
        assert!(Timer { ends: Instant::now(), ..Timer::new(60, false) }.over());
    }
    #[test]
    fn news_is_in_the_pill_or_on_a_card() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let note = os::notify::Note { id: 1, app: "a".into(), aumid: String::new(), title: "b".into(), body: String::new(), at: 0, face: None, click: None, source: None, tray: None, asks: false };
        st.toast = Some(Toast { note, until: Instant::now() + Duration::from_secs(60), to: To::Sender });
        assert!(st.pill(1) == Pill::Toast && st.card(1).is_none());
        st.cfg.alerts.card = Corner::TopRight;
        assert!(st.pill(1) == Pill::Idle && st.card(1) == Some(Corner::TopRight));
        st.told_on = Some(2);
        assert_eq!([st.card(1), st.card(2)], [None, Some(Corner::TopRight)]);
    }
    pub fn track(app: &str, playing: bool) -> os::media::Track {
        let (title, artist) = ("Northern Lights".into(), "The Quiet Hours".into());
        os::media::Track {
            app: app.into(),
            title,
            artist,
            cover: None,
            playing,
            position: 0.0,
            duration: 200.0,
            at: Instant::now(),
            can_next: true,
            can_prev: true,
            can_seek: true,
            source: Some(0),
            sources: 1,
        }
    }
    #[test]
    fn the_pill_of_an_upright_bar_lies_down_only_to_tell() {
        use smooth_core::config::Edge;
        let look = os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.track = Some(track("player", true));
        let soon = Some(Instant::now() + Duration::from_secs(60));
        st.volume_until = soon;
        assert!(!st.pill_lies(1), "it always does on the others");
        for edge in [Edge::Left, Edge::Right] {
            (st.cfg.bar.edge, st.volume_until) = (edge, soon);
            assert!(st.pill_lies(1) && st.pill_lies(2));
            // A panel is open there, on one of the screens.
            st.no_place.set(Some(1));
            assert!(!st.pill_lies(1) && st.pill_lies(2));
            (st.volume_until, st.no_place) = (None, Cell::new(None));
            assert!(!st.pill_lies(1), "music can go on for hours");
            st.told_until = soon;
            assert!(st.pill_lies(1));
            (st.told_until, st.keys) = (None, Some(Keys { monitor: 2, width: 200.0, hold: false }));
            assert!(!st.pill_lies(1) && st.pill_lies(2), "where it is pointed at");
            st.keys = None;
        }
        let playing = st.pill_news();
        assert!(playing.is_some());
        st.track = None;
        assert_eq!((st.pill_news(), st.pill_lies(1)), (None, false));
        assert_ne!(playing, st.pill_news());
    }
    #[test]
    fn the_pill_keeps_the_song_until_the_next_one() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        assert!(!st.between_songs(None, false));
        st.track = Some(track("a", true));
        let (paused, other) = (track("a", false), track("b", false));
        assert!(st.between_songs(None, false) && !st.between_songs(Some(&track("a", true)), false));
        assert!(!st.between_songs(Some(&paused), false), "the song stays in the pill anyway");
        st.now = Date::new(2026, 12, 24).at(14 * 60 + 30);
        st.own = vec![OwnEvent { title: "Dentist".into(), start: st.now + 600 }];
        assert!(st.between_songs(Some(&paused), false));
        assert!(!st.between_songs(Some(&paused), true) && !st.between_songs(Some(&other), false));
    }
    #[test]
    fn a_new_song_is_shown_for_a_moment_if_that_is_wanted() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let song = |title: &str, playing| os::media::Track { title: title.into(), ..track("a", playing) };
        let (a, b) = (song("One", true), song("Two", true));
        assert!(st.song_news(Some(&a)).is_none(), "it was already playing when Smooth began");
        st.track = Some(a.clone());
        assert!(st.song_news(Some(&b)).is_none(), "nobody asked for it");
        st.cfg.home.new_songs = true;
        assert!(st.song_news(Some(&b)).is_some() && st.song_news(Some(&song("One", false))).is_some());
        assert!(st.song_news(Some(&a)).is_none() && st.song_news(None).is_none());
        st.cfg.pill.quiet = vec!["a".into()];
        assert!(st.song_news(Some(&b)).is_none(), "the pill leaves this player out");
        st.cfg.pill.quiet.clear();
        st.timer = Some(Timer { ends: Instant::now(), total: 60, paused: None, focus: false });
        assert!(st.pill(0) == Pill::Timer);
        st.song_until = Some(Instant::now() + Duration::from_secs(9));
        assert!(st.pill(0) == Pill::Media);
    }
    #[test]
    fn music_that_is_left_out_is_not_in_the_pill() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.track = Some(track("video", true));
        assert_eq!(st.pill(0), Pill::Media);
        st.cfg.pill.quiet = vec!["video".into()];
        assert_eq!(st.pill(0), Pill::Idle);
        st.track = Some(track("songs", false));
        assert_eq!(st.pill(0), Pill::Media);
        st.cfg.pill.music = false;
        assert_eq!(st.pill(0), Pill::Idle);
    }
    #[test]
    fn music_paused_in_the_pill_stays_there() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.track = Some(track("player", false));
        st.events = vec![Event { title: "Dentist".into(), place: String::new(), start: st.now + 600, end: st.now + 1200, all_day: false, link: None }];
        assert!(matches!(st.pill(0), Pill::Next(..)));
        st.keys = Some(Keys { monitor: 1, width: 200.0, hold: true });
        assert_eq!(st.pill(0), Pill::Media);
        st.track = None;
        assert!(matches!(st.pill(0), Pill::Next(..)));
    }
    #[test]
    fn silent_music_gives_way_to_what_was_chosen() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.track = Some(track("player", false));
        let ago = |s| Instant::now().checked_sub(Duration::from_secs(s));
        st.silent = ago(400);
        assert_eq!(st.pill(0), Pill::Media);
        st.cfg.pill.at_rest = AtRest::Nothing;
        assert!(st.pill_away(0));
        st.silent = ago(20);
        assert_eq!((st.pill(0), st.pill_away(0)), (Pill::Media, false));
        st.track = None;
        assert!(st.pill_away(0));
        st.volume_until = Some(Instant::now() + Duration::from_secs(60));
        assert!(!st.pill_away(0));
    }
    #[test]
    fn previews_can_be_kept_for_apps_with_several_windows() {
        let mut st = with(vec![]);
        for (hwnd, app) in [(1, "one"), (2, "two"), (3, "two")] {
            st.owner.insert(hwnd, app.into());
            st.wins.push(os::wins::Win { hwnd, title: String::new(), aumid: String::new(), exe: String::new(), pid: 1, minimized: false, monitor: 1, topmost: false });
        }
        let mut shown = |p| {
            st.cfg.bar.previews = p;
            ["none", "one", "two"].map(|id| st.previewed(id, 1))
        };
        assert_eq!(shown(Previews::Always), [false, true, true]);
        assert_eq!(shown(Previews::Several), [false, false, true]);
        assert_eq!(shown(Previews::Never), [false; 3]);
    }
    #[test]
    fn an_app_wears_the_badge_of_one_of_its_windows() {
        let mut st = with(vec![]);
        let task = |id: &str, windows: &[isize]| Task { id: id.into(), windows: windows.to_vec(), pinned: true, ..Default::default() };
        let b = Bitmap::new(1, 1, vec![255; 4]);
        st.badges.insert(11, b.clone());
        assert!(st.badge(&task("a", &[10, 11])) == Some(Badge::Picture(b)));
        assert!(st.badge(&task("a", &[10])).is_none() && st.badge(&task("a", &[])).is_none());
        // An app from the Store has a number instead, also without a window.
        st.numbers.insert("shop.chat_x!app".into(), "3".into());
        assert!(st.badge(&task("Shop.Chat_x!App", &[])) == Some(Badge::Number("3".into())));
        st.cfg.bar.badges = false;
        assert!(st.badge(&task("Shop.Chat_x!App", &[])).is_none() && st.badge(&task("a", &[11])).is_none(), "switched off");
    }
    #[test]
    fn an_app_shows_the_work_that_will_take_longest() {
        let mut st = with(vec![]);
        let at = |percent| os::tray::Progress { percent, pace: os::tray::Pace::Going };
        st.progress = [(2, at(98)), (3, at(12)), (9, at(5))].into();
        let mut of = |windows: &[isize], on| {
            st.cfg.bar.badges = on;
            st.progress(&Task { id: "a".into(), windows: windows.to_vec(), pinned: false, ..Default::default() }).map(|p| p.percent)
        };
        assert_eq!((of(&[1, 2, 3], true), of(&[1, 2], true), of(&[1], true), of(&[2], false)), (Some(12), Some(98), None, None));
    }
    #[test]
    fn a_pinned_profile_is_known_without_a_window() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let p = |name: &str, icon: &str| Profile { app: "B".into(), name: name.into(), icon: icon.into(), command: "b.exe".into() };
        st.cfg.bar.profiles.insert("B.2".into(), p("Work", r"C:\2.ico"));
        assert_eq!(st.app_name("B.2"), "Work");
        assert!(st.icon("B.2").is_none() && st.wanted.borrow().contains(r"C:\2.ico"), "its own picture is asked for");
        // An open window knows better.
        st.profiles.insert("B.2".into(), p("Renamed", ""));
        assert_eq!(st.app_name("B.2"), "Renamed");
        assert!(st.icon("B.2").is_none() && st.wanted.borrow().contains("B"));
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
        assert_eq!((st.this_leaf(), st.turned(1)), (Leaf::Now, Leaf::Day));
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
        assert_eq!((st.pill(0), st.docked()), (Pill::Idle, true));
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
        for playing in [true, false] {
            st.track = Some(track("Player", playing));
            assert_eq!(st.pill(0), Pill::Media);
            // Music that is only for the panel leaves the pill alone, and is still there to open.
            st.cfg.pill.music = false;
            assert_eq!(st.pill(0), Pill::Idle);
            assert!(st.visible_track().is_some());
            st.cfg.pill.music = true;
        }
        // What the song was hiding comes out.
        st.cfg.pill.music = false;
        st.track = Some(track("Player", true));
        st.events = vec![Event { title: "Call".into(), place: String::new(), link: None, start: st.now + 600, end: st.now + 1200, all_day: false }];
        assert_eq!(st.pill(0), Pill::Next(st.now + 600, "Call".into()));
        st.cfg.pill.music = true;
        assert_eq!(st.pill(0), Pill::Media);
    }
    #[test]
    fn a_hidden_pill_comes_out_only_with_news() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        assert!(st.on_bar(Island::Pill));
        st.cfg.bar.put(Island::Pill, None);
        st.events = vec![Event { title: "Call".into(), place: String::new(), link: None, start: st.now + 600, end: st.now + 1200, all_day: false }];
        assert!(!st.on_bar(Island::Pill));
        st.volume_until = Some(Instant::now() + std::time::Duration::from_secs(60));
        assert!(st.on_bar(Island::Pill));
        st.volume_until = None;
        assert!(!st.on_bar(Island::Pill));
        // No other island has anything to say.
        st.cfg.bar.put(Island::Status, None);
        assert!(!st.on_bar(Island::Status));
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        assert_eq!(st.count(d, 3), 0);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true, link: None }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
        st.own = (0..5).map(|h| OwnEvent { title: "x".into(), start: d.at(h * 60) }).collect();
        assert_eq!([st.count(d, 3), st.count(d, 9), st.count(d.add(1), 3), st.count(d.add(2), 3)], [3, 6, 1, 0]);
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(0), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false, link: None }];
        assert_eq!(st.pill(0), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // Who has switched the calendar off does not want it in the pill either.
        st.cfg.home.calendar = false;
        assert_eq!(st.pill(0), Pill::Idle);
        st.cfg.home.calendar = true;
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
