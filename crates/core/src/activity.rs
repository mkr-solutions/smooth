//! What other programs show in the island: something that is going on, and how far it is. Also what our own watching
//! finds for them: a download, the last line of a script.

/// How long one stays without news of it, in seconds.
pub const KEEP: i64 = 600;
/// More than this are not kept: the oldest goes.
pub const MOST: usize = 8;
const TEXT: usize = 80;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Activity {
    pub id: String,
    pub title: String,
    pub text: String,
    /// 0 – 1, if it is known how far it is.
    pub progress: Option<f32>,
    /// An app, or the path of a program or a picture. Empty: none.
    pub icon: String,
    /// What a click opens: an address, a file, a program.
    pub open: String,
    /// Local seconds at which what it counts down to happens.
    pub until: Option<i64>,
    /// Local seconds after which it is gone.
    pub ends: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Show(Activity),
    End(String),
}

/// One `key=value` on each line: `id`, `title`, `text`, `progress` (`0.4` or `40%`), `icon`, `open`, `countdown` (seconds
/// from now), `seconds` (how long it stays), and the word `end` to take it away.
pub fn parse(text: &str, now: i64) -> Result<Change, &'static str> {
    let mut a = Activity { ends: now + KEEP, ..Default::default() };
    let mut end = false;
    let short = |v: &str| v.trim().chars().filter(|c| !c.is_control()).take(TEXT).collect::<String>();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (key, val) = line.split_once('=').unwrap_or((line, ""));
        match key.trim().to_ascii_lowercase().as_str() {
            "id" => a.id = short(val),
            "title" => a.title = short(val),
            "text" => a.text = short(val),
            "progress" => {
                let v = val.trim();
                let n = match v.strip_suffix('%') {
                    Some(p) => p.trim().parse::<f32>().map(|x| x / 100.0),
                    None => v.parse::<f32>(),
                };
                a.progress = Some(n.ok().filter(|x| x.is_finite()).ok_or("progress is a number from 0 to 1, or a percentage")?.clamp(0.0, 1.0));
            }
            "icon" => a.icon = val.trim().trim_matches('"').chars().take(400).collect(),
            "open" => a.open = val.trim().trim_matches('"').chars().take(2000).collect(),
            "countdown" => a.until = Some(now + val.trim().parse::<i64>().ok().filter(|s| (0..=86_400 * 7).contains(s)).ok_or("countdown is a number of seconds")?),
            "seconds" => a.ends = now + val.trim().parse::<i64>().ok().filter(|s| *s > 0).ok_or("seconds is a number above 0")?.min(86_400),
            "end" => end = true,
            _ => return Err("only id, title, text, progress, icon, open, countdown, seconds and end are known"),
        }
    }
    if a.id.is_empty() {
        return Err("an id is needed, to change it or end it later");
    }
    if end {
        return Ok(Change::End(a.id));
    }
    if a.title.is_empty() {
        return Err("a title is needed");
    }
    // A countdown that is over has nothing left to say.
    if let Some(t) = a.until {
        a.ends = a.ends.min(t.max(now + 1));
    }
    Ok(Change::Show(a))
}

/// What is new comes first; what is known keeps its place.
pub fn apply(list: &mut Vec<Activity>, c: Change) {
    match c {
        Change::End(id) => list.retain(|a| a.id != id),
        Change::Show(a) => match list.iter_mut().find(|x| x.id == a.id) {
            Some(x) => *x = a,
            None => {
                list.insert(0, a);
                list.truncate(MOST);
            }
        },
    }
}

/// Take away those whose time is over. Whether any went.
pub fn expire(list: &mut Vec<Activity>, now: i64) -> bool {
    let n = list.len();
    list.retain(|a| a.ends > now);
    list.len() != n
}

/// When the next of them is over, if any.
pub fn next_end(list: &[Activity]) -> Option<i64> {
    list.iter().map(|a| a.ends).min()
}

/// A line as the user writes it for a button, as the program to start and what to pass to it. An address, or a path
/// that is there even with spaces in it, is all program.
pub fn command(line: &str, exists: impl Fn(&str) -> bool) -> (String, String) {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix('"') {
        if let Some((program, args)) = rest.split_once('"') {
            return (program.to_string(), args.trim().to_string());
        }
    }
    if line.contains("://") || exists(line) {
        return (line.to_string(), String::new());
    }
    match line.split_once(char::is_whitespace) {
        Some((program, args)) => (program.to_string(), args.trim().to_string()),
        None => (line.to_string(), String::new()),
    }
}

/// What a script says: its last line that has something on it, without what a terminal would do with it.
pub fn last_line(out: &str) -> String {
    let line = out.lines().rev().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    line.chars().filter(|c| !c.is_control()).take(60).collect()
}

/// What a browser calls a file while it is still coming, and what it will be called: `film.mkv.crdownload` → `film.mkv`.
pub fn download(file: &str) -> Option<&str> {
    let lower = file.to_ascii_lowercase();
    let cut = [".crdownload", ".part", ".partial", ".opdownload", ".download"].into_iter().find(|e| lower.ends_with(e))?;
    let name = &file[..file.len() - cut.len()];
    // Chrome begins with a name of its own making, before it knows the real one.
    (!name.is_empty() && !lower.starts_with("unconfirmed ")).then_some(name)
}

/// `1.4 GB`, `320 MB`, `12 KB`.
pub fn size(bytes: u64) -> String {
    let b = bytes as f64;
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1024..=1_048_575 => format!("{:.0} KB", b / 1024.0),
        1_048_576..=1_073_741_823 => format!("{:.0} MB", b / 1_048_576.0),
        _ => format!("{:.1} GB", b / 1_073_741_824.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_says_what_it_does() {
        let Ok(Change::Show(a)) = parse("id=build\ntitle= Building \ntext=3 of 10\nprogress=30%\nopen=\"https://example.com/x=y\"\nseconds=20", 1000) else { panic!() };
        assert_eq!((a.id.as_str(), a.title.as_str(), a.text.as_str()), ("build", "Building", "3 of 10"));
        assert_eq!(a.progress, Some(0.3));
        assert_eq!(a.open, "https://example.com/x=y");
        assert_eq!(a.ends, 1020);
        assert_eq!(parse("id=build\nend", 0), Ok(Change::End("build".into())));
        assert_eq!(parse("id=a\ntitle=b\nprogress=7", 0).map(|c| matches!(c, Change::Show(a) if a.progress == Some(1.0))), Ok(true));
    }
    #[test]
    fn what_is_not_understood_is_said() {
        assert!(parse("title=x", 0).is_err());
        assert!(parse("id=x", 0).is_err());
        assert!(parse("id=x\ntitle=y\nprogress=half", 0).is_err());
        assert!(parse("id=x\ntitle=y\ncolour=red", 0).is_err());
        assert!(parse("id=x\ntitle=y\nseconds=0", 0).is_err());
        assert!(parse("id=x\ntitle=y\nprogress=NaN", 0).is_err());
    }
    #[test]
    fn a_countdown_ends_with_what_it_counts_to() {
        let Ok(Change::Show(a)) = parse("id=tea\ntitle=Tea\ncountdown=180", 50) else { panic!() };
        assert_eq!((a.until, a.ends), (Some(230), 230));
    }
    #[test]
    fn the_newest_is_first_and_the_known_stay() {
        let show = |id: &str, t: &str| Change::Show(Activity { id: id.into(), title: t.into(), ends: 100, ..Default::default() });
        let mut v = vec![];
        apply(&mut v, show("a", "1"));
        apply(&mut v, show("b", "2"));
        apply(&mut v, show("a", "3"));
        assert_eq!(v.iter().map(|a| (a.id.as_str(), a.title.as_str())).collect::<Vec<_>>(), [("b", "2"), ("a", "3")]);
        for i in 0..20 {
            apply(&mut v, show(&i.to_string(), ""));
        }
        assert_eq!(v.len(), MOST);
        apply(&mut v, Change::End("19".into()));
        assert_eq!(v.len(), MOST - 1);
        assert_eq!(next_end(&v), Some(100));
        assert!(!expire(&mut v, 99) && expire(&mut v, 100) && v.is_empty());
    }
    #[test]
    fn a_line_is_a_program_and_what_it_gets() {
        let none = |_: &str| false;
        assert_eq!(command("notepad.exe C:\\a b.txt", none), ("notepad.exe".into(), "C:\\a b.txt".into()));
        assert_eq!(command("\"C:\\Program Files\\x.exe\" --go now", none), ("C:\\Program Files\\x.exe".into(), "--go now".into()));
        assert_eq!(command("https://example.com/a b", none), ("https://example.com/a b".into(), String::new()));
        assert_eq!(command("C:\\My Files\\notes.txt", |p| p.ends_with("notes.txt")), ("C:\\My Files\\notes.txt".into(), String::new()));
        assert_eq!(command("  ms-settings:display ", none), ("ms-settings:display".into(), String::new()));
    }
    #[test]
    fn a_script_says_its_last_line() {
        assert_eq!(last_line("one\r\n two \r\n\r\n"), "two");
        assert_eq!(last_line("\u{1b}[1mhi\u{7}"), "[1mhi");
        assert_eq!(last_line(""), "");
        assert_eq!(last_line(&"x".repeat(500)).len(), 60);
    }
    #[test]
    fn a_download_is_known_by_its_name() {
        assert_eq!(download("film.mkv.crdownload"), Some("film.mkv"));
        assert_eq!(download("setup.exe.part"), Some("setup.exe"));
        assert_eq!(download("Unconfirmed 123456.crdownload"), None);
        assert_eq!(download("notes.txt"), None);
        assert_eq!(download(".part"), None);
        assert_eq!((size(12), size(2048), size(5 << 20), size(3 << 30)), ("12 B".into(), "2 KB".into(), "5 MB".into(), "3.0 GB".into()));
    }
}
