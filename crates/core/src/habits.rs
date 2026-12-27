//! What is opened from the search, and how often. What is opened a lot comes first the next time.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// After so many days a use counts half.
const HALF: f32 = 30.0;
/// No more of them are remembered than this.
const ROOM: usize = 400;
/// The most that being used can add to a match. Typing the beginning of a name is worth 800, the beginning of one of
/// its words 600: much use lifts the second over the first, a little only decides between equals.
const MOST: f32 = 250.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Use {
    /// How often, with what is long ago counting less.
    pub weight: f32,
    /// The day of the last time, in days since 1970.
    pub day: i64,
}
impl Use {
    fn on(&self, day: i64) -> f32 {
        self.weight * 0.5f32.powf((day - self.day).max(0) as f32 / HALF)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Habits {
    /// By what was opened.
    pub uses: BTreeMap<String, Use>,
}
impl Habits {
    pub fn used(&mut self, key: &str, day: i64) {
        let before = self.uses.get(key).map_or(0.0, |u| u.on(day));
        self.uses.insert(key.into(), Use { weight: before + 1.0, day });
        // What has faded goes, and with too many of them the faintest.
        self.uses.retain(|_, u| u.on(day) >= 0.05);
        if self.uses.len() > ROOM {
            let mut all: Vec<(f32, String)> = self.uses.iter().map(|(k, u)| (u.on(day), k.clone())).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (_, k) in all.into_iter().skip(ROOM - 1).filter(|(_, k)| k != key) {
                self.uses.remove(&k);
            }
        }
    }
    /// What it adds to a match: nothing for what was never opened, and never more than typing a name better would.
    pub fn bonus(&self, key: &str, day: i64) -> i32 {
        let w = self.uses.get(key).map_or(0.0, |u| u.on(day));
        (w.ln_1p() * 60.0).round().min(MOST) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_opened_a_lot_counts_for_more() {
        let mut h = Habits::default();
        assert_eq!(h.bonus("code", 100), 0);
        h.used("code", 100);
        let once = h.bonus("code", 100);
        assert!((30..60).contains(&once), "{once}");
        for _ in 0..9 {
            h.used("code", 100);
        }
        let often = h.bonus("code", 100);
        // More, but not ten times more, and never enough to beat a name typed in full.
        assert!(often > once * 2 && often < once * 5, "{often}");
        for _ in 0..5000 {
            h.used("code", 100);
        }
        assert_eq!(h.bonus("code", 100), MOST as i32);
        assert_eq!(h.bonus("other", 100), 0);
    }
    #[test]
    fn old_habits_fade() {
        let mut h = Habits::default();
        for _ in 0..10 {
            h.used("old", 100);
        }
        let then = h.bonus("old", 100);
        assert!(h.bonus("old", 130) < then && h.bonus("old", 130) > then / 2);
        assert!(h.bonus("old", 400) < 10);
        // A clock that was set back does not make it count for more.
        assert_eq!(h.bonus("old", 50), then);
        // Used again after a long time, what is left of the old uses is added to.
        h.used("old", 130);
        assert!((h.uses["old"].weight - 6.0).abs() < 0.01 && h.uses["old"].day == 130);
        // What has faded away is forgotten when something else is opened.
        h.used("new", 1000);
        assert!(!h.uses.contains_key("old") && h.uses.contains_key("new"));
    }
    #[test]
    fn there_is_room_for_so_many() {
        let mut h = Habits::default();
        for n in 0..ROOM + 50 {
            h.used(&format!("k{n}"), 100);
            h.used(&format!("k{n}"), 100);
        }
        h.used("last", 100);
        assert!((ROOM - 1..=ROOM).contains(&h.uses.len()), "{}", h.uses.len());
        assert!(h.uses.contains_key("last"));
        let text = serde_json::to_string(&h).unwrap();
        assert_eq!(serde_json::from_str::<Habits>(&text).unwrap(), h);
    }
}
