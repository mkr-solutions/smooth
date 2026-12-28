//! One screen: its two windows, the islands and whatever is open above them.
use crate::clips::Flight;
use crate::layout;
use crate::state::*;
use crate::surface::{dress, px, Cx, Place, Surface};
use crate::ui::{Ctx, Spot};
use crate::views;
use crate::win;
use smooth_compose::parts::{Frame, Lens};
use smooth_compose::play::{Away, Carrier, Held, Touch};
use smooth_compose::{Backdrop, Bitmap, Gfx, Glass, GlassStyle, Layer, Shape, Thumbs};
use smooth_core::config::{Behind, Corner, Edge, Island};
use smooth_core::{rect, Rect};
use smooth_motion::Motion;
use smooth_platform::taskbar::Strip;
use smooth_platform::util::Monitor;
use smooth_platform::wins::Landing;
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::*;

/// What lies over a screen behind Start, and which kind it is.
struct Veil {
    root: ContainerVisual,
    kind: Behind,
}

/// Something open on a screen.
#[derive(Clone, Debug, PartialEq)]
pub struct Panel {
    pub what: What,
    pub monitor: isize,
    /// What it belongs to: an island, a button, the point of a click.
    pub from: Rect,
}

/// A window taken from the bar by its picture, on its way to another place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cargo {
    pub win: isize,
    /// The pointer, on the desktop, and where on the picture it holds it, in units of the interface.
    pub at: (i32, i32),
    pub grip: (f32, f32),
    /// The part of the desktop where letting go puts it back.
    pub home: Rect,
    /// Where it goes when it is let go now, if anywhere.
    pub to: Option<Landing>,
}

/// Which island a panel grows out of, if it does. What belongs to a hidden island floats, also while the pill is out
/// with some news: it would lose the ground under it a moment later.
pub fn grows_from(st: &State, w: &What) -> Option<Island> {
    // Start stays with the apps when the pill is docked far away from them.
    // Nor when it takes the screen, which no island grows into.
    panel_owner(w).filter(|i| !st.cfg.bar.floating_panels && st.cfg.bar.shows(*i) && !((st.docked() || st.cfg.search.launchpad) && *w == What::Start))
}
/// Whether a panel that would grow out of an island opens beside the bar instead.
pub fn floats(st: &State, w: &What) -> bool {
    panel_owner(w).is_some() && grows_from(st, w).is_none()
}
/// The settings are there until they are closed. Everything else leaves when another window is used.
pub fn stays(w: &What) -> bool {
    matches!(w, What::Settings(_))
}

/// Settings that have a place on the bar to wait at can be put away there: with their own button, or by going on with
/// another window. Without that place they stay open, as they would be far to fetch.
pub fn put_away(st: &crate::state::State, w: &What) -> bool {
    matches!(w, What::Settings(_)) && st.cfg.bar.minimised
}

/// What is laid over the rest of a screen while this is open there: only Start that takes the screen asks for it.
pub fn veil(st: &State, panel: Option<&What>) -> Behind {
    match panel {
        Some(What::Start) if st.cfg.search.launchpad => st.cfg.search.behind,
        _ => Behind::Off,
    }
}
/// How much longer than a panel it takes to come and to go: it is the whole screen, and what is quick for a panel is
/// a flash there.
const VEIL: f32 = 3.4;
/// How far the picture of the desktop comes in from: it settles like something that was put down. Going, it only
/// fades: a picture that moves while the windows show through it is two things at once, and looks like a flash.
const VEIL_FROM: f32 = 1.05;

/// The island that normally expands, even when the panel is set to float.
pub fn panel_owner(w: &What) -> Option<Island> {
    match w {
        What::Home | What::Start | What::Code | What::Clips | What::Shot | What::Update => Some(Island::Pill),
        What::Quick(_) => Some(Island::Status),
        _ => None,
    }
}
pub fn in_the_middle(w: &What) -> bool {
    matches!(w, What::Settings(_) | What::Welcome(_) | What::Switcher | What::Palette)
}

/// How much of the bar a screen shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Here,
    /// Only the pill, because it has something to say.
    Pill,
    /// What is at the top edge, while the row at the other edge is away.
    Top,
    /// Nothing of it, but there is a panel in the middle of the screen.
    Panel,
    /// Nothing at all, and the window is gone too.
    Gone,
}

/// What decides about that.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scene {
    /// The bar is not wanted right now.
    pub away: bool,
    /// The pointer called it back.
    pub revealed: bool,
    /// Something belonging to the bar is open.
    pub used: bool,
    pub middle: bool,
    pub news: bool,
    /// The pill has a place of its own at the top edge, and nothing wants that for itself.
    pub docked: bool,
    /// It has company up there.
    pub top: bool,
}
impl Side {
    pub fn of(s: Scene) -> Side {
        match s {
            _ if !s.away || s.revealed || s.used => Side::Here,
            _ if s.docked && s.top => Side::Top,
            _ if s.news || s.docked => Side::Pill,
            _ if s.middle => Side::Panel,
            _ => Side::Gone,
        }
    }
    pub fn shows(self, i: Island) -> bool {
        match self {
            Side::Here => true,
            Side::Pill => i == Island::Pill,
            Side::Top => Island::TOP.contains(&i),
            Side::Panel | Side::Gone => false,
        }
    }
}

/// The pointer touches the edge of a screen whose bar is away.
#[derive(Clone, Copy, Debug, Default)]
pub struct Beckon {
    /// Something is full screen there.
    pub full: bool,
    /// That is a game, or nobody knows what it is, or the settings leave the edge to it.
    pub sealed: bool,
    /// The pointer cannot be seen, or is not free to go everywhere: whoever moves it means something else.
    pub captive: bool,
    /// It is where the islands would be, and not in a corner it was only thrown into.
    pub at_bar: bool,
}
impl Beckon {
    /// How long the pointer has to stay in a corner of the screen for something to happen, in milliseconds. A film or a
    /// game has its corners to itself: that is where a pointer is put to be out of the way.
    pub fn corner(self, wait: u64) -> Option<u64> {
        (!self.full).then_some(wait)
    }
    /// How long it has to stay to call the bar, in milliseconds. `None`: it does not call it.
    pub fn calls(self) -> Option<u64> {
        match self {
            _ if self.sealed => None,
            _ if !self.full => Some(30),
            // Long enough for a pointer that is only on its way to the buttons of a video.
            _ if self.at_bar && !self.captive => Some(350),
            _ => None,
        }
    }
}

#[derive(Default, Clone)]
pub struct Shown {
    pub panel: Option<Panel>,
    pub menu: Option<Panel>,
    pub tip: Option<Panel>,
    /// The colour preview outlives hover and the bar itself.
    pub picker: Option<Panel>,
    /// An island under the pointer while it is being dragged, and the pointer's place.
    pub held: Option<(Island, f32)>,
    pub cargo: Option<Cargo>,
}

/// The layers of a screen, from the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Menu,
    Sheet,
    Pop,
    Bar(Island),
}

pub struct Overlay {
    pub m: Monitor,
    pub scale: f32,
    pub ctx: Ctx,
    pub show: isize,
    pub input: isize,
    pub input_bounds: (i32, i32, i32, i32),
    gfx: Rc<Gfx>,
    _target: DesktopWindowTarget,
    /// The islands, and what opens above them.
    bars: ContainerVisual,
    panels: ContainerVisual,
    touch: Touch,
    style: GlassStyle,
    wall: Option<Layer>,
    /// Glass is a plain colour: there is nothing to blur.
    solid: bool,
    /// The wallpaper to lay over the screen, what lies over it now, and when that is gone for good.
    cover: Option<Layer>,
    veil: Option<Veil>,
    veil_gone: Option<Instant>,
    lens: Lens,
    thumbs: Thumbs,
    thumbs_at: Option<Instant>,
    thumbs_for: Vec<(isize, Rect)>,
    /// Those of them that are on the bar: they do not wait where they were while their island moves.
    thumbs_bar: Vec<(isize, Rect)>,
    /// The bar at the top: one strip of glass from side to side.
    ledge: Option<Glass>,
    strip: Option<Strip>,
    strip_at: Option<Instant>,
    /// The same at the top, for a docked pill.
    top_strip: Option<Strip>,
    pub bar: Vec<(Island, Surface)>,
    /// What takes each of them over the edge and back.
    carriers: Vec<(Island, Carrier)>,
    pop: Option<Surface>,
    sheet: Option<Surface>,
    menu: Option<Surface>,
    tip: Option<Surface>,
    /// The picture under the pointer, and the outline and the shade of the place the window goes to.
    cargo: Option<Surface>,
    target: Option<[Frame; 2]>,
    leaving: Vec<(Surface, Option<Carrier>)>,
    /// Drag previews fading out after a drop, and when to remove them.
    fading_drags: Vec<(ContainerVisual, Instant)>,
    /// Only one screenshot can own the pill. Fading clipboard drags are independent.
    shot_flight: Option<ContainerVisual>,
    /// What is being dragged out of the stash.
    held: Option<Held>,
    region: Vec<(i32, i32, i32, i32, i32)>,
    /// The windows in the corners where something happens: top left, top right, bottom left, bottom right.
    pub corners: [Option<isize>; 4],
    pub side: Side,
    /// The pill is out without the others, so it takes the middle of the screen.
    alone: bool,
    /// What was out of sight goes to its new place unseen.
    unseen: bool,
    /// Something is full screen here, and the edge belongs to it.
    kept_off: bool,
    hide_at: Option<Instant>,
}

impl Overlay {
    pub fn new(gfx: &Rc<Gfx>, st: &State, m: &Monitor) -> Result<Overlay> {
        let (show, input) = win::pair(m.x, m.y, m.w, m.h)?;
        Self::inside(gfx, st, m, show, input).inspect_err(|_| {
            win::destroy(input);
            win::destroy(show);
        })
    }
    fn inside(gfx: &Rc<Gfx>, st: &State, m: &Monitor, show: isize, input: isize) -> Result<Overlay> {
        let scale = m.scale * st.cfg.general.size.factor();
        let c = &gfx.compositor;
        // Not the topmost layer: live pictures of windows go above it.
        let target = unsafe { c.cast::<ICompositorDesktopInterop>()?.CreateDesktopWindowTarget(smooth_platform::util::hwnd(show), false)? };
        let root = c.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let (bars, panels) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let glow = st.pal.accent;
        let touch = Touch::new(gfx, (620.0 * scale, 150.0 * scale), glow.alpha(0.55))?;
        root.Children()?.InsertAtTop(&touch.visual)?;
        root.Children()?.InsertAtTop(&bars)?;
        root.Children()?.InsertAtTop(&panels)?;
        let o = Overlay {
            ctx: Ctx { apps: 0, monitor: m.id, w: m.w as f32 / scale, h: m.h as f32 / scale },
            m: m.clone(),
            scale,
            show,
            input,
            input_bounds: (0, 0, 1, 1),
            gfx: gfx.clone(),
            _target: target,
            bars,
            panels,
            touch,
            style: GlassStyle::new(gfx, Backdrop::Solid, scale, Self::shadow(st), st.cfg.look.liquid)?,
            wall: None,
            solid: true,
            cover: None,
            veil: None,
            veil_gone: None,
            lens: Lens::new(gfx)?,
            thumbs: Thumbs::new(gfx, show),
            thumbs_at: None,
            thumbs_for: vec![],
            thumbs_bar: vec![],
            ledge: None,
            strip: None,
            strip_at: None,
            top_strip: None,
            bar: vec![],
            carriers: vec![],
            pop: None,
            sheet: None,
            menu: None,
            tip: None,
            cargo: None,
            target: None,
            leaving: vec![],
            fading_drags: vec![],
            shot_flight: None,
            held: None,
            region: vec![],
            corners: [None; 4],
            side: Side::Here,
            alone: false,
            unseen: false,
            kept_off: false,
            hide_at: None,
        };
        win::visible(show, true);
        win::visible(input, true);
        Ok(o)
    }
    fn shadow(st: &State) -> f32 {
        if st.pal.dark {
            1.0
        } else {
            0.55
        }
    }
    /// Pixels of the window as units of the interface.
    pub fn point(&self, x: i32, y: i32) -> (f32, f32) {
        (x as f32 / self.scale, y as f32 / self.scale)
    }
    /// Pixels of the desktop as units of the interface on this screen.
    pub fn desktop_point(&self, sx: i32, sy: i32) -> (f32, f32) {
        self.point(sx - self.m.x, sy - self.m.y)
    }

    /// Glass made of a blurred picture of the wallpaper; `None` for live blur or a plain colour.
    pub fn restyle(&mut self, st: &State, motion: Motion, solid: bool, wall: Option<&Rc<Bitmap>>) -> Result<()> {
        self.solid = solid;
        let backdrop = match wall {
            _ if solid => Backdrop::Solid,
            Some(b) => {
                let l = self.gfx.layer()?;
                l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0))?;
                l.stretch()?;
                let brush = l.brush().cast()?;
                self.wall = Some(l);
                Backdrop::Wallpaper(brush)
            }
            None => Backdrop::Live,
        };
        self.style = GlassStyle::new(&self.gfx, backdrop, self.scale, Self::shadow(st), st.cfg.look.liquid)?;
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            s.redo(&cx, &self.style)?;
        }
        self.target = None;
        if let Some(g) = &self.ledge {
            let black = st.cfg.bar.top_black;
            g.style(&dress(&self.style, black), &st.pal_if(black))?;
        }
        Ok(())
    }
    /// The bar at the top is one strip of glass from side to side. What is on it has no glass of its own.
    fn lay_ledge(&mut self, st: &State) -> Result<()> {
        if !st.ledge() {
            if let Some(g) = self.ledge.take() {
                self.bars.Children()?.Remove(&g.root)?;
            }
            return Ok(());
        }
        if self.ledge.is_none() {
            let g = Glass::new(&self.gfx, (self.m.w as f32, self.m.h as f32))?;
            g.set_anchor(0.5, 0.0)?;
            // Its upper edge and its ends are out of sight, so only the line under it is seen.
            g.dock((layout::DOCK * self.scale).round(), 0.0)?;
            let black = st.cfg.bar.top_black;
            g.style(&dress(&self.style, black), &st.pal_if(black))?;
            // It is the edge of the screen, and a shadow under it would lie on every window.
            g.flat(true)?;
            self.bars.Children()?.InsertAtBottom(&g.root)?;
            if self.side.shows(Island::Status) {
                g.show()?;
            }
            self.ledge = Some(g);
        }
        let Some(g) = &self.ledge else { return Ok(()) };
        g.move_to(Shape { rect: px(rect(-6.0, 0.0, self.ctx.w + 12.0, layout::TOP), self.scale), radius: 0.0 }, None)
    }

    /// Keep maximised windows from under a docked pill: they begin below it. Windows knows a strip by its window, and the
    /// one that shows things already has the strip of the bar.
    pub fn reserve_top(&mut self, on: bool) {
        if !on {
            self.top_strip = None;
            return;
        }
        let height = (layout::DOCK * self.scale).round() as i32;
        self.top_strip.get_or_insert_with(|| Strip::new(self.input, win::STRIP)).set(&self.m, true, height);
        self.strip_at = Some(Instant::now());
    }
    /// Keep maximised windows off the bar.
    pub fn reserve(&mut self, st: &State, on: bool) {
        if !on {
            self.strip = None;
            self.strip_at = None;
            return;
        }
        let height = (layout::STRIP * self.scale).round() as i32;
        self.strip.get_or_insert_with(|| Strip::new(self.show, win::STRIP)).set(&self.m, st.cfg.bar.edge == Edge::Top, height);
        self.strip_at = Some(Instant::now());
    }
    /// Re-apply the reserved strip if Explorer dropped it from this screen's work area.
    pub fn check_strip(&mut self, st: &State) {
        if self.strip_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        let dock = (layout::DOCK * self.scale).round() as i32;
        if self.top_strip.is_some() && smooth_platform::taskbar::work_area(self.m.id).is_some_and(|w| smooth_platform::taskbar::strip_uncovered(w, &self.m, true, dock)) {
            self.reserve_top(true);
        }
        if self.strip.is_none() {
            return;
        }
        let height = (layout::STRIP * self.scale).round() as i32;
        let top = st.cfg.bar.edge == Edge::Top;
        if smooth_platform::taskbar::work_area(self.m.id).is_some_and(|w| smooth_platform::taskbar::strip_uncovered(w, &self.m, top, height)) {
            self.reserve(st, true);
        }
    }
    /// The part of the monitor the bar needs, down to the edge: `left, top, right, bottom`.
    pub fn area(&self, st: &State) -> (i32, i32, i32, i32) {
        let (m, h) = (&self.m, ((layout::STRIP + 4.0 - layout::MARGIN) * self.scale).round() as i32);
        match st.cfg.bar.edge {
            Edge::Bottom => (m.x, m.y + m.h - h, m.x + m.w, m.y + m.h),
            Edge::Top => (m.x, m.y, m.x + m.w, m.y + h),
        }
    }
    pub fn forget_strip(&mut self) {
        self.top_strip = None;
        self.strip = None;
        self.strip_at = None;
    }

    /// Bring everything on this screen in line with the state.
    /// The picture of the wallpaper that stands for the desktop behind Start, or none if that is not wanted.
    pub fn cover(&mut self, wall: Option<&Rc<Bitmap>>) {
        self.cover = wall.and_then(|b| {
            let l = self.gfx.layer().ok()?;
            l.paint(b.w as f32, b.h as f32, 1.0, |p| p.image(b, p.area(), 0.0, 1.0)).ok()?;
            l.stretch().ok()?;
            Some(l)
        });
        // What lies there now was made of the old one.
        if let Some(v) = self.veil.take() {
            let _ = self.panels.Parent().and_then(|p| p.Children()).and_then(|k| k.Remove(&v.root));
            self.veil_gone = None;
        }
    }
    /// Lay something over the whole screen, below the bar and what is open, or take it away again. No window is
    /// touched: they are only not seen, or not clearly.
    fn lay(&mut self, st: &State, motion: Motion, want: Behind) -> Result<()> {
        use smooth_compose::glass::{fade_gently, zoom_gently};
        // As fast as the panels are, and not at all where they do not move either. Evenly, so that it goes along with
        // Start all the way and is not there at once.
        let time = motion.popover().mul_f32(VEIL);
        match (&self.veil, want) {
            (None, Behind::Off) => return Ok(()),
            (Some(v), Behind::Off) => {
                if self.veil_gone.is_none() {
                    fade_gently(&v.root, 0.0, time)?;
                    self.veil_gone = Some(Instant::now() + time);
                }
                return Ok(());
            }
            (Some(v), _) if v.kind == want => {
                // It may have been on its way out.
                if self.veil_gone.take().is_some() {
                    fade_gently(&v.root, 1.0, time)?;
                }
                return Ok(());
            }
            (Some(v), _) => {
                self.panels.Parent()?.Children()?.Remove(&v.root)?;
                self.veil = None;
            }
            (None, _) => {}
        }
        self.veil_gone = None;
        let c = &self.gfx.compositor;
        let size = (self.m.w as f32, self.m.h as f32);
        let (root, back, shade) = (c.CreateContainerVisual()?, c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        for v in [&back, &shade] {
            smooth_compose::glass::sized(v, size.0, size.1)?;
            root.Children()?.InsertAtTop(v)?;
        }
        smooth_compose::glass::sized(&root, size.0, size.1)?;
        // The wallpaper in place of the windows; or the windows out of focus; or, where nothing can be blurred or
        // the picture is not there yet, only a shade over them.
        let cover = self.cover.as_ref().filter(|_| want == Behind::Desktop);
        let dark = match (cover, c.CreateHostBackdropBrush()) {
            (Some(l), _) => {
                back.SetBrush(l.brush())?;
                0.14
            }
            (None, Ok(behind)) if !self.solid => {
                back.SetBrush(&behind)?;
                0.38
            }
            _ => 0.6,
        };
        shade.SetBrush(&c.CreateColorBrushWithColor(smooth_compose::glass::ui_color(st.pal.solid.alpha(dark)))?)?;
        self.panels.Parent()?.Children()?.InsertBelow(&root, &self.bars)?;
        // The picture comes a little closer than it is and settles; what is blurred live has no size to change.
        smooth_compose::glass::pivot(&back, size.0 / 2.0, size.1 / 2.0)?;
        if !time.is_zero() {
            smooth_compose::glass::fade(&root, Some(0.0), 0.0, Duration::ZERO, Duration::ZERO)?;
            zoom_gently(&back, Some(VEIL_FROM), 1.0, time)?;
        }
        fade_gently(&root, 1.0, time)?;
        self.veil = Some(Veil { root, kind: want });
        Ok(())
    }
    pub fn refresh(&mut self, st: &State, motion: Motion, shown: &Shown, dirty: u32) -> Result<()> {
        let sh = self.gfx.shared.clone();
        let mine = |p: &Option<Panel>| p.clone().filter(|p| p.monitor == self.m.id);
        let (panel, menu, tip) = (mine(&shown.panel), mine(&shown.menu), mine(&shown.picker).or_else(|| mine(&shown.tip)));
        self.lay(st, motion, veil(st, panel.as_ref().map(|p| &p.what)))?;
        let grown = panel.as_ref().and_then(|p| Some((grows_from(st, &p.what)?, views::size(st, &sh, self.ctx, &p.what))));
        let mut places = layout::islands(st, &sh, &mut self.ctx, grown);
        // Adding a pin changes the width of the whole bar. Keep the switches under the pointer.
        if matches!(panel.as_ref().map(|p| &p.what), Some(What::Quick(Quick::Tray))) {
            let old = self.surface(Slot::Bar(Island::Status)).filter(|s| s.what == What::Quick(Quick::Tray));
            if let (Some(old), Some((_, new))) = (old, places.iter().find(|p| p.0 == Island::Status)) {
                let dx = old.rect.x - new.x;
                places.retain_mut(|(i, r)| {
                    r.x += dx;
                    *i == Island::Status || (r.x >= layout::MARGIN && r.right() <= self.ctx.w - layout::MARGIN)
                });
            }
        }
        if self.alone {
            if let Some(p) = places.iter_mut().find(|p| p.0 == Island::Pill) {
                p.1.x = ((self.ctx.w - p.1.w) / 2.0).round();
            }
        }
        if let Some((i, x)) = shown.held {
            if let Some(p) = places.iter_mut().find(|p| p.0 == i) {
                p.1.x = x - p.1.w / 2.0;
            }
        }
        let bottom = st.cfg.bar.edge == Edge::Bottom;
        let edge = if bottom { (0.5, 1.0) } else { (0.5, 0.0) };
        // What stays in place while it grows: the side at its edge.
        let hold = |e: Edge| if e == Edge::Bottom { (0.5, 1.0) } else { (0.5, 0.0) };
        self.lay_ledge(st)?;
        let ledge = self.side.shows(Island::Status);
        // What lies on the bar at the top is not rounded off towards the edge: the bar is the edge.
        let lies = |i: Island, what: &What, r: &Rect| ledge && matches!(what, What::Island(_)) && st.on_ledge(i, r.h);
        let dock = |i: Island, lies: bool| match st.aloft(i) {
            true => ((layout::DOCK * self.scale).round(), if lies { 0.0 } else { (layout::EAR * self.scale).round() }),
            false => (0.0, 0.0),
        };
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let first = self.bar.is_empty();
        let unseen = std::mem::take(&mut self.unseen);

        let mut old = std::mem::take(&mut self.bar);
        for (i, r) in &places {
            let what = panel.as_ref().map(|p| &p.what).filter(|_| grown.is_some_and(|(owner, _)| owner == *i)).cloned().unwrap_or(What::Island(*i));
            match old.iter().position(|b| b.0 == *i) {
                Some(k) => {
                    let (_, mut s) = old.remove(k);
                    let held = shown.held.is_some_and(|h| h.0 == *i);
                    let opens = matches!(s.what, What::Island(_)) && !matches!(what, What::Island(_));
                    // Growing swings a little, going back does not.
                    let spring = match panel {
                        _ if held || unseen => None,
                        None if r.w <= s.rect.w && r.h <= s.rect.h => motion.retreat(),
                        _ => motion.panel(),
                    };
                    let at = hold(st.edge_of(*i));
                    s.glass.set_anchor(at.0, at.1)?;
                    // A panel that closes is seen going back, as it was seen coming. What lies on the bar at the top
                    // has no glass of its own, and the panel would be gone at once: it keeps its glass until it is small.
                    let shuts = spring.is_some() && !matches!(s.what, What::Island(_)) && matches!(what, What::Island(_));
                    if shuts {
                        s.update(&cx, &what, *r, dirty, spring)?;
                        let now = Instant::now();
                        s.glass.keep(now + s.glass.left(now));
                    }
                    let lies = lies(*i, &what, r);
                    s.dock(&cx, dock(*i, lies).0, dock(*i, lies).1)?;
                    s.glass.bare(lies)?;
                    s.glass.flat(ledge && matches!(what, What::Island(_)) && st.in_ledge(*i, r.h))?;
                    if !shuts {
                        s.update(&cx, &what, *r, dirty, spring)?;
                    }
                    if opens || held {
                        s.glass.lift(0.0, motion.feedback())?;
                        // Panels lie above the other islands.
                        if let Some((_, c)) = self.carriers.iter().find(|c| c.0 == *i) {
                            self.bars.Children()?.Remove(&c.visual)?;
                            self.bars.Children()?.InsertAtTop(&c.visual)?;
                        }
                    }
                    if *i == Island::Apps {
                        s.page.turn(&cx, panel.as_ref().is_some_and(|p| p.what == What::Start))?;
                    }
                    self.bar.push((*i, s));
                }
                None => {
                    let mut s = Surface::new(&cx, &self.style, size, &what, *r, hold(st.edge_of(*i)))?;
                    let lies = lies(*i, &what, r);
                    s.dock(&cx, dock(*i, lies).0, dock(*i, lies).1)?;
                    s.glass.bare(lies)?;
                    s.glass.flat(ledge && matches!(what, What::Island(_)) && st.in_ledge(*i, r.h))?;
                    let c = Carrier::new(&self.gfx, &s.glass)?;
                    self.bars.Children()?.InsertAtTop(&c.visual)?;
                    if first || !self.side.shows(*i) {
                        c.stow()?;
                        s.glass.show()?;
                    } else {
                        s.glass.pop_in(px(*r, self.scale).center_point(), motion.popover())?;
                    }
                    self.carriers.push((*i, c));
                    self.bar.push((*i, s));
                }
            }
        }
        for (i, s) in old {
            s.glass.pop_out(motion.popover())?;
            let c = self.carriers.iter().position(|c| c.0 == i).map(|k| self.carriers.remove(k).1);
            self.leaving.push((s, c));
        }

        if first {
            self.carry(st, motion, None, |i| self.side.shows(i).then_some(true));
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };

        // What floats: at most one popover, one sheet, one menu, one tooltip.
        let floating = |p: &Option<Panel>, sheet: bool| p.clone().filter(|p| grown.is_none() && in_the_middle(&p.what) == sheet);
        let apps = places.iter().find(|i| i.0 == Island::Apps && st.cfg.bar.magnify).map(|i| i.1);
        let rect_of = |p: &Panel| {
            let s = views::size(st, &sh, cx.ctx, &p.what);
            match &p.what {
                w if in_the_middle(w) => layout::middle(cx.ctx, s),
                What::Menu(_) => layout::at(st, cx.ctx, p.from.x, p.from.y, s),
                // Magnified apps reach above the bar.
                What::Tip(_) => layout::above(st, cx.ctx, p.from, s, if apps.is_some_and(|a| a.contains(p.from.cx(), p.from.cy())) { 19.0 } else { 9.0 }),
                w if floats(st, w) => layout::settled(st, cx.ctx, w, layout::popover(st, cx.ctx, layout::opens_from(st, cx.ctx, w, p.from), s)),
                _ => layout::above(st, cx.ctx, p.from, s, 10.0),
            }
        };
        let near = |p: &Option<Panel>| p.as_ref().map_or(edge, |p| hold(layout::edge_at(st, cx.ctx, p.from.cy())));
        let (pop_edge, tip_edge) = (near(&panel), near(&tip));
        let slots = [(&mut self.pop, floating(&panel, false), pop_edge), (&mut self.sheet, floating(&panel, true), (0.5, 0.5)), (&mut self.menu, menu, (0.0, 0.0)), (&mut self.tip, tip, tip_edge)];
        for (slot, want, anchor) in slots {
            match (slot.as_mut(), want) {
                (Some(s), Some(p)) => {
                    let r = rect_of(&p);
                    let jump = matches!(p.what, What::Menu(_)) && s.what != p.what;
                    // From one app to the next the pointer is waiting for the pictures.
                    let quick = s.what == p.what || matches!((&s.what, &p.what), (What::Windows(_), What::Windows(_)));
                    s.update(&cx, &p.what, r, dirty, if jump { None } else { motion.follow().filter(|_| quick).or(motion.panel()) })?;
                }
                (None, Some(p)) => {
                    let r = rect_of(&p);
                    let s = Surface::new(&cx, &self.style, size, &p.what, r, anchor)?;
                    self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                    let at = match &p.what {
                        What::Menu(_) => (p.from.x, p.from.y),
                        _ if anchor == (0.5, 0.5) => (r.cx(), r.cy()),
                        _ => (p.from.cx(), if anchor.1 > 0.5 { r.bottom() } else { r.y }),
                    };
                    let time = if p.what == What::Switcher { motion.popover().mul_f32(0.6) } else { motion.popover() };
                    s.glass.pop_in((at.0 * self.scale, at.1 * self.scale), time)?;
                    *slot = Some(s);
                }
                (Some(_), None) => {
                    let s = slot.take().unwrap();
                    s.glass.pop_out(motion.popover().mul_f32(0.8))?;
                    self.leaving.push((s, None));
                }
                (None, None) => {}
            }
        }
        self.haul(st, motion, shown.cargo.as_ref(), dirty)?;
        if self.cargo.is_none() {
            self.pictures(motion);
        }
        self.mask(st);
        Ok(())
    }

    /// The picture of a carried window, if any of it is on this screen.
    fn card(&self, c: &Cargo) -> Option<Rect> {
        let (x, y) = self.point(c.at.0 - self.m.x, c.at.1 - self.m.y);
        let (w, h) = views::widgets::PREVIEW;
        let r = rect(x - c.grip.0, y - c.grip.1, w, h);
        (r.right() > 0.0 && r.x < self.ctx.w && r.bottom() > 0.0 && r.y < self.ctx.h).then_some(r)
    }
    pub fn concerns(&self, c: &Cargo) -> bool {
        c.to.is_some_and(|l| l.monitor == self.m.id) || self.card(c).is_some()
    }
    /// The pointer moves with a window, or without one again. Screens next to each other each show
    /// their part of the picture.
    pub fn haul(&mut self, st: &State, motion: Motion, cargo: Option<&Cargo>, dirty: u32) -> Result<()> {
        if cargo.is_none() && self.cargo.is_none() && self.target.is_none() {
            return Ok(());
        }
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let size = (self.m.w as f32, self.m.h as f32);
        let card = cargo.and_then(|c| Some((What::Carried(c.win), self.card(c)?)));
        match (self.cargo.as_mut(), &card) {
            (Some(s), Some((what, r))) => s.update(&cx, what, *r, dirty, None)?,
            (None, Some((what, r))) => {
                // At once: it takes the place of what the pointer was on.
                let s = Surface::new(&cx, &self.style, size, what, *r, (0.0, 0.0))?;
                self.panels.Children()?.InsertAtTop(&s.glass.root)?;
                s.glass.show()?;
                self.cargo = Some(s);
            }
            (Some(_), None) => {
                let s = self.cargo.take().unwrap();
                s.glass.pop_out(motion.popover())?;
                self.leaving.push((s, None));
                self.thumbs.clear();
                self.thumbs_for.clear();
            }
            (None, None) => {}
        }
        if self.cargo.is_some() {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.show_pictures(&list);
        }

        let k = self.scale;
        let to = cargo.and_then(|c| c.to).filter(|l| l.monitor == self.m.id).map(|l| l.seen.offset(-self.m.x as f32, -self.m.y as f32).inset(3.0 * k, 3.0 * k));
        match (to, &self.target) {
            (Some(to), t) => {
                if t.is_none() {
                    let accent = st.pal.accent;
                    let f = [Frame::new(&self.gfx, size, (2.0 * k).round(), accent)?, Frame::new(&self.gfx, size, 0.0, accent.alpha(0.12))?];
                    for f in &f {
                        self.panels.Children()?.InsertAtBottom(&f.visual)?;
                    }
                    self.target = Some(f);
                }
                for f in self.target.iter().flatten() {
                    // It opens out of the picture.
                    if let (None, Some((_, r))) = (f.at(), &card) {
                        f.go(px(*r, k), 15.0 * k, None, motion.popover())?;
                    }
                    f.go(to, 11.0 * k, motion.follow(), motion.popover())?;
                }
            }
            (None, Some(t)) => {
                for f in t {
                    f.hide(motion.popover())?;
                }
            }
            (None, None) => {}
        }
        Ok(())
    }
    /// The open popover and what is between it and the edge, on the desktop.
    pub fn nest(&self, st: &State) -> Option<Rect> {
        let r = self.pop.as_ref()?.rect;
        let r = if layout::edge_at(st, self.ctx, r.cy()) == Edge::Bottom { rect(r.x, r.y, r.w, self.ctx.h - r.y) } else { rect(r.x, 0.0, r.w, r.bottom()) };
        Some(px(r, self.scale).offset(self.m.x as f32, self.m.y as f32))
    }
    /// Drop the thumbnail composition device after a display or graphics reset and refresh any open preview.
    pub fn recover_thumbs(&mut self) {
        self.thumbs.recover();
        self.thumbs_for.clear();
        let list = self.wanted_pictures();
        if list.is_empty() {
            self.thumbs_at = None;
        } else {
            self.thumbs_for = list;
            self.thumbs_at = Some(Instant::now());
        }
    }
    /// Rebuild thumbnails only when their composition device has been lost.
    pub fn check_thumbs(&mut self) {
        if !self.thumbs.healthy() {
            self.recover_thumbs();
        }
    }
    /// Live pictures of windows belong to the compositor, not to our glass, so they are placed by hand. They
    /// cannot travel with it: they go when it sets out, and come when it is there.
    fn pictures(&mut self, motion: Motion) {
        self.pictures_after(motion, Duration::ZERO);
    }
    /// `least`: how long what they are on is still on its way, at least.
    fn pictures_after(&mut self, motion: Motion, least: Duration) {
        let list = self.wanted_pictures();
        let now = Instant::now();
        let there = self.pop.as_ref().map_or(Duration::ZERO, |s| s.glass.left(now));
        let delay = if self.sheet.is_some() { motion.content_out() / 2 } else { motion.popover().max(there) }.max(least);
        // A picture on an island that moves or leaves would stay behind: it goes at once and comes back when the island is there.
        // A picture whose icon has only now been loaded is shown anew, with it.
        self.thumbs.badges(self.badges());
        let bar = self.bar_pictures();
        let old = std::mem::replace(&mut self.thumbs_bar, bar);
        let stays = &self.thumbs_bar;
        self.thumbs.keep(|h, at| !old.contains(&(h, at)) || stays.contains(&(h, at)));
        match plan_thumbs(&list, self.thumbs.shows(&list), self.thumbs_at, &self.thumbs_for, now, delay) {
            ThumbPlan::Clear => {
                self.thumbs.clear();
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Shown => {
                self.thumbs_at = None;
                self.thumbs_for.clear();
            }
            ThumbPlan::Keep => {}
            ThumbPlan::Wait(at) => {
                if !self.thumbs.any(&list) {
                    // The windows of another app, whose panel this was a moment ago.
                    self.thumbs.clear();
                }
                self.thumbs_for = list;
                self.thumbs_at = Some(at);
            }
        }
    }
    fn wanted_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        let panels = [&self.sheet, &self.pop, &self.cargo].into_iter().flatten().flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(r.offset(s.rect.x, s.rect.y), k))));
        panels.chain(self.bar_pictures()).collect()
    }
    /// How large the picture of a window is.
    pub fn picture_size(&self, win: isize) -> Option<(f32, f32)> {
        self.thumbs.source_size(win)
    }
    /// A window was minimised: its picture goes from where it was into its place on the bar. `was`: where it was on
    /// the desktop. `false` if nothing is shown.
    pub fn genie(&mut self, st: &State, win: isize, was: (i32, i32, i32, i32), size: (f32, f32)) -> bool {
        use smooth_core::genie;
        let k = self.scale;
        // The picture is the window without the edge that only the mouse can feel, so it is centred on where the window was.
        let centre = (was.0 as f32 + was.2 as f32 / 2.0 - self.m.x as f32, was.1 as f32 + was.3 as f32 / 2.0 - self.m.y as f32);
        let from = rect(centre.0 - size.0 / 2.0, centre.1 - size.1 / 2.0, size.0, size.1);
        // Into its own picture if those are on the bar, else into the icon of its app, or of the folder that is in.
        let button = || {
            let id = st.owner.get(&win)?;
            let key = st.cfg.bar.folder_of(id).map_or(id.clone(), |f| smooth_core::tasks::folder_key(f.id));
            let s = self.surface(Slot::Bar(Island::Apps))?;
            let p = s.page.out.spots.iter().find(|p| p.drag.as_deref() == Some(key.as_str()))?;
            Some(px(p.r.offset(s.rect.x, s.rect.y).center(26.0, 26.0), k))
        };
        let bottom = st.cfg.bar.edge == Edge::Bottom;
        let edge = rect(self.m.w as f32 / 2.0 - 20.0 * k, if bottom { self.m.h as f32 - 30.0 * k } else { 4.0 * k }, 40.0 * k, 26.0 * k);
        // Where it waits with its name, the icon there is its place.
        let name = || {
            let s = self.surface(Slot::Bar(Island::Folders))?;
            let p = s.page.out.spots.iter().find(|p| matches!(p.act, Act::Window(h) if h == win))?;
            Some(px(rect(p.r.x + 7.0, p.r.cy() - 10.0, 20.0, 20.0).offset(s.rect.x, s.rect.y), k))
        };
        let to = self.bar_pictures().into_iter().find(|p| p.0 == win).map(|p| p.1).or_else(name).or_else(button).unwrap_or(edge);
        let way = |c: genie::Curve| smooth_compose::thumbs::Way { pieces: c.pieces, end: c.end };
        let rows: Vec<_> = genie::plan(from, to, size, false)
            .into_iter()
            .map(|b| smooth_compose::thumbs::Row {
                lines: b.lines,
                tall: way(b.tall),
                top: way(b.top),
                slant: way(b.slant),
                left: way(b.left),
                spread: way(b.spread),
                width: way(b.width),
                wide: way(b.wide),
                lean: way(b.lean),
                shift: way(b.shift),
            })
            .collect();
        let flies = self.thumbs.fly(win, &rows, genie::TIME);
        if flies {
            // Its picture on the bar waits for it to arrive.
            self.thumbs_for = self.wanted_pictures();
            self.thumbs_at = Some(Instant::now() + Duration::from_secs_f32(genie::TIME));
        }
        flies
    }
    /// What lies on the pictures of windows: the icon of an app in front of its window on the bar.
    fn badges(&self) -> Vec<smooth_compose::thumbs::Badge> {
        let k = self.scale;
        let on = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| &b.1);
        on.flat_map(|s| {
            let at = move |r: &Rect| px(r.offset(s.rect.x, s.rect.y), k);
            s.page.out.badges.iter().map(move |(source, on, picture, r)| smooth_compose::thumbs::Badge { source: *source, on: at(on), picture: picture.clone(), at: at(r) })
        })
        .collect()
    }
    /// Show these pictures of windows, with what lies on them.
    fn show_pictures(&mut self, list: &[(isize, Rect)]) {
        self.thumbs.badges(self.badges());
        self.thumbs.show(list, 9.0 * self.scale);
    }
    /// The pictures on islands that are on show and at rest as islands.
    fn bar_pictures(&self) -> Vec<(isize, Rect)> {
        let k = self.scale;
        let on = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| &b.1);
        on.flat_map(|s| s.page.out.thumbs.iter().map(move |(h, r)| (*h, px(r.offset(s.rect.x, s.rect.y), k)))).collect()
    }

    /// How far a corner of the screen reaches, in pixels.
    pub fn corner_reach(&self) -> i32 {
        (2.0 * self.scale).round().max(2.0) as i32
    }
    /// A corner where something happens hears the pointer. The others have no window.
    fn hot_corners(&mut self, st: &State) {
        let reach = self.corner_reach();
        for (i, c) in st.cfg.general.corners.all().into_iter().enumerate() {
            match (c != Corner::Nothing, self.corners[i]) {
                (true, None) => {
                    let (x, y) = (if i % 2 == 0 { self.m.x } else { self.m.x + self.m.w - reach }, if i < 2 { self.m.y } else { self.m.y + self.m.h - reach });
                    self.corners[i] = win::corner(x, y, reach).ok();
                }
                (false, Some(h)) => {
                    win::destroy(h);
                    self.corners[i] = None;
                }
                _ => {}
            }
        }
    }
    /// Take clicks exactly where there is glass.
    fn mask(&mut self, st: &State) {
        self.hot_corners(st);
        let k = self.scale;
        let mut v: Vec<_> = vec![];
        if self.side != Side::Here && !self.kept_off {
            // A thread at the edge brings the bar back.
            let strip = (2.0 * k).round().max(2.0) as i32;
            let y = if st.cfg.bar.edge == Edge::Bottom { self.m.h - strip } else { 0 };
            v.push((0, y, self.m.w, y + strip, 0));
        }
        let resting: Vec<Rect> = self.bar.iter().filter(|b| self.side.shows(b.0) && matches!(b.1.what, What::Island(_))).map(|b| self.to_the_edge(st, b.0, b.1.rect)).collect();
        for r in resting {
            let r = px(r, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, 0));
        }
        for s in self.bar.iter().filter(|b| self.side.shows(b.0)).map(|b| &b.1).chain([&self.pop, &self.sheet, &self.menu].into_iter().flatten()) {
            let r = px(s.rect, k);
            v.push((r.x as i32, r.y as i32, r.right() as i32, r.bottom() as i32, (views::radius(&s.what, s.rect.h) * k) as i32));
        }
        // While windows are chosen from, a click anywhere else on this screen is ours: it means never mind.
        if [&self.pop, &self.sheet].into_iter().flatten().any(|s| s.what == What::Switcher) {
            v.push((0, 0, self.m.w, self.m.h, 0));
        }
        if v != self.region {
            let bounds = smooth_core::layout::input_bounds(&v, self.m.w, self.m.h);
            if bounds != self.input_bounds {
                win::place(self.input, self.m.x + bounds.0, self.m.y + bounds.1, bounds.2, bounds.3);
                self.input_bounds = bounds;
            }
            win::region(self.input, (bounds.0, bounds.1), &v);
            self.region = v;
        }
    }

    /// The part between the middle of an island and the edge of the screen. It belongs to the island
    /// too: the edge is easy to hit, and the pointer is there when it has called the bar. The button for the
    /// desktop has all of its corner.
    fn to_the_edge(&self, st: &State, i: Island, r: Rect) -> Rect {
        if i == Island::Pill && st.docked() {
            // A pointer that comes close to the pill at the top means it.
            return rect(r.x - layout::NEAR, 0.0, r.w + 2.0 * layout::NEAR, r.h + layout::NEAR / 2.0);
        }
        let corner = i == Island::ShowDesktop && r.right() > self.ctx.w - layout::MARGIN - 1.0;
        let r = if corner { rect(r.x, r.y, self.ctx.w - r.x, r.h) } else { r };
        match st.edge_of(i) {
            Edge::Bottom => rect(r.x, r.cy(), r.w, self.ctx.h - r.cy()),
            Edge::Top => rect(r.x, 0.0, r.w, r.cy()),
        }
    }

    /// The places whose list changed under its chrome since anyone asked.
    pub fn swapped(&mut self) -> Vec<Slot> {
        let mut out = vec![];
        for (i, s) in &mut self.bar {
            if std::mem::take(&mut s.swapped) {
                out.push(Slot::Bar(*i));
            }
        }
        for (slot, s) in [(Slot::Pop, &mut self.pop), (Slot::Sheet, &mut self.sheet), (Slot::Menu, &mut self.menu)] {
            if let Some(s) = s {
                if std::mem::take(&mut s.swapped) {
                    out.push(slot);
                }
            }
        }
        for s in [&mut self.tip, &mut self.cargo].into_iter().flatten() {
            s.swapped = false;
        }
        out
    }
    pub fn surface(&self, s: Slot) -> Option<&Surface> {
        match s {
            Slot::Menu => self.menu.as_ref(),
            Slot::Sheet => self.sheet.as_ref(),
            Slot::Pop => self.pop.as_ref(),
            Slot::Bar(i) => self.bar.iter().find(|b| b.0 == i).map(|b| &b.1),
        }
    }
    /// Do something to a surface that may paint.
    pub fn with<R>(&mut self, st: &State, motion: Motion, s: Slot, f: impl FnOnce(&Cx, &mut Surface) -> R) -> Option<R> {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let surface = match s {
            Slot::Menu => self.menu.as_mut(),
            Slot::Sheet => self.sheet.as_mut(),
            Slot::Pop => self.pop.as_mut(),
            Slot::Bar(i) => self.bar.iter_mut().find(|b| b.0 == i).map(|b| &mut b.1),
        }?;
        Some(f(&cx, surface))
    }
    /// What is at a point, from the top layer down.
    pub fn hit(&self, st: &State, x: f32, y: f32) -> Option<(Slot, Option<Place>)> {
        let mut slots = vec![Slot::Menu, Slot::Sheet, Slot::Pop];
        // An open panel covers its neighbours.
        let (open, rest): (Vec<_>, Vec<_>) = self.bar.iter().filter(|b| self.side.shows(b.0)).partition(|b| !matches!(b.1.what, What::Island(_)));
        slots.extend(open.into_iter().chain(rest).map(|b| Slot::Bar(b.0)));
        slots.into_iter().find_map(|s| {
            let f = self.surface(s)?;
            let below = || {
                let What::Island(i) = f.what else { return None };
                self.to_the_edge(st, i, f.rect).contains(x, y).then(|| ((x - f.rect.x).clamp(0.0, f.rect.w - 1.0), f.rect.h / 2.0))
            };
            let (lx, ly) = f.local(x, y).or_else(below)?;
            Some((s, f.page.hit(lx, ly)))
        })
    }
    pub fn spot(&self, s: Slot, p: Place) -> Option<(&Spot, Rect)> {
        let f = self.surface(s)?;
        Some((f.page.spot(p)?, f.page.place(p)?.offset(f.rect.x, f.rect.y)))
    }
    /// The rows that can be dragged, by what they are called, and where they are on the screen.
    pub fn rows(&self, s: Slot) -> Vec<(String, Rect)> {
        let Some(f) = self.surface(s) else { return vec![] };
        f.page.order().into_iter().filter_map(|p| Some((f.page.spot(p)?.drag.clone()?, f.page.place(p)?.offset(f.rect.x, f.rect.y)))).collect()
    }
    /// Where a folder is on the bar. One that is so new that it has not been painted is where its apps are.
    pub fn folder_place(&self, st: &State, id: u32) -> Option<Rect> {
        let (key, f) = (smooth_core::tasks::folder_key(id), st.cfg.bar.app_folder(id)?);
        let bar = self.surface(Slot::Bar(Island::Apps))?;
        let of = |k: &String| *k == key || f.apps.contains(k);
        bar.page.out.spots.iter().find(|s| s.drag.as_ref().is_some_and(of)).map(|s| s.r.offset(bar.rect.x, bar.rect.y))
    }
    pub fn island(&self, i: Island) -> Option<Rect> {
        self.bar.iter().find(|b| b.0 == i).map(|b| b.1.rect)
    }

    /// The pointer is over the apps, at `x` in units of the interface, or no longer there.
    pub fn magnify(&self, x: Option<f32>, motion: Motion) {
        let _ = match x {
            Some(x) => {
                let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
                self.lens.follow((x - left) * self.scale)
            }
            None => Ok(()),
        }
        .and_then(|_| self.lens.strength(x.is_some() as u8 as f32, motion.popover()));
    }
    pub fn lens_to(&self, x: f32) {
        let left = self.island(Island::Apps).map_or(0.0, |r| r.x);
        let _ = self.lens.follow((x - left) * self.scale);
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        for (_, s) in &self.bar {
            s.page.levels(v, time);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.bar.iter().any(|b| self.side.shows(b.0) && b.1.page.has_wave())
    }

    /// Send islands over the edge (`false`) or bring them back (`true`), in a wave that starts at
    /// `from`, a place along the bar, or ends there. Returns how long the last one is on its way.
    fn carry(&self, st: &State, motion: Motion, from: Option<f32>, which: impl Fn(Island) -> Option<bool>) -> Duration {
        let cx = Cx { gfx: &self.gfx, st, motion, ctx: self.ctx, scale: self.scale, lens: &self.lens };
        let x = from.unwrap_or(self.ctx.w / 2.0);
        let dy = |i: Island| if st.edge_of(i) == Edge::Bottom { 76.0 } else { -76.0 } * self.scale;
        // The pill alone comes out from below itself.
        let far = |r: Rect| if self.alone { 0.0 } else { (r.x - x).max(x - r.right()).max(0.0) };
        let list: Vec<_> = self.bar.iter().filter_map(|(i, s)| Some((*i, s, &self.carriers.iter().find(|c| c.0 == *i)?.1, which(*i)?))).collect();
        let (first, last) = list.iter().map(|l| far(l.1.rect)).fold((f32::MAX, 0.0f32), |a, f| (a.0.min(f), a.1.max(f)));
        let mut longest = Duration::ZERO;
        for (i, s, c, on) in list {
            let f = far(s.rect);
            // Gathered under the pointer, from where they spread out.
            let pull = if self.alone { 0.0 } else { ((x - s.rect.cx()) * 0.24).clamp(-150.0, 150.0) * self.scale };
            let _ = if on {
                let after = motion.wave(f - first);
                if i == Island::Apps {
                    let _ = s.page.emerge(&cx, x - s.rect.x, after);
                }
                // What grows from less swings further, so the place of the pointer stands out.
                let near = (1.0 - f / 600.0).max(0.0);
                c.enter(Away { x: pull, y: dy(i), scale: 0.66 - 0.36 * near }, motion.emerge(near), after, motion.content_out())
            } else {
                // The furthest go first, the last one is where the pointer was.
                let after = motion.wave((last - f) * 0.4);
                longest = longest.max(after);
                c.leave(Away { x: pull * 0.6, y: dy(i), scale: 0.72 }, motion.sink(), after, motion.popover())
            };
        }
        longest + motion.popover()
    }

    /// Step aside, or come back. `from`: where along the bar the pointer is, if it is on this screen.
    pub fn step_aside(&mut self, st: &State, motion: Motion, side: Side, from: Option<f32>) {
        let was = std::mem::replace(&mut self.side, side);
        if was == side {
            return;
        }
        if side.shows(Island::Pill) {
            let alone = side == Side::Pill;
            self.unseen |= !was.shows(Island::Pill) && self.alone != alone;
            self.alone = alone;
        }
        let time = self.carry(st, motion, from, |i| Some(side.shows(i)).filter(|on| *on != was.shows(i)));
        self.pictures_after(motion, time);
        if let Some(g) = &self.ledge {
            // The strip comes and goes with what is on it.
            let on = side.shows(Island::Status);
            if on && !g.visible() {
                let _ = g.show();
            }
            let _ = smooth_compose::glass::fade(&g.root, None, if on { 1.0 } else { 0.0 }, time, Duration::ZERO);
        }
        if side == Side::Gone {
            // Gone from the screen altogether, so the system can hand it to the video or the game.
            self.hide_at = Some(Instant::now() + time + Duration::from_millis(60));
            if !self.kept_off {
                win::raise(self.input);
            }
        } else if was == Side::Gone {
            self.wake();
        }
        self.mask(st);
    }
    fn wake(&mut self) {
        self.hide_at = None;
        win::visible(self.show, true);
        win::raise(self.show);
        win::raise(self.input);
    }
    /// Leave the edge to what is full screen: neither the pointer nor clicks end up with us there.
    pub fn keep_off(&mut self, st: &State, on: bool) {
        if std::mem::replace(&mut self.kept_off, on) != on {
            self.mask(st);
        }
    }
    /// Whether the islands are, or would be, at `x` along the bar. The button in the corner does not count.
    pub fn spans(&self, x: f32) -> bool {
        let row = || self.bar.iter().filter(|b| b.0 != Island::ShowDesktop).map(|b| b.1.rect);
        row().any(|r| r.x <= x) && row().any(|r| r.right() >= x)
    }
    /// The pointer touches the edge where the bar is hidden: answer at once.
    pub fn touched(&mut self, st: &State, motion: Motion, x: f32) {
        let time = motion.bloom();
        if time.is_zero() || self.side == Side::Here {
            return;
        }
        if self.side == Side::Gone {
            self.wake();
            self.hide_at = Some(Instant::now() + time);
        }
        let _ = self.touch.at(x * self.scale, if st.cfg.bar.edge == Edge::Bottom { self.m.h as f32 } else { 0.0 }, time);
    }
    /// An island rises to meet the pointer.
    pub fn lift(&self, st: &State, i: Island, up: bool, motion: Motion) {
        // Nor one with pictures of windows on it, which could not come along.
        let Some(s) = self.surface(Slot::Bar(i)).filter(|s| i != Island::Apps && s.page.out.thumbs.is_empty() && (!up || matches!(s.what, What::Island(_)))) else { return };
        // What is part of the edge does not leave it.
        let dy = if st.aloft(i) {
            0.0
        } else if st.cfg.bar.edge == Edge::Bottom {
            -3.0
        } else {
            3.0
        } * self.scale;
        let _ = s.glass.lift(if up && !motion.reduced { dy.round() } else { 0.0 }, motion.follow());
    }
    /// Would something of this size show here, with the pointer there on the desktop?
    pub fn touches(&self, (w, h): (f32, f32), at: (i32, i32)) -> bool {
        // As it leans, it takes a little more.
        let (x, y, r) = (at.0 - self.m.x, at.1 - self.m.y, (w.max(h) * self.scale) as i32 + 40);
        x > -r && x < self.m.w + r && y > -r && y < self.m.h + r
    }
    /// Something of the stash hangs on the pointer. Screens next to each other show their part of it.
    pub fn hold(&mut self, motion: Motion, b: &Bitmap, size: (f32, f32), at: (i32, i32), lean: f32) -> Result<()> {
        let k = self.scale;
        if self.held.is_none() {
            if !self.touches(size, at) {
                return Ok(());
            }
            let (w, h) = ((size.0 * k).round(), (size.1 * k).round());
            // By its lower part, so that the place it goes to can be seen.
            let v = Held::new(&self.gfx, b, (w, h), (w / 2.0, h * 0.86), k, motion.follow())?;
            self.panels.Children()?.InsertAtTop(&v.root)?;
            self.held = Some(v);
            // Over windows that stay on top as well.
            self.raise();
        }
        let v = self.held.as_ref().unwrap();
        v.at((at.0 - self.m.x) as f32, (at.1 - self.m.y) as f32)?;
        v.lean(lean, motion.swing())
    }
    /// The button is up. What was held goes into the program below, or is gone at once.
    pub fn let_go(&mut self, motion: Motion, gently: bool) {
        let Some(v) = self.held.take() else { return };
        let time = if gently { motion.popover() } else { Duration::ZERO };
        if !time.is_zero() {
            let _ = v.leave(motion.retreat(), time);
        }
        self.fading_drags.push((v.root, Instant::now() + time));
    }
    pub fn end_flight(&mut self) -> bool {
        let Some(v) = self.shot_flight.take() else { return false };
        let _ = self.panels.Children().and_then(|c| c.Remove(&v));
        true
    }
    /// The picture of a screenshot flies from the pointer into the pill. Says when it is there; `None`
    /// if it cannot go.
    pub fn fly(&mut self, st: &State, motion: Motion, f: &Flight) -> Option<Duration> {
        if st.pill() != Pill::Shot {
            return None;
        }
        let (b, at) = (&f.picture, f.at);
        let time = motion.flight();
        let k = self.scale;
        let pill = self.surface(Slot::Bar(Island::Pill)).filter(|s| !time.is_zero() && self.side.shows(Island::Pill) && matches!(s.what, What::Island(_)))?.rect;
        let to = px(views::bar::shot_place(st)?.offset(pill.x, pill.y), k);
        // As large as the pointer can hold, and all of it on the screen.
        let w = (f.width * k).min(self.m.w as f32 / 3.0);
        let h = w * to.h / to.w;
        let on = |at: i32, size: f32, all: i32| (at as f32 - size / 2.0).clamp(12.0 * k, (all as f32 - size - 12.0 * k).max(12.0 * k));
        let from = rect(on(at.0 - self.m.x, w, self.m.w), on(at.1 - self.m.y, h, self.m.h), w, h);
        let v = smooth_compose::play::fly(&self.gfx, b, k, from, to, views::bar::SHOT_ROUND * k, f.fresh, time).ok()?;
        self.panels.Children().and_then(|c| c.InsertAtTop(&v)).ok()?;
        self.shot_flight = Some(v);
        Some(time)
    }
    /// Something has landed in an island: it gives way for a moment.
    pub fn land(&self, i: Island, motion: Motion) {
        if let Some(s) = self.surface(Slot::Bar(i)).filter(|_| !motion.reduced && self.side.shows(i)) {
            let _ = s.glass.press(true, None).and_then(|_| s.glass.press(false, motion.bounce()));
        }
    }
    /// For games: not even the thread at the edge stays.
    pub fn vanish(&self, gone: bool) {
        win::visible(self.input, !gone);
    }

    /// Finish what was scheduled. Returns when to look again.
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let mut next: Option<Instant> = None;
        let mut soon = |t: Option<Instant>| {
            if let Some(t) = t {
                next = Some(next.map_or(t, |n| n.min(t)));
            }
        };
        for s in self.bar.iter_mut().map(|b| &mut b.1).chain([&mut self.pop, &mut self.sheet, &mut self.menu, &mut self.tip, &mut self.cargo].into_iter().flatten()) {
            soon(s.tick(now));
        }
        self.leaving.retain_mut(|(s, c)| {
            let t = s.tick(now);
            soon(t);
            // A surface on its way out lives until its glass is hidden.
            let keep = s.glass.leaving();
            if !keep {
                let _ = match c {
                    Some(c) => self.bars.Children().and_then(|k| k.Remove(&c.visual)),
                    None => self.panels.Children().and_then(|k| k.Remove(&s.glass.root)),
                };
            }
            keep
        });
        if self.veil_gone.is_some_and(|t| now >= t) {
            self.veil_gone = None;
            if let Some(v) = self.veil.take() {
                let _ = self.panels.Parent().and_then(|p| p.Children()).and_then(|k| k.Remove(&v.root));
            }
        }
        soon(self.veil_gone);
        if self.thumbs_at.is_some_and(|t| now >= t) {
            self.thumbs_at = None;
            self.thumbs_for.clear();
            let list = self.wanted_pictures();
            self.show_pictures(&list);
        }
        soon(self.thumbs_at);
        soon(self.thumbs.landed(now));
        let panels = &self.panels;
        self.fading_drags.retain(|(v, t)| {
            if now >= *t {
                let _ = panels.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        soon(self.fading_drags.iter().map(|f| f.1).min());
        if self.hide_at.is_some_and(|t| now >= t) {
            self.hide_at = None;
            win::visible(self.show, false);
        }
        soon(self.hide_at);
        next
    }
    pub fn raise(&self) {
        if self.side != Side::Gone {
            win::raise(self.show);
            win::raise(self.input);
        } else if !self.kept_off {
            win::raise(self.input);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.thumbs.clear();
        self.top_strip = None;
        self.strip = None;
        crate::uia::forget(self.input);
        crate::drop::refuse(self.input);
        self.corners.iter().flatten().for_each(|h| win::destroy(*h));
        win::destroy(self.input);
        win::destroy(self.show);
    }
}

#[derive(Debug, PartialEq)]
enum ThumbPlan {
    Clear,
    Shown,
    Keep,
    Wait(Instant),
}

/// Decide whether live window previews need a new reveal timer. Repeated refreshes while a popover
/// is still opening must keep the first deadline instead of pushing it forward indefinitely.
fn plan_thumbs(list: &[(isize, Rect)], shown: bool, pending_at: Option<Instant>, pending_for: &[(isize, Rect)], now: Instant, delay: Duration) -> ThumbPlan {
    if list.is_empty() {
        return ThumbPlan::Clear;
    }
    if shown {
        return ThumbPlan::Shown;
    }
    if pending_at.is_some() && pending_for == list {
        return ThumbPlan::Keep;
    }
    ThumbPlan::Wait(now + delay)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_start_that_takes_the_screen_has_something_laid_behind_it() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = crate::state::State::new(Default::default(), look);
        // Nothing unless it is asked for.
        st.cfg.search.launchpad = true;
        assert_eq!(veil(&st, Some(&What::Start)), Behind::Off);
        for kind in [Behind::Blur, Behind::Desktop] {
            st.cfg.search.behind = kind;
            assert_eq!(veil(&st, Some(&What::Start)), kind);
            // Not behind anything else, and not when nothing is open.
            assert_eq!((veil(&st, Some(&What::Clips)), veil(&st, Some(&What::Home)), veil(&st, None)), (Behind::Off, Behind::Off, Behind::Off));
        }
        // The small Start is a panel like the others.
        st.cfg.search.launchpad = false;
        assert_eq!(veil(&st, Some(&What::Start)), Behind::Off);
    }
    #[test]
    fn settings_are_put_away_only_where_they_have_a_place_to_wait() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = crate::state::State::new(Default::default(), look);
        let settings = What::Settings(crate::state::Page::Look);
        st.cfg.bar.minimised = false;
        assert!(!put_away(&st, &settings) && stays(&settings));
        st.cfg.bar.minimised = true;
        assert!(put_away(&st, &settings));
        // Nothing else waits there.
        assert!(!put_away(&st, &What::Start) && !put_away(&st, &What::Welcome(0)));
    }
    #[test]
    fn refreshes_do_not_starve_pending_window_previews() {
        let t0 = Instant::now();
        let delay = Duration::from_millis(180);
        let a = [(1, rect(10.0, 20.0, 160.0, 90.0))];
        let b = [(2, rect(10.0, 20.0, 160.0, 90.0))];

        assert_eq!(plan_thumbs(&a, false, None, &[], t0, delay), ThumbPlan::Wait(t0 + delay));
        // Another refresh arrives before the reveal deadline: keep the original deadline.
        assert_eq!(plan_thumbs(&a, false, Some(t0 + delay), &a, t0 + Duration::from_millis(80), delay), ThumbPlan::Keep);
        // Once shown on a healthy device, no extra timer is armed.
        assert_eq!(plan_thumbs(&a, true, None, &[], t0 + delay, delay), ThumbPlan::Shown);
        // Switching to another app reschedules for the new target.
        assert_eq!(plan_thumbs(&b, false, Some(t0 + delay), &a, t0 + Duration::from_millis(100), delay), ThumbPlan::Wait(t0 + Duration::from_millis(100) + delay));
        // If the preview device is lost (`shown == false`), a refresh schedules recovery immediately.
        assert_eq!(plan_thumbs(&a, false, None, &[], t0 + Duration::from_secs(5), delay), ThumbPlan::Wait(t0 + Duration::from_secs(5) + delay));
        assert_eq!(plan_thumbs(&[], false, Some(t0 + delay), &a, t0, delay), ThumbPlan::Clear);
    }
    #[test]
    fn floating_panels_leave_their_islands_in_place() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        for floating in [false, true, false] {
            st.cfg.bar.floating_panels = floating;
            for what in [What::Start, What::Home, What::Clips, What::Code, What::Shot, What::Update] {
                assert_eq!(grows_from(&st, &what), (!floating).then_some(Island::Pill));
            }
            assert_eq!(grows_from(&st, &What::Quick(Quick::Main)), (!floating).then_some(Island::Status));
            assert_eq!(grows_from(&st, &What::Widget(Island::Github)), None);
        }
    }
    #[test]
    fn corners_are_left_to_what_is_full_screen() {
        assert_eq!(Beckon::default().corner(140), Some(140));
        assert_eq!(Beckon { full: true, at_bar: true, ..Default::default() }.corner(140), None);
    }
    #[test]
    fn start_stays_with_the_apps_when_the_pill_is_docked() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.cfg.bar.pill_on_top = true;
        assert!(floats(&st, &What::Start));
        for what in [What::Home, What::Clips, What::Code, What::Shot, What::Update] {
            assert_eq!(grows_from(&st, &what), Some(Island::Pill));
        }
        assert_eq!((st.edge_of(Island::Pill), st.edge_of(Island::Apps)), (Edge::Top, Edge::Bottom));
        st.cfg.bar.edge = Edge::Top;
        assert!(!floats(&st, &What::Start));
    }
    #[test]
    fn panels_of_a_hidden_island_float() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        let quick = What::Quick(Quick::Main);
        assert!(!floats(&st, &What::Start) && !floats(&st, &quick));
        // Across the screen it is nobody's panel.
        st.cfg.search.launchpad = true;
        assert!(floats(&st, &What::Start) && !floats(&st, &What::Home));
        st.cfg.search.launchpad = false;
        st.cfg.bar.show(Island::Pill, false);
        assert!(floats(&st, &What::Start) && floats(&st, &What::Clips) && !floats(&st, &quick));
        // A pill that is out for a moment is nothing to grow from.
        st.volume_until = Some(Instant::now() + Duration::from_secs(60));
        assert!(st.on_bar(Island::Pill) && floats(&st, &What::Start));
        st.cfg.bar.show(Island::Status, false);
        assert!(floats(&st, &quick));
        // These never grew out of anything.
        assert!(!floats(&st, &What::Switcher) && !floats(&st, &What::Widget(Island::Cpu)));
    }
    #[test]
    fn over_full_screen_the_edge_wants_to_be_meant() {
        // Hidden by the settings or by a window: at once, anywhere.
        assert_eq!(Beckon::default().calls(), Some(30));
        assert_eq!(Beckon { captive: true, ..Default::default() }.calls(), Some(30));
        let film = Beckon { full: true, at_bar: true, ..Default::default() };
        assert!(film.calls().is_some_and(|ms| ms > 200));
        assert_eq!(Beckon { at_bar: false, ..film }.calls(), None);
        assert_eq!(Beckon { captive: true, ..film }.calls(), None);
        assert_eq!(Beckon { sealed: true, ..film }.calls(), None);
    }
    #[test]
    fn the_bar_leaves_only_when_nobody_needs_it() {
        let away = Scene { away: true, ..Default::default() };
        assert_eq!(Side::of(Scene { news: true, middle: true, ..Default::default() }), Side::Here);
        assert_eq!(Side::of(away), Side::Gone);
        assert_eq!(Side::of(Scene { revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { used: true, news: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { news: true, middle: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { middle: true, ..away }), Side::Panel);
        // Docked at the top it is in nobody's way, and stays while the rest is gone.
        assert_eq!(Side::of(Scene { docked: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { docked: true, middle: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { docked: true, revealed: true, ..away }), Side::Here);
        assert_eq!(Side::of(Scene { docked: true, ..Default::default() }), Side::Here);
        assert!(Side::Pill.shows(Island::Pill) && !Side::Pill.shows(Island::Apps));
        // With a bar up there, all of it stays while the row at the bottom is away.
        assert_eq!(Side::of(Scene { docked: true, top: true, ..away }), Side::Top);
        assert_eq!(Side::of(Scene { top: true, news: true, ..away }), Side::Pill);
        assert_eq!(Side::of(Scene { top: true, ..away }), Side::Gone);
        assert!(Side::Top.shows(Island::Status) && Side::Top.shows(Island::Pill) && !Side::Top.shows(Island::Apps));
    }
}
