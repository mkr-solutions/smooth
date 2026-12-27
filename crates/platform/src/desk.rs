//! A click on the wallpaper, where no icon is. Looked for only where the user wants the desktop shown that way.
use crate::Post;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

static ON: AtomicBool = AtomicBool::new(false);
static THREAD: AtomicU32 = AtomicU32::new(0);
const DOWN: u32 = WM_APP + 1;
const UP: u32 = WM_APP + 2;
/// A press that travels further than this before it ends is a frame drawn around icons.
const STILL: i32 = 4;

/// Every step of the mouse waits for this, so it only passes on where the button went down and came up.
unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if code == HC_ACTION as i32 {
            // The button that chooses is the right one for those who have swapped them.
            let (down, up) = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { (WM_RBUTTONDOWN, WM_RBUTTONUP) } else { (WM_LBUTTONDOWN, WM_LBUTTONUP) };
            let what = w.0 as u32;
            if what == down || what == up {
                let p = (*(l.0 as *const MSLLHOOKSTRUCT)).pt;
                let _ = PostThreadMessageW(GetCurrentThreadId(), if what == down { DOWN } else { UP }, WPARAM(p.x as u32 as usize), LPARAM(p.y as isize));
            }
        }
        CallNextHookEx(None, code, w, l)
    }
}

fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

/// What is at this place of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The desktop, between its icons.
    Wallpaper,
    /// One of the icons on the desktop.
    Icon,
    /// A window, a bar, anything else.
    Other,
}
pub fn place(p: POINT) -> Place {
    match role(p) {
        Some(ROLE_SYSTEM_LIST | ROLE_SYSTEM_CLIENT | ROLE_SYSTEM_WINDOW | ROLE_SYSTEM_PANE) => Place::Wallpaper,
        Some(_) => Place::Icon,
        None => Place::Other,
    }
}
/// What the desktop says is at this place of it, if it is the desktop that is there.
fn role(p: POINT) -> Option<u32> {
    unsafe {
        let h = WindowFromPoint(p);
        if h.is_invalid() || !matches!(class(GetAncestor(h, GA_ROOT)).as_str(), "Progman" | "WorkerW") {
            return None;
        }
        if !matches!(class(h).as_str(), "SysListView32" | "SHELLDLL_DefView" | "Progman" | "WorkerW") {
            return None;
        }
        // The icons are a list. What is under the pointer says whether it is one of them or the room between them;
        // where that cannot be asked, it is taken for an icon, and nothing happens.
        let (mut found, mut child) = (None, VARIANT::default());
        if AccessibleObjectFromPoint(p, &mut found, &mut child).is_err() {
            return Some(0);
        }
        Some(found.and_then(|a| a.get_accRole(&child).ok()).and_then(|r| i32::try_from(&r).ok()).unwrap_or(0) as u32)
    }
}

fn held(k: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(k.0 as i32) < 0 }
}

/// Tell of every click on the wallpaper, or stop doing so. The mouse is listened to only in between.
pub fn watch(on: bool, post: Post<()>) {
    if !on {
        ON.store(false, Relaxed);
        let t = THREAD.swap(0, Relaxed);
        if t != 0 {
            unsafe {
                let _ = PostThreadMessageW(t, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
        return;
    }
    if ON.swap(true, Relaxed) {
        return;
    }
    crate::util::thread("wallpaper", move || unsafe {
        let Ok(hook) = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), None, 0) else {
            return ON.store(false, Relaxed);
        };
        THREAD.store(GetCurrentThreadId(), Relaxed);
        let (mut pressed, mut last): (Option<POINT>, Option<Instant>) = (None, None);
        let mut m = MSG::default();
        // Switched off again before this got going.
        while ON.load(Relaxed) && GetMessageW(&mut m, None, 0, 0).as_bool() {
            let p = POINT { x: m.wParam.0 as u32 as i32, y: m.lParam.0 as i32 };
            match m.message {
                // With a key held it selects, and the place is looked at while the button is still down: a window
                // that closes under the click leaves the wallpaper behind.
                DOWN => pressed = (![VK_CONTROL, VK_SHIFT, VK_MENU].into_iter().any(held) && place(p) == Place::Wallpaper).then_some(p),
                UP => {
                    let still = pressed.take().is_some_and(|d| (d.x - p.x).abs() <= STILL && (d.y - p.y).abs() <= STILL);
                    // The second half of a double click is not another click.
                    let twice = Duration::from_millis(GetDoubleClickTime() as u64);
                    if still && last.is_none_or(|t| t.elapsed() > twice) {
                        last = Some(Instant::now());
                        post(());
                    }
                }
                _ => {}
            }
        }
        let _ = UnhookWindowsHookEx(hook);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Clicks on the wallpaper of this computer, where there is some to be seen, and puts the pointer back. Nothing
    /// is done with the clicks but counting them.
    #[test]
    #[ignore = "moves the pointer and clicks on the desktop"]
    fn clicks_on_the_wallpaper_are_heard() {
        use std::sync::atomic::AtomicU32;
        use std::sync::Arc;
        use windows::Win32::UI::HiDpi::*;
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            // A place with wallpaper all around it, so that a little way from it is wallpaper too.
            let free = |p: POINT| [(0, 0), (60, 0), (-60, 0), (0, 60), (0, -60)].into_iter().all(|(dx, dy)| place(POINT { x: p.x + dx, y: p.y + dy }) == Place::Wallpaper);
            let spot = (100..w - 100).step_by(50).flat_map(|x| (100..h - 100).step_by(50).map(move |y| POINT { x, y })).find(|p| free(*p));
            let Some(p) = spot else { return println!("no wallpaper to be seen on {w}x{h}") };
            let heard = Arc::new(AtomicU32::new(0));
            let count = heard.clone();
            watch(
                true,
                Arc::new(move |()| {
                    count.fetch_add(1, Relaxed);
                }),
            );
            std::thread::sleep(Duration::from_millis(400));
            let mut before = POINT::default();
            let _ = GetCursorPos(&mut before);
            let front = GetForegroundWindow();
            let button = |flags| {
                let i = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } };
                SendInput(&[i], size_of::<INPUT>() as i32);
                std::thread::sleep(Duration::from_millis(40));
            };
            let quiet = Duration::from_millis(GetDoubleClickTime() as u64 + 300);
            let mut said = vec![];
            let mut step = |what: &str, act: &dyn Fn()| {
                // Only where the wallpaper still is: a window may have come there meanwhile.
                if place(p) != Place::Wallpaper {
                    return said.push(format!("{what}: skipped, something is there now"));
                }
                let was = heard.load(Relaxed);
                let _ = SetCursorPos(p.x, p.y);
                std::thread::sleep(Duration::from_millis(60));
                act();
                std::thread::sleep(quiet);
                said.push(format!("{what}: {}", heard.load(Relaxed) - was));
            };
            step("a click", &|| {
                button(MOUSEEVENTF_LEFTDOWN);
                button(MOUSEEVENTF_LEFTUP);
            });
            step("a double click", &|| {
                for _ in 0..2 {
                    button(MOUSEEVENTF_LEFTDOWN);
                    button(MOUSEEVENTF_LEFTUP);
                }
            });
            step("a press that travels", &|| {
                button(MOUSEEVENTF_LEFTDOWN);
                let _ = SetCursorPos(p.x + 40, p.y + 30);
                std::thread::sleep(Duration::from_millis(80));
                button(MOUSEEVENTF_LEFTUP);
            });
            watch(false, Arc::new(|()| {}));
            std::thread::sleep(Duration::from_millis(300));
            step("a click when it is switched off", &|| {
                button(MOUSEEVENTF_LEFTDOWN);
                button(MOUSEEVENTF_LEFTUP);
            });
            let _ = SetCursorPos(before.x, before.y);
            // The window that was in front is in front again, where Windows allows that.
            let _ = SetForegroundWindow(front);
            println!("{}", said.join("; "));
        }
    }
    /// Reads what is where on this screen, and changes nothing. Says only how much of each there is.
    #[test]
    #[ignore = "looks at the screen of this computer"]
    fn the_places_of_this_screen() {
        let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
        let mut n = [0; 3];
        let mut roles = std::collections::BTreeMap::new();
        for x in (10..w).step_by(20) {
            for y in (10..h).step_by(20) {
                let p = POINT { x, y };
                n[place(p) as usize] += 1;
                if let Some(r) = role(p) {
                    *roles.entry(r).or_insert(0) += 1;
                }
            }
        }
        println!("{w}x{h}: wallpaper {}, icons {}, other {}, by what the desktop says: {roles:?}", n[0], n[1], n[2]);
    }
}
