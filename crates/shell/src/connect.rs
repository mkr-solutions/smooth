//! What the user's own buttons open, and what is done to the windows of other programs.
use crate::app::App;
use smooth_core::activity;
use smooth_core::config::CornerLook;
use smooth_platform::{util, wins};

impl App {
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
