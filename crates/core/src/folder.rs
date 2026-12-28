//! The folders on the bar: what is shown of them, and in which order.
use crate::config::Folder;
use std::cmp::Ordering;

/// More than this nobody looks through in a panel. The rest is a click away in Explorer.
pub const MOST: usize = 240;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    /// When it was changed or got here, whichever is later: seconds since 1970.
    pub changed: i64,
    /// Its content is in the cloud. Looking into it would fetch it.
    pub away: bool,
}
impl Entry {
    /// What it is called on the screen: shortcuts do not say that they are some.
    pub fn label(&self) -> &str {
        match self.name.rsplit_once('.') {
            Some((stem, ext)) if !self.folder && !stem.is_empty() && ["lnk", "url"].contains(&ext.to_lowercase().as_str()) => stem,
            _ => &self.name,
        }
    }
}

/// What is in a folder, as far as it is shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    pub path: String,
    pub entries: Vec<Entry>,
    /// How many there are altogether.
    pub total: usize,
    /// It is gone, or not ours to read.
    pub failed: bool,
}
impl Listing {
    /// `found`: everything in there, or nothing if it could not be read. `since`: only what came or was changed from
    /// then on is wanted.
    pub fn new(path: &str, found: Option<Vec<Entry>>, newest: bool, since: Option<i64>) -> Listing {
        let failed = found.is_none();
        let mut entries = found.unwrap_or_default();
        entries.retain(|e| since.is_none_or(|s| e.changed >= s));
        let total = entries.len();
        let by_name = |a: &Entry, b: &Entry| natural(a.label(), b.label());
        if newest {
            entries.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| by_name(a, b)));
        } else {
            entries.sort_by(|a, b| b.folder.cmp(&a.folder).then_with(|| by_name(a, b)));
        }
        entries.truncate(MOST);
        Listing { path: path.into(), entries, total, failed }
    }
}

/// From when on something is of today, if only that is wanted of this folder. What is in the folders within it is
/// shown as it is: one of them is of today as a whole. `now`: the moment, `local`: the same on the clock here.
pub fn since(path: &str, bar: &[Folder], now: i64, local: i64) -> Option<i64> {
    root(path, bar).filter(|f| f.today && same(&f.path, path))?;
    Some(now - local.rem_euclid(86400))
}

/// The order of names in Explorer: capitals do not matter, and `2` comes before `10`.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    loop {
        let (Some(p), Some(q)) = (x.peek().copied(), y.peek().copied()) else {
            return x.peek().is_some().cmp(&y.peek().is_some()).then_with(|| a.cmp(b));
        };
        let order = if p.is_ascii_digit() && q.is_ascii_digit() {
            let (m, n) = (number(&mut x), number(&mut y));
            m.len().cmp(&n.len()).then_with(|| m.cmp(&n))
        } else {
            x.next();
            y.next();
            p.to_lowercase().cmp(q.to_lowercase())
        };
        if order != Ordering::Equal {
            return order;
        }
    }
}
/// The digits that come next, without zeros in front.
fn number(s: &mut std::iter::Peekable<std::str::Chars>) -> String {
    let mut all = String::new();
    while let Some(d) = s.next_if(char::is_ascii_digit) {
        all.push(d);
    }
    all.trim_start_matches('0').into()
}

fn bare(path: &str) -> &str {
    path.trim_end_matches(['\\', '/'])
}
/// Windows does not care about capitals in a path, nor about a slash at its end.
pub fn same(a: &str, b: &str) -> bool {
    bare(a).to_lowercase() == bare(b).to_lowercase()
}
/// What a folder is called: the last part of its path, or the disk.
pub fn name(path: &str) -> &str {
    let p = bare(path);
    p.rsplit(['\\', '/']).next().unwrap_or(p)
}
/// The folder of the bar that this one is, or is somewhere in.
pub fn root<'a>(path: &str, bar: &'a [Folder]) -> Option<&'a Folder> {
    let path = bare(path).to_lowercase();
    let holds = |f: &&Folder| path.strip_prefix(&bare(&f.path).to_lowercase()).is_some_and(|rest| rest.is_empty() || rest.starts_with(['\\', '/']));
    bar.iter().filter(holds).max_by_key(|f| bare(&f.path).len())
}
/// Where the way back leads. A folder of the bar is where it ends.
pub fn up(path: &str, bar: &[Folder]) -> Option<String> {
    if same(&root(path, bar)?.path, path) {
        return None;
    }
    let (above, _) = bare(path).rsplit_once(['\\', '/'])?;
    // `C:` alone would be wherever a program happens to be on that disk.
    Some(if above.ends_with(':') { format!("{above}\\") } else { above.into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, folder: bool, changed: i64) -> Entry {
        Entry { name: name.into(), path: format!("C:\\x\\{name}"), folder, changed, away: false }
    }
    fn names(l: &Listing) -> Vec<&str> {
        l.entries.iter().map(Entry::label).collect()
    }
    fn bar(paths: &[&str]) -> Vec<Folder> {
        paths.iter().map(|p| Folder { path: p.to_string(), ..Default::default() }).collect()
    }

    #[test]
    fn by_name_or_the_newest_first() {
        let all = vec![entry("b10.txt", false, 3), entry("Zoo", true, 1), entry("B2.txt", false, 9), entry("Paint.lnk", false, 5), entry("app", true, 7)];
        assert_eq!(names(&Listing::new("C:\\x", Some(all.clone()), false, None)), ["app", "Zoo", "B2.txt", "b10.txt", "Paint"]);
        assert_eq!(names(&Listing::new("C:\\x", Some(all), true, None)), ["B2.txt", "app", "Paint", "b10.txt", "Zoo"]);
    }
    #[test]
    fn only_what_is_of_today_if_that_is_wanted() {
        let all = vec![entry("old.txt", false, 99), entry("new.txt", false, 100), entry("Zoo", true, 150), entry("past", true, 1)];
        let l = Listing::new("C:\\x", Some(all), true, Some(100));
        assert_eq!((names(&l), l.total), (vec!["Zoo", "new.txt"], 2));
        // Midnight here, not where the clock of the world is: three hours ahead, half past one at night.
        let mut folders = bar(&["C:\\x", "C:\\y"]);
        folders[0].today = true;
        let (now, local) = (10 * 86400 + 22 * 3600 + 1800, 11 * 86400 + 3600 + 1800);
        assert_eq!(since("C:\\x\\", &folders, now, local), Some(now - 5400));
        // Not for a folder within it, and not for one that shows everything.
        assert_eq!((since("C:\\x\\in", &folders, now, local), since("C:\\y", &folders, now, local)), (None, None));
    }
    #[test]
    fn a_long_list_is_cut_after_it_was_sorted() {
        let all: Vec<_> = (0..1000).map(|n| entry(&format!("{n}"), false, n)).collect();
        let l = Listing::new("C:\\x", Some(all), true, None);
        assert_eq!((l.entries.len(), l.total, l.entries[0].changed), (MOST, 1000, 999));
        let gone = Listing::new("C:\\x", None, true, None);
        assert!(gone.failed && gone.entries.is_empty() && !Listing::new("C:\\x", Some(vec![]), true, None).failed);
    }
    #[test]
    fn names_are_ordered_as_people_count() {
        for (a, b) in [("2", "10"), ("a2b", "a10a"), ("file", "File 1"), ("007", "8"), ("Ärger", "ärgern"), ("x", "x1")] {
            assert_eq!((natural(a, b), natural(b, a)), (Ordering::Less, Ordering::Greater), "{a} {b}");
        }
        assert_eq!(natural("99999999999999999999999", "100000000000000000000000"), Ordering::Less);
        // Never equal unless they are the same, or the order would depend on the disk.
        assert_ne!(natural("A", "a"), Ordering::Equal);
        assert_ne!(natural("01", "1"), Ordering::Equal);
    }
    #[test]
    fn only_shortcuts_lose_their_ending() {
        let label = |n: &str, folder| entry(n, folder, 0).label().to_string();
        assert_eq!([label("Paint.LNK", false), label("Site.url", false), label("a.txt", false), label("x.lnk", true), label(".lnk", false)], ["Paint", "Site", "a.txt", "x.lnk", ".lnk"]);
    }
    #[test]
    fn the_way_back_ends_at_the_bar() {
        let b = bar(&["C:\\Users\\me\\Downloads", "D:\\", "C:\\Users\\me\\Downloads\\Music"]);
        assert_eq!(up("C:\\Users\\me\\Downloads", &b), None);
        assert_eq!(up("c:\\users\\ME\\downloads\\", &b), None);
        assert_eq!(up("C:\\Users\\me\\Downloads\\a\\b", &b).unwrap(), "C:\\Users\\me\\Downloads\\a");
        assert_eq!(up("C:\\Users\\me\\Downloads\\Music", &b), None);
        assert_eq!(up("D:\\Films", &b).unwrap(), "D:\\");
        // Not in there, even though it begins the same.
        assert_eq!(up("C:\\Users\\me\\Downloads 2\\a", &b), None);
        assert_eq!([name("C:\\Users\\me\\Downloads\\"), name("D:\\")], ["Downloads", "D:"]);
    }
}
