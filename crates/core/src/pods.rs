//! What AirPods and the Beats with the same chip say about themselves to whoever listens: how full the two of them
//! and their case are. They broadcast it a few times a second over Bluetooth, as part of what tells an iPhone to show
//! its picture of them, so it can be had without talking to them and without a driver.
use crate::i18n::{percent, tr};

/// The mark of Apple on something that is broadcast.
pub const APPLE: u16 = 0x004C;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pods {
    /// How full, in hundredths. They say it in tenths; `None` while one is not there to ask.
    pub left: Option<u8>,
    pub right: Option<u8>,
    pub case: Option<u8>,
    /// Left, right, case.
    pub charging: [bool; 3],
    /// Left and right are in an ear.
    pub worn: [bool; 2],
}

/// Read a broadcast of Apple: what follows the mark of the company. Only the one that says how full they are counts,
/// and of that only the beginning, the rest is for their own phone alone.
pub fn read(data: &[u8]) -> Option<Pods> {
    let [0x07, 0x19, _, _, _, state, both, rest, ..] = *data else { return None };
    // The two halves of a byte.
    let hi = |b: u8| (b >> 4, b & 0x0F);
    let level = |n: u8| (n <= 10).then_some(n * 10);
    // Which of the two is speaking: it names itself first, so the sides change places with it.
    let flipped = hi(state).0 & 0x2 == 0;
    let (first, second) = hi(both);
    let (left, right) = if flipped { (first, second) } else { (second, first) };
    let (flags, case) = hi(rest);
    let on = |bit: u8| flags & bit != 0;
    let ear = |bit: u8| hi(state).1 & bit != 0;
    let p = Pods {
        left: level(left),
        right: level(right),
        case: level(case),
        charging: if flipped { [on(2), on(1), on(4)] } else { [on(1), on(2), on(4)] },
        worn: if flipped { [ear(8), ear(2)] } else { [ear(2), ear(8)] },
    };
    // One that knows nothing says nothing.
    (p.left.is_some() || p.right.is_some() || p.case.is_some()).then_some(p)
}

/// What the ears say the music should do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ear {
    /// One was taken out: stop.
    Out,
    /// It is back: go on, if it was us who stopped.
    Back,
}
/// What changed in the ears between two things heard. Nothing while none was worn before and none is now, which is
/// what they say in their case, and nothing when one is put in that was never taken out to stop the music.
pub fn ear(before: &Pods, now: &Pods) -> Option<Ear> {
    let worn = |p: &Pods| p.worn.iter().filter(|w| **w).count();
    match worn(now).cmp(&worn(before)) {
        std::cmp::Ordering::Less => Some(Ear::Out),
        std::cmp::Ordering::Greater => Some(Ear::Back),
        std::cmp::Ordering::Equal => None,
    }
}
/// How far something that fills up has come after `ms` of its `whole`: fast at first, gently to the end.
pub fn filled(ms: u64, whole: u64) -> f32 {
    let t = (ms as f32 / whole.max(1) as f32).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Whether a paired device is one of those, by what it is called: Windows knows no other way to tell.
pub fn named(name: &str) -> bool {
    let n = name.to_lowercase();
    ["airpods", "beats", "powerbeats"].iter().any(|k| n.contains(k))
}

impl Pods {
    /// The emptier of the two, which is the one that ends the music.
    pub fn lowest(&self) -> Option<u8> {
        self.left.into_iter().chain(self.right).min()
    }
    /// In words: `Left 80 % · Right 90 % · Case 60 %`, without what is not known.
    pub fn told(&self) -> String {
        self.told_as([tr("Left"), tr("Right"), tr("Case")], percent)
    }
    /// The same with the words given: what left, right and the case are called, and how a share is written.
    fn told_as(&self, names: [&str; 3], share: impl Fn(u8) -> String) -> String {
        let parts = names.into_iter().zip([self.left, self.right, self.case]);
        parts.filter_map(|(name, v)| Some(format!("{name} {}", share(v?)))).collect::<Vec<_>>().join(" · ")
    }
    /// One of the two has become nearly empty since `before`, and is not being charged.
    pub fn ran_low(&self, before: Option<&Pods>) -> bool {
        let low = |p: &Pods| [(p.left, p.charging[0]), (p.right, p.charging[1])].iter().any(|(v, c)| v.is_some_and(|v| v <= 10) && !c);
        low(self) && !before.is_some_and(low)
    }
}

/// Of all that is heard, which is ours: there is no name in it, so the strongest counts, and only from close by, or the
/// ones of somebody at the next table would speak for ours. `held`: how strong the one was that is believed now, and
/// how many seconds ago it was heard. Signals are in dBm, so nearer to zero is stronger.
pub fn believe(signal: i16, held: Option<(i16, u64)>) -> bool {
    const NEAR: i16 = -62;
    const SILENT: u64 = 6;
    signal >= NEAR && held.is_none_or(|(strength, ago)| ago >= SILENT || signal >= strength - 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A broadcast as it is: kind, length, a byte, two for the model, state, the two, flags and case, then the rest.
    fn said(state: u8, both: u8, rest: u8) -> Vec<u8> {
        let mut v = vec![0x07, 0x19, 0x01, 0x0E, 0x20, state, both, rest, 0x09];
        v.resize(27, 0xAA);
        v
    }

    #[test]
    fn what_they_broadcast_says_how_full_each_is() {
        // The right one speaks: itself first. Left 80, right 90, case 60, the case and the left one charging.
        let p = read(&said(0x20, 0x98, 0x56)).unwrap();
        assert_eq!((p.left, p.right, p.case), (Some(80), Some(90), Some(60)));
        assert_eq!(p.charging, [true, false, true]);
        // The left one speaks: the same told the other way round.
        let q = read(&said(0x00, 0x89, 0x66)).unwrap();
        assert_eq!((q.left, q.right, q.case, q.charging), (Some(80), Some(90), Some(60), [true, false, true]));
        // In the ears: the bits change places as well.
        assert_eq!((read(&said(0x22, 0x98, 0x06)).unwrap().worn, read(&said(0x08, 0x89, 0x06)).unwrap().worn), ([true, false], [true, false]));
        // One that is not there, and a case that is out of reach.
        let alone = read(&said(0x20, 0x9F, 0x0F)).unwrap();
        assert_eq!((alone.left, alone.right, alone.case, alone.lowest()), (None, Some(90), None, Some(90)));
    }

    #[test]
    fn everything_else_of_apple_is_not_about_them() {
        // Another kind of message, one that is cut short, one that knows nothing, and nothing at all.
        let mut other = said(0x20, 0x98, 0x56);
        other[0] = 0x10;
        assert_eq!((read(&other), read(&said(0x20, 0x98, 0x56)[..6]), read(&said(0x20, 0xFF, 0x0F)), read(&[])), (None, None, None, None));
    }

    #[test]
    fn a_bud_out_of_the_ear_stops_the_music_and_one_put_back_lets_it_go_on() {
        let worn = |l, r| Pods { left: Some(80), right: Some(80), worn: [l, r], ..Default::default() };
        assert_eq!(ear(&worn(true, true), &worn(true, false)), Some(Ear::Out));
        assert_eq!(ear(&worn(true, false), &worn(true, true)), Some(Ear::Back));
        assert_eq!(ear(&worn(true, false), &worn(false, false)), Some(Ear::Out));
        // The same ears, another level; one for the other; and both lying in the case.
        assert_eq!(ear(&worn(true, true), &Pods { left: Some(70), ..worn(true, true) }), None);
        assert_eq!((ear(&worn(true, false), &worn(false, true)), ear(&worn(false, false), &worn(false, false))), (None, None));
        // What fills up begins empty, ends full, and has most of the way behind it at half time.
        assert_eq!((filled(0, 600), filled(600, 600), filled(9000, 600)), (0.0, 1.0, 1.0));
        assert!(filled(300, 600) > 0.8 && filled(100, 600) < filled(200, 600));
    }

    #[test]
    fn only_the_ones_close_by_speak_for_ours() {
        // Close and nobody believed yet; far away; weaker than the one believed; that one silent for a while.
        assert!(believe(-50, None) && !believe(-75, None));
        assert!(!believe(-61, Some((-45, 1))) && believe(-50, Some((-45, 1))) && believe(-61, Some((-45, 9))));
    }

    #[test]
    fn told_in_words_and_warned_of_once() {
        let p = read(&said(0x20, 0x98, 0x56)).unwrap();
        // The words are given here: other tests change the language while this one runs.
        let words = |p: Pods| p.told_as(["L", "R", "C"], |v| format!("{v}%"));
        assert_eq!((words(p).as_str(), words(Pods { right: Some(50), ..Default::default() }).as_str()), ("L 80% · R 90% · C 60%", "R 50%"));
        assert!(named("Markus’s AirPods Pro") && named("Beats Studio Buds") && !named("WH-1000XM5"));
        let low = Pods { left: Some(10), right: Some(40), ..Default::default() };
        let charging = Pods { charging: [true, false, false], ..low };
        assert!(low.ran_low(Some(&p)) && low.ran_low(None) && !low.ran_low(Some(&low)) && !charging.ran_low(Some(&p)) && !p.ran_low(None));
    }
}
