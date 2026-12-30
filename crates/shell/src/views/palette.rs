//! The command palette: one field and one list in the middle of the screen. A result can be a page of its own.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::rect;

const PAD: f32 = 16.0;
pub const ROWS: usize = 8;
const ROW: f32 = 46.0;
const FIELD: f32 = 48.0;
const FOOT: f32 = 20.0;

/// Always the same, so that nothing jumps while something is typed or a page is gone into.
pub fn size(_: &State, ctx: Ctx) -> (f32, f32) {
    (720.0f32.min(ctx.w - 24.0), (PAD + FIELD + 10.0 + ROWS as f32 * ROW + 10.0 + FOOT + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut top = a.cut_top(FIELD);
    // On a page the field says where it searches, and the way back is next to it.
    let (glyph, hint) = match st.pages.last() {
        Some(s) => {
            ui.icon_button(top.cut_left(40.0).center(36.0, 36.0), g::BACK, tr("Back"), Act::Back);
            top.cut_left(4.0);
            crate::search::sub_face(s)
        }
        None => (g::SEARCH, tr("Search apps, files and the web")),
    };
    ui.field(top, Field::Search, hint, Some(glyph), 15.0);
    a.cut_top(10.0);
    let mut foot = a.cut_bottom(FOOT);
    a.cut_bottom(10.0);

    let chosen = st.results.get(st.selected);
    if st.results.len() > ROWS {
        let place = format!("{} / {}", st.selected + 1, st.results.len());
        let w = ui.p.measure(&place, 11.5, 400) + 8.0;
        ui.right(&place, foot.cut_right(w), 11.5, 400, c.faint);
    }
    let enter = if chosen.is_some_and(|h| matches!(h.act, Act::Sub(_))) { tr("Choose") } else { tr("Open") };
    let more = chosen.is_some_and(|h| crate::search::has_more(st, h)).then(|| ("Ctrl + K", tr("More")));
    let esc = if st.pages.is_empty() { tr("Close") } else { tr("Back") };
    let keys = match st.peek_file {
        Some(_) => [Some(("Enter", tr("Open"))), Some(("Space", tr("Close"))), None],
        None => [Some(("Enter", enter)), more, Some(("Esc", esc))],
    };
    for (key, what) in keys.into_iter().flatten() {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }

    if let Some(p) = &st.peek_file {
        return peek(ui, a, p);
    }
    if st.results.is_empty() {
        match st.pages.last() {
            Some(Sub::Name(h)) => ui.empty(a, g::TEXT, tr("Type a short name"), &h.title),
            _ => ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search)),
        }
        return;
    }
    for (i, h) in st.results.iter().enumerate().skip(st.first).take(ROWS) {
        if a.h < ROW {
            break;
        }
        let q = a.cut_top(ROW).inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 12.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 12.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = if crate::search::has_more(st, h) { Act::More(i) } else { Act::None };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(26.0, 26.0));
        r.cut_left(12.0);
        if matches!(h.act, Act::Sub(_)) {
            // It leads on.
            ui.p.icon(g::RIGHT, r.cut_right(18.0), 11.0, c.faint);
        } else {
            let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
            ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        }
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 4.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 22.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
}

/// A file as large as there is room for, without opening it. A click anywhere on it puts it away.
pub fn peek(ui: &mut Ui, mut a: smooth_core::Rect, path: &str) {
    let c = ui.c;
    ui.card(a);
    ui.spot(a, tr("Preview"), 16.0, Act::PeekFile(String::new()));
    a = a.inset(14.0, 12.0);
    let mut words = a.cut_bottom(42.0);
    a.cut_bottom(8.0);
    // Until the large picture is here, the small one that is.
    match ui.st.icon(&format!("{}{path}", crate::icons::PEEK)) {
        Some(b) => ui.p.image_fit(&b, a, 1.0),
        None => ui.picture(&IconRef::File(path.into()), a.center(64.0, 64.0)),
    }
    let file = std::path::Path::new(path);
    let name = file.file_name().map_or(path.to_string(), |n| n.to_string_lossy().into_owned());
    let folder = file.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
    ui.center(&name, words.cut_top(22.0), 14.0, 600, c.text);
    ui.center(&folder, words, 11.5, 400, c.dim);
}
