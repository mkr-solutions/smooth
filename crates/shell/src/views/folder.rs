//! A folder of the bar, opened.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::TextStyle;
use smooth_compose::Align;
use smooth_core::folder::{self, Entry, Listing};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const PAD: f32 = 14.0;
const HEAD: f32 = 40.0;
const FOOT: f32 = 46.0;
const COLS: usize = 5;
const CELL: (f32, f32) = (104.0, 104.0);
const ICON: f32 = 44.0;
const NAME: f32 = 11.8;
/// Two lines of a name.
const LINES: f32 = 34.0;

/// What is known of this folder; nothing while it is being read.
fn listing<'a>(st: &'a State, path: &str) -> Option<&'a Listing> {
    Some(&st.folder).filter(|l| l.path == path)
}
fn rows(st: &State, path: &str) -> f32 {
    // An empty one still has something to say.
    let n = listing(st, path).map_or(0, |l| l.entries.len());
    n.div_ceil(COLS).max(1) as f32 * CELL.1
}
fn more(st: &State, path: &str) -> Option<usize> {
    listing(st, path).filter(|l| l.total > l.entries.len()).map(|l| l.total)
}

pub fn size(st: &State, ctx: Ctx, path: &str) -> (f32, f32) {
    let foot = if more(st, path).is_some() { FOOT } else { 0.0 };
    let h = PAD * 2.0 + HEAD + rows(st, path) + foot;
    (COLS as f32 * CELL.0 + PAD * 2.0, h.min(ctx.h - 90.0).min(600.0))
}

pub fn draw(ui: &mut Ui, path: &str) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(HEAD);
    head.h = 32.0;
    if let Some(up) = folder::up(path, &st.cfg.bar.folders) {
        ui.icon_button(head.cut_left(32.0), g::BACK, tr("Back"), Act::Open(What::Stack(up)));
        head.cut_left(4.0);
    } else {
        head.cut_left(8.0);
    }
    ui.icon_button(head.cut_right(32.0), g::FOLDER, tr("Open in Explorer"), Act::Url(path.into())).tip = Some(tr("Open in Explorer").into());
    head.cut_right(8.0);
    ui.text(folder::name(path), head, 15.0, 600, c.text);
    let Some(l) = listing(st, path) else { return };
    if l.failed {
        return ui.empty(a, g::FOLDER, tr("This folder cannot be opened"), tr("It may have been moved, or its disk is not here"));
    }
    if l.entries.is_empty() {
        // Nothing of today is not nothing at all.
        let today = folder::root(path, &st.cfg.bar.folders).is_some_and(|f| f.today && folder::same(&f.path, path));
        return ui.empty(a, g::FOLDER, if today { tr("Nothing from today") } else { tr("This folder is empty") }, if today { tr("The rest is in Explorer") } else { "" });
    }
    if let Some(total) = more(st, path) {
        let foot = a.cut_bottom(FOOT);
        let r = rect(foot.x, foot.bottom() - 34.0, foot.w, 34.0);
        ui.button(r, None, &tr("Show all {} in Explorer").replace("{}", &total.to_string()), Kind::Normal, Act::Url(path.into()));
    }
    ui.out.body = Some((a, rows(st, path)));
}

pub fn body(ui: &mut Ui, path: &str) {
    let Some(l) = listing(ui.st, path) else { return };
    let mut a = ui.p.area();
    for row in l.entries.chunks(COLS) {
        for (e, r) in row.iter().zip(a.cut_top(CELL.1).columns(COLS, 0.0)) {
            cell(ui, e, r.inset(2.0, 2.0));
        }
    }
}

/// Names of files are often one long word. They may go on in the next line after a sign.
fn breakable(name: &str) -> String {
    name.chars().flat_map(|c| [Some(c), ['_', '-', '.'].contains(&c).then_some('\u{200B}')]).flatten().collect()
}
fn cell(ui: &mut Ui, e: &Entry, r: Rect) {
    let name = e.label();
    let act = if e.folder { Act::Open(What::Stack(e.path.clone())) } else { Act::Url(e.path.clone()) };
    let words = rect(r.x + 5.0, r.y + ICON + 15.0, r.w - 10.0, LINES);
    let cut = ui.p.measure(name, NAME, 400) > words.w;
    let s = ui.spot(r, name, 14.0, act);
    s.alt = Act::Open(What::Menu(Menu::File(e.path.clone())));
    s.take = Some(Take::File(e.path.clone()));
    // Only a name that may have been cut has more to say.
    s.tip = cut.then(|| name.to_string());
    if !ui.p.sees(r) {
        return;
    }
    let key = if e.away { format!("{}{}", crate::icons::KIND, e.path) } else { e.path.clone() };
    ui.picture(&IconRef::File(key), rect(r.cx() - ICON / 2.0, r.y + 9.0, ICON, ICON));
    ui.p.text(&breakable(name), words, TextStyle { size: NAME, weight: 400, align: Align::Center, color: ui.c.text, wrap: true });
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::Folder;

    #[test]
    fn the_panel_is_as_tall_as_what_is_in_it() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.bar.add_folder(Folder { path: "C:\\x".into(), ..Default::default() });
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let mut of = |n: usize| {
            let all = (0..n).map(|i| Entry { name: format!("{i}"), path: format!("C:\\x\\{i}"), ..Default::default() }).collect();
            st.folder = Listing::new("C:\\x", Some(all), false, None);
            (size(&st, ctx, "C:\\x").1, size(&st, ctx, "C:\\other").1)
        };
        let (none, unread) = of(0);
        assert_eq!((none, of(COLS).0), (unread, unread), "it does not jump when one row arrives");
        assert_eq!(of(COLS + 1).0, unread + CELL.1);
        assert!(of(5000).0 <= 600.0);
    }
}
