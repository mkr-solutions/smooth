//! Which windows Alt+Tab goes through, and in which order.
use crate::config::{Minimised, Switcher};
use crate::Rect;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub win: isize,
    /// The app it belongs to.
    pub app: String,
    pub minimised: bool,
    /// On the screen that is asked about.
    pub here: bool,
    /// It stays above the others, like a film in a small window of its own.
    pub topmost: bool,
}

/// Windows in the order they were used in. The stack they are in says it, but for those that stay on top: they are
/// at its head whether they were used or not, and would be gone to at every quick press. `used` are the windows
/// that were in front, the last one first; it puts those where they belong, and one that never was in front last.
pub fn by_use(stack: Vec<Entry>, used: &[isize]) -> Vec<Entry> {
    let rank = |w: isize| used.iter().position(|u| *u == w);
    let (mut top, mut out): (Vec<Entry>, Vec<Entry>) = stack.into_iter().partition(|e| e.topmost);
    top.sort_by_key(|e| rank(e.win).unwrap_or(usize::MAX));
    for t in top {
        let at = rank(t.win).and_then(|r| out.iter().position(|e| rank(e.win).is_none_or(|o| o > r)));
        out.insert(at.unwrap_or(out.len()), t);
    }
    out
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

/// Every window side by side, to look at and to choose from, and not only those that Alt+Tab goes through: of all
/// screens, each window on its own, the ones that are shown before those that are put away. `only`: just this app.
pub fn overview(all: &[Entry], only: Option<&str>) -> Vec<isize> {
    let mut v: Vec<&Entry> = all.iter().filter(|e| only.is_none_or(|a| e.app == a)).collect();
    v.sort_by_key(|e| e.minimised);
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

/// The window one row up (`dy` below zero) or down from the chosen one: in the nearest such row, the one that is
/// nearest sideways. `tiles`: where each window is drawn, in the order of the list. Without such a row there is none.
pub fn row(tiles: &[Rect], from: usize, dy: f32) -> Option<usize> {
    let here = tiles.get(from)?;
    let far = |r: &Rect| (r.y - here.y).abs() * 10.0 + (r.cx() - here.cx()).abs();
    tiles.iter().enumerate().filter(|(_, r)| (r.y - here.y) * dy > 1.0).min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> Vec<Entry> {
        let e = |win, app: &str, minimised, here| Entry { win, app: app.into(), minimised, here, topmost: false };
        vec![e(1, "edit", false, true), e(2, "web", true, true), e(3, "edit", false, false), e(4, "web", false, true), e(5, "mail", true, false)]
    }
    #[test]
    fn the_overview_has_every_window() {
        assert_eq!(overview(&all(), None), [1, 3, 4, 2, 5]);
        assert_eq!(overview(&all(), Some("web")), [4, 2]);
        assert!(overview(&all(), Some("none")).is_empty());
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
    fn a_window_that_stays_on_top_is_not_the_one_used_last() {
        let e = |win, topmost| Entry { win, app: String::new(), minimised: false, here: true, topmost };
        let wins = |v: Vec<Entry>| v.iter().map(|e| e.win).collect::<Vec<_>>();
        // A film in a small window over a browser, and a game behind them. The film was never in front.
        let stack = || vec![e(9, true), e(1, false), e(2, false)];
        assert_eq!(wins(by_use(stack(), &[1, 2])), [1, 2, 9]);
        assert_eq!(start(&wins(by_use(stack(), &[1, 2])), 1, false), 0, "one step on is the game");
        // It was used between the two, or it is in front.
        assert_eq!(wins(by_use(stack(), &[1, 9, 2])), [1, 9, 2]);
        assert_eq!(wins(by_use(stack(), &[9, 1, 2])), [9, 1, 2]);
        // Before anything is known the others keep their order, and two on top keep theirs.
        assert_eq!(wins(by_use(stack(), &[])), [1, 2, 9]);
        assert_eq!(wins(by_use(vec![e(8, true), e(9, true), e(1, false), e(2, false)], &[1, 9, 8])), [1, 9, 8, 2]);
        // Windows that were not in front since are older than those that were.
        assert_eq!(wins(by_use(stack(), &[9])), [9, 1, 2]);
    }
    #[test]
    fn a_step_up_or_down_stays_among_the_windows() {
        use crate::rect;
        // Three above, two below that stand between them, and one alone under those.
        let tiles =
            [rect(0.0, 0.0, 100.0, 80.0), rect(100.0, 0.0, 100.0, 80.0), rect(200.0, 0.0, 100.0, 80.0), rect(50.0, 80.0, 100.0, 80.0), rect(150.0, 80.0, 100.0, 80.0), rect(100.0, 160.0, 100.0, 80.0)];
        let down: Vec<_> = (0..6).map(|i| row(&tiles, i, 1.0)).collect();
        let up: Vec<_> = (0..6).map(|i| row(&tiles, i, -1.0)).collect();
        assert_eq!(down, [Some(3), Some(3), Some(4), Some(5), Some(5), None]);
        assert_eq!(up, [None, None, None, Some(0), Some(1), Some(3)]);
        // Not from a place that is no window, and not in a single row.
        assert_eq!((row(&tiles, 6, 1.0), row(&tiles[..3], 1, 1.0), row(&tiles[..3], 1, -1.0), row(&[], 0, 1.0)), (None, None, None, None));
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
