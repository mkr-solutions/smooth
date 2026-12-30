//! Alt+Tab: live pictures of every window, numbered, filtered by typing.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 16.0;
const HEAD: f32 = 32.0;

/// Columns and tile size for `n` windows on this screen. `large`: they are there to look at, and take the screen.
fn grid(n: usize, ctx: Ctx, large: bool) -> (usize, f32, f32) {
    let n = n.max(1);
    let (part, most) = if large { ((0.94, 0.84), 620.0) } else { ((0.86, 0.74), 330.0) };
    let room = (ctx.w * part.0 - 2.0 * PAD, ctx.h * part.1 - 2.0 * PAD);
    let tile = |cols: usize| (room.0 / cols as f32).min(most).min((room.1 / n.div_ceil(cols) as f32 - HEAD) * 1.6);
    // Allow a small reduction in tile width to avoid an unnecessarily tall grid.
    // E.g. nine windows on a 1920x1080 screen fit 5+4 almost as large as 3+3+3.
    let most = (1..=n.min(9)).map(tile).fold(0.0, f32::max);
    let shape = |cols: usize| {
        let rows = n.div_ceil(cols);
        let w = tile(cols);
        let wide = cols as f32 * w / (rows as f32 * (w / 1.6 + HEAD));
        let empty = (cols * rows - n) as f32 / cols as f32;
        (wide / 2.6).ln().abs() + 0.75 * empty
    };
    let cols = (1..=n.min(9)).filter(|c| tile(*c) >= most * 0.95).min_by(|a, b| shape(*a).total_cmp(&shape(*b))).unwrap_or(1);
    let w = tile(cols);
    (cols, w, w / 1.6 + HEAD)
}

/// Column and row of the `i`th of `n` windows. A last row that is not full stands in the middle.
fn cell(i: usize, n: usize, cols: usize) -> (f32, f32) {
    let row = i / cols;
    let free = cols - (n - row * cols).min(cols);
    ((i % cols) as f32 + free as f32 / 2.0, row as f32)
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = st.switch.len();
    let filter = if st.draft(Field::Filter).is_empty() { 0.0 } else { 40.0 };
    if n == 0 {
        return (380.0, 130.0 + filter);
    }
    let (cols, w, h) = grid(n, ctx, st.overview);
    ((cols as f32 * w + 2.0 * PAD).max(260.0), n.div_ceil(cols) as f32 * h + 2.0 * PAD + filter)
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    if !st.draft(Field::Filter).is_empty() {
        let mut f = a.cut_top(34.0);
        a.cut_top(6.0);
        ui.p.icon(g::SEARCH, f.cut_left(28.0), 14.0, c.dim);
        ui.edit(f, Field::Filter, "", 14.0);
    }
    if st.switch.is_empty() {
        return ui.empty(a, g::WINDOW, tr("No windows"), if st.draft(Field::Filter).is_empty() { "" } else { tr("Nothing matches") });
    }
    let (cols, w, h) = grid(st.switch.len(), ui.ctx, st.overview);
    let left = a.cx() - cols as f32 * w / 2.0;
    let mut close = None;
    for (i, hwnd) in st.switch.iter().enumerate() {
        let Some(win) = st.wins.iter().find(|x| x.hwnd == *hwnd) else { continue };
        let id = st.owner.get(hwnd).cloned().unwrap_or_default();
        let (x, y) = cell(i, st.switch.len(), cols);
        let r = rect(left + x * w, a.y + y * h, w, h).inset(4.0, 4.0);
        let on = i == st.selected;
        if on {
            ui.out.ring = Some((r, 16.0));
            ui.p.fill(r, 16.0, c.card);
        }
        // With one for each app it stands for the app, not for this window of it.
        let name = if st.cfg.switcher.per_app && !st.overview && !id.is_empty() { st.app_name(&id) } else { win.title.clone() };
        let s = ui.spot(r, &name, 16.0, Act::Window(*hwnd));
        s.role = Role::Radio(on);
        // Where pointing does not choose, it still has to show what a click would hit.
        s.glow = st.cfg.switcher.by_click.then_some(16.0);
        let mut t = rect(r.x + 10.0, r.y + 5.0, r.w - 14.0, 22.0);
        ui.picture(&IconRef::App(id.clone()), t.cut_left(20.0).center(19.0, 19.0));
        t.cut_left(7.0);
        // Where its number would be. Under the pointer, or on the chosen one while the keys choose.
        if st.pointed == Some(*hwnd) || (on && st.pointed.is_none()) {
            close = Some((t.cut_right(24.0).center(24.0, 24.0), format!("{} {name}", tr("Close")), *hwnd));
        } else if i < 9 {
            ui.center(&(i + 1).to_string(), t.cut_right(18.0), 11.0, 600, c.faint);
        }
        if win.minimized {
            ui.p.icon(g::DOWN, t.cut_right(18.0), 10.0, c.faint);
        }
        ui.text(&name, t, 12.5, if on { 600 } else { 400 }, if on { c.text } else { c.dim });
        let shot = rect(r.x + 7.0, r.y + 30.0, r.w - 14.0, r.h - 37.0);
        ui.plate(shot, 11.0, c.card);
        if win.minimized {
            // The window manager keeps the last picture of it, which covers this. One that was never open has none.
            ui.picture(&IconRef::App(id), shot.center(48.0, 48.0));
        }
        ui.out.thumbs.push((*hwnd, shot));
    }
    // Behind all the others, which keep their numbers while the pointer goes from one to the next.
    if let Some((r, label, hwnd)) = close {
        ui.icon_button(r, g::CLOSE, &label, Act::CloseWindow(hwnd));
    }
}

/// The window one row up (`dy` below zero) or down from the chosen one, if there is a row there. `spots`: the places
/// of the view as it was drawn; `list`: the windows in it. The cross that closes the chosen window and the field that
/// filters are places too, but no windows: counted along, they led beside the row and past the last window.
pub fn row(spots: &[Spot], list: &[isize], from: usize, dy: f32) -> Option<usize> {
    let place = |h: &isize| spots.iter().find(|s| matches!(s.act, Act::Window(w) if w == *h)).map(|s| s.r);
    let (which, tiles): (Vec<usize>, Vec<Rect>) = list.iter().enumerate().filter_map(|(i, h)| Some((i, place(h)?))).unzip();
    let at = which.iter().position(|i| *i == from)?;
    smooth_core::switch::row(&tiles, at, dy).map(|i| which[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    const SCREEN: Ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };

    /// A state with windows to choose from. `minimized`: one for each.
    fn windows(minimized: &[bool]) -> State {
        let mut st = state();
        for (i, minimized) in minimized.iter().enumerate() {
            let hwnd = i as isize + 1;
            st.wins.push(smooth_platform::wins::Win { hwnd, title: "Files".into(), aumid: String::new(), exe: String::new(), pid: 1, minimized: *minimized, monitor: 0, topmost: false });
            st.switch.push(hwnd);
        }
        st
    }
    /// Draw the windows given as (window, app, minimized), and say which have a live picture.
    fn drawn(st: &mut State, windows: &[(isize, &str, bool)]) -> Vec<isize> {
        out(st, windows).thumbs.iter().map(|t| t.0).collect()
    }
    fn out(st: &mut State, windows: &[(isize, &str, bool)]) -> Out {
        for &(hwnd, id, minimized) in windows {
            st.wins.push(smooth_platform::wins::Win { hwnd, title: "Files".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized, monitor: 0, topmost: false });
            st.owner.insert(hwnd, id.into());
            st.switch.push(hwnd);
        }
        paint(st)
    }
    /// What drawing the view leaves behind.
    fn paint(st: &State) -> Out {
        use windows::Win32::System::WinRT::*;
        // The compositor wants one on its thread.
        let queue = DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA };
        // A test that draws twice asks twice, and the thread keeps the first one.
        let _queue = unsafe { CreateDispatcherQueueController(queue) };
        let (w, h) = size(st, SCREEN);
        let mut out = Out::default();
        let gfx = smooth_compose::Gfx::new().unwrap();
        gfx.offscreen(w.ceil() as u32, h.ceil() as u32, 1.0, |p| {
            p.inner(rect(0.0, 0.0, w, h), |p| {
                let mut ui = Ui::new(p, st, SCREEN);
                draw(&mut ui);
                out = ui.done();
            })
        })
        .unwrap();
        out
    }
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn minimized_windows_have_a_picture_too() {
        assert_eq!(drawn(&mut state(), &[(1, "", false), (2, "", true)]), [1, 2]);
    }
    #[test]
    fn the_window_under_the_pointer_can_be_closed() {
        let mut st = state();
        st.pointed = Some(1);
        let is = out(&mut st, &[(1, "", false), (2, "", false)]).spots.into_iter().map(|s| s.act).collect::<Vec<_>>();
        assert!(matches!(is[..], [Act::Window(1), Act::Window(2), Act::CloseWindow(1)]), "the windows keep their places");
    }
    #[test]
    fn the_chosen_window_can_be_closed_while_nothing_is_pointed_at() {
        let mut st = windows(&[false, false]);
        st.selected = 1;
        let is = paint(&st).spots.into_iter().map(|s| s.act).collect::<Vec<_>>();
        assert!(matches!(is[..], [Act::Window(1), Act::Window(2), Act::CloseWindow(2)]), "the windows keep their places");
    }
    #[test]
    fn a_chosen_icon_is_shown_here_too() {
        let mut st = state();
        st.cfg.bar.icons.insert("a".into(), r"C:\a.png".into());
        drawn(&mut st, &[(1, "a", false), (2, "b", false)]);
        let mut asked: Vec<String> = st.wanted.borrow_mut().drain().collect();
        asked.sort();
        assert_eq!(asked, [r"C:\a.png", "a", "b"], "its own one as well, until the chosen one is there");
    }

    #[test]
    fn up_and_down_go_to_a_window_in_the_next_row_and_nowhere_else() {
        // Five windows are three above and two below, which stand between them.
        let mut st = windows(&[false; 5]);
        let step = |st: &State, dy: f32| row(&paint(st).spots, &st.switch, st.selected, dy);
        for (from, down, up) in [(0, Some(3), None), (1, Some(3), None), (2, Some(4), None), (3, None, Some(0)), (4, None, Some(1))] {
            st.selected = from;
            assert_eq!((step(&st, 1.0), step(&st, -1.0)), (down, up), "from {from}");
        }
        // The field that filters is a place too, and it is the first one.
        st.drafts.entry(Field::Filter).or_default().insert("f");
        for (from, down, up) in [(0, Some(3), None), (2, Some(4), None), (4, None, Some(1))] {
            st.selected = from;
            assert_eq!((step(&st, 1.0), step(&st, -1.0)), (down, up), "from {from} with a filter");
        }
    }

    #[test]
    fn any_number_of_windows_fits_the_screen() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (1080.0, 1920.0), (2560.0, 1440.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            for n in 1..60 {
                let (cols, tw, th) = grid(n, ctx, false);
                assert!(cols as f32 * tw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * th + 2.0 * PAD <= h * 0.8, "{n} on {w}x{h}");
                assert!(tw > 40.0, "{n} on {w}x{h}: {tw}");
                // To look at they are larger, and still all there.
                let (cols, lw, lh) = grid(n, ctx, true);
                assert!(cols as f32 * lw + 2.0 * PAD <= w && n.div_ceil(cols) as f32 * lh + 2.0 * PAD <= h * 0.9, "{n} on {w}x{h}");
                assert!(lw >= tw, "{n} on {w}x{h}: {lw} {tw}");
            }
        }
    }

    #[test]
    fn a_short_last_row_stands_in_the_middle() {
        let cells = |n, cols| (0..n).map(|i| cell(i, n, cols)).collect::<Vec<_>>();
        assert_eq!(cells(5, 3), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (0.5, 1.0), (1.5, 1.0)]);
        assert_eq!(cells(4, 2), [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]);
        assert_eq!(cells(1, 1), [(0.0, 0.0)]);
    }

    #[test]
    fn nine_windows_use_two_centered_rows_on_landscape_screens() {
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            let ctx = Ctx { apps: 0, monitor: 0, w, h };
            assert_eq!(grid(8, ctx, false).0, 4);
            let (cols, tw, th) = grid(9, ctx, false);
            assert_eq!(cols, 5);
            assert_eq!(cell(5, 9, cols), (0.5, 1.0));
            assert_eq!(cell(8, 9, cols), (3.5, 1.0));
            assert!(cols as f32 * tw + 2.0 * PAD <= w * 0.86 + 0.01);
            assert!(2.0 * th + 2.0 * PAD <= h * 0.74 + 0.01);
            assert_eq!(grid(10, ctx, false).0, 5);
        }
    }

    #[test]
    fn wide_rather_than_tall() {
        let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let cols = |n| grid(n, ctx, false).0;
        assert_eq!((cols(1), cols(2), cols(3), cols(4)), (1, 2, 3, 2));
        assert_eq!((cols(5), cols(6), cols(7), cols(8), cols(9)), (3, 3, 4, 4, 5));
    }
}
