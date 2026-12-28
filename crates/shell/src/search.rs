//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::{calc, convert, quickadd, search};

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char)] = &[
    ("Display", "ms-settings:display", g::SCREEN),
    ("Sound", "ms-settings:sound", g::SPEAKER),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "ms-settings:network", g::NETWORK),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "ms-settings:startupapps", g::APPS),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART),
    ("Power and sleep", "ms-settings:powersleep", g::POWER),
    ("Storage", "ms-settings:storagesense", g::DISK),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "ms-settings:printers", g::FILE),
    ("Accounts", "ms-settings:yourinfo", g::PERSON),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "windowsdefender:", g::SHIELD),
    ("Night light", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "ms-settings:taskbar", g::APPS),
    ("About this PC", "ms-settings:about", g::INFO),
];

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::pinned(st).iter().any(|p| p == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
pub fn file_hit(f: &smooth_platform::files::Hit) -> Hit {
    let dir = std::path::Path::new(&f.path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let mut h = hit(&f.name, &dir, IconRef::File(f.path.clone()), if f.folder { tr("Folder") } else { tr("File") }, Act::Url(f.path.clone()), 60);
    h.more = vec![(g::FOLDER, tr("Show in folder"), Act::Reveal(f.path.clone())), (g::COPY, tr("Copy the path"), Act::Copy(f.path.clone()))];
    if !f.folder {
        h.more.insert(0, (g::PICTURE, tr("Preview"), Act::Peek(f.path.clone())));
    }
    h
}
/// What Smooth itself does when asked by name: the name in English, and the result.
fn commands(st: &State) -> Vec<(&'static str, Hit)> {
    let all: [(&'static str, char, Act); 16] = [
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Hibernate", g::HIBERNATE, Act::Session(Session::Hibernate)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Task Manager", g::SPEED, Act::Url("taskmgr.exe".into())),
        ("Weather", g::SUN, Act::Open(What::Weather)),
        ("Command palette", g::SEARCH, Act::Open(What::Palette)),
        ("All windows", g::APPS, Act::Overview(None)),
    ];
    let there = |name: &str| match name {
        "Weather" => st.weather.is_some(),
        "Hibernate" => st.hibernate,
        _ => true,
    };
    all.into_iter().filter(|c| there(c.0)).map(|(name, glyph, act)| (name, hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, 0))).collect()
}
fn setting(name: &'static str, url: &str, glyph: char, score: i32) -> Hit {
    hit(tr(name), tr("Windows settings"), IconRef::Glyph(glyph), tr("Settings"), Act::Url(url.to_string()), score)
}
fn profile_hit(st: &State, p: &smooth_core::palette::Profile) -> Hit {
    let icon = st.apps.iter().find(|a| is_terminal(&a.id)).map_or(IconRef::Glyph(g::TERMINAL), |a| IconRef::App(a.id.clone()));
    let mut h = hit(&p.name, &p.about, icon, tr("Profile"), Act::Profile(p.args(), false), 0);
    h.more = vec![(g::SHIELD, tr("As administrator"), Act::Profile(p.args(), true))];
    h
}

/// The place of what the user gave a short name to: before everything that is only found.
pub const NAMED: i32 = 2000;
/// What a result is remembered by: for how often it is opened, and for a short name of the user's own. Nothing
/// for what is different every time, such as a sum or a search of the web.
pub fn habit_key(h: &Hit) -> Option<String> {
    match (&h.act, &h.icon) {
        (Act::Launch(id), _) => Some(id.clone()),
        // A terminal that asks which profile is still the terminal.
        (Act::Sub(Sub::Terminal), IconRef::App(id)) => Some(id.clone()),
        (Act::Profile(with, _), _) => Some(format!("wt {with}")),
        (Act::Url(u), _) if !u.starts_with("http") => Some(u.clone()),
        (Act::Open(w), _) => Some(format!("open:{w:?}")),
        (Act::Session(s), _) => Some(format!("session:{s:?}")),
        (Act::Overview(None), _) => Some("overview".into()),
        _ => None,
    }
}
/// What is opened often comes sooner.
pub fn learned(st: &State, h: &mut Hit) {
    if st.cfg.search.learn {
        if let Some(k) = habit_key(h) {
            h.score += st.habits.bonus(&k, st.now.div_euclid(86_400));
        }
    }
}
/// The result that is remembered under this, if it is still there.
pub fn named(st: &State, key: &str, score: i32) -> Option<Hit> {
    let mut h = if st.apps.iter().any(|a| a.id == key) {
        app_hit(st, key, 0)
    } else if let Some(p) = st.profiles.iter().find(|p| format!("wt {}", p.args()) == key) {
        profile_hit(st, p)
    } else if let Some((name, url, glyph)) = PAGES.iter().find(|p| p.1 == key) {
        setting(name, url, *glyph, 0)
    } else if let Some((_, h)) = commands(st).into_iter().find(|c| habit_key(&c.1).as_deref() == Some(key)) {
        h
    } else if key.contains(":\\") {
        file_hit(&smooth_platform::files::Hit { name: key.rsplit('\\').next().unwrap_or(key).into(), path: key.into(), folder: false })
    } else {
        return None;
    };
    h.score = score;
    Some(h)
}
fn nameable(st: &State, h: &Hit) -> bool {
    habit_key(h).is_some_and(|k| named(st, &k, 0).is_some())
}
/// Whether a result has a page of further things to do: what it brings along, or a short name to give it.
pub fn has_more(st: &State, h: &Hit) -> bool {
    !matches!(st.pages.last(), Some(Sub::More(_) | Sub::Name(_))) && (!h.more.is_empty() || nameable(st, h))
}
/// The page where a short name is typed: what Enter does with it, and the names there are to take away.
fn naming(st: &State, h: &Hit, typed: &str) -> Vec<Hit> {
    let Some(key) = habit_key(h) else { return vec![] };
    let name = typed.trim().to_lowercase();
    let mut v = vec![];
    if !name.is_empty() {
        // A name that is taken goes to this one.
        let other = st.cfg.search.names.get(&name).filter(|k| **k != key).and_then(|k| named(st, k, 0));
        let sub = other.map_or(h.title.clone(), |o| tr("Until now: {}").replace("{}", &o.title));
        v.push(hit(&tr("Call it {}").replace("{}", &name), &sub, h.icon.clone(), "", Act::SetName(name, key.clone()), 0));
    }
    for n in st.cfg.search.names.iter().filter(|n| *n.1 == key).map(|n| n.0) {
        v.push(hit(&tr("Forget the name {}").replace("{}", n), &h.title, IconRef::Glyph(g::DELETE), "", Act::SetName(n.clone(), String::new()), 0));
    }
    v
}

/// Everything that can be answered at once. Files arrive later, from `file_hit`.
pub fn results(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if q.is_empty() {
        return vec![];
    }
    let mut v = vec![];
    let comma = smooth_platform::util::decimal_comma();
    if let Some(x) = calc::eval(q, comma) {
        let s = calc::show(x);
        v.push(hit(&s, q, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000));
    }
    let joiners: Vec<&str> = smooth_core::i18n::words().iter().flat_map(|w| w.into.iter().copied()).collect();
    if let Some(a) = convert::parse(q, comma, &joiners).and_then(|a| convert::answer(&a, st.cfg.search.money.then_some(&st.rates))) {
        v.push(hit(&a.title, &a.from, IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(a.copy), 995));
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    if let Some(s) = quickadd::timer(q) {
        v.push(hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990));
    }
    if let Some((name, url)) = search::shortcut(q) {
        v.push(hit(&format!("{}: {}", name, words[1..].join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950));
    }
    for a in &st.apps {
        if let Some(s) = search::score(q, &a.name) {
            // Something already open or pinned is more likely to be meant.
            let known = st.tasks.iter().any(|t| t.id == a.id) as i32 * 25;
            v.push(app_hit(st, &a.id, s + known));
        }
    }
    for (name, mut h) in commands(st) {
        if let Some(s) = search::score(q, &h.title).max(search::score(q, name)) {
            h.score = s - 30;
            v.push(h);
        }
    }
    for (name, url, glyph) in PAGES {
        if let Some(s) = search::score(q, tr(name)).max(search::score(q, name)) {
            v.push(setting(name, url, *glyph, s - 45));
        }
    }
    for w in &st.wins {
        if q.chars().count() >= 3 {
            if let Some(s) = search::score(q, &w.title).filter(|s| *s > 100) {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                v.push(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 70));
            }
        }
    }
    if let Some(u) = search::as_url(q) {
        v.push(hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940));
    }
    let e = st.cfg.search.engine;
    v.push(hit(q, &tr("Search with {}").replace("{}", e.name()), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(e.url(q)), 40));
    v.iter_mut().for_each(|h| learned(st, h));
    // A short name of the user's own is the first answer, whatever else it is the beginning of.
    if let Some(h) = st.cfg.search.names.get(&q.to_lowercase()).and_then(|key| named(st, key, NAMED)) {
        let key = habit_key(&h);
        v.retain(|x| habit_key(x) != key);
        v.push(h);
    }
    sort(&mut v);
    v
}
pub fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(a.title.len().cmp(&b.title.len())));
}
/// A terminal, which has profiles to choose from before it opens.
fn is_terminal(id: &str) -> bool {
    id.starts_with("Microsoft.WindowsTerminal")
}
/// What a page of the command palette is called, and its sign.
pub fn sub_face(s: &Sub) -> (char, &'static str) {
    match s {
        Sub::Terminal => (g::TERMINAL, tr("Terminal profiles")),
        Sub::Windows => (g::WINDOW, tr("Open windows")),
        Sub::Clips => (g::STASH, tr("Clipboard")),
        Sub::Settings => (g::SETTINGS, tr("Windows settings")),
        Sub::Power => (g::POWER, tr("Power")),
        Sub::More(_) => (g::MORE, tr("More")),
        Sub::Name(_) => (g::TEXT, tr("Short name")),
    }
}
/// The pages there are to go into now.
fn subs(st: &State) -> Vec<Sub> {
    let mut v = vec![];
    if !st.profiles.is_empty() {
        v.push(Sub::Terminal);
    }
    if st.wins.iter().any(|w| !w.title.is_empty()) {
        v.push(Sub::Windows);
    }
    if st.cfg.feeds.clipboard && st.stash.shown(true).next().is_some() {
        v.push(Sub::Clips);
    }
    v.extend([Sub::Settings, Sub::Power]);
    v
}
fn sub_hit(s: Sub, score: i32) -> Hit {
    let (glyph, name) = sub_face(&s);
    hit(name, "", IconRef::Glyph(glyph), "", Act::Sub(s), score)
}
/// Everything on a page, in the order it has there.
fn page(st: &State, s: &Sub) -> Vec<Hit> {
    let with = |mut h: Hit, more: (char, &'static str, Act)| {
        h.more = vec![more];
        h
    };
    match s {
        Sub::Terminal => st.profiles.iter().map(|p| profile_hit(st, p)).collect(),
        Sub::Windows => {
            let one = |w: &smooth_platform::wins::Win| {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                with(hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), 0), (g::CLOSE, tr("Close"), Act::CloseWindow(w.hwnd)))
            };
            st.wins.iter().filter(|w| !w.title.is_empty()).map(one).collect()
        }
        Sub::Clips => {
            use crate::views::clips::{about, title};
            st.stash.shown(true).map(|i| with(hit(&title(i), &about(i), IconRef::Glyph(g::STASH), tr("Copy"), Act::StashCopy(i.id), 0), (g::DELETE, tr("Delete"), Act::StashDelete(i.id)))).collect()
        }
        Sub::Settings => PAGES.iter().map(|(name, url, glyph)| hit(tr(name), "", IconRef::Glyph(*glyph), tr("Settings"), Act::Url(url.to_string()), 0)).collect(),
        Sub::Power => {
            let all = [
                ("Lock", g::LOCK, Session::Lock),
                ("Sleep", g::MOON, Session::Sleep),
                ("Hibernate", g::HIBERNATE, Session::Hibernate),
                ("Restart", g::RESTART, Session::Restart),
                ("Shut down", g::POWER, Session::ShutDown),
                ("Sign out", g::SIGN_OUT, Session::SignOut),
            ];
            all.into_iter().filter(|c| c.2 != Session::Hibernate || st.hibernate).map(|(name, glyph, s)| hit(tr(name), "", IconRef::Glyph(glyph), tr("Command"), Act::Session(s), 0)).collect()
        }
        Sub::More(h) => {
            let rest = h.more.iter().map(|(glyph, name, act)| hit(name, "", IconRef::Glyph(*glyph), "", act.clone(), 0));
            let mut v: Vec<Hit> = std::iter::once(hit(tr("Open"), &h.title, h.icon.clone(), "", h.act.clone(), 0)).chain(rest).collect();
            if nameable(st, h) {
                let key = habit_key(h);
                let names: Vec<&str> = st.cfg.search.names.iter().filter(|n| Some(n.1) == key.as_ref()).map(|n| n.0.as_str()).collect();
                v.push(hit(tr("Short name"), &names.join(", "), IconRef::Glyph(g::TEXT), "", Act::Sub(Sub::Name(h.clone())), 0));
            }
            v
        }
        // What is typed there is the name, not a search.
        Sub::Name(_) => vec![],
    }
}
/// What the command palette lists: everything on its first page, and one kind of thing on each of the others.
pub fn listed(st: &State, query: &str) -> Vec<Hit> {
    let q = query.trim();
    if let Some(Sub::Name(h)) = st.pages.last() {
        return naming(st, h, q);
    }
    let Some(sub) = st.pages.last() else {
        let pages = subs(st);
        if q.is_empty() {
            // Before anything is typed: where one can go, and what is pinned.
            let pins = crate::views::start::pinned(st);
            return pages.into_iter().map(|s| sub_hit(s, 0)).chain(pins.iter().map(|id| app_hit(st, id, 0))).collect();
        }
        let mut v = results(st, q);
        // Not itself, and not the panel of copied things where they have a page here.
        let clips = pages.iter().any(|s| matches!(s, Sub::Clips));
        v.retain(|h| !matches!(&h.act, Act::Open(What::Palette)) && !(clips && matches!(&h.act, Act::Open(What::Clips))));
        for h in &mut v {
            // With more than one profile, a terminal asks which.
            if st.profiles.len() > 1 && matches!(&h.act, Act::Launch(id) if is_terminal(id)) {
                h.act = Act::Sub(Sub::Terminal);
            }
        }
        v.extend(pages.into_iter().filter_map(|s| Some(search::score(q, sub_face(&s).1)? - 30).map(|score| sub_hit(s, score))));
        v.extend(page(st, &Sub::Terminal).into_iter().filter_map(|mut h| {
            h.score = search::score(q, &h.title)? - 60;
            learned(st, &mut h);
            Some(h)
        }));
        sort(&mut v);
        return v;
    };
    let all = page(st, sub);
    if q.is_empty() {
        return all;
    }
    let mut v: Vec<Hit> = all
        .into_iter()
        .filter_map(|mut h| {
            h.score = search::score(q, &h.title).or_else(|| search::score(q, &h.sub))?;
            Some(h)
        })
        .collect();
    v.sort_by_key(|h| std::cmp::Reverse(h.score));
    v
}
/// A file that the index of Windows found, and not one that is there for its short name.
pub fn found(h: &Hit) -> bool {
    matches!(h.icon, IconRef::File(_)) && h.score < NAMED
}
/// The same after something changed, keeping the files that were found in the meantime.
pub fn relisted(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = listed(st, query);
    if st.pages.is_empty() && !query.trim().is_empty() {
        v.extend(previous.iter().filter(|h| found(h)).cloned());
        sort(&mut v);
    }
    v
}
/// Recompute search results after the app list changed, keeping file hits that arrived earlier.
pub fn refresh(st: &State, query: &str, previous: &[Hit]) -> Vec<Hit> {
    let mut v = results(st, query);
    if !v.is_empty() {
        v.extend(previous.iter().filter(|h| found(h)).cloned());
        sort(&mut v);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| results(&st, q)[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert_eq!(first("how tall is the eiffel tower"), "how tall is the eiffel tower");
        assert!(results(&st, "  ").is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = results(&st, "notep");
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(vec!["notepad".into()]);
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn a_terminal_asks_which_profile() {
        let mut st = state();
        st.apps.push(smooth_platform::apps::App { id: "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App".into(), name: "Terminal".into(), ..Default::default() });
        let profile = |n: &str| smooth_core::palette::Profile { name: n.into(), ..Default::default() };
        let first = |st: &State, q: &str| listed(st, q).into_iter().next().unwrap();
        // Without profiles to choose from it is an app like any other.
        assert!(matches!(first(&st, "termi").act, Act::Launch(_)));
        st.profiles = vec![profile("PowerShell")];
        assert!(matches!(first(&st, "termi").act, Act::Launch(_)));
        st.profiles.push(profile("Ubuntu"));
        assert!(matches!(first(&st, "termi").act, Act::Sub(Sub::Terminal)));
        // Start goes on opening it at once.
        assert!(matches!(results(&st, "termi")[0].act, Act::Launch(_)));
        // A profile is found by its own name as well, and on its page all of them are there, as Terminal has them.
        assert!(matches!(&first(&st, "ubun").act, Act::Profile(with, false) if with == "-p \"Ubuntu\""));
        st.pages = vec![Sub::Terminal];
        assert_eq!(listed(&st, "").iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["PowerShell", "Ubuntu"]);
        assert_eq!(listed(&st, "ubu").iter().map(|h| h.title.as_str()).collect::<Vec<_>>(), ["Ubuntu"]);
        assert!(matches!(&listed(&st, "")[0].more[..], [(_, _, Act::Profile(_, true))]));
    }
    #[test]
    fn the_palette_has_pages() {
        let mut st = state();
        let names = |st: &State, q: &str| listed(st, q).iter().map(|h| h.title.clone()).collect::<Vec<_>>();
        // Before anything is typed: where one can go. There is no terminal and no window here.
        assert_eq!(names(&st, ""), ["Windows settings", "Power"]);
        assert!(listed(&st, "").iter().all(|h| matches!(h.act, Act::Sub(_))));
        // A page is found by its name, and the palette does not offer itself.
        assert!(matches!(listed(&st, "power")[0].act, Act::Sub(Sub::Power)));
        assert!(results(&st, "command pal").iter().any(|h| matches!(h.act, Act::Open(What::Palette))));
        assert!(!listed(&st, "command pal").iter().any(|h| matches!(h.act, Act::Open(What::Palette))));
        // On a page there is only what belongs there, and typing narrows it down.
        st.pages = vec![Sub::Power];
        assert_eq!(names(&st, ""), ["Lock", "Sleep", "Restart", "Shut down", "Sign out"]);
        assert_eq!(names(&st, "sl"), ["Sleep"]);
        assert!(names(&st, "notepad").is_empty());
        // What else can be done with a result is a page too, with the result itself first.
        st.pages.clear();
        let notepad = listed(&st, "notep").remove(0);
        st.pages = vec![Sub::More(Box::new(notepad.clone()))];
        let more = listed(&st, "");
        assert_eq!(more.len(), notepad.more.len() + 2);
        assert!(matches!(&more[0].act, Act::Launch(id) if id == "notepad") && more[0].sub == "Notepad");
        assert!(matches!(&more.last().unwrap().act, Act::Sub(Sub::Name(_))));
        // Files that were found stay when the list is made again, but only where everything is searched.
        st.pages.clear();
        let file = file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false });
        assert!(relisted(&st, "notes", std::slice::from_ref(&file)).iter().any(|h| matches!(h.icon, IconRef::File(_))));
        st.pages = vec![Sub::Settings];
        assert!(!relisted(&st, "notes", &[file]).iter().any(|h| matches!(h.icon, IconRef::File(_))));
    }
    #[test]
    fn what_is_opened_often_comes_first() {
        let mut st = state();
        let first = |st: &State, q: &str| results(st, q)[0].title.clone();
        // Both begin with these letters, and the shorter name wins.
        assert_eq!(first(&st, "not"), "Notion");
        let day = st.now.div_euclid(86_400);
        let notepad = results(&st, "notep").remove(0);
        for _ in 0..3 {
            st.habits.used(&habit_key(&notepad).unwrap(), day);
        }
        assert_eq!(first(&st, "not"), "Notepad");
        // Not where that is not wanted, and never over what was typed in full.
        assert_eq!(first(&st, "notion"), "Notion");
        st.cfg.search.learn = false;
        assert_eq!(first(&st, "not"), "Notion");
        // A sum and a search of the web are different every time, and are not remembered.
        assert!(results(&st, "2+2").iter().all(|h| h.kind != "Result" || habit_key(h).is_none()));
        assert!(habit_key(results(&st, "zzzz").last().unwrap()).is_none());
        assert_eq!(habit_key(&results(&st, "shut")[0]).as_deref(), Some("session:ShutDown"));
    }
    #[test]
    fn a_short_name_finds_what_it_was_given_to() {
        let mut st = state();
        st.profiles = vec![smooth_core::palette::Profile { name: "Ubuntu".into(), ..Default::default() }, smooth_core::palette::Profile { name: "PowerShell".into(), ..Default::default() }];
        let ubuntu = listed(&st, "ubun").remove(0);
        let key = habit_key(&ubuntu).unwrap();
        // Its page says what Enter will do, and nothing before a name is typed.
        st.pages = vec![Sub::Name(Box::new(ubuntu.clone()))];
        assert!(listed(&st, "").is_empty());
        let call = listed(&st, " UB ").remove(0);
        assert!(matches!(&call.act, Act::SetName(name, to) if name == "ub" && *to == key));
        st.cfg.search.names.insert("ub".into(), key.clone());
        assert!(matches!(&listed(&st, "").last().unwrap().act, Act::SetName(name, to) if name == "ub" && to.is_empty()));
        // The name is the first answer in both searches, though it is the beginning of nothing.
        st.pages.clear();
        assert!(matches!(&listed(&st, "ub")[0].act, Act::Profile(with, false) if with == "-p \"Ubuntu\""));
        assert!(matches!(&results(&st, "UB")[0].act, Act::Profile(..)));
        // An app that has one is not listed twice, and a name for something that is gone finds nothing.
        st.cfg.search.names.insert("n".into(), "notepad".into());
        let n = results(&st, "n");
        assert!(matches!(&n[0].act, Act::Launch(id) if id == "notepad") && n.iter().filter(|h| h.title == "Notepad").count() == 1);
        st.cfg.search.names.insert("gone".into(), "no such app".into());
        assert!(!results(&st, "gone").iter().any(|h| h.score == NAMED));
        // A file with a name stays when the list is made again, once.
        st.cfg.search.names.insert("todo".into(), r"C:\notes.txt".into());
        let first = results(&st, "todo");
        assert!(first[0].score == NAMED && !found(&first[0]));
        assert_eq!(refresh(&st, "todo", &first).iter().filter(|h| h.title == "notes.txt").count(), 1);
        // Settings of Windows, commands and files can have one too.
        for key in ["ms-settings:display", "session:Lock", "open:Clips", r"C:\notes.txt"] {
            assert!(named(&st, key, 0).is_some(), "{key}");
        }
        assert!(has_more(&st, &named(&st, "ms-settings:display", 0).unwrap()));
        st.pages = vec![Sub::More(Box::new(ubuntu))];
        assert!(listed(&st, "").iter().all(|h| !has_more(&st, h)));
    }
    #[test]
    fn units_are_converted_and_money_only_when_asked_to() {
        let mut st = state();
        let first = |st: &State, q: &str| results(st, q)[0].title.clone();
        assert_eq!(first(&st, "10 km in miles"), "6.2137 mi");
        assert_eq!(first(&st, "72 f"), "22.2222 °C");
        st.rates = smooth_core::convert::Rates::read("<Cube time='2026-12-24'><Cube currency='USD' rate='1.25'/></Cube>", 0).unwrap();
        assert_ne!(first(&st, "10 usd in eur"), "8.00 EUR");
        st.cfg.search.money = true;
        assert_eq!(first(&st, "10 usd in eur"), "8.00 EUR");
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(results(&state(), "zzzz").iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn refresh_drops_uninstalled_apps_and_keeps_files() {
        let mut st = state();
        let mut prev = results(&st, "notep");
        prev.push(file_hit(&smooth_platform::files::Hit { name: "notes.txt".into(), path: r"C:\notes.txt".into(), folder: false }));
        st.apps.retain(|a| a.id != "notepad");
        let after = refresh(&st, "notep", &prev);
        assert!(!after.iter().any(|h| matches!(&h.act, Act::Launch(id) if id == "notepad")));
        assert!(after.iter().any(|h| matches!(&h.icon, IconRef::File(p) if p == r"C:\notes.txt")));
    }
}
