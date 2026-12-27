//! When to look at something that cannot say that it has changed, but leaves a mark somewhere when it does.

/// So many looks follow a change: the mark may be there a moment before the thing itself.
const AFTER: u32 = 2;
/// And after so many turns without one there is a look anyway, in case the mark is wrong.
const ANYWAY: u32 = 40;

/// So many looks in a row may find nothing new although the mark called for each of them.
const CALM: u32 = 3;
/// After that the mark is not believed at once: at most so many turns pass first.
const REST: u32 = 8;

/// Asked once every turn, with the mark as it is now.
pub struct Looks<M> {
    mark: Option<M>,
    more: u32,
    skipped: u32,
    /// The last look was because of a new mark.
    called: bool,
    /// Such looks in a row that found nothing new.
    vain: u32,
    /// Turns to sit out before a new mark is believed.
    rest: u32,
}
impl<M> Default for Looks<M> {
    fn default() -> Self {
        Looks { mark: None, more: 0, skipped: 0, called: false, vain: 0, rest: 0 }
    }
}
impl<M: PartialEq> Looks<M> {
    /// Is it worth a look? Without a mark it always is.
    pub fn due(&mut self, mark: Option<M>) -> bool {
        self.called = mark.is_some() && mark != self.mark;
        if self.called && self.rest > 0 {
            // Not taken yet, so it is still new when the rest is over.
            self.rest -= 1;
            return false;
        }
        if mark.is_none() || mark != self.mark {
            self.mark = mark;
            self.more = AFTER;
        } else if self.more > 0 {
            self.more -= 1;
        } else if self.skipped < ANYWAY {
            self.skipped += 1;
            return false;
        }
        self.skipped = 0;
        true
    }
    /// The mark as it is after a look. Where looking itself leaves one, that is no news: without this every look would
    /// call for the next, for ever.
    pub fn seen(&mut self, mark: Option<M>) {
        if mark.is_some() {
            self.mark = mark;
        }
    }
    /// The look found nothing new. When a new mark called for it, and that again and again, something keeps leaving
    /// marks without changing anything: then looks come further and further apart, until one finds something.
    pub fn in_vain(&mut self) {
        if std::mem::take(&mut self.called) {
            self.vain += 1;
            if self.vain > CALM {
                self.rest = (1 << (self.vain - CALM).min(8)).min(REST);
            }
        }
    }
    /// The look found something new.
    pub fn found(&mut self) {
        (self.called, self.vain, self.rest) = (false, 0, 0);
    }
    /// The last look was not the whole truth, or something is about to change.
    pub fn again(&mut self) {
        self.more = self.more.max(1);
        self.rest = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn turns(l: &mut Looks<u32>, mark: Option<u32>, n: usize) -> usize {
        (0..n).filter(|_| l.due(mark)).count()
    }
    #[test]
    fn nothing_new_is_not_looked_at() {
        let mut l = Looks::default();
        assert!(l.due(Some(1)), "the first time there is always something to see");
        assert_eq!(turns(&mut l, Some(1), 40), AFTER as usize);
        assert!(l.due(Some(2)), "a change is seen in the same turn");
    }
    #[test]
    fn a_wrong_mark_only_delays() {
        let mut l = Looks::default();
        turns(&mut l, Some(1), 1 + AFTER as usize);
        assert_eq!(turns(&mut l, Some(1), ANYWAY as usize), 0);
        assert!(l.due(Some(1)));
        assert_eq!(turns(&mut l, Some(1), ANYWAY as usize), 0, "one look, then it is quiet again");
        assert_eq!(turns(&mut l, None, 5), 5, "no mark, no shortcut");
    }
    #[test]
    fn a_look_that_leaves_a_mark_does_not_call_for_the_next() {
        // Every look changes the mark by one, as a list does that is written whenever it is read.
        let looks = |tell: bool| {
            let (mut l, mut mark, mut n) = (Looks::default(), 0u32, 0);
            for _ in 0..200 {
                if l.due(Some(mark)) {
                    n += 1;
                    mark += 1;
                    if tell {
                        l.seen(Some(mark));
                    }
                }
            }
            n
        };
        assert_eq!(looks(false), 200, "untold, it never rests");
        assert!(looks(true) <= 1 + AFTER as usize + 200 / ANYWAY as usize, "{}", looks(true));
        // What somebody else writes is still seen at once.
        let mut l = Looks::default();
        turns(&mut l, Some(1), 10);
        l.seen(Some(1));
        assert!(l.due(Some(2)));
    }
    #[test]
    fn marks_that_mean_nothing_are_believed_less_and_less() {
        // Something else leaves a new mark every turn, and no look finds anything new.
        let (mut l, mut n) = (Looks::default(), 0);
        for mark in 0..400u32 {
            if l.due(Some(mark)) {
                n += 1;
                l.in_vain();
            }
        }
        assert!(n <= 400 / REST as usize && n >= 400 / (REST as usize + 1) - 1, "{n}");
        // Being asked to look goes before that, and something new ends it.
        l.again();
        assert!(l.due(Some(1000)));
        l.found();
        assert_eq!((1001..1004).filter(|m| l.due(Some(*m))).count(), 3);
        // A look now and then that finds nothing is no reason to wait.
        let mut l = Looks::default();
        for _ in 0..20 {
            turns(&mut l, Some(1), 1 + ANYWAY as usize);
            l.in_vain();
        }
        assert!(l.due(Some(2)));
    }
    #[test]
    fn an_unfinished_look_is_repeated() {
        let mut l = Looks::default();
        turns(&mut l, Some(1), 10);
        for _ in 0..5 {
            l.again();
            assert!(l.due(Some(1)));
        }
        assert!(!l.due(Some(1)));
    }
}
