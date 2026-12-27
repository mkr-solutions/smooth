//! A window that is minimised goes into its place on the bar like a genie into its lamp: its picture is cut into
//! rows, and each row gets narrower and moves down a funnel that ends in that place.
use crate::{rect, Rect};

/// How long it takes, in seconds.
pub const TIME: f32 = 0.42;
/// How many rows the picture is cut into. Each has straight sides, so more of them make the funnel rounder.
pub const ROWS: usize = 96;
/// How many pieces the way of a row is described in.
const PIECES: usize = 16;

fn smooth(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Where the rows `v0..v1` of the window (0 its top, 1 its bottom) are at `p` of the way from `from` into `to`.
pub fn strip(from: Rect, to: Rect, v0: f32, v1: f32, p: f32) -> Rect {
    let p = p.clamp(0.0, 1.0);
    // First the sides bend towards the place, then the picture slides between them into it.
    let (bend, slide) = (smooth(p / 0.45), smooth((p - 0.12) / 0.88));
    let mouth = to.cy();
    // The end of the window that is furthest from the place has the longest way, and all rows go at its pace.
    let far = if mouth >= from.cy() { from.y } else { from.bottom() };
    let way = (mouth - far).abs().max(1.0);
    let row = |v: f32| {
        let y = from.y + v * from.h;
        y + (mouth - y).signum() * (way * slide).min((mouth - y).abs())
    };
    let (a, b) = (row(v0), row(v1));
    let (top, bottom) = (a.min(b), a.max(b));
    let near = 1.0 - (((top + bottom) / 2.0 - mouth).abs() / way).clamp(0.0, 1.0);
    let c = bend * smooth(near);
    let (left, right) = (from.x + (to.x - from.x) * c, from.right() + (to.right() - from.right()) * c);
    rect(left, top, (right - left).max(0.0), bottom - top)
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

/// One row of the picture: which lines of it, counted in its own pixels, and how it is stretched and moved over time.
/// A point `(x, y)` of the picture is at `(x·wide + left, y·tall + top)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub lines: (f32, f32),
    pub wide: Curve,
    pub tall: Curve,
    pub left: Curve,
    pub top: Curve,
}
/// The whole way for a picture of `size`, from where the window was into its place.
pub fn plan(from: Rect, to: Rect, size: (f32, f32)) -> Vec<Band> {
    let rows = ROWS.min((size.1 / 2.0) as usize).max(1);
    (0..rows)
        .map(|i| {
            let (v0, v1) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
            let lines = (v0 * size.1, v1 * size.1);
            let at: Vec<Rect> = (0..=PIECES).map(|k| strip(from, to, v0, v1, k as f32 / PIECES as f32)).collect();
            let over = |f: &dyn Fn(Rect) -> f32| curve(&at.iter().map(|r| f(*r)).collect::<Vec<_>>(), TIME);
            let tall = |r: Rect| r.h / (lines.1 - lines.0);
            Band { lines, wide: over(&|r| r.w / size.0), tall: over(&tall), left: over(&|r| r.x), top: over(&|r| r.y - lines.0 * tall(r)) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }
    #[test]
    fn the_rows_are_the_window_at_first_and_its_place_at_last() {
        let (from, down, up) = (rect(300.0, 200.0, 800.0, 500.0), rect(1000.0, 1040.0, 40.0, 30.0), rect(20.0, 4.0, 60.0, 24.0));
        for to in [down, up] {
            let rows: Vec<(f32, f32)> = (0..10).map(|i| (i as f32 / 10.0, (i + 1) as f32 / 10.0)).collect();
            for (v0, v1) in &rows {
                let r = strip(from, to, *v0, *v1, 0.0);
                assert!(close(r.x, 300.0) && close(r.w, 800.0) && close(r.y, 200.0 + v0 * 500.0) && close(r.h, 50.0), "{r:?}");
                let r = strip(from, to, *v0, *v1, 1.0);
                assert!(close(r.x, to.x) && close(r.w, to.w) && close(r.y, to.cy()) && close(r.h, 0.0), "{r:?}");
            }
            for p in 1..20 {
                let p = p as f32 / 20.0;
                let at: Vec<Rect> = rows.iter().map(|(a, b)| strip(from, to, *a, *b, p)).collect();
                // No gap between one row and the next, and none is wider than the window or narrower than the place.
                assert!(at.windows(2).all(|w| close(w[0].bottom(), w[1].y)), "{p}");
                assert!(at.iter().all(|r| r.w <= 800.01 && r.w >= to.w - 0.01 && r.h >= 0.0), "{p}");
                // Towards the place it only gets narrower.
                let towards: Vec<f32> = if to == down { at.iter().map(|r| r.w).collect() } else { at.iter().rev().map(|r| r.w).collect() };
                assert!(towards.windows(2).all(|w| w[1] <= w[0] + 0.01), "{p} {towards:?}");
            }
        }
        // A place in the middle of the window, as under one that fills the screen: both ends come to it.
        let inside = rect(900.0, 600.0, 40.0, 30.0);
        let (top, bottom) = (strip(from, inside, 0.0, 0.1, 0.6), strip(from, inside, 0.9, 1.0, 0.6));
        assert!(top.y > 200.0 && bottom.bottom() < 700.0 && top.y < bottom.y);
        assert!(close(strip(from, inside, 0.9, 1.0, 1.0).y, inside.cy()));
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
    #[test]
    fn the_plan_begins_with_the_window_and_ends_in_its_place() {
        let (from, to, size) = (rect(300.0, 200.0, 800.0, 500.0), rect(1000.0, 1040.0, 40.0, 30.0), (1200.0, 750.0));
        let bands = plan(from, to, size);
        assert_eq!(bands.len(), ROWS);
        assert!(close(bands[0].lines.0, 0.0) && close(bands[ROWS - 1].lines.1, 750.0));
        for b in &bands {
            // A point of the picture is where it was in the window.
            assert!(close(b.left.at(0.0), 300.0) && close(b.wide.at(0.0) * 1200.0, 800.0));
            assert!(close(b.lines.0 * b.tall.at(0.0) + b.top.at(0.0), 200.0 + b.lines.0 / 750.0 * 500.0));
            assert!(close(b.left.at(TIME), 1000.0) && close(b.wide.at(TIME) * 1200.0, 40.0) && close(b.tall.at(TIME), 0.0));
        }
        // On the way the rows stay together.
        for t in [0.1, 0.2, 0.3] {
            for w in bands.windows(2) {
                let (end, begin) = (w[0].lines.1 * w[0].tall.at(t) + w[0].top.at(t), w[1].lines.0 * w[1].tall.at(t) + w[1].top.at(t));
                assert!((end - begin).abs() < 0.5, "{t}: {end} {begin}");
            }
        }
        // A picture of a few lines is not cut finer than it is.
        assert_eq!(plan(from, to, (100.0, 9.0)).len(), 4);
    }
}
