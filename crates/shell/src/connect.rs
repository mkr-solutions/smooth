//! What other programs show here, and what is watched for them: activities in the island, downloads, the user's own
//! scripts. Also what is done to the windows of other programs.
use crate::app::{App, Tick};
use crate::jobs::{self, Msg};
use crate::views::topic;
use smooth_core::activity::{self, Activity, Change};
use smooth_core::config::CornerLook;
use smooth_platform::{files, util, wins};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

/// What marks a download among the activities.
const COMING: &str = "download:";

impl App {
    /// Another program has told what it is doing.
    pub fn told(&mut self, text: &str) {
        if !self.st.cfg.connect.activities {
            return;
        }
        self.st.now = util::local_now();
        if let Ok(c) = activity::parse(text, self.st.now) {
            // The names we give our own are ours.
            if matches!(&c, Change::Show(a) if a.id.starts_with(COMING)) {
                return;
            }
            activity::apply(&mut self.st.activities, c);
            self.activities_changed();
        }
    }
    /// Show them as they are now, and come back when the next of them is over, or every second while one counts down.
    pub fn activities_changed(&mut self) {
        self.st.now = util::local_now();
        activity::expire(&mut self.st.activities, self.st.now);
        self.dirty |= topic::PILL | topic::VIEW;
        self.cancel(Tick::Activity);
        let Some(end) = activity::next_end(&self.st.activities) else { return };
        let counting = self.st.activities.first().is_some_and(|a| a.until.is_some());
        let wait = if counting { 1 } else { (end - self.st.now).max(1) };
        self.after(Tick::Activity, wait as u64 * 1000);
    }
    /// Watch the Downloads folder, if that is wanted. The watching itself costs nothing while nothing comes.
    pub fn watch_downloads(&mut self) {
        let on = self.st.cfg.connect.downloads && !self.run.hands_off;
        match &self.coming {
            Some(flag) => flag.store(on, Relaxed),
            None if on => {
                let Some(dir) = files::downloads() else { return };
                let flag = Arc::new(AtomicBool::new(true));
                files::watch_folder(dir, flag.clone(), |name| activity::download(name).is_some(), self.link.post(Msg::Coming));
                self.coming = Some(flag);
            }
            None => {}
        }
        if !on && self.st.activities.iter().any(|a| a.id.starts_with(COMING)) {
            self.st.activities.retain(|a| !a.id.starts_with(COMING));
            self.activities_changed();
        }
    }
    /// The files that are on their way right now, and how much of each is there.
    pub fn coming(&mut self, list: Vec<(String, u64)>) {
        if !self.st.cfg.connect.downloads {
            return;
        }
        let now = util::local_now();
        self.st.activities.retain(|a| !a.id.starts_with(COMING) || list.iter().any(|f| a.id[COMING.len()..] == f.0));
        let folder = files::downloads().unwrap_or_default();
        for (file, bytes) in list {
            let Some(name) = activity::download(&file) else { continue };
            // A browser that is gone leaves its half files behind: without news they go after a while.
            let a = Activity { id: format!("{COMING}{file}"), title: name.to_string(), text: activity::size(bytes), open: folder.clone(), ends: now + 120, ..Default::default() };
            let same = self.st.activities.iter().any(|x| x.id == a.id && x.text == a.text);
            if !same {
                activity::apply(&mut self.st.activities, Change::Show(a));
            }
        }
        self.activities_changed();
    }
    /// Ask the set of icons the user has chosen for the icons of the apps on the bar, those that were not asked for yet.
    pub fn fetch_pack(&mut self) {
        let pack = self.st.cfg.look.icon_pack.clone();
        if pack.is_empty() || self.run.hands_off {
            return;
        }
        let st = &self.st;
        let ids = st.tasks.iter().flat_map(|t| if t.apps.is_empty() { vec![t.id.clone()] } else { t.apps.clone() });
        let new: Vec<String> = ids.filter(|id| !self.pack_asked.contains(id) && !st.cfg.bar.icons.contains_key(id)).collect();
        if new.is_empty() {
            return;
        }
        let apps: Vec<(String, String, String)> = new
            .iter()
            .map(|id| {
                let app = st.apps.iter().find(|a| a.id == *id);
                // One that is not among the installed apps goes by the path of its program.
                (id.clone(), st.app_name(id), app.map_or(id.clone(), |a| a.target.clone()))
            })
            .collect();
        self.pack_asked.extend(new);
        jobs::icon_pack(&self.link, pack, apps);
    }
    /// Start the user's scripts anew. Those that ran end by themselves.
    pub fn run_scripts(&mut self) {
        self.scripts.0 += 1;
        let list = self.st.cfg.connect.scripts.clone();
        self.st.scripts = vec![String::new(); list.len()];
        self.scripts.1 = if self.run.hands_off { vec![] } else { jobs::scripts(&self.link, &list, self.scripts.0) };
        self.dirty |= topic::VIEW;
        self.look_around();
    }
    pub fn script_said(&mut self, run: u64, n: usize, line: String) {
        if run != self.scripts.0 {
            return;
        }
        if let Some(l) = self.st.scripts.get_mut(n).filter(|l| **l != line) {
            let was = l.is_empty();
            *l = line;
            self.dirty |= topic::VIEW;
            if was || self.st.scripts[n].is_empty() {
                // The island comes and goes with what there is to say.
                self.look_around();
            }
        }
    }
    /// Open a program, a file or an address the user has written down.
    pub fn run_line(&mut self, line: String) {
        self.expect();
        self.close(false);
        util::thread("open", move || {
            let (program, args) = activity::command(&line, |p| std::path::Path::new(p).exists());
            util::run(&program, &args, false);
        });
    }

    /// Take the line around the windows of other programs away, and shape their corners, as far as that is wanted;
    /// give back what is no longer wanted. A test copy that keeps its hands off leaves them alone.
    pub fn dress_windows(&mut self) {
        let w = self.st.cfg.windows.clone();
        if self.run.hands_off || !w.any() && self.dressed.is_empty() {
            return;
        }
        let here: std::collections::HashSet<isize> = self.st.wins.iter().map(|x| x.hwnd).collect();
        self.dressed.retain(|h, _| here.contains(h));
        for x in &self.st.wins {
            let exe = x.exe.rsplit(['\\', '/']).next().unwrap_or("");
            let want = if w.spares(exe) { (false, CornerLook::Windows) } else { (w.borderless, w.corners) };
            let has = self.dressed.get(&x.hwnd).copied().unwrap_or((false, CornerLook::Windows));
            if want == has {
                continue;
            }
            if want.0 != has.0 {
                wins::set_border(x.hwnd, want.0);
            }
            if want.1 != has.1 {
                wins::set_corners(x.hwnd, corner(want.1));
            }
            match want == (false, CornerLook::Windows) {
                true => self.dressed.remove(&x.hwnd),
                false => self.dressed.insert(x.hwnd, want),
            };
        }
    }
    /// Before leaving: every window is as Windows made it.
    pub fn undress_windows(&mut self) {
        for (h, was) in self.dressed.drain() {
            if was.0 {
                wins::set_border(h, false);
            }
            if was.1 != CornerLook::Windows {
                wins::set_corners(h, 0);
            }
        }
    }
}

/// As Windows numbers them.
fn corner(c: CornerLook) -> u32 {
    match c {
        CornerLook::Windows => 0,
        CornerLook::Square => 1,
        CornerLook::Round => 2,
        CornerLook::Small => 3,
    }
}
