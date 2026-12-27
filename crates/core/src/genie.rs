//! A window that is minimised goes into its place on the bar like a genie into its lamp, and comes out of it the
//! same way: its picture is cut into rows, and each row gets narrower and moves down a funnel that ends in that place.
use crate::Rect;

/// How long it takes, in seconds.
pub const TIME: f32 = 0.5;
/// A row is about this tall, in pixels of the picture. Each has straight sides, so finer ones make the funnel rounder.
const ROW: f32 = 10.0;
/// No more rows than this, however tall the picture.
pub const ROWS: usize = 160;
/// How many pieces the way of a row is described in.
const PIECES: usize = 16;

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// One line of the picture on its way: how high it is and where its ends are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub y: f32,
    pub left: f32,
    pub right: f32,
}
/// Where the line `v` of the window (0 its top, 1 its bottom) is at `p` of the way from `from` into `to`.
pub fn line(from: Rect, to: Rect, v: f32, p: f32) -> Line {
    let p = p.clamp(0.0, 1.0);
    // First the sides bend towards the place, then the picture slides between them into it, slowly at first.
    let (bend, slide) = (smooth(p / 0.42), ((p - 0.1) / 0.9).clamp(0.0, 1.0).powf(1.7));
    let mouth = to.cy();
    // The end of the window that is furthest from the place has the longest way, and all lines go at its pace.
    let far = if mouth >= from.cy() { from.y } else { from.bottom() };
    let way = (mouth - far).abs().max(1.0);
    let at = from.y + v * from.h;
    let y = at + (mouth - at).signum() * (way * slide).min((mouth - at).abs());
    let near = 1.0 - ((y - mouth).abs() / way).clamp(0.0, 1.0);
    // Nearly as wide as the window for most of the way, and then quickly as narrow as the place: the neck of the lamp.
    let c = bend * smooth(near * near);
    Line { y, left: from.x + (to.x - from.x) * c, right: from.right() + (to.right() - from.right()) * c }
}

/// A value over time, in pieces that are each `a + b·t + c·t² + d·t³`, with `t` counted in seconds from the start of the piece.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    /// When each piece begins, and its four numbers.
    pub pieces: Vec<(f32, [f32; 4])>,
    /// When it is over, and what the value is from then on.
    pub end: (f32, f32),
}
impl Curve {
    pub fn at(&self, t: f32) -> f32 {
        if t >= self.end.0 {
            return self.end.1;
        }
        let Some((begin, k)) = self.pieces.iter().rev().find(|p| p.0 <= t) else { return self.end.1 };
        let t = t - begin;
        k[0] + k[1] * t + k[2] * t * t + k[3] * t * t * t
    }
}
/// A curve through values that are as far apart in time as each other, over `seconds` in all. It goes through every one of
/// them, and two values that are put together in the same way everywhere give a curve that is put together the same way.
pub fn curve(values: &[f32], seconds: f32) -> Curve {
    let n = values.len().saturating_sub(1).max(1);
    let d = seconds / n as f32;
    let v = |i: usize| values[i.min(values.len() - 1)];
    // How fast it goes at each of them: as its neighbours say.
    let pace = |i: usize| {
        if i == 0 {
            (v(1) - v(0)) / d
        } else if i >= n {
            (v(n) - v(n - 1)) / d
        } else {
            (v(i + 1) - v(i - 1)) / (2.0 * d)
        }
    };
    let pieces = (0..n)
        .map(|i| {
            let (a, b, m0, m1) = (v(i), v(i + 1), pace(i), pace(i + 1));
            (i as f32 * d, [a, m0, 3.0 * (b - a) / (d * d) - (2.0 * m0 + m1) / d, 2.0 * (a - b) / (d * d * d) + (m0 + m1) / (d * d)])
        })
        .collect();
    Curve { pieces, end: (seconds, v(n)) }
}

/// One row of the picture: which lines of it, counted in its own pixels, and where it is over time. A row is drawn
/// inside two frames, one for each of its sides, so that the sides of the funnel are straight lines from row to row
/// and not steps. In all three, `y` is counted in lines from the first line of the row.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub lines: (f32, f32),
    /// The outer frame lets through what is right of the row's left side: its `(x, y)` is on the screen at
    /// `(x + y·slant + left, y·tall + top)`, and it shows `x ≥ 0`.
    pub tall: Curve,
    pub top: Curve,
    pub slant: Curve,
    pub left: Curve,
    /// The inner frame lets through what is left of the row's right side: its `(x, y)` is in the outer one at
    /// `(x + y·spread + width, y)`, and it shows `x ≤ 0`.
    pub spread: Curve,
    pub width: Curve,
    /// The picture: its `(x, y)` is in the inner frame at `(x·wide + y·lean + shift, y)`.
    pub wide: Curve,
    pub lean: Curve,
    pub shift: Curve,
}
/// The whole way for a picture of `size`, from where the window was into its place; `back`: out of it again.
pub fn plan(from: Rect, to: Rect, size: (f32, f32), back: bool) -> Vec<Band> {
    let rows = ((size.1 / ROW) as usize).clamp(1, ROWS);
    let when = |k: usize| if back { 1.0 - k as f32 / PIECES as f32 } else { k as f32 / PIECES as f32 };
    // Whole lines, so that each row can be taken from the picture by itself.
    let edge = |i: usize| (i as f32 * size.1 / rows as f32).round();
    (0..rows)
        .map(|i| {
            let (a, b) = (edge(i), edge(i + 1).max(edge(i) + 1.0));
            let n = b - a;
            let at: Vec<(Line, Line)> = (0..=PIECES).map(|k| (line(from, to, a / size.1, when(k)), line(from, to, b / size.1, when(k)))).collect();
            let over = |f: &dyn Fn(Line, Line) -> f32| curve(&at.iter().map(|(t, u)| f(*t, *u)).collect::<Vec<_>>(), TIME);
            // How far the right side goes sideways for each line down.
            let right = |t: Line, u: Line| (u.right - t.right) / n;
            // As wide as the row is at its wider end, and a little more for where the curves do not agree to the hair;
            // what is too much of it, the frames cut off.
            let wide = |t: Line, u: Line| ((t.right - t.left).max(u.right - u.left) + 2.0) / size.0;
            let lean = |t: Line, u: Line| ((u.left + u.right) - (t.left + t.right)) / 2.0 / n;
            Band {
                lines: (a, b),
                tall: over(&|t, u| (u.y - t.y) / n),
                top: over(&|t, _| t.y),
                slant: over(&|t, u| (u.left - t.left) / n),
                left: over(&|t, _| t.left),
                spread: over(&|t, u| right(t, u) - (u.left - t.left) / n),
                width: over(&|t, _| t.right - t.left),
                wide: over(&wide),
                lean: over(&|t, u| lean(t, u) - right(t, u)),
                shift: over(&|t, u| (t.left + t.right) / 2.0 - wide(t, u) * size.0 / 2.0 - t.right),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rect;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }
    #[test]
    fn the_lines_are_the_window_at_first_and_its_place_at_last() {
        let (from, down, up) = (rect(300.0, 200.0, 800.0, 500.0), rect(1000.0, 1040.0, 40.0, 30.0), rect(20.0, 4.0, 60.0, 24.0));
        for to in [down, up] {
            let lines: Vec<f32> = (0..=10).map(|i| i as f32 / 10.0).collect();
            for v in &lines {
                let l = line(from, to, *v, 0.0);
                assert!(close(l.left, 300.0) && close(l.right, 1100.0) && close(l.y, 200.0 + v * 500.0), "{l:?}");
                let l = line(from, to, *v, 1.0);
                assert!(close(l.left, to.x) && close(l.right, to.right()) && close(l.y, to.cy()), "{l:?}");
            }
            for p in 1..20 {
                let p = p as f32 / 20.0;
                let at: Vec<Line> = lines.iter().map(|v| line(from, to, *v, p)).collect();
                // They stay in their order, and none is wider than the window or narrower than the place.
                assert!(at.windows(2).all(|w| w[0].y <= w[1].y + 0.01), "{p}");
                assert!(at.iter().all(|l| l.right - l.left <= 800.01 && l.right - l.left >= to.w - 0.01), "{p}");
                // Towards the place it only gets narrower.
                let towards: Vec<f32> = if to == down { at.iter().map(|l| l.right - l.left).collect() } else { at.iter().rev().map(|l| l.right - l.left).collect() };
                assert!(towards.windows(2).all(|w| w[1] <= w[0] + 0.01), "{p} {towards:?}");
            }
        }
        // A place in the middle of the window, as under one that fills the screen: both ends come to it.
        let inside = rect(900.0, 600.0, 40.0, 30.0);
        let (top, bottom) = (line(from, inside, 0.0, 0.6), line(from, inside, 1.0, 0.6));
        assert!(top.y > 200.0 && bottom.y < 700.0 && top.y < bottom.y);
        assert!(close(line(from, inside, 1.0, 1.0).y, inside.cy()));
    }
    #[test]
    fn a_curve_goes_through_what_it_was_given() {
        let values = [3.0, 4.0, 9.0, 2.0, 2.0, -5.0];
        let c = curve(&values, 1.0);
        assert_eq!((c.pieces.len(), c.end), (5, (1.0, -5.0)));
        for (i, v) in values.iter().enumerate() {
            assert!(close(c.at(i as f32 * 0.2), *v), "{i}");
        }
        // Without a jump where one piece ends and the next begins.
        for i in 1..5 {
            let t = i as f32 * 0.2;
            assert!((c.at(t - 0.0005) - c.at(t + 0.0005)).abs() < 0.1, "{i}");
        }
        assert_eq!(c.at(7.0), -5.0);
        // The curve of a sum is the sum of the curves, so rows that touch keep touching all the way.
        let (a, b): (Vec<f32>, Vec<f32>) = ((0..9).map(|i| (i * i) as f32).collect(), (0..9).map(|i| 40.0 - 3.0 * i as f32).collect());
        let sum: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x + 2.0 * y).collect();
        let (ca, cb, cs) = (curve(&a, 0.4), curve(&b, 0.4), curve(&sum, 0.4));
        for i in 0..40 {
            let t = i as f32 * 0.01;
            assert!((ca.at(t) + 2.0 * cb.at(t) - cs.at(t)).abs() < 0.01, "{t}");
        }
        // One value alone stays what it is.
        assert_eq!(curve(&[5.0], 1.0).at(0.5), 5.0);
    }
    /// Where a point of the picture is drawn at a time, and where the two sides of its row are on that line.
    fn drawn(b: &Band, x: f32, y: f32, t: f32) -> ((f32, f32), (f32, f32)) {
        let y = y - b.lines.0;
        let left = y * b.slant.at(t) + b.left.at(t);
        let right = left + y * b.spread.at(t) + b.width.at(t);
        ((x * b.wide.at(t) + y * b.lean.at(t) + b.shift.at(t) + right, y * b.tall.at(t) + b.top.at(t)), (left, right))
    }
    #[test]
    fn the_plan_begins_with_the_window_and_ends_in_its_place() {
        let (from, to, size) = (rect(300.0, 200.0, 800.0, 500.0), rect(1000.0, 1040.0, 40.0, 30.0), (1200.0, 750.0));
        let bands = plan(from, to, size, false);
        assert_eq!(bands.len(), 75);
        assert!(close(bands[0].lines.0, 0.0) && close(bands[74].lines.1, 750.0));
        for b in &bands {
            // A point of the picture is where it was in the window, and its sides are the window's.
            for (x, y) in [(0.0, b.lines.0), (1200.0, b.lines.1), (600.0, b.lines.0)] {
                let ((px, py), sides) = drawn(b, x, y, 0.0);
                assert!((px - (300.0 + x / 1200.0 * 800.0)).abs() < 1.05 && (py - (200.0 + y / 750.0 * 500.0)).abs() < 0.05, "{px} {py}");
                assert!((sides.0 - 300.0).abs() < 0.05 && (sides.1 - 1100.0).abs() < 0.05, "{sides:?}");
            }
            let (at, sides) = drawn(b, 0.0, b.lines.1, TIME);
            assert!(close(at.1, 1055.0) && (sides.0 - 1000.0).abs() < 0.05 && (sides.1 - 1040.0).abs() < 0.05, "{at:?} {sides:?}");
        }
        for t in [0.1, 0.2, 0.3, 0.4] {
            for w in bands.windows(2) {
                // On the way the rows stay together, and their sides go on from one row to the next without a step.
                let (end, begin) = (drawn(&w[0], 600.0, w[0].lines.1, t), drawn(&w[1], 600.0, w[1].lines.0, t));
                assert!((end.0 .1 - begin.0 .1).abs() < 0.01, "{t}: {end:?} {begin:?}");
                assert!((end.1 .0 - begin.1 .0).abs() < 0.01 && (end.1 .1 - begin.1 .1).abs() < 0.01, "{t}: {end:?} {begin:?}");
                assert!((end.0 .0 - begin.0 .0).abs() < 12.0, "{t}: {end:?} {begin:?}");
            }
            for b in &bands {
                // The picture reaches both sides everywhere, so nothing behind it shows between them.
                for y in [b.lines.0, b.lines.1] {
                    let ((first, _), sides) = drawn(b, 0.0, y, t);
                    let ((last, _), _) = drawn(b, 1200.0, y, t);
                    assert!(first <= sides.0 + 0.05 && last >= sides.1 - 0.05 && sides.0 <= sides.1 + 0.01, "{t}: {first} {last} {sides:?}");
                }
            }
        }
        // Out of its place again it is the same way backwards.
        let out = plan(from, to, size, true);
        for (b, o) in bands.iter().zip(&out) {
            for t in [0.0, 0.125, 0.25, 0.5] {
                let (there, back) = (drawn(b, 400.0, b.lines.0, t), drawn(o, 400.0, o.lines.0, TIME - t));
                assert!((there.0 .0 - back.0 .0).abs() < 1.0 && (there.0 .1 - back.0 .1).abs() < 1.0, "{t}: {there:?} {back:?}");
            }
        }
        // A picture of a few lines is not cut finer than it is, and a very tall one not into more rows than can be drawn.
        assert_eq!((plan(from, to, (100.0, 9.0), false).len(), plan(from, to, (100.0, 9000.0), false).len()), (1, ROWS));
    }
}
