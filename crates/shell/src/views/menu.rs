//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';
/// Leaves the place of the icon empty.
const NONE: char = '\0';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    match m {
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            // The files it opened last. They are at the end that is away from the bar, so that the rest stays where it
            // is when they arrive.
            let mut files: Vec<_> = st.files_of.iter().filter(|f| f.0 == *id).flat_map(|f| &f.1).map(|(name, path)| i(g::FILE, name, Act::OpenIn(id.clone(), vec![path.clone()]))).collect();
            if !files.is_empty() && st.cfg.bar.edge == smooth_core::config::Edge::Bottom {
                v.append(&mut files);
                v.push(None);
            }
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Overview(Some(id.clone()))));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            v.push(match st.cfg.bar.folder_of(id) {
                Some(_) => i(g::UP, tr("Take out of the folder"), Act::TakeOut(id.clone())),
                None if st.cfg.bar.app_folders.is_empty() => i(g::FOLDER, tr("New folder"), Act::PutIn(id.clone(), None)),
                None => i(g::FOLDER, tr("Put in a folder"), Act::Open(What::Menu(Menu::Into(id.clone())))),
            });
            let shown = |t: &smooth_core::tasks::Task| st.windows_on(&t.id, monitor).iter().any(|w| !w.minimized);
            if open {
                v.push(None);
                if st.windows_on(id, monitor).iter().any(|w| !w.minimized) {
                    v.push(i(g::DOWN, tr("Hide windows"), Act::Away(id.clone())));
                }
                if st.tasks.iter().any(|t| t.id != *id && shown(t)) {
                    v.push(i(g::FOCUS, tr("Hide the others"), Act::Others(id.clone())));
                }
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            } else if t.is_some_and(|t| t.lingers) {
                v.push(None);
                v.push(i(g::CLOSE, tr("Remove from the bar"), Act::Forget(id.clone())));
            }
            if !files.is_empty() {
                v.push(None);
                v.append(&mut files);
            }
            v
        }
        Menu::Folder(id) => {
            vec![i(g::APPS, tr("Open"), Act::Open(What::Folder(*id))), i(g::EDIT, tr("Rename"), Act::RenameFolder(*id)), None, i(g::UP, tr("Take all apps out"), Act::Ungroup(*id))]
        }
        Menu::StartFolder(id) => {
            vec![i(g::APPS, tr("Open"), Act::StartFolder(Some(*id))), i(g::EDIT, tr("Rename"), Act::StartRename(*id)), None, i(g::UP, tr("Take all apps out"), Act::StartUngroup(*id))]
        }
        Menu::Into(app) => {
            let mut v: Vec<_> = st.cfg.bar.app_folders.iter().map(|f| i(g::FOLDER, &st.folder_name(f.id), Act::PutIn(app.clone(), Some(f.id)))).collect();
            v.extend([None, i(g::ADD, tr("New folder"), Act::PutIn(app.clone(), None))]);
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if st.cfg.bar.start_folder_of(id).is_some() {
                v.push(i(g::UP, tr("Take out of the folder"), Act::StartTakeOut(id.clone())));
            }
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Bin => vec![
            i(g::FOLDER, tr("Open"), Act::Url(format!("shell:{}", smooth_platform::files::BIN))),
            st.bin.filter(|n| *n > 0).and_then(|_| bad(g::DELETE, tr("Empty Recycle Bin…"), Act::EmptyBin)),
            None,
            i(g::UNPIN, tr("Unpin from the bar"), Act::Set(std::rc::Rc::new(|c: &mut smooth_core::config::Config| c.bar.set_bin(false)))),
        ],
        Menu::Stack(path) => {
            let set = |f: fn(&mut smooth_core::config::Bar, &str)| {
                let p = path.clone();
                Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| f(&mut c.bar, &p)))
            };
            let newest = st.cfg.bar.folders.iter().any(|f| f.path == *path && f.newest);
            let turn = set(|b, p| b.folders.iter_mut().filter(|f| f.path == p).for_each(|f| f.newest ^= true));
            let today = st.cfg.bar.folders.iter().any(|f| f.path == *path && f.today);
            let only = set(|b, p| b.folders.iter_mut().filter(|f| f.path == p).for_each(|f| f.today ^= true));
            vec![
                i(g::FOLDER, tr("Open in Explorer"), Act::Url(path.clone())),
                i(if newest { g::CHECK } else { NONE }, tr("Newest first"), turn),
                i(if today { g::CHECK } else { NONE }, tr("Only from today"), only),
                None,
                if st.cfg.bar.icons.contains_key(path) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(path.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(path.clone())) },
                i(g::UNPIN, tr("Unpin from the bar"), set(|b, p| b.remove_folder(p))),
            ]
        }
        Menu::Island(who) => {
            let mut v = items(st, monitor, &Menu::Bar);
            if who.can_hide() {
                let who = *who;
                v.splice(0..0, [i(g::HIDE, tr("Hide from the bar"), Act::Set(std::rc::Rc::new(move |c| c.bar.show(who, false)))), None]);
            }
            v
        }
        Menu::Bar => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            v.extend([
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                None,
                i(g::SPEED, tr("Task Manager"), Act::Url("taskmgr.exe".into())),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            v
        }
        Menu::Language => {
            let now = st.cfg.general.language.as_str();
            let line = |code: &str, label: &str| {
                let chosen = code.to_string();
                let act = Act::Set(std::rc::Rc::new(move |c: &mut smooth_core::config::Config| c.general.language = chosen.clone()));
                i(if now == code { g::CHECK } else { NONE }, label, act)
            };
            let mut v = vec![line(smooth_core::i18n::AUTO, tr("Auto"))];
            v.extend(smooth_core::i18n::locales().iter().map(|l| line(l.code, l.name())));
            v
        }
        Menu::Corner(n) => {
            let now = st.cfg.general.corners.all().get(*n).copied();
            let n = *n;
            let line = |c: smooth_core::config::Corner| {
                let act = Act::Set(std::rc::Rc::new(move |cfg: &mut smooth_core::config::Config| cfg.general.corners.set(n, c)));
                i(if now == Some(c) { g::CHECK } else { NONE }, super::settings::corner_name(c), act)
            };
            smooth_core::config::Corner::ALL.map(line).into()
        }
        Menu::Power => {
            let mut v = vec![i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)), i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep))];
            if st.hibernate {
                v.push(i(g::HIBERNATE, tr("Hibernate"), Act::Session(Session::Hibernate)));
            }
            v.extend([
                i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
                None,
                i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
                i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
            ]);
            v
        }
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![i(glyph, label, super::quick::toggle_pin(key.clone()))];
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    (w.ceil() + 68.0, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, ui.ctx.monitor, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        ui.spot(r, &i.label, 11.0, i.act);
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        let place = q.cut_left(16.0);
        if i.glyph != NONE {
            ui.p.icon(i.glyph, place, 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}
