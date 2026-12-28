//! Where the islands of one screen go.
use crate::state::{State, What};
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;
/// How far the glass of a docked pill runs past the edge of the screen. More than any corner is round.
pub const DOCK: f32 = 32.0;
/// How far beside a docked pill the pointer already has it. Half as far below, where windows have their own things.
pub const NEAR: f32 = 22.0;
/// How high an island at the top is while it has nothing to show but itself.
pub const TOP: f32 = 32.0;
/// How large the two pieces are that round a docked pill off towards the edge.
pub const EAR: f32 = 6.0;

/// The edge that something at height `y` belongs to: that of the bar, or the top where the pill is docked.
pub fn edge_at(st: &State, ctx: Ctx, y: f32) -> Edge {
    if st.docked() && y < ctx.h / 2.0 {
        Edge::Top
    } else {
        st.cfg.bar.edge
    }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Pill).unwrap_or(0);
    // A docked pill is not in the row. The others stay in the middle without it.
    let docked = st.docked();
    let mut items: Vec<_> = order.iter().filter(|i| st.on_bar(**i) && !st.aloft(**i)).map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| !i.kind.collects() || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.buttons_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (10.0 + bar::SLOT, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // At the end of the row, the button for the desktop goes to the corner, where Windows has its own. The rest stays in the middle.
    let corner = items.pop_if(|i| i.kind == Island::ShowDesktop).map(|i| Placed { kind: i.kind, x: (ctx.w - MARGIN - i.w).floor(), w: i.w });
    let mut placed = row(&items, ctx.w, GAP);
    let corner = corner.filter(|c| {
        let room = placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x);
        if !room {
            items.push(Item { kind: c.kind, w: c.w });
            placed = row(&items, ctx.w, GAP);
        }
        room
    });
    if let Some((i, s)) = grown.filter(|g| !st.aloft(g.0)) {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = order.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, GAP, MARGIN);
    }
    // Like everything next to a panel, it leaves when there is no room for both.
    placed.extend(corner.filter(|c| placed.last().is_none_or(|p| p.x + p.w + GAP <= c.x)));
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::PILL_H / 2.0 } else { MARGIN + bar::PILL_H / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { bar::PILL_H } else { bar::H };
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::pill_height(st),
            _ => bar::H,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    let mut all: Vec<_> = placed.into_iter().map(place).collect();
    if docked && st.on_bar(Island::Pill) {
        // In the middle of the top edge, and down from there.
        let (w, h) = match grown {
            Some((Island::Pill, s)) => s,
            _ => (bar::size(st, sh, *ctx, Island::Pill).0, bar::pill_height(st)),
        };
        let w = w.min(ctx.w - MARGIN * 2.0);
        all.push((Island::Pill, rect(((ctx.w - w) / 2.0).round(), 0.0, w, h)));
    }
    if docked && st.cfg.bar.top_bar {
        // A bar at the top: the status in the corner where the clock is on a Mac, the tray beside it, the app in front at the other end.
        // The pill was there first; what would touch it stays away.
        let pill = all.last().filter(|p| p.0 == Island::Pill).map(|p| p.1);
        let size = |i: Island| match grown {
            Some((g, s)) if g == i => s,
            _ => (bar::size(st, sh, *ctx, i).0, TOP),
        };
        let mut right = ctx.w - MARGIN;
        // Then what the user has sent up, in the order of the row.
        let up = order.iter().copied().filter(|i| st.cfg.bar.up.contains(i));
        for i in [Island::Status, Island::Tray].into_iter().chain(up) {
            let (w, h) = size(i);
            let x = (right - w).round();
            if !st.on_bar(i) || w <= 0.0 || pill.is_some_and(|p| x < p.right() + GAP) || x < MARGIN {
                continue;
            }
            all.push((i, rect(x, 0.0, w, h)));
            right = x - GAP;
        }
        let (w, h) = size(Island::Front);
        if st.on_bar(Island::Front) && MARGIN + w + GAP <= pill.map_or(right, |p| p.x.min(right)) {
            all.push((Island::Front, rect(MARGIN, 0.0, w, h)));
        }
    }
    all
}

/// Keep the whole row clear, even when a notification makes the pill taller.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let top = edge_at(st, ctx, from.cy()) == Edge::Top;
    let gap = if st.cfg.bar.magnify && !st.docked() { 16.0 } else { 10.0 };
    // The row has the height of a pill, whether or not the pill is in it.
    let inset = match (st.docked(), top) {
        (true, true) => bar::pill_height(st),
        (true, false) => MARGIN + bar::PILL_H,
        _ => MARGIN + bar::pill_height(st),
    } + gap;
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if top { inset } else { ctx.h - inset - h };
    rect(x, y, w, h)
}

/// What a floating panel opens beside. Start that takes the screen stands in the middle of it, however many apps it
/// shows and wherever its button is on the bar: beside the button it leaned against the edge of the screen.
pub fn opens_from(st: &State, ctx: Ctx, w: &What, from: Rect) -> Rect {
    if *w == What::Start && st.cfg.search.launchpad {
        rect(ctx.w / 2.0, from.y, 0.0, from.h)
    } else {
        from
    }
}

/// Start that takes the screen is in the middle of it from top to bottom as well, as far as the bar and a pill at the
/// top leave room: with a few apps it would otherwise sit on the bar and leave the screen above it empty. `r`: where
/// it would be as a panel beside the bar.
pub fn settled(st: &State, ctx: Ctx, w: &What, r: Rect) -> Rect {
    if *w != What::Start || !st.cfg.search.launchpad {
        return r;
    }
    let (lo, hi) = if edge_at(st, ctx, r.cy()) == Edge::Top { (r.y, ctx.h - MARGIN - r.h) } else { (if st.docked() { bar::PILL_H + MARGIN } else { MARGIN }, r.y) };
    let y = if hi > lo { ((ctx.h - r.h) / 2.0).clamp(lo, hi) } else { r.y };
    rect(r.x, y, r.w, r.h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let y = if edge_at(st, ctx, from.cy()) == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::PILL_H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if st.docked() && y < bar::PILL_H {
        return above(st, ctx, rect(x, bar::PILL_H, 0.0, 0.0), s, 4.0);
    }
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn start_that_takes_the_screen_is_in_the_middle_of_it() {
        let (ctx, mut st) = screen(1706.0, 1066.0);
        // Its button is far to the left on the bar.
        let button = rect(300.0, 1020.0, 40.0, 40.0);
        let place = |st: &State, w: &What, size: (f32, f32)| settled(st, ctx, w, popover(st, ctx, opens_from(st, ctx, w, button), size));
        let middle = |st: &State, w: &What, size: (f32, f32)| place(st, w, size).cx();
        st.cfg.search.launchpad = true;
        // A few apps, a screen full of them, and the search that typing makes of it.
        for size in [(700.0, 300.0), (1560.0, 900.0), (800.0, 500.0)] {
            assert!((middle(&st, &What::Start, size) - ctx.w / 2.0).abs() < 1.0, "{size:?}");
        }
        // From top to bottom too, with the bar at either edge. One that needs all the room stays clear of the bar.
        for edge in [Edge::Bottom, Edge::Top] {
            st.cfg.bar.edge = edge;
            let button = rect(300.0, if edge == Edge::Top { 6.0 } else { 1020.0 }, 40.0, 40.0);
            let at = |size| settled(&st, ctx, &What::Start, popover(&st, ctx, opens_from(&st, ctx, &What::Start, button), size));
            for size in [(700.0, 300.0), (800.0, 500.0)] {
                assert!((at(size).cy() - ctx.h / 2.0).abs() < 1.0, "{edge:?} {size:?}");
            }
            let full = at((1560.0, 1000.0));
            assert_eq!(full, popover(&st, ctx, opens_from(&st, ctx, &What::Start, button), (1560.0, 1000.0)), "{edge:?}");
        }
        st.cfg.bar.edge = Edge::Bottom;
        // Under a pill at the top it does not go, however it is centred.
        st.cfg.bar.pill_on_top = true;
        assert!(place(&st, &What::Start, (700.0, 960.0)).y >= bar::PILL_H);
        st.cfg.bar.pill_on_top = false;
        // Everything else is beside what it belongs to, and so is a small Start.
        assert!(place(&st, &What::Clips, (400.0, 300.0)).bottom() > 900.0);
        assert!(middle(&st, &What::Clips, (400.0, 300.0)) < 600.0);
        st.cfg.search.launchpad = false;
        assert!(middle(&st, &What::Start, (640.0, 500.0)) < 700.0);
    }

    #[test]
    fn a_docked_pill_is_at_the_top_and_the_row_closes_up() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let row = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.pill_on_top = true;
        let v = islands(&st, &sh, &mut ctx, None);
        let pill = v.iter().find(|i| i.0 == Island::Pill).unwrap().1;
        // With nothing to say it is the clock, smaller than a pill in the row.
        assert_eq!((pill.y, pill.h), (0.0, 32.0));
        assert!(pill.h < bar::PILL_H && pill.w < 140.0 && (pill.cx() - 960.0).abs() <= 1.0);
        let rest: Vec<_> = v.iter().filter(|i| i.0 != Island::Pill).collect();
        assert_eq!(rest.len(), row.len() - 1);
        let (left, right) = (rest.iter().map(|i| i.1.x).fold(f32::MAX, f32::min), rest.iter().filter(|i| i.0 != Island::ShowDesktop).map(|i| i.1.right()).fold(0.0, f32::max));
        assert!((left + right - 1920.0).abs() <= 2.0, "{left} {right}");
        assert!(rest.iter().all(|i| i.1.y > 1000.0));
        // It grows down from the edge, and nothing in the row moves for it.
        let open = islands(&st, &sh, &mut ctx, Some((Island::Pill, (456.0, 700.0))));
        let panel = open.iter().find(|i| i.0 == Island::Pill).unwrap().1;
        assert_eq!((panel.y, panel.w, panel.h, panel.cx().round()), (0.0, 456.0, 700.0, 960.0));
        assert!(open.iter().filter(|i| i.0 != Island::Pill).all(|i| v.contains(i)));
        // What opens next to it, opens below it; what belongs to the bar, above that.
        assert_eq!(edge_at(&st, ctx, 20.0), Edge::Top);
        assert_eq!(edge_at(&st, ctx, 1060.0), Edge::Bottom);
        assert!(popover(&st, ctx, pill, (400.0, 300.0)).y >= pill.bottom());
        assert!(above(&st, ctx, pill, (80.0, 30.0), 9.0).y >= pill.bottom());
        assert!(at(&st, ctx, 960.0, 10.0, (200.0, 300.0)).y >= pill.bottom());
        let apps = rest.iter().find(|i| i.0 == Island::Apps).unwrap().1;
        assert!(popover(&st, ctx, apps, (400.0, 300.0)).bottom() <= apps.y);
        // With the bar at the top it is one of the row again.
        st.cfg.bar.edge = Edge::Top;
        assert_eq!(edge_at(&st, ctx, 20.0), Edge::Top);
        assert!(islands(&st, &sh, &mut ctx, None).iter().all(|i| i.1.y > 0.0));
    }
    #[test]
    fn a_bar_at_the_top_has_the_status_in_its_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.pill_on_top = true;
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.top_bar = true;
        st.owner.insert(7, "app".into());
        st.active = 7;
        let v = islands(&st, &sh, &mut ctx, None);
        let at = |i: Island| v.iter().find(|p| p.0 == i).map(|p| p.1);
        let (status, front, pill) = (at(Island::Status).unwrap(), at(Island::Front).unwrap(), at(Island::Pill).unwrap());
        assert_eq!((status.y, status.h, status.right()), (0.0, TOP, 1920.0 - MARGIN));
        assert_eq!((front.x, front.y, front.h), (MARGIN, 0.0, TOP));
        // The pill stays where it was, and the row at the bottom is without what went up.
        assert_eq!(Some(pill), before.iter().find(|p| p.0 == Island::Pill).map(|p| p.1));
        assert!(v.iter().filter(|p| p.1.y > 500.0).all(|p| !Island::TOP.contains(&p.0)));
        assert_eq!(v.len(), before.len() + 1);
        // Quick settings grow down from the corner, and stay on the screen.
        let open = islands(&st, &sh, &mut ctx, Some((Island::Status, (380.0, 520.0))));
        let panel = open.iter().find(|p| p.0 == Island::Status).unwrap().1;
        assert_eq!((panel.y, panel.w, panel.h, panel.right()), (0.0, 380.0, 520.0, 1920.0 - MARGIN));
        // Nothing in front: nothing to name.
        st.active = 8;
        assert!(islands(&st, &sh, &mut ctx, None).iter().all(|p| p.0 != Island::Front));
        // On a screen too narrow for all of it the pill stays, and what would touch it does not come.
        st.active = 7;
        let (mut narrow, _) = screen(520.0, 900.0);
        let v = islands(&st, &sh, &mut narrow, Some((Island::Pill, (372.0, 300.0))));
        let pill = v.iter().find(|p| p.0 == Island::Pill).unwrap().1;
        assert!(v.iter().filter(|p| p.0 != Island::Pill && p.1.y == 0.0).all(|p| p.1.right() + GAP <= pill.x || p.1.x >= pill.right() + GAP));
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn folders_take_space_once_there_are_some() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::Folders);
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        for (n, p) in ["C:\\a", "C:\\b"].into_iter().enumerate() {
            st.cfg.bar.add_folder(smooth_core::config::Folder { path: p.into(), ..Default::default() });
            let v = islands(&st, &sh, &mut ctx, None);
            assert_eq!(v.last().map(|(i, r)| (*i, r.w)), Some((Island::Folders, 10.0 + (n + 1) as f32 * bar::SLOT)));
        }
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::PILL_H - 10.0);
        }
    }
    #[test]
    fn the_button_for_the_desktop_goes_to_the_corner() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1536.4, 864.0);
        let before = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.order.push(Island::ShowDesktop);
        let mut after = islands(&st, &sh, &mut ctx, None);
        let (i, r) = after.pop().unwrap();
        assert_eq!((i, r.w, r.h), (Island::ShowDesktop, bar::H, bar::H));
        assert!((ctx.w - MARGIN - 1.0..=ctx.w - MARGIN).contains(&r.right()));
        assert_eq!(after, before, "the others do not make room for it");
        // It gives way to a panel that needs its place.
        for (w, stays) in [(300.0, true), (1500.0, false)] {
            let v = islands(&st, &sh, &mut ctx, Some((Island::Pill, (w, 500.0))));
            assert_eq!(v.iter().any(|(i, _)| *i == Island::ShowDesktop), stays);
        }
        // Anywhere else, and without room to stand apart, it is one of the row.
        st.cfg.bar.order.rotate_right(1);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[0].0, v[0].1.right() + GAP), (Island::ShowDesktop, v[1].1.x));
        st.cfg.bar.order.rotate_left(1);
        let w = before.last().unwrap().1.right() - before[0].1.x + 2.0 * MARGIN + GAP + bar::H;
        let v = islands(&st, &sh, &mut screen(w, 864.0).0, None);
        assert_eq!(v[v.len() - 2].1.right() + GAP, v[v.len() - 1].1.x);
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn hidden_islands_leave_the_rest_in_the_middle() {
        let sh = shared();
        for hidden in [vec![Island::Pill], vec![Island::Status], vec![Island::Pill, Island::Status, Island::Ai]] {
            let (mut ctx, mut st) = screen(1920.0, 1080.0);
            for i in &hidden {
                st.cfg.bar.show(*i, false);
            }
            let v = islands(&st, &sh, &mut ctx, None);
            assert!(v.iter().any(|i| i.0 == Island::Apps) && !v.iter().any(|i| hidden.contains(&i.0)), "{v:?}");
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!((first.x - (1920.0 - last.right())).abs() <= 1.0, "{first:?} {last:?}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
