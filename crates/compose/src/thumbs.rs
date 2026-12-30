//! Live pictures of other windows, drawn by the window manager on top of everything else in ours.
use crate::gfx::Gfx;
use crate::painter::Bitmap;
use smooth_shapes::{rect, Rect};
use std::ffi::c_void;
use std::rc::Rc;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM};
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
    /// `paints`: what small pictures of our own are painted with. Without it there are none of those.
    fn new(win: HWND, paints: &ID2D1Device) -> Option<Tree> {
        unsafe {
            (|| -> Result<Tree> {
                let dev: IDCompositionDesktopDevice = DCompositionCreateDevice2(paints).or_else(|_| DCompositionCreateDevice2(None))?;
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
/// One row of a picture on its way somewhere: which of its lines, and where they are drawn. It is drawn inside two
/// frames, one for each of its sides, which may slant. `y` is counted in lines from the first line of the row.
pub struct Row {
    pub lines: (f32, f32),
    /// The outer frame: its `(x, y)` is in the window at `(x + y·slant + left, y·tall + top)`; it shows `x ≥ 0`.
    pub tall: Way,
    pub top: Way,
    pub slant: Way,
    pub left: Way,
    /// The inner frame: its `(x, y)` is in the outer one at `(x + y·spread + width, y)`; it shows `x ≤ 0`.
    pub spread: Way,
    pub width: Way,
    /// The picture: its `(x, y)` is in the inner frame at `(x·wide + y·lean + shift, y)`.
    pub wide: Way,
    pub lean: Way,
    pub shift: Way,
}
/// A picture in rows that the compositor moves by itself.
struct Flight {
    ids: Vec<isize>,
    rows: Vec<IDCompositionVisual2>,
    until: std::time::Instant,
}

/// A small picture of our own that lies on the picture of a window: whose window, where its picture is, what to
/// draw and where, all in pixels of our window.
#[derive(Clone)]
pub struct Badge {
    pub source: isize,
    pub on: Rect,
    pub picture: Rc<Bitmap>,
    pub at: Rect,
}
impl Badge {
    fn same(&self, o: &Badge) -> bool {
        self.source == o.source && self.on == o.on && self.looks(o)
    }
    /// The same on its picture, wherever that is: a picture that only moves takes it along.
    fn looks(&self, o: &Badge) -> bool {
        let near = |a: f32, b: f32| (a - b).abs() < 1.5;
        let (p, q) = ((self.at.x - self.on.x, self.at.y - self.on.y), (o.at.x - o.on.x, o.at.y - o.on.y));
        Rc::ptr_eq(&self.picture, &o.picture) && near(p.0, q.0) && near(p.1, q.1) && near(self.at.w, o.at.w) && near(self.at.h, o.at.h)
    }
    /// Whether it lies on this picture.
    fn lies(&self, source: isize, at: Rect) -> bool {
        self.source == source && (self.on.w - at.w).abs() < 1.5 && (self.on.h - at.h).abs() < 1.5
    }
}

pub struct Thumbs {
    win: HWND,
    gfx: Rc<Gfx>,
    badges: Vec<Badge>,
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
    id: isize,
    /// Only with rounded corners.
    page: Option<IDCompositionVisual2>,
    /// What lies on it, and where that is from its own corner.
    badge: Option<(IDCompositionVisual2, (f32, f32))>,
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
    pub fn new(gfx: &Rc<Gfx>, win: isize) -> Thumbs {
        Thumbs { win: HWND(win as _), gfx: gfx.clone(), badges: vec![], flight: None, tree: None, shown: vec![], wanted: vec![] }
    }
    /// What lies on the pictures that are shown from now on. A picture whose badge is another one now is taken away,
    /// and comes back with the right one the next time the pictures are shown.
    pub fn badges(&mut self, list: Vec<Badge>) {
        if list.len() == self.badges.len() && list.iter().zip(&self.badges).all(|(a, b)| a.same(b)) {
            return;
        }
        let old = std::mem::replace(&mut self.badges, list);
        let now = self.badges.clone();
        let changed = |source: isize, at: Rect| {
            let of = |l: &[Badge]| l.iter().find(|b| b.lies(source, at)).cloned();
            match (of(&old), of(&now)) {
                (None, None) => false,
                (Some(a), Some(b)) => !a.looks(&b),
                _ => true,
            }
        };
        self.keep(|source, at| !changed(source, at));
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
            self.tree = Tree::new(self.win, &self.gfx.paints());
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
                for row in rows {
                    // Each takes only its own lines of the picture: the window manager draws all of what a picture is of,
                    // however little of it is let through, and a whole window some hundred times over is too much for it.
                    // One line more than its own, so that no gap shows between two rows.
                    let (first, last) = (row.lines.0.round() as i32, (row.lines.1.round() as i32 + 1).min(h as i32));
                    let p = DWM_THUMBNAIL_PROPERTIES {
                        dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | ENABLE_3D,
                        rcDestination: RECT { left: 0, top: 0, right: w as i32, bottom: last - first },
                        rcSource: RECT { left: 0, top: first, right: w as i32, bottom: last },
                        opacity: 255,
                        fVisible: true.into(),
                        ..Default::default()
                    };
                    let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                    f(win, HWND(src as _), 2, &p, dev.as_raw(), &mut v, &mut id).ok()?;
                    flight.ids.push(id);
                    if v.is_null() {
                        return Err(Error::from(E_FAIL));
                    }
                    let v: IDCompositionVisual2 = IUnknown::from_raw(v).cast()?;
                    // What is in a frame at `(x, y)` is drawn at `(x·wide + y·lean + across, y·tall + down)`, and of that
                    // only what is between `from` and `to` across and within the lines of the row.
                    let frame = |wide: Option<&Way>, lean: &Way, across: &Way, down: Option<(&Way, &Way)>, (from, to): (f32, f32)| -> Result<IDCompositionVisual2> {
                        let m = dev.CreateMatrixTransform()?;
                        if let Some(wide) = wide {
                            m.SetMatrixElement(0, 0, &way(wide)?)?;
                        }
                        m.SetMatrixElement(1, 0, &way(lean)?)?;
                        m.SetMatrixElement(2, 0, &way(across)?)?;
                        if let Some((tall, top)) = down {
                            m.SetMatrixElement(1, 1, &way(tall)?)?;
                            m.SetMatrixElement(2, 1, &way(top)?)?;
                        }
                        let f = dev.CreateVisual()?;
                        f.SetTransform(&m)?;
                        if from < to {
                            let clip = dev.CreateRectangleClip()?;
                            clip.SetLeft2(from)?;
                            clip.SetRight2(to)?;
                            clip.SetTop2(0.0)?;
                            clip.SetBottom2((last - first) as f32)?;
                            f.SetClip(&clip)?;
                        }
                        Ok(f)
                    };
                    const FAR: f32 = 100_000.0;
                    let outer = frame(None, &row.slant, &row.left, Some((&row.tall, &row.top)), (0.0, FAR))?;
                    let inner = frame(None, &row.spread, &row.width, None, (-FAR, 0.0))?;
                    let picture = frame(Some(&row.wide), &row.lean, &row.shift, None, (0.0, 0.0))?;
                    picture.AddVisual(&v, false, None)?;
                    inner.AddVisual(&picture, false, None)?;
                    outer.AddVisual(&inner, false, None)?;
                    host.AddVisual(&outer, true, None)?;
                    flight.rows.push(outer);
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
    /// Take the rows away now, wherever they are.
    pub fn land(&mut self) {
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
            if let Some(t) = &self.tree {
                for v in p.page.iter().chain(p.badge.iter().map(|b| &b.0)) {
                    let _ = t.host.RemoveVisual(v);
                }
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
            let q = at.center((w * k).round().max(1.0), (h * k).round().max(1.0));
            let q = rect(q.x.round(), q.y.round(), q.w, q.h);
            // A small one is not all corner.
            let radius = radius.min(q.h / 7.0);
            let whole = RECT { left: 0, top: 0, right: size.cx, bottom: size.cy };
            if rounded {
                let lies = self.badges.iter().find(|b| b.lies(src, at)).cloned();
                if let (Some(f), Some(t)) = (shared(), self.tree()) {
                    const ENABLE_3D: u32 = 0x400_0000;
                    // Windows makes it small. Shrunk by the compositor, text loses whole rows of pixels.
                    let p = DWM_THUMBNAIL_PROPERTIES {
                        dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION | DWM_TNP_RECTSOURCE | DWM_TNP_OPACITY | ENABLE_3D,
                        rcDestination: RECT { left: 0, top: 0, right: q.w as i32, bottom: q.h as i32 },
                        rcSource: whole,
                        opacity: 255,
                        fVisible: true.into(),
                        ..Default::default()
                    };
                    let (mut v, mut id) = (std::ptr::null_mut(), 0isize);
                    if f(win, source, 2, &p, t.dev.as_raw(), &mut v, &mut id).is_ok() && !v.is_null() {
                        let v = IUnknown::from_raw(v);
                        if let Ok(page) = place(t, &v, q, radius) {
                            let _ = DwmUnregisterThumbnail(plain);
                            let badge = lies.and_then(|b| Some((badge(t, &page, &b, (at.x - b.on.x, at.y - b.on.y)).ok()?, (b.at.x - b.on.x, b.at.y - b.on.y))));
                            return Some(Pic { source: src, at, fills: q, id, page: Some(page), badge });
                        }
                        let _ = DwmUnregisterThumbnail(id);
                    }
                }
            }
            let p = Pic { source: src, at, fills: q, id: plain, page: None, badge: None };
            p.put();
            Some(p)
        }
    }
}

impl Pic {
    fn moved(mut self, at: Rect) -> Pic {
        let q = at.center(self.fills.w, self.fills.h);
        // Between two pixels it would be blurred.
        self.fills = rect(q.x.round(), q.y.round(), q.w, q.h);
        self.at = at;
        self.put();
        self
    }
    fn put(&self) {
        let q = self.fills;
        unsafe {
            if let Some((v, (dx, dy))) = &self.badge {
                let _ = v.SetOffsetX2((self.at.x + dx).round());
                let _ = v.SetOffsetY2((self.at.y + dy).round());
            }
            let _ = match &self.page {
                Some(v) => v.SetTransform2(&Matrix3x2::translation(q.x, q.y)),
                None => {
                    let to = RECT { left: q.x as i32, top: q.y as i32, right: q.right() as i32, bottom: q.bottom() as i32 };
                    let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_VISIBLE | DWM_TNP_RECTDESTINATION, rcDestination: to, fVisible: true.into(), ..Default::default() };
                    DwmUpdateThumbnailProperties(self.id, &p)
                }
            };
        }
    }
}

/// Paint a small picture of our own and lay it on the picture of a window.
fn badge(t: &Tree, on: &IDCompositionVisual2, b: &Badge, moved: (f32, f32)) -> Result<IDCompositionVisual2> {
    unsafe {
        let (w, h) = (b.at.w.round().max(1.0), b.at.h.round().max(1.0));
        let surface = t.dev.CreateSurface(w as u32, h as u32, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
        let mut from = POINT::default();
        let dc: ID2D1DeviceContext = surface.BeginDraw(None, &mut from)?;
        // The surface is a part of a larger one, so nothing is painted outside of what was handed out.
        let to = D2D_RECT_F { left: from.x as f32, top: from.y as f32, right: from.x as f32 + w, bottom: from.y as f32 + h };
        let painted = (|| -> Result<()> {
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let p = &b.picture;
            let img = dc.CreateBitmap(D2D_SIZE_U { width: p.w, height: p.h }, Some(p.bgra.as_ptr() as _), p.w * 4, &props)?;
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::identity());
            dc.PushAxisAlignedClip(&to, D2D1_ANTIALIAS_MODE_ALIASED);
            dc.Clear(None);
            dc.DrawBitmap(&img, Some(&to), 1.0, D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC, None, None);
            dc.PopAxisAlignedClip();
            Ok(())
        })();
        surface.EndDraw()?;
        painted?;
        let v = t.dev.CreateVisual()?;
        v.SetContent(&surface)?;
        v.SetOffsetX2((b.at.x + moved.0).round())?;
        v.SetOffsetY2((b.at.y + moved.1).round())?;
        t.host.AddVisual(&v, true, on)?;
        Ok(v)
    }
}

fn place(t: &Tree, v: &IUnknown, at: Rect, radius: f32) -> Result<IDCompositionVisual2> {
    unsafe {
        let v: IDCompositionVisual2 = v.cast()?;
        let clip = t.dev.CreateRectangleClip()?;
        clip.SetLeft2(0.0)?;
        clip.SetTop2(0.0)?;
        clip.SetRight2(at.w)?;
        clip.SetBottom2(at.h)?;
        clip.SetTopLeftRadiusX2(radius)?;
        clip.SetTopLeftRadiusY2(radius)?;
        clip.SetTopRightRadiusX2(radius)?;
        clip.SetTopRightRadiusY2(radius)?;
        clip.SetBottomLeftRadiusX2(radius)?;
        clip.SetBottomLeftRadiusY2(radius)?;
        clip.SetBottomRightRadiusX2(radius)?;
        clip.SetBottomRightRadiusY2(radius)?;
        let page = t.dev.CreateVisual()?;
        page.SetTransform2(&Matrix3x2::translation(at.x, at.y))?;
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
