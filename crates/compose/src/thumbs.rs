//! Live pictures of other windows, drawn by the window manager on top of everything else in ours.
use smooth_shapes::{rect, Rect};
use std::ffi::c_void;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::*;
use windows_numerics::Matrix3x2;

type Shared = unsafe extern "system" fn(HWND, HWND, u32, *const DWM_THUMBNAIL_PROPERTIES, *mut c_void, *mut *mut c_void, *mut isize) -> HRESULT;

/// Not in the documentation, but what the system's own window switcher is made of. Without it
/// the pictures still work, only their corners are square.
fn shared() -> Option<Shared> {
    unsafe {
        let f = GetProcAddress(GetModuleHandleW(w!("dwmapi.dll")).ok()?, PCSTR(147 as _))?;
        Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Shared>(f))
    }
}

struct Tree {
    dev: IDCompositionDesktopDevice,
    host: IDCompositionVisual2,
    _target: IDCompositionTarget,
}

impl Tree {
    fn new(win: HWND) -> Option<Tree> {
        unsafe {
            (|| -> Result<Tree> {
                let dev: IDCompositionDesktopDevice = DCompositionCreateDevice2(None)?;
                let _target = dev.CreateTargetForHwnd(win, true)?;
                let host = dev.CreateVisual()?;
                _target.SetRoot(&host)?;
                Ok(Tree { dev, host, _target })
            })()
            .ok()
        }
    }
    fn valid(&self) -> bool {
        unsafe {
            match self.dev.cast::<IDCompositionDevice>() {
                Ok(d) => d.CheckDeviceState().is_ok_and(|ok| ok.as_bool()),
                Err(_) => true,
            }
        }
    }
}

/// A value over time, in pieces that are each `a + b·t + c·t² + d·t³` from when they begin, in seconds.
pub struct Way {
    pub pieces: Vec<(f32, [f32; 4])>,
    /// When it is over, and what the value is then.
    pub end: (f32, f32),
}
/// One row of a picture on its way somewhere: which of its lines, and how wide and tall they are drawn, and where.
pub struct Row {
    pub lines: (f32, f32),
    pub wide: Way,
    pub tall: Way,
    pub left: Way,
    pub top: Way,
}
/// A picture in rows that the compositor moves by itself.
struct Flight {
    ids: Vec<isize>,
    rows: Vec<IDCompositionVisual2>,
    until: std::time::Instant,
}

pub struct Thumbs {
    win: HWND,
    flight: Option<Flight>,
    tree: Option<Tree>,
    shown: Vec<Pic>,
    /// The last list applied on the current tree, including windows DWM refused to register.
    wanted: Vec<(isize, Rect)>,
}

struct Pic {
    source: isize,
    /// The place it was given, and the part of it that it fills.
    at: Rect,
    fills: Rect,
    k: f32,
    id: isize,
    /// Only with rounded corners.
    page: Option<IDCompositionVisual2>,
}

#[derive(Debug, PartialEq)]
enum Recovery {
    /// Committed cleanly, or nothing needed DirectComposition.
    Done,
    /// Device failed on first try: drop it, build a fresh one, and try rounded thumbnails again.
    Rebuild,
    /// Still failing after a rebuild: drop it and fall back to plain DWM thumbnails.
    Plain,
}

fn after_commit(ok: bool, rebuilt: bool) -> Recovery {
    if ok {
        Recovery::Done
    } else if !rebuilt {
        Recovery::Rebuild
    } else {
        Recovery::Plain
    }
}

fn settled(tree_valid: bool, wanted: &[(isize, Rect)], list: &[(isize, Rect)]) -> bool {
    tree_valid && wanted == list
}

impl Thumbs {
    pub fn new(win: isize) -> Thumbs {
        Thumbs { win: HWND(win as _), flight: None, tree: None, shown: vec![], wanted: vec![] }
    }
    /// Whether the composition device, if created, is still valid.
    pub fn healthy(&self) -> bool {
        self.tree.as_ref().is_none_or(Tree::valid)
    }
    fn tree(&mut self) -> Option<&Tree> {
        if !self.healthy() {
            self.tree = None;
        }
        if self.tree.is_none() {
            self.tree = Tree::new(self.win);
        }
        self.tree.as_ref()
    }
    /// Whether this exact list has already been applied on a healthy device.
    pub fn shows(&self, list: &[(isize, Rect)]) -> bool {
        settled(self.healthy(), &self.wanted, list)
    }
    /// Drop the composition device so the next preview builds a fresh one after a display or DWM reset.
    pub fn recover(&mut self) {
        self.clear();
        self.tree = None;
    }
    /// Show exactly these windows at these places, in pixels of our window. Each is fitted inside its place.
    pub fn show(&mut self, list: &[(isize, Rect)], radius: f32) {
        if !self.healthy() {
            self.recover();
        }
        if self.wanted == list {
            return;
        }
        self.apply(list, radius, true);
        let mut rebuilt = false;
        loop {
            let ok = self.tree.as_ref().is_none_or(|t| unsafe { t.dev.Commit() }.is_ok());
            match after_commit(ok, rebuilt) {
                Recovery::Done => break,
                Recovery::Rebuild => {
                    rebuilt = true;
                    self.recover();
                    self.apply(list, radius, true);
                }
                Recovery::Plain => {
                    self.recover();
                    self.apply(list, radius, false);
                    break;
                }
            }
        }
        self.wanted.clear();
        self.wanted.extend_from_slice(list);
    }
    fn apply(&mut self, list: &[(isize, Rect)], radius: f32, rounded: bool) {
        let mut old = std::mem::take(&mut self.shown);
        for (source, at) in list {
            // Starting over makes it blink, so one that has only moved is moved. Rounding to whole
            // pixels may have changed its size by one.
            let same = |p: &Pic| p.source == *source && (p.at.w - at.w).abs() < 1.5 && (p.at.h - at.h).abs() < 1.5;
            let pic = match old.iter().position(same) {
                Some(i) => Some(old.remove(i).moved(*at)),
                None => self.add(*source, *at, radius, rounded),
            };
            self.shown.extend(pic);
        }
        for p in old {
            self.drop_pic(p);
        }
    }
    /// How large the picture is that the window manager has of a window, also of one that is minimised.
    pub fn source_size(&self, src: isize) -> Option<(f32, f32)> {
        unsafe {
            let id = DwmRegisterThumbnail(self.win, HWND(src as _)).ok()?;
            let size = DwmQueryThumbnailSourceSize(id).unwrap_or_default();
            let _ = DwmUnregisterThumbnail(id);
            (size.cx > 0 && size.cy > 0).then_some((size.cx as f32, size.cy as f32))
        }
    }
    /// Send the picture of a window on its way, row by row. The compositor does the moving, nothing here has to
    /// run for it. `false` when this cannot be done; then nothing is shown.
    pub fn fly(&mut self, src: isize, rows: &[Row], seconds: f32) -> bool {
        self.land();
        let Some(f) = shared() else { return false };
        let Some((w, h)) = self.source_size(src) else { return false };
        let win = self.win;
        let Some((dev, host)) = self.tree().map(|t| (t.dev.clone(), t.host.clone())) else { return false };
        let mut flight = Flight { ids: vec![], rows: vec![], until: std::time::Instant::now() + std::time::Duration::from_secs_f32(seconds) };
        let made = (|| -> Result<()> {
            unsafe {
                let way = |w: &Way| -> Result<IDCompositionAnimation> {
                    let a = dev.CreateAnimation()?;
                    for (begin, k) in &w.pieces {
                        a.AddCubic(*begin as f64, k[0], k[1], k[2], k[3])?;
                    }
                    a.End(w.end.0 as f64, w.end.1)?;
                    Ok(a)
                };
                const ENABLE_3D: u32 = 0x400_0000;
                let whole = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
                let p = DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | ENABLE_3D,
                    rcDestination: whole,
                    rcSource: whole,
                    opacity: 255,
                    fVisible: true.into(),
                    ..Default::default()
                };
                for row in rows {
                    let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                    f(win, HWND(src as _), 2, &p, dev.as_raw(), &mut v, &mut id).ok()?;
                    flight.ids.push(id);
                    if v.is_null() {
                        return Err(Error::from(E_FAIL));
                    }
                    let v: IDCompositionVisual2 = IUnknown::from_raw(v).cast()?;
                    // A little more than its lines, so that no gap shows between two rows.
                    let clip = dev.CreateRectangleClip()?;
                    clip.SetLeft2(0.0)?;
                    clip.SetRight2(w)?;
                    clip.SetTop2(row.lines.0 - 0.5)?;
                    clip.SetBottom2(row.lines.1 + 0.5)?;
                    let stretch = dev.CreateScaleTransform()?;
                    stretch.SetScaleX(&way(&row.wide)?)?;
                    stretch.SetScaleY(&way(&row.tall)?)?;
                    let shift = dev.CreateTranslateTransform()?;
                    shift.SetOffsetX(&way(&row.left)?)?;
                    shift.SetOffsetY(&way(&row.top)?)?;
                    let both = dev.CreateTransformGroup(&[Some(stretch.cast()?), Some(shift.cast()?)])?;
                    let page = dev.CreateVisual()?;
                    page.SetTransform(&both)?;
                    page.SetClip(&clip)?;
                    page.AddVisual(&v, false, None)?;
                    host.AddVisual(&page, true, None)?;
                    flight.rows.push(page);
                }
                dev.Commit()
            }
        })();
        self.flight = Some(flight);
        if made.is_err() {
            self.land();
        }
        made.is_ok()
    }
    /// Take the rows away once they are where they were going. Returns when that is, while they are on their way.
    pub fn landed(&mut self, now: std::time::Instant) -> Option<std::time::Instant> {
        let until = self.flight.as_ref()?.until;
        if now < until {
            return Some(until);
        }
        self.land();
        None
    }
    fn land(&mut self) {
        let Some(f) = self.flight.take() else { return };
        unsafe {
            for id in f.ids {
                let _ = DwmUnregisterThumbnail(id);
            }
            if let Some(t) = &self.tree {
                for v in &f.rows {
                    let _ = t.host.RemoveVisual(v);
                }
                let _ = t.dev.Commit();
            }
        }
    }
    /// Take away those that are not wanted like this any more, at once. The rest stays as it is.
    pub fn keep(&mut self, wanted: impl Fn(isize, Rect) -> bool) {
        let (stay, go): (Vec<_>, Vec<_>) = std::mem::take(&mut self.shown).into_iter().partition(|p| wanted(p.source, p.at));
        self.shown = stay;
        if go.is_empty() {
            return;
        }
        self.wanted.clear();
        for p in go {
            self.drop_pic(p);
        }
        if let Some(t) = &self.tree {
            let _ = unsafe { t.dev.Commit() };
        }
    }
    /// Whether any of these windows is on show.
    pub fn any(&self, list: &[(isize, Rect)]) -> bool {
        self.shown.iter().any(|p| list.iter().any(|l| l.0 == p.source))
    }
    pub fn clear(&mut self) {
        self.wanted.clear();
        if self.shown.is_empty() {
            if !self.healthy() {
                self.tree = None;
            }
            return;
        }
        for p in std::mem::take(&mut self.shown) {
            self.drop_pic(p);
        }
        if let Some(t) = &self.tree {
            if !t.valid() || unsafe { t.dev.Commit() }.is_err() {
                self.tree = None;
            }
        }
    }
    fn drop_pic(&self, p: Pic) {
        unsafe {
            let _ = DwmUnregisterThumbnail(p.id);
            if let (Some(v), Some(t)) = (p.page, &self.tree) {
                let _ = t.host.RemoveVisual(&v);
            }
        }
    }
    fn add(&mut self, src: isize, at: Rect, radius: f32, rounded: bool) -> Option<Pic> {
        let win = self.win;
        let source = HWND(src as _);
        unsafe {
            let plain = DwmRegisterThumbnail(win, source).ok()?;
            let size = DwmQueryThumbnailSourceSize(plain).unwrap_or_default();
            if size.cx <= 0 || size.cy <= 0 {
                let _ = DwmUnregisterThumbnail(plain);
                return None;
            }
            let (w, h) = (size.cx as f32, size.cy as f32);
            let k = (at.w / w).min(at.h / h).min(1.0);
            let q = at.center((w * k).round(), (h * k).round());
            let q = rect(q.x.round(), q.y.round(), q.w, q.h);
            // A small one is not all corner.
            let radius = radius.min(q.h / 7.0);
            let whole = RECT { left: 0, top: 0, right: size.cx, bottom: size.cy };
            if rounded {
                if let (Some(f), Some(t)) = (shared(), self.tree()) {
                    const ENABLE_3D: u32 = 0x400_0000;
                    let p = DWM_THUMBNAIL_PROPERTIES {
                        dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | ENABLE_3D,
                        rcDestination: whole,
                        rcSource: whole,
                        opacity: 255,
                        fVisible: true.into(),
                        ..Default::default()
                    };
                    let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                    if f(win, source, 2, &p, t.dev.as_raw(), &mut v, &mut id).is_ok() && !v.is_null() {
                        let v = IUnknown::from_raw(v);
                        if let Ok(page) = place(t, &v, q, k, (w, h), radius) {
                            let _ = DwmUnregisterThumbnail(plain);
                            return Some(Pic { source: src, at, fills: q, k, id, page: Some(page) });
                        }
                        let _ = DwmUnregisterThumbnail(id);
                    }
                }
            }
            let p = Pic { source: src, at, fills: q, k, id: plain, page: None };
            p.put();
            Some(p)
        }
    }
}

impl Pic {
    fn moved(mut self, at: Rect) -> Pic {
        self.fills = self.fills.offset(at.x - self.at.x, at.y - self.at.y);
        self.at = at;
        self.put();
        self
    }
    fn put(&self) {
        let q = self.fills;
        unsafe {
            let _ = match &self.page {
                Some(v) => v.SetTransform2(&Matrix3x2 { M11: self.k, M12: 0.0, M21: 0.0, M22: self.k, M31: q.x, M32: q.y }),
                None => {
                    let to = RECT { left: q.x as i32, top: q.y as i32, right: q.right() as i32, bottom: q.bottom() as i32 };
                    let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION, rcDestination: to, fVisible: true.into(), ..Default::default() };
                    DwmUpdateThumbnailProperties(self.id, &p)
                }
            };
        }
    }
}

fn place(t: &Tree, v: &IUnknown, at: Rect, k: f32, size: (f32, f32), radius: f32) -> Result<IDCompositionVisual2> {
    unsafe {
        let v: IDCompositionVisual2 = v.cast()?;
        let clip = t.dev.CreateRectangleClip()?;
        clip.SetLeft2(0.0)?;
        clip.SetTop2(0.0)?;
        clip.SetRight2(size.0)?;
        clip.SetBottom2(size.1)?;
        let q = radius / k;
        clip.SetTopLeftRadiusX2(q)?;
        clip.SetTopLeftRadiusY2(q)?;
        clip.SetTopRightRadiusX2(q)?;
        clip.SetTopRightRadiusY2(q)?;
        clip.SetBottomLeftRadiusX2(q)?;
        clip.SetBottomLeftRadiusY2(q)?;
        clip.SetBottomRightRadiusX2(q)?;
        clip.SetBottomRightRadiusY2(q)?;
        let page = t.dev.CreateVisual()?;
        page.SetTransform2(&Matrix3x2 { M11: k, M12: 0.0, M21: 0.0, M22: k, M31: at.x, M32: at.y })?;
        page.SetClip(&clip)?;
        page.AddVisual(&v, false, None)?;
        t.host.AddVisual(&page, false, None)?;
        Ok(page)
    }
}

impl Drop for Thumbs {
    fn drop(&mut self) {
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_failure_rebuilds_once_then_falls_back_to_plain() {
        assert_eq!(after_commit(true, false), Recovery::Done);
        assert_eq!(after_commit(true, true), Recovery::Done);
        assert_eq!(after_commit(false, false), Recovery::Rebuild);
        assert_eq!(after_commit(false, true), Recovery::Plain);
    }

    #[test]
    fn settled_list_requires_a_healthy_device_and_matching_targets() {
        let a = [(1, rect(0.0, 0.0, 100.0, 60.0))];
        let b = [(2, rect(0.0, 0.0, 100.0, 60.0))];
        assert!(settled(true, &a, &a));
        assert!(!settled(false, &a, &a), "a lost device must rebuild even for the same list");
        assert!(!settled(true, &a, &b));
        assert!(!settled(true, &[], &a));
    }
}
