//! Which windows Alt+Tab goes through, and in which order.
use crate::config::{Minimised, Switcher};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub win: isize,
    /// The app it belongs to.
    pub app: String,
    pub minimised: bool,
    /// On the screen that is asked about.
    pub here: bool,
}

/// `all`: every window, the one used last first. `only`: just the windows of this app, as for the key above Tab.
pub fn list(all: &[Entry], opt: &Switcher, only: Option<&str>) -> Vec<isize> {
    let mut seen = std::collections::HashSet::new();
    let keep = |e: &&Entry| (!opt.this_screen || e.here) && only.is_none_or(|a| e.app == a) && !(opt.minimised == Minimised::Hide && e.minimised);
    // One for each app is its window that was used last. Not when it is one app that is gone through.
    let mut v: Vec<&Entry> = all.iter().filter(keep).filter(|e| only.is_some() || !opt.per_app || seen.insert(e.app.as_str())).collect();
    if opt.minimised == Minimised::Last {
        v.sort_by_key(|e| e.minimised);
    }
    v.into_iter().map(|e| e.win).collect()
}

/// Where to begin, so that the first step lands on the window to go to. With the window in front at the head of the
/// list that is the next one; without it, as when it is on another screen, the head itself.
pub fn start(list: &[isize], front: isize, back: bool) -> usize {
    match list.first() {
        Some(w) if *w != front && !back => list.len() - 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Entry> {
        let e = |win, app: &str, minimised, here| Entry { win, app: app.into(), minimised, here };
        vec![e(1, "edit", false, true), e(2, "web", true, true), e(3, "edit", false, false), e(4, "web", false, true), e(5, "mail", true, false)]
    }
    #[test]
    fn as_they_were_used_when_nothing_is_set() {
        assert_eq!(list(&all(), &Switcher::default(), None), [1, 2, 3, 4, 5]);
    }
    #[test]
    fn minimised_windows_can_come_last_or_not_at_all() {
        let last = Switcher { minimised: Minimised::Last, ..Default::default() };
        assert_eq!(list(&all(), &last, None), [1, 3, 4, 2, 5]);
        let hide = Switcher { minimised: Minimised::Hide, ..Default::default() };
        assert_eq!(list(&all(), &hide, None), [1, 3, 4]);
    }
    #[test]
    fn only_this_screen_and_one_for_each_app() {
        let here = Switcher { this_screen: true, ..Default::default() };
        assert_eq!(list(&all(), &here, None), [1, 2, 4]);
        let apps = Switcher { per_app: true, ..Default::default() };
        assert_eq!(list(&all(), &apps, None), [1, 2, 5]);
        // With minimised ones hidden, an app is its window that can be seen.
        let both = Switcher { per_app: true, minimised: Minimised::Hide, ..Default::default() };
        assert_eq!(list(&all(), &both, None), [1, 4]);
    }
    #[test]
    fn the_key_above_tab_goes_through_one_app() {
        let apps = Switcher { per_app: true, ..Default::default() };
        assert_eq!(list(&all(), &apps, Some("edit")), [1, 3]);
        assert_eq!(list(&all(), &Switcher::default(), Some("none")), Vec::<isize>::new());
    }
    #[test]
    fn the_first_step_goes_to_the_window_before() {
        // The one in front is the head: one step on is the one before it.
        assert_eq!(start(&[1, 2, 3], 1, false), 0);
        // It is not in the list: one step on has to be the head.
        assert_eq!((start(&[2, 3, 4], 1, false) + 1) % 3, 0);
        assert_eq!(start(&[2, 3, 4], 1, true), 0);
        assert_eq!(start(&[], 1, false), 0);
    }
}
