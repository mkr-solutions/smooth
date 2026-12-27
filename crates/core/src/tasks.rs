//! Which app buttons the bar shows, and matching windows to apps.
use crate::config::AppFolder;

/// The app that is also the desktop.
pub const EXPLORER: &str = "Microsoft.Windows.Explorer";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Task {
    pub id: String,
    pub windows: Vec<isize>,
    pub pinned: bool,
    /// The apps behind this button, if it is a folder.
    pub apps: Vec<String>,
}

const FOLDER: &str = "folder:";
/// The button of a folder goes by this name.
pub fn folder_key(id: u32) -> String {
    format!("{FOLDER}{id}")
}
pub fn folder_id(key: &str) -> Option<u32> {
    key.strip_prefix(FOLDER)?.parse().ok()
}

/// Exchange the apps that are in a folder for one button, where the first of them was.
pub fn fold(tasks: Vec<Task>, folders: &[AppFolder]) -> Vec<Task> {
    let mut out: Vec<Task> = vec![];
    for t in tasks {
        let Some(f) = folders.iter().find(|f| f.apps.contains(&t.id)) else {
            out.push(t);
            continue;
        };
        let key = folder_key(f.id);
        let at = out.iter().position(|o| o.id == key).unwrap_or_else(|| {
            out.push(Task { id: key, pinned: true, ..Default::default() });
            out.len() - 1
        });
        out[at].windows.extend(t.windows);
        out[at].apps.push(t.id);
    }
    out
}

/// Put `moved` next to `mates` in the arrangement. Both keep their order among themselves.
pub fn shift(order: &mut Vec<String>, moved: &[String], mates: &[String], after: bool) {
    if moved.iter().any(|m| mates.contains(m)) || !mates.iter().any(|m| order.contains(m)) {
        return;
    }
    let (block, mut rest): (Vec<_>, Vec<_>) = std::mem::take(order).into_iter().partition(|o| moved.contains(o));
    let at = if after { rest.iter().rposition(|o| mates.contains(o)).map(|i| i + 1) } else { rest.iter().position(|o| mates.contains(o)) };
    let at = at.unwrap_or(rest.len());
    rest.splice(at..at, block);
    *order = rest;
}
/// The apps of a folder stand together, even if one was started later than others outside of it.
pub fn gather(order: &mut Vec<String>, folders: &[AppFolder]) {
    for f in folders {
        let Some(first) = order.iter().find(|o| f.apps.contains(o)).cloned() else { continue };
        let others: Vec<_> = order.iter().filter(|o| f.apps.contains(o) && **o != first).cloned().collect();
        shift(order, &others, &[first], true);
    }
}

/// `order` is the user's arrangement and survives between calls; new apps go to its end.
/// `windows` are `(window, app id)`, front to back.
pub fn arrange(order: &mut Vec<String>, pins: &[String], windows: &[(isize, String)], hidden: &[String]) -> Vec<Task> {
    let mut seen = std::collections::HashSet::new();
    order.retain(|id| (pins.contains(id) || windows.iter().any(|w| w.1 == *id)) && seen.insert(id.clone()));
    for p in pins {
        if !order.contains(p) {
            // After the pin before it, so that pins keep their order when nothing was moved.
            let i = pins.iter().position(|x| x == p).unwrap_or(0);
            let at = pins[..i].iter().rev().find_map(|q| order.iter().position(|o| o == q)).map_or(0, |x| x + 1);
            order.insert(at, p.clone());
        }
    }
    // Older windows are at the back.
    for (_, id) in windows.iter().rev() {
        if !order.contains(id) {
            order.push(id.clone());
        }
    }
    order
        .iter()
        .filter(|id| !hidden.contains(id))
        .map(|id| Task { id: id.clone(), windows: windows.iter().filter(|w| w.1 == *id).map(|w| w.0).collect(), pinned: pins.contains(id), ..Default::default() })
        .collect()
}

/// Apps that had no window and have one now.
pub fn opened<'a>(before: &'a [Task], now: &'a [Task]) -> impl Iterator<Item = &'a Task> {
    now.iter().filter(|t| !t.windows.is_empty() && !before.iter().any(|b| b.id == t.id && !b.windows.is_empty()))
}

/// The window of an app to bring forward when one of its messages is clicked: the one in use, or else the
/// one that was used last. `windows` are front to back.
pub fn to_show(windows: &[isize], active: isize) -> Option<isize> {
    windows.iter().find(|w| **w == active).or(windows.first()).copied()
}

/// What a window is called where there is little room, next to the icon of its app: its title without the name of
/// the app at its end, which the icon says already. `New Tab - Google Chrome` is `New Tab`.
pub fn short_title(title: &str, app: &str) -> String {
    let (t, a) = (title.trim(), app.trim());
    let cut = |sep: &str| {
        let i = t.rfind(sep)?;
        let last = t[i + sep.len()..].trim();
        // Chrome calls itself Google Chrome in its titles, and the other way round with others.
        let same = !last.is_empty() && !a.is_empty() && (last.eq_ignore_ascii_case(a) || last.to_lowercase().contains(&a.to_lowercase()) || a.to_lowercase().contains(&last.to_lowercase()));
        same.then(|| t[..i].trim().to_string()).filter(|s| !s.is_empty())
    };
    [" - ", " – ", " — ", " | "].into_iter().find_map(cut).unwrap_or_else(|| if t.is_empty() { a.to_string() } else { t.to_string() })
}

/// What is left of `tasks` for a screen that shows only its own windows. `pins`: whether pinned apps stay without one.
pub fn only(tasks: &[Task], pins: bool, here: impl Fn(isize) -> bool) -> Vec<Task> {
    let own = tasks.iter().map(|t| Task { id: t.id.clone(), windows: t.windows.iter().copied().filter(|w| here(*w)).collect(), pinned: t.pinned, ..Default::default() });
    own.filter(|t| !t.windows.is_empty() || pins && t.pinned).collect()
}

/// Pins first and in their order, then the rest as it was. For when the pins become known after the open windows.
pub fn pins_first(order: &mut [String], pins: &[String]) {
    order.sort_by_key(|id| pins.iter().position(|p| p == id).unwrap_or(pins.len()));
}

/// Whether a Start shortcut already lists a game found in a Steam library.
pub fn same_steam_game(id: &str, name: &str, game_id: &str, game_name: &str) -> bool {
    // The shortcut and the manifest can differ in punctuation or trailing spaces.
    if id.starts_with("steam://rungameid/") {
        id == game_id
    } else {
        name == game_name
    }
}

/// Finds the installed app a window belongs to. `apps` are `(id, program behind the shortcut)`.
pub fn match_app(aumid: &str, exe: &str, apps: &[(&str, &str)]) -> Option<usize> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    if !aumid.is_empty() {
        if let Some(i) = apps.iter().position(|a| same(a.0, aumid)) {
            return Some(i);
        }
    }
    if exe.is_empty() {
        return None;
    }
    // Folder windows do not say whose they are.
    if exe.to_lowercase().ends_with("\\explorer.exe") {
        if let Some(i) = apps.iter().position(|a| same(a.0, EXPLORER)) {
            return Some(i);
        }
    }
    if let Some(i) = apps.iter().position(|a| same(a.1, exe)) {
        return Some(i);
    }
    // Launchers that update themselves: `…\Name\Update.exe` or `…\Name\Name.exe` starts `…\Name\app-1.2\Name.exe`.
    let split = |p: &str| p.rfind('\\').map(|i| (p[..=i].to_lowercase(), p[i + 1..].to_lowercase()));
    let (dir, name) = split(exe)?;
    let same_name = apps.iter().position(|a| split(a.1).is_some_and(|(d, n)| (n == "update.exe" || n == name) && dir.starts_with(&d)));
    // Games are below the folder of Steam, but they are not Steam.
    if same_name.is_some() || dir.contains("\\steamapps\\") {
        return same_name;
    }
    // Programs that leave their windows to a helper further down: `…\Steam.exe` to `…\bin\steamwebhelper.exe`,
    // `…\Name.Launcher.exe` to `…\v1.2\Name.Client.exe`.
    apps.iter().position(|a| {
        split(a.1).is_some_and(|(d, n)| {
            let own = n.trim_end_matches(".exe").trim_end_matches("launcher").trim_end_matches(['.', '-', '_', ' ']);
            own.len() > 2 && name.starts_with(own) && dir.len() > d.len() && dir.starts_with(&d)
        })
    })
}

/// Which task owns a media session? Each window supplies (task, app id, executable).
/// Some players publish only a file name. Two browser profiles can share that file.
pub fn media_owner<'a>(source: &str, windows: impl Iterator<Item = (&'a str, &'a str, &'a str)> + Clone) -> Option<&'a str> {
    if source.is_empty() {
        return None;
    }
    let same = |s: &str| source.eq_ignore_ascii_case(s);
    let mut exact = windows.clone().filter_map(|(task, app, _)| (same(app) || same(task)).then_some(task));
    if let Some(first) = exact.next() {
        return exact.all(|id| id == first).then_some(first);
    }
    let file = source.rsplit_once('.').is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("exe"));
    let mut by_exe = windows.filter_map(|(task, _, exe)| (same(exe) || file && exe.rsplit('\\').next().is_some_and(same)).then_some(task));
    let first = by_exe.next()?;
    by_exe.all(|id| id == first).then_some(first)
}

/// Something pinned to the Windows taskbar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shortcut {
    pub id: String,
    /// What it starts, if that is all it does. With arguments it can be anything the program does, such as a web
    /// page in a window of its own or one profile of a browser.
    pub program: String,
    /// The file of the shortcut.
    pub file: String,
}

/// The pins, with those that cannot be started exchanged for the app they stand for. That is a helper pinned
/// from its window, or a name that only the shortcut on the taskbar uses. If the program is in no list of apps, it
/// goes by its path, and if there is more to it than the program, by the shortcut. A pin that nobody recognises
/// stays as it is.
pub fn mend(pins: &[String], shortcuts: &[Shortcut], apps: &[(&str, &str)]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for p in pins {
        let known = apps.iter().any(|a| a.0 == p);
        let shortcut = shortcuts.iter().find(|s| s.id == *p);
        let exe = if p.contains(":\\") { p } else { shortcut.map_or("", |s| &s.program) };
        let app = if known { None } else { match_app("", exe, apps) };
        let id = match app {
            Some(i) => apps[i].0,
            None if known || apps.is_empty() => p,
            None if exe.is_empty() => shortcut.map_or(p, |s| &s.file),
            None => exe,
        };
        let id = id.to_string();
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// A window that names itself like a shortcut on the taskbar belongs to that one: it is how the profiles of a browser
/// stay apart. Apps in the list keep their own names.
pub fn own_shortcut<'a>(aumid: &str, shortcuts: &'a [Shortcut], apps: &[(&str, &str)]) -> Option<&'a str> {
    let s = shortcuts.iter().find(|s| !aumid.is_empty() && s.id.eq_ignore_ascii_case(aumid))?;
    (s.program.is_empty() && !s.file.is_empty() && !apps.iter().any(|a| a.0.eq_ignore_ascii_case(aumid))).then_some(&s.file)
}

/// The pin a window belongs to, if the name found for it is not that of a pin. A shortcut on the bar goes by its
/// file when it is more than a program, while its window is found under the name both share: then there were two
/// buttons for one thing. Only where exactly one pinned shortcut has that name; never by the program alone, which
/// the profiles of a browser share.
pub fn pin_of<'a>(found: &str, aumid: &str, pins: &'a [String], shortcuts: &[Shortcut]) -> Option<&'a str> {
    let same = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);
    if let Some(p) = pins.iter().find(|p| same(p, found)) {
        return Some(p).filter(|p| *p != found).map(|p| p.as_str());
    }
    let named = |p: &&String| shortcuts.iter().any(|s| same(&s.file, p) && (same(&s.id, found) || same(&s.id, aumid)));
    let mut of = pins.iter().filter(named);
    let first = of.next()?;
    of.next().is_none().then_some(first.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }
    fn ids(t: &[Task]) -> String {
        t.iter().map(|t| t.id.as_str()).collect()
    }
    #[test]
    fn a_title_is_short_without_the_name_of_its_app() {
        assert_eq!(short_title("New Tab - Google Chrome", "Google Chrome"), "New Tab");
        assert_eq!(short_title("New Tab - Google Chrome", "Chrome"), "New Tab");
        assert_eq!(short_title("notes.txt – Notepad", "Notepad"), "notes.txt");
        assert_eq!(short_title("Inbox - a - b - Mail", "Mail"), "Inbox - a - b");
        // Only the app at the end is cut, and never everything.
        assert_eq!(short_title("Chrome - how to", "Chrome"), "Chrome - how to");
        assert_eq!(short_title("Spotify Premium", "Spotify"), "Spotify Premium");
        assert_eq!(short_title(" - Notepad", "Notepad"), "- Notepad");
        assert_eq!(short_title("", "Notepad"), "Notepad");
        assert_eq!(short_title("Ünïcode — Äpp", "äpp"), "Ünïcode");
    }

    #[test]
    fn steam_shortcuts_can_have_different_titles() {
        let id = "steam://rungameid/10";
        assert!(same_steam_game(id, "Game", id, "Game "));
        assert!(same_steam_game(id, "Game Edition", id, "Game: Edition"));
    }
    #[test]
    fn steam_games_can_share_a_title() {
        assert!(!same_steam_game("steam://rungameid/10", "Game", "steam://rungameid/20", "Game"));
    }
    #[test]
    fn shortcuts_without_a_steam_id_still_match_by_name() {
        let id = "steam://rungameid/10";
        assert!(same_steam_game("Shortcut", "Game", id, "Game"));
        assert!(!same_steam_game("Shortcut", "Other", id, "Game"));
    }
    #[test]
    fn a_message_shows_the_window_in_use() {
        assert_eq!(to_show(&[], 7), None);
        assert_eq!(to_show(&[1, 2], 7), Some(1));
        // Already in front: that one stays, instead of the next one coming or it being put away.
        assert_eq!(to_show(&[1], 1), Some(1));
        assert_eq!(to_show(&[1, 2], 2), Some(2));
    }
    #[test]
    fn apps_that_were_opened() {
        let t = |id: &str, windows: &[isize]| Task { id: id.into(), windows: windows.to_vec(), ..Default::default() };
        let before = [t("a", &[]), t("b", &[1]), t("c", &[2])];
        let now = [t("a", &[3]), t("b", &[1, 4]), t("c", &[]), t("d", &[5]), t("e", &[])];
        assert_eq!(opened(&before, &now).map(|t| t.id.as_str()).collect::<String>(), "ad");
        assert_eq!(opened(&now, &now).count(), 0);
    }
    #[test]
    fn pins_first_then_open_ones() {
        let mut o = vec![];
        let w = [(1, "x".to_string()), (2, "b".into()), (3, "y".into()), (4, "x".into())];
        let t = arrange(&mut o, &s(&["a", "b"]), &w, &[]);
        assert_eq!(ids(&t), "abxy");
        assert_eq!((t[2].windows.as_slice(), t[2].pinned, t[0].windows.len()), (&[1, 4][..], false, 0));
        // Moved by the user: the arrangement holds, a closed app leaves, a new pin finds its place.
        o = s(&["x", "a", "b", "y"]);
        let t = arrange(&mut o, &s(&["a", "c", "b"]), &w[..2], &[]);
        assert_eq!(ids(&t), "xacb");
        assert_eq!(ids(&arrange(&mut o, &s(&["a"]), &w, &s(&["x"]))), "aby");
    }
    fn folder(id: u32, apps: &[&str]) -> AppFolder {
        AppFolder { id, name: String::new(), apps: s(apps) }
    }
    #[test]
    fn a_folder_stands_where_its_first_app_was() {
        let w = [(1, "x".to_string()), (2, "b".into()), (3, "d".into())];
        let all = arrange(&mut vec![], &s(&["a", "b", "c", "d"]), &w, &[]);
        let folders = [folder(7, &["d", "b"]), folder(8, &["gone"])];
        let v = fold(all.clone(), &folders);
        assert_eq!(v.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["a", "folder:7", "c", "x"]);
        assert_eq!((v[1].apps.clone(), v[1].windows.clone(), v[1].pinned), (s(&["b", "d"]), vec![2, 3], true));
        assert!(v.iter().filter(|t| t.id != "folder:7").all(|t| t.apps.is_empty()));
        assert_eq!(fold(all.clone(), &[]), all);
        assert_eq!([folder_id("folder:7"), folder_id("folder:x"), folder_id("a")], [Some(7), None, None]);
    }
    #[test]
    fn buttons_move_with_all_that_is_in_them() {
        let after = |moved: &[&str], mates: &[&str], after| {
            let mut o = s(&["a", "b", "c", "d", "e"]);
            shift(&mut o, &s(moved), &s(mates), after);
            o.concat()
        };
        assert_eq!(after(&["a"], &["c"], true), "bcade");
        assert_eq!(after(&["d", "b"], &["e"], true), "acebd");
        assert_eq!(after(&["e"], &["b", "c"], false), "aebcd");
        assert_eq!(after(&["a"], &["b", "c"], true), "bcade");
        // Nothing is lost when it makes no sense.
        assert_eq!(after(&["a"], &["a", "b"], true), "abcde");
        assert_eq!(after(&["a"], &["x"], true), "abcde");
        assert_eq!(after(&["x"], &["b"], true), "abcde");
        let mut o = s(&["a", "b", "c", "d", "e"]);
        gather(&mut o, &[folder(1, &["e", "b"]), folder(2, &["x"]), folder(3, &["c"])]);
        assert_eq!(o.concat(), "abecd");
    }
    #[test]
    fn a_screen_with_only_its_own_windows() {
        let w = [(1, "x".to_string()), (2, "b".into()), (3, "y".into()), (4, "x".into())];
        let all = arrange(&mut vec![], &s(&["a", "b"]), &w, &[]);
        let there = only(&all, false, |h| h == 3 || h == 4);
        assert_eq!(ids(&there), "xy");
        assert_eq!(there[0].windows, [4], "not the one on the other screen");
        let main = only(&all, true, |h| h == 1);
        assert_eq!((ids(&main).as_str(), main[1].windows.len()), ("abx", 0), "pins stay, without a mark");
    }
    #[test]
    fn a_helper_belongs_to_its_app() {
        let apps = [("Steam", r"C:\Steam\steam.exe"), ("Vpn", r"C:\P\Vpn\Vpn.Launcher.exe"), ("Go", r"C:\P\go.exe")];
        assert_eq!(match_app("", r"C:\Steam\bin\cef\steamwebhelper.exe", &apps), Some(0));
        assert_eq!(match_app("", r"C:\P\Vpn\v5.1\Vpn.Client.exe", &apps), Some(1));
        assert_eq!(match_app("", r"C:\Steam\steamapps\common\World\steamworld.exe", &apps), None, "a game is not Steam");
        assert_eq!(match_app("", r"C:\Steam\steamreport.exe", &apps), None, "next to the app, not below it");
        assert_eq!(match_app("", r"C:\P\Other\gopher.exe", &apps), None, "too short a name to go by");
    }
    #[test]
    fn pins_that_cannot_be_started_are_exchanged() {
        let apps = [("Edge", r"C:\Edge\msedge.exe"), ("Steam", r"C:\Steam\steam.exe"), ("Vpn", r"C:\P\Vpn\Vpn.Launcher.exe")];
        let shortcuts = [("Vpn.Taskbar", r"C:\P\Vpn\Vpn.Launcher.exe"), ("Only.Pinned", r"D:\only.exe"), ("Edge", r"C:\old.exe")];
        let shortcuts = shortcuts.map(|(id, exe)| Shortcut { id: id.into(), program: exe.into(), file: format!(r"C:\Pins\{id}.lnk") });
        let pins = s(&["Edge", r"C:\Steam\bin\cef\steamwebhelper.exe", "Vpn.Taskbar", "Gone", r"C:\other.exe", "Steam", "Only.Pinned"]);
        let good = mend(&pins, &shortcuts, &apps);
        assert_eq!(good, s(&["Edge", "Steam", "Vpn", "Gone", r"C:\other.exe", r"D:\only.exe"]));
        assert_eq!(mend(&good, &shortcuts, &apps), good);
        assert_eq!(mend(&pins, &shortcuts, &[]), pins, "before the apps are known");
    }
    #[test]
    fn a_window_goes_to_the_shortcut_that_is_pinned_for_it() {
        let link = |id: &str, file: &str| Shortcut { id: id.into(), program: String::new(), file: file.into() };
        let shortcuts = [link("Chat.App", r"C:\Pins\Chat.lnk"), link("Browser", r"C:\Pins\Browser.lnk"), link("Browser", r"C:\Pins\Work.lnk")];
        let pins = s(&[r"C:\Pins\Chat.lnk", "Edit", r"C:\Pins\Browser.lnk"]);
        // Found by its program, pinned by its shortcut: one button.
        assert_eq!(pin_of(r"C:\Chat\chat.exe", "Chat.App", &pins, &shortcuts), Some(r"C:\Pins\Chat.lnk"));
        assert_eq!(pin_of("chat.app", "", &pins, &shortcuts), Some(r"C:\Pins\Chat.lnk"));
        // A pin of its own stays, and so does what is not pinned at all.
        assert_eq!(pin_of("Edit", "Edit", &pins, &shortcuts), None);
        assert_eq!(pin_of("edit", "", &pins, &shortcuts), Some("Edit"), "only the letters differ");
        assert_eq!(pin_of(r"C:\Other\other.exe", "", &pins, &shortcuts), None);
        // Two pinned shortcuts with one name: nobody can say which.
        let both = s(&[r"C:\Pins\Browser.lnk", r"C:\Pins\Work.lnk"]);
        assert_eq!(pin_of("Browser", "Browser", &both, &shortcuts), None);
        assert_eq!(pin_of("Browser", "Browser", &pins, &shortcuts), Some(r"C:\Pins\Browser.lnk"));
    }
    #[test]
    fn profiles_of_a_browser_stay_apart() {
        let apps = [("Browser", r"C:\B\browser.exe")];
        let own = |n: u8| Shortcut { id: format!("Browser.UserData.Profile{n}"), program: String::new(), file: format!(r"C:\Pins\{n}\Browser.lnk") };
        let shortcuts = [own(1), own(2), Shortcut { id: "Browser".into(), program: String::new(), file: r"C:\Pins\Browser.lnk".into() }];
        let pins = s(&["Browser.UserData.Profile1", "Browser", "Browser.UserData.Profile2"]);
        assert_eq!(mend(&pins, &shortcuts, &apps), s(&[r"C:\Pins\1\Browser.lnk", "Browser", r"C:\Pins\2\Browser.lnk"]));
        assert_eq!(own_shortcut("Browser.UserData.Profile2", &shortcuts, &apps), Some(r"C:\Pins\2\Browser.lnk"));
        assert_eq!(own_shortcut("Browser", &shortcuts, &apps), None, "an app of its own");
        assert_eq!(own_shortcut("", &shortcuts, &apps), None);
        assert_eq!(own_shortcut("Browser.UserData.Profile3", &shortcuts, &apps), None);
    }
    #[test]
    fn pins_that_come_late_still_lead() {
        let w = [(1, "c".to_string()), (2, "x".into()), (3, "a".into())];
        let mut o = vec![];
        arrange(&mut o, &[], &w, &[]);
        let pins = s(&["a", "b", "c"]);
        pins_first(&mut o, &pins);
        assert_eq!(ids(&arrange(&mut o, &pins, &w, &[])), "abcx");
    }
    #[test]
    fn media_owner_needs_one_task_even_with_several_windows() {
        let work = ("work.lnk", "Browser.Work", r"C:\Apps\Browser.exe");
        let home = ("home.lnk", "Browser.Home", work.2);
        let windows = [work, home, work];
        assert_eq!(media_owner("browser.WORK", windows.into_iter()), Some("work.lnk"));
        assert_eq!(media_owner("browser.exe", windows.into_iter()), None);
        assert_eq!(media_owner(work.2, windows.into_iter()), None);
        assert_eq!(media_owner("BROWSER.exe", [work, work].into_iter()), Some("work.lnk"));
        assert_eq!(media_owner("", [("task", "", "")].into_iter()), None);
    }

    #[test]
    fn whose_window() {
        let apps = [
            ("Brave", r"C:\Brave\brave.exe"),
            ("Discord.Discord", r"C:\L\Discord\Update.exe"),
            ("Edge", r"C:\Edge\msedge.exe"),
            ("Kit", r"C:\Windows\explorer.exe"),
            ("Microsoft.Windows.Explorer", ""),
        ];
        assert_eq!(match_app("", r"C:\Windows\Explorer.EXE", &apps), Some(4));
        assert_eq!(match_app("brave", r"C:\other.exe", &apps), Some(0));
        assert_eq!(match_app("", r"c:\edge\MSEDGE.exe", &apps), Some(2));
        assert_eq!(match_app("", r"C:\L\Discord\app-1.0\Discord.exe", &apps), Some(1));
        let apps = [("Discord.Discord", r"C:\L\Discord\Discord.exe")];
        assert_eq!(match_app("", r"C:\L\discord\app-1.0\Discord.exe", &apps), Some(0));
        assert_eq!(match_app("", r"C:\L\Discord\app-1.0\Tool.exe", &apps), None);
        assert_eq!(match_app("Unknown", r"C:\L\tool.exe", &apps), None);
        assert_eq!(match_app("", "", &[("a", "")]), None);
    }
}
