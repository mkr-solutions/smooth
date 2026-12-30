//! A piece of glass: backdrop, tint, rim, shadow and content that all follow one shape.
//!
//! The shape is five numbers in one property set. Springs run on those numbers inside the
//! compositor, and everything else is an expression of them, so no part can lag behind another.
use crate::effect::Effect;
use crate::gfx::Gfx;
use smooth_motion::{Animated, Spring};
use smooth_shapes::color::{Color, Palette};
use smooth_shapes::{rect, Rect};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Foundation::{IReference, PropertyValue, TimeSpan};
use windows::Graphics::Effects::IGraphicsEffectSource;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

pub fn ui_color(c: Color) -> windows::UI::Color {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    windows::UI::Color { A: q(c.a), R: q(c.r), G: q(c.g), B: q(c.b) }
}
/// Give a visual its size, in pixels.
pub fn sized(v: &impl Interface, w: f32, h: f32) -> Result<()> {
    v.cast::<Visual>()?.SetSize(Vector2 { X: w, Y: h })
}
/// The point a visual grows from and shrinks to, in its own pixels.
pub fn pivot(v: &impl Interface, x: f32, y: f32) -> Result<()> {
    v.cast::<Visual>()?.SetCenterPoint(Vector3 { X: x, Y: y, Z: 0.0 })
}
pub fn single(v: f32) -> Result<IReference<f32>> {
    PropertyValue::CreateSingle(v)?.cast()
}
pub fn span(d: Duration) -> TimeSpan {
    TimeSpan { Duration: (d.as_nanos() / 100) as i64 }
}

/// How the glass is made; shared by all pieces on one screen.
#[derive(Clone)]
pub enum Backdrop {
    /// What is behind the window, blurred live by the compositor.
    Live,
    /// The wallpaper, blurred once. Placed at the origin of the overlay.
    Wallpaper(CompositionBrush),
    Solid,
}

#[derive(Clone)]
pub struct GlassStyle {
    pub backdrop: Backdrop,
    /// None at all, if nobody wants one.
    shadow: Option<CompositionNineGridBrush>,
    shadow_reach: f32,
    /// How far it falls, and which way.
    shadow_drop: (f32, f32),
    /// Pixels to a unit of the interface.
    pub scale: f32,
    /// Thick, clear glass: light is caught at its edges and lies on its upper part.
    pub liquid: bool,
}

impl GlassStyle {
    /// `round`: 1 for a shadow of round corners, 0 for one of square ones. `way`: where it falls, `(0, 1)` is down.
    pub fn new(gfx: &Rc<Gfx>, backdrop: Backdrop, scale: f32, (strength, round): (f32, f32), way: (f32, f32), liquid: bool) -> Result<GlassStyle> {
        let (reach, corner) = ((34.0 * scale).round(), (22.0 * scale * round).round());
        let make = || -> Result<CompositionNineGridBrush> {
            let inset = reach + corner;
            let n = (inset * 2.0) as u32 + 2;
            let px = shadow_pixels(n, reach, corner, strength);
            let layer = gfx.layer()?;
            layer.paint(n as f32, n as f32, 1.0, |p| p.raw(n, n, &px))?;
            layer.stretch()?;
            let nine = gfx.compositor.CreateNineGridBrush()?;
            nine.SetInsets(inset)?;
            nine.SetSource(layer.brush())?;
            Ok(nine)
        };
        let shadow = if strength > 0.0 { Some(make()?) } else { None };
        let drop = (reach * 0.18).round();
        Ok(GlassStyle { backdrop, shadow, shadow_reach: reach, shadow_drop: (way.0 * drop, way.1 * drop), scale, liquid })
    }
}

fn shadow_pixels(n: u32, reach: f32, corner: f32, strength: f32) -> Vec<u8> {
    let half = n as f32 / 2.0;
    let edge = half - reach;
    let mut out = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5 - half).abs(), (y as f32 + 0.5 - half).abs());
            let (qx, qy) = (px - edge + corner, py - edge + corner);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
            // A wide soft fall-off plus a tight contact shadow.
            let soft = (1.0 - (d / reach + 0.12).clamp(0.0, 1.0)).powi(3) * 0.62;
            let tight = (1.0 - (d / (reach * 0.22)).clamp(0.0, 1.0)).powi(2) * 0.30;
            let a = ((soft + tight) * strength).clamp(0.0, 1.0);
            out.extend_from_slice(&[0, 0, 0, (a * 255.0).round() as u8]);
        }
    }
    out
}

/// Where a piece of glass is, in physical pixels of its overlay. `ax`/`ay` say which point of it
/// stays put while it grows: `(0.5, 1.0)` is the middle of the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub rect: Rect,
    pub radius: f32,
}

pub struct Glass {
    gfx: Rc<Gfx>,
    pub root: ContainerVisual,
    props: CompositionPropertySet,
    backdrop: SpriteVisual,
    tint: SpriteVisual,
    /// Light that lies on the upper part of liquid glass.
    sheen: SpriteVisual,
    /// Hardly a trace of white, and only while the glass is drawn anew.
    veil: SpriteVisual,
    shadow: SpriteVisual,
    rim: ShapeVisual,
    /// The thickness of liquid glass, seen at its edge.
    band: CompositionSpriteShape,
    /// The two pieces that lead a docked glass into the edge of the screen, and how large they are.
    ears: RefCell<Option<([ShapeVisual; 2], f32)>>,
    /// What its lines and ears are painted with.
    skin: Cell<Option<Skin>>,
    /// Clipped to the shape; its origin is the overlay's origin.
    pub content: ContainerVisual,
    /// Not clipped; its origin is the overlay's origin too.
    pub above: ContainerVisual,
    anchor: Cell<(f32, f32)>,
    /// How far it runs past its upper edge.
    docked: Cell<f32>,
    bare: Cell<bool>,
    flat: Cell<bool>,
    /// Until when it keeps its look, and what was asked of it since: bare, flat, `top` and `ear`.
    kept: Cell<Option<Instant>>,
    asked: Cell<Asked>,
    values: RefCell<[Animated; 5]>,
    visible: Cell<bool>,
    pressed: Cell<bool>,
    lifted: Cell<(f32, f32)>,
    fade_until: Cell<Option<Instant>>,
    /// Blurs what other glass of the same window shows underneath.
    frost: RefCell<Option<SpriteVisual>>,
}

type Asked = (Option<bool>, Option<bool>, Option<(f32, f32)>);

#[derive(Clone, Copy)]
struct Skin {
    /// The colour of the glass where the ears are.
    body: Color,
    /// The line around it, at its top and at its bottom.
    rim: (Color, Color),
    dark: bool,
    liquid: bool,
    scale: f32,
}

const NAMES: [&HSTRING; 5] = [h!("px"), h!("py"), h!("w"), h!("h"), h!("r")];

impl Glass {
    pub fn new(gfx: &Rc<Gfx>, overlay: (f32, f32)) -> Result<Glass> {
        let c = &gfx.compositor;
        let props = c.CreatePropertySet()?;
        for n in NAMES.iter().chain(&[h!("ax"), h!("ay"), h!("top"), h!("b")]) {
            props.InsertScalar(n, 0.0)?;
        }
        let expr = |e: &HSTRING| -> Result<ExpressionAnimation> {
            let x = c.CreateExpressionAnimationWithExpression(e)?;
            x.SetReferenceParameter(h!("g"), &props)?;
            Ok(x)
        };
        const POS: &str = "Vector2(g.px - g.w * g.ax, g.py - g.h * g.ay - g.top)";
        let pos2 = expr(&HSTRING::from(POS))?;
        let pos3 = expr(&HSTRING::from("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay - g.top, 0)"))?;
        let size = expr(h!("Vector2(g.w, g.h + g.top)"))?;
        let radius = expr(h!("Vector2(Min(g.r, Min(g.w, g.h + g.top) / 2), Min(g.r, Min(g.w, g.h + g.top) / 2))"))?;

        let geo = c.CreateRoundedRectangleGeometry()?;
        geo.StartAnimation(h!("Offset"), &pos2)?;
        geo.StartAnimation(h!("Size"), &size)?;
        geo.StartAnimation(h!("CornerRadius"), &radius)?;

        let root = c.CreateContainerVisual()?;
        let shadow = c.CreateSpriteVisual()?;
        let body = c.CreateContainerVisual()?;
        body.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        body.SetClip(&c.CreateGeometricClipWithGeometry(&geo)?)?;
        let (backdrop, tint, sheen, veil) = (c.CreateSpriteVisual()?, c.CreateSpriteVisual()?, c.CreateSpriteVisual()?, c.CreateSpriteVisual()?);
        veil.SetBrush(&c.CreateColorBrushWithColor(windows::UI::Color { A: 1, R: 255, G: 255, B: 255 })?)?;
        veil.SetOpacity(0.0)?;
        for v in [&backdrop, &tint, &sheen, &veil] {
            v.StartAnimation(h!("Offset"), &pos3)?;
            v.StartAnimation(h!("Size"), &size)?;
            body.Children()?.InsertAtTop(v)?;
        }
        let content = c.CreateContainerVisual()?;
        body.Children()?.InsertAtTop(&content)?;
        let above = c.CreateContainerVisual()?;

        let rim = c.CreateShapeVisual()?;
        rim.SetSize(Vector2 { X: overlay.0, Y: overlay.1 })?;
        let line = c.CreateRoundedRectangleGeometry()?;
        line.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 0.5, g.py - g.h * g.ay - g.top + 0.5)"))?)?;
        line.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 1, 0), Max(g.h + g.top - 1, 0))"))?)?;
        line.StartAnimation(h!("CornerRadius"), &expr(h!("Vector2(Max(Min(g.r, Min(g.w, g.h + g.top) / 2) - 0.5, 0), Max(Min(g.r, Min(g.w, g.h + g.top) / 2) - 0.5, 0))"))?)?;
        let shape = c.CreateSpriteShapeWithGeometry(&line)?;
        shape.SetStrokeThickness(1.0)?;
        rim.Shapes()?.Append(&shape)?;
        // A second line inside the first, `b` pixels wide.
        let inner = c.CreateRoundedRectangleGeometry()?;
        inner.StartAnimation(h!("Offset"), &expr(h!("Vector2(g.px - g.w * g.ax + 1 + g.b / 2, g.py - g.h * g.ay - g.top + 1 + g.b / 2)"))?)?;
        inner.StartAnimation(h!("Size"), &expr(h!("Vector2(Max(g.w - 2 - g.b, 0), Max(g.h + g.top - 2 - g.b, 0))"))?)?;
        inner.StartAnimation(h!("CornerRadius"), &expr(h!("Vector2(Max(Min(g.r, Min(g.w, g.h + g.top) / 2) - 1 - g.b / 2, 0), Max(Min(g.r, Min(g.w, g.h + g.top) / 2) - 1 - g.b / 2, 0))"))?)?;
        let band = c.CreateSpriteShapeWithGeometry(&inner)?;
        band.SetStrokeThickness(0.0)?;
        rim.Shapes()?.Append(&band)?;

        let kids = root.Children()?;
        kids.InsertAtTop(&shadow)?;
        kids.InsertAtTop(&body)?;
        kids.InsertAtTop(&rim)?;
        kids.InsertAtTop(&above)?;
        root.SetIsVisible(false)?;
        Ok(Glass {
            gfx: gfx.clone(),
            root,
            props,
            backdrop,
            tint,
            sheen,
            veil,
            shadow,
            rim,
            band,
            ears: RefCell::new(None),
            skin: Cell::new(None),
            content,
            above,
            anchor: Cell::new((0.0, 0.0)),
            docked: Cell::new(0.0),
            bare: Cell::new(false),
            flat: Cell::new(false),
            kept: Cell::new(None),
            asked: Cell::new(Asked::default()),
            values: RefCell::new([Animated::new(0.0); 5]),
            visible: Cell::new(false),
            pressed: Cell::new(false),
            lifted: Cell::new((0.0, 0.0)),
            fade_until: Cell::new(None),
            frost: RefCell::new(None),
        })
    }

    /// For glass that lies on other glass. The live backdrop only knows what is behind the window, so
    /// without this the text underneath would shine through. Call it before `style`.
    pub fn over(&self) -> Result<()> {
        let v = self.gfx.compositor.CreateSpriteVisual()?;
        v.StartAnimation(h!("Offset"), &self.expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay - g.top, 0)"))?)?;
        v.StartAnimation(h!("Size"), &self.expr(h!("Vector2(g.w, g.h + g.top)"))?)?;
        self.backdrop.Parent()?.Children()?.InsertAbove(&v, &self.backdrop)?;
        self.frost.replace(Some(v));
        Ok(())
    }
    /// A formula in which `g` is the shape.
    fn expr(&self, e: &HSTRING) -> Result<ExpressionAnimation> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(e)?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        Ok(x)
    }

    pub fn style(&self, s: &GlassStyle, p: &Palette) -> Result<()> {
        let c = &self.gfx.compositor;
        match &s.backdrop {
            Backdrop::Live => {
                if let Ok(behind) = c.CreateHostBackdropBrush() {
                    // Raw blur washes colours out; put some life back.
                    let src = CompositionEffectSourceParameter::Create(h!("behind"))?;
                    let fx = Effect::saturation(src.cast::<IGraphicsEffectSource>()?, if p.dark { 1.55 } else { 1.35 });
                    let brush = c.CreateEffectFactory(&fx)?.CreateBrush()?;
                    brush.SetSourceParameter(h!("behind"), &behind)?;
                    self.backdrop.SetBrush(&brush)?;
                } else {
                    self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?;
                }
            }
            Backdrop::Wallpaper(b) => self.backdrop.SetBrush(b)?,
            Backdrop::Solid => self.backdrop.SetBrush(&c.CreateColorBrushWithColor(ui_color(p.solid))?)?,
        }
        if let Some(f) = &*self.frost.borrow() {
            let live = matches!(s.backdrop, Backdrop::Live);
            if live {
                let src = CompositionEffectSourceParameter::Create(h!("below"))?;
                let brush = c.CreateEffectFactory(&Effect::blur(src.cast::<IGraphicsEffectSource>()?, s.shadow_reach * 0.6))?.CreateBrush()?;
                brush.SetSourceParameter(h!("below"), &c.CreateBackdropBrush()?)?;
                f.SetBrush(&brush)?;
            }
            f.SetIsVisible(live)?;
        }
        // The wallpaper is drawn as if the sprite were the whole screen.
        let expr = |e: &HSTRING| self.expr(e);
        if let Backdrop::Wallpaper(_) = s.backdrop {
            self.backdrop.StopAnimation(h!("Offset"))?;
            self.backdrop.StopAnimation(h!("Size"))?;
            self.backdrop.SetOffset(Vector3::default())?;
            self.backdrop.SetSize(self.rim.Size()?)?;
        } else {
            self.backdrop.StartAnimation(h!("Offset"), &expr(h!("Vector3(g.px - g.w * g.ax, g.py - g.h * g.ay - g.top, 0)"))?)?;
            self.backdrop.StartAnimation(h!("Size"), &expr(h!("Vector2(g.w, g.h + g.top)"))?)?;
        }
        let tint = c.CreateLinearGradientBrush()?;
        tint.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        tint.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        tint.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(0.0, ui_color(p.tint.0))?)?;
        tint.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(1.0, ui_color(p.tint.1))?)?;
        self.tint.SetBrush(&tint)?;

        let white = Color::WHITE;
        // A contrast theme has its own lines, and no light that plays on anything.
        let liquid = s.liquid && p.edge.is_none();
        if liquid {
            // The sheen is as tall on a panel as on an island.
            let sheen = self.down(&[(0.0, white.alpha(if p.dark { 0.10 } else { 0.32 })), (1.0, white.alpha(0.0))])?;
            sheen.SetMappingMode(CompositionMappingMode::Absolute)?;
            sheen.SetEndPoint(Vector2 { X: 0.0, Y: (30.0 * s.scale).round() })?;
            self.sheen.SetBrush(&sheen)?;
        } else {
            self.sheen.SetBrush(None)?;
        }
        // The ears have no blur under them, and are too small for anyone to tell.
        let body = if matches!(s.backdrop, Backdrop::Solid) { p.solid.mix(p.tint.0.alpha(1.0), p.tint.0.a) } else { p.tint.0 };
        self.skin.set(Some(Skin { body, rim: p.rim, dark: p.dark, liquid, scale: s.scale }));
        self.lines()?;
        self.rim.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?.SetStrokeThickness(if p.edge.is_some() { 2.0 } else { 1.0 })?;

        let Some(shadow) = &s.shadow else { return self.shadow.SetBrush(None::<&CompositionBrush>) };
        self.shadow.SetBrush(shadow)?;
        let (r, (dx, dy)) = (s.shadow_reach, s.shadow_drop);
        self.shadow.StartAnimation(h!("Offset"), &expr(&HSTRING::from(format!("Vector3(g.px - g.w * g.ax - {}, g.py - g.h * g.ay - g.top - {}, 0)", r - dx, r - dy)))?)?;
        self.shadow.StartAnimation(h!("Size"), &expr(&HSTRING::from(format!("Vector2(g.w + {}, g.h + g.top + {})", r * 2.0, r * 2.0)))?)
    }

    /// A brush that goes from top to bottom.
    fn down(&self, stops: &[(f32, Color)]) -> Result<CompositionLinearGradientBrush> {
        let c = &self.gfx.compositor;
        let b = c.CreateLinearGradientBrush()?;
        b.SetStartPoint(Vector2 { X: 0.0, Y: 0.0 })?;
        b.SetEndPoint(Vector2 { X: 0.0, Y: 1.0 })?;
        for (at, col) in stops {
            b.ColorStops()?.Append(&c.CreateColorGradientStopWithOffsetAndColor(*at, ui_color(*col))?)?;
        }
        Ok(b)
    }
    /// The line around the glass. Light comes from above: on liquid glass the upper lip is bright, the sides are not, and
    /// the lower lip catches some again. A docked glass has its upper lip out of sight, so its sides are as faint as the ears
    /// that lead into them, and one line goes from the edge of the screen around all of it.
    fn lines(&self) -> Result<()> {
        let Some(k) = self.skin.get() else { return Ok(()) };
        let docked = self.docked.get() > 0.0;
        let line = self.rim.Shapes()?.GetAt(0)?.cast::<CompositionSpriteShape>()?;
        let white = Color::WHITE;
        let side = if k.liquid {
            let top = if k.dark { 0.62 } else { 0.95 };
            let (side, lip) = (white.alpha(top * 0.22), white.alpha(top * 0.6));
            line.SetStrokeBrush(&self.down(&[(0.0, if docked { side } else { white.alpha(top) }), (0.5, side), (1.0, lip)])?)?;
            let wide = (2.5 * k.scale).round();
            self.props.InsertScalar(h!("b"), wide)?;
            self.band.SetStrokeThickness(wide)?;
            let deep = if k.dark { 0.13 } else { 0.4 };
            // Where a docked glass leaves the edge, the second line comes in slowly.
            self.band.SetStrokeBrush(&self.down(&[(0.0, white.alpha(if docked { 0.0 } else { deep })), (0.5, white.alpha(deep * 0.15)), (1.0, white.alpha(deep * 0.55))])?)?;
            side
        } else {
            // Halfway down it is between what it is at the top and at the bottom.
            let (high, low) = k.rim;
            let side = high.mix(low, 0.57);
            line.SetStrokeBrush(&self.down(&[(0.0, if docked { side } else { high }), (0.5, side), (1.0, low)])?)?;
            self.band.SetStrokeThickness(0.0)?;
            side
        };
        let c = &self.gfx.compositor;
        if let Some((ears, _)) = &*self.ears.borrow() {
            for v in ears {
                for (i, col) in [k.body, side].into_iter().enumerate() {
                    v.Shapes()?.GetAt(i as u32)?.cast::<CompositionSpriteShape>()?.SetStrokeBrush(&c.CreateColorBrushWithColor(ui_color(col))?)?;
                }
            }
        }
        Ok(())
    }

    pub fn resize_overlay(&self, w: f32, h: f32) -> Result<()> {
        let s = Vector2 { X: w, Y: h };
        self.rim.SetSize(s)?;
        self.content.Parent()?.cast::<Visual>()?.SetSize(s)
    }

    /// Tie content of size `w`×`h` to the resting point: while the glass grows from its bottom
    /// edge the content stays on that edge and is only uncovered.
    pub fn pin(&self, v: &ContainerVisual, w: f32, h: f32) -> Result<()> {
        v.SetSize(Vector2 { X: w, Y: h })?;
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(&HSTRING::from(format!("Vector3(g.px - {w} * g.ax, g.py - {h} * g.ay, 0)")))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("Offset"), &x)
    }

    fn numbers(&self, s: Shape) -> [f32; 5] {
        let (ax, ay) = self.anchor.get();
        [s.rect.x + s.rect.w * ax, s.rect.y + s.rect.h * ay, s.rect.w, s.rect.h, s.radius]
    }

    /// Let the glass run `top` pixels past its upper edge. At the top of a screen its upper corners are out of
    /// sight that way, and it looks like a part of the edge. What is on it stays where it was.
    /// Two small pieces, `ear` pixels each, round it off towards the edge on both sides, so that it comes out of it.
    pub fn dock(&self, top: f32, ear: f32) -> Result<()> {
        // Its ears go when its look does. Leaving the edge or coming to it cannot wait: the shape depends on it.
        if self.kept.get().is_some() && (self.docked.get() > 0.0) == (top > 0.0) {
            self.ask(|a| a.2 = Some((top, ear)));
            return Ok(());
        }
        let was = self.docked.replace(top);
        if was != top {
            self.props.InsertScalar(h!("top"), top)?;
        }
        if self.ears.borrow().as_ref().map_or(0.0, |e| e.1) == ear {
            return if (was > 0.0) != (top > 0.0) { self.lines() } else { Ok(()) };
        }
        let kids = self.root.Children()?;
        if let Some((old, _)) = self.ears.take() {
            for v in &old {
                kids.Remove(v)?;
            }
            self.rim.SetClip(None)?;
        }
        if ear > 0.0 {
            let c = &self.gfx.compositor;
            let make = |right: bool| -> Result<ShapeVisual> {
                let v = c.CreateShapeVisual()?;
                // One pixel of it lies on the glass: there its line goes on as the line of the glass.
                v.SetSize(Vector2 { X: ear + 1.0, Y: ear })?;
                // What is left of a square when a circle around its outer lower corner is taken away.
                let centre = Vector2 { X: if right { ear + 1.0 } else { 0.0 }, Y: ear };
                for (radius, wide) in [(ear * 1.5, ear), (ear + 0.5, 1.0)] {
                    let ring = c.CreateEllipseGeometry()?;
                    ring.SetCenter(centre)?;
                    ring.SetRadius(Vector2 { X: radius, Y: radius })?;
                    let shape = c.CreateSpriteShapeWithGeometry(&ring)?;
                    shape.SetStrokeThickness(wide)?;
                    v.Shapes()?.Append(&shape)?;
                }
                let x = if right { "g.px - g.w * g.ax + g.w - 1".to_string() } else { format!("g.px - g.w * g.ax - {ear}") };
                v.StartAnimation(h!("Offset"), &self.expr(&HSTRING::from(format!("Vector3({x}, g.py - g.h * g.ay, 0)")))?)?;
                kids.InsertBelow(&v, &self.rim)?;
                Ok(v)
            };
            self.ears.replace(Some(([make(false)?, make(true)?], ear)));
            // The line around the glass begins where the ears end.
            let clip = c.CreateInsetClip()?;
            clip.StartAnimation(h!("TopInset"), &self.expr(&HSTRING::from(format!("g.py - g.h * g.ay + {ear}")))?)?;
            self.rim.SetClip(&clip)?;
        }
        self.lines()
    }
    /// For what lies on other glass and has none of its own to show: only what is on it is seen. Its own glass
    /// goes and comes within `time`.
    pub fn bare(&self, on: bool, time: Duration) -> Result<()> {
        if self.kept.get().is_some() {
            self.ask(|a| a.0 = Some(on));
            return Ok(());
        }
        if self.bare.replace(on) == on {
            return Ok(());
        }
        let parts: [Visual; 5] = [self.shadow.cast()?, self.backdrop.cast()?, self.tint.cast()?, self.sheen.cast()?, self.rim.cast()?];
        parts.iter().try_for_each(|v| fade(v, None, if on { 0.0 } else { 1.0 }, time, Duration::ZERO))
    }
    /// For what is a part of the screen and does not lie on it, or ends where windows begin: it casts no shadow.
    pub fn flat(&self, on: bool) -> Result<()> {
        if self.kept.get().is_some() {
            self.ask(|a| a.1 = Some(on));
            return Ok(());
        }
        if self.flat.replace(on) == on {
            return Ok(());
        }
        self.shadow.SetIsVisible(!on)
    }
    /// Keep the look it has until `until`. A panel that shrinks back into something without glass of its own is
    /// seen all the way that way, and not gone the moment it is closed. What is asked of its look before then is
    /// done then; `tick` does it.
    pub fn keep(&self, until: Instant) {
        self.kept.set(Some(until));
    }
    fn ask(&self, f: impl FnOnce(&mut Asked)) {
        let mut a = self.asked.get();
        f(&mut a);
        self.asked.set(a);
    }
    fn release(&self) -> Result<()> {
        self.kept.set(None);
        let (bare, flat, dock) = self.asked.take();
        if let Some((top, ear)) = dock {
            self.dock(top, ear)?;
        }
        if let Some(on) = flat {
            self.flat(on)?;
        }
        match bare {
            Some(on) => self.bare(on, Duration::ZERO),
            None => Ok(()),
        }
    }
    pub fn is_bare(&self) -> bool {
        self.bare.get()
    }
    /// How far it runs past its upper edge.
    pub fn docked(&self) -> f32 {
        self.docked.get()
    }

    /// Change the resting point without moving anything.
    pub fn set_anchor(&self, ax: f32, ay: f32) -> Result<()> {
        if self.anchor.get() == (ax, ay) {
            return Ok(());
        }
        let now = Instant::now();
        let shape = self.shape(now);
        self.anchor.set((ax, ay));
        self.props.InsertScalar(h!("ax"), ax)?;
        self.props.InsertScalar(h!("ay"), ay)?;
        self.move_to(shape, None)
    }

    /// Head for a shape. `None` jumps there.
    pub fn move_to(&self, s: Shape, spring: Option<Spring>) -> Result<()> {
        let now = Instant::now();
        let target = self.numbers(s);
        let mut vals = self.values.borrow_mut();
        for (i, a) in vals.iter_mut().enumerate() {
            if a.target() == target[i] && (spring.is_some() || a.settled(now)) {
                continue;
            }
            drive(&self.gfx.compositor, &self.props, NAMES[i], a, target[i], spring, now)?;
        }
        Ok(())
    }
    /// Put what has arrived where it belongs once more. A spring that runs while the screen is off can get
    /// stuck on its way, and nothing tells.
    pub fn settle(&self) -> Result<()> {
        let now = Instant::now();
        for (a, name) in self.values.borrow_mut().iter_mut().zip(NAMES) {
            if a.settled(now) {
                let to = a.target();
                drive(&self.gfx.compositor, &self.props, name, a, to, None, now)?;
            }
        }
        Ok(())
    }
    /// Where it is on screen right now.
    pub fn shape(&self, now: Instant) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].value(now));
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    pub fn target(&self) -> Shape {
        let v = self.values.borrow();
        let [px, py, w, h, r] = [0, 1, 2, 3, 4].map(|i| v[i].target());
        let (ax, ay) = self.anchor.get();
        Shape { rect: rect(px - w * ax, py - h * ay, w, h), radius: r }
    }
    /// How long until nothing of it is more than a pixel from where it belongs.
    pub fn left(&self, now: Instant) -> Duration {
        self.values.borrow().iter().map(|v| v.left(now, 1.0)).max().unwrap_or_default()
    }
    pub fn settled(&self, now: Instant) -> bool {
        self.values.borrow().iter().all(|v| v.settled(now))
    }
    pub fn visible(&self) -> bool {
        self.visible.get()
    }
    pub fn show(&self) -> Result<()> {
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        fade(&self.root, None, 1.0, Duration::ZERO, Duration::ZERO)?;
        scale(&self.root, None, 1.0, None, Duration::ZERO)
    }
    pub fn hide(&self) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(None);
        self.root.SetIsVisible(false)
    }
    /// Have all of it drawn again for a moment. Windows keeps the blur it has until something in front of
    /// it changes, even one that was made while other glass was open.
    pub fn freshen(&self) -> Result<()> {
        fade(&self.veil, Some(1.0), 0.0, Duration::from_millis(1500), Duration::ZERO)
    }
    /// Give way a little under the finger.
    pub fn press(&self, down: bool, on: Option<Spring>) -> Result<()> {
        if self.pressed.replace(down) == down {
            return Ok(());
        }
        let r = self.target().rect;
        self.root.SetCenterPoint(Vector3 { X: r.cx(), Y: r.cy(), Z: 0.0 })?;
        scale(&self.root, None, if down { 0.955 } else { 1.0 }, on, Duration::ZERO)
    }
    /// Rise towards the pointer by so many pixels; none to lie down again.
    pub fn lift(&self, by: (f32, f32), on: Option<Spring>) -> Result<()> {
        let was = self.lifted.replace(by);
        if was.0 != by.0 {
            go(&self.root, h!("Offset.X"), None, by.0, on, Duration::ZERO)?;
        }
        if was.1 != by.1 {
            go(&self.root, h!("Offset.Y"), None, by.1, on, Duration::ZERO)?;
        }
        Ok(())
    }
    /// The point that stays while the glass grows, for expressions about it.
    pub(crate) fn rest(&self, v: &Visual) -> Result<()> {
        let x = self.gfx.compositor.CreateExpressionAnimationWithExpression(h!("Vector3(g.px, g.py, 0)"))?;
        x.SetReferenceParameter(h!("g"), &self.props)?;
        v.StartAnimation(h!("CenterPoint"), &x)
    }
    pub fn anchor(&self) -> (f32, f32) {
        self.anchor.get()
    }
    /// Fade and scale in from the point nearest its owner.
    pub fn pop_in(&self, from: (f32, f32), time: Duration) -> Result<()> {
        self.show()?;
        if time.is_zero() {
            return Ok(());
        }
        self.root.SetCenterPoint(Vector3 { X: from.0, Y: from.1, Z: 0.0 })?;
        fade(&self.root, Some(0.0), 1.0, time, Duration::ZERO)?;
        zoom(&self.root, Some(0.93), 1.0, time)
    }
    pub fn pop_out(&self, time: Duration) -> Result<()> {
        if time.is_zero() || !self.visible() {
            return self.hide();
        }
        self.fade_out(time)?;
        zoom(&self.root, None, 0.96, time)
    }
    /// Appear in place. On its way out it turns around where it is.
    pub fn fade_in(&self, time: Duration) -> Result<()> {
        let from = (!self.leaving()).then_some(0.0);
        self.visible.set(true);
        self.fade_until.set(None);
        self.root.SetIsVisible(true)?;
        fade(&self.root, from, 1.0, time, Duration::ZERO)
    }
    pub fn fade_out(&self, time: Duration) -> Result<()> {
        self.visible.set(false);
        self.fade_until.set(Some(Instant::now() + time));
        fade(&self.root, None, 0.0, time, Duration::ZERO)
    }
    /// On its way out, but still to be seen.
    pub fn leaving(&self) -> bool {
        self.fade_until.get().is_some()
    }
    /// Finish a `pop_out`, and give up a look that was kept. Returns when to call again.
    pub fn tick(&self, now: Instant) -> Result<Option<Instant>> {
        let kept = match self.kept.get() {
            Some(t) if now >= t => self.release().map(|_| None)?,
            other => other,
        };
        let fade = match self.fade_until.get() {
            Some(t) if now >= t => self.hide().map(|_| None)?,
            other => other,
        };
        Ok(kept.into_iter().chain(fade).min())
    }
}

/// Run one number on a spring in the compositor, starting from where it is and how fast it moves.
pub fn drive(c: &Compositor, props: &CompositionPropertySet, name: &HSTRING, a: &mut Animated, target: f32, spring: Option<Spring>, now: Instant) -> Result<()> {
    let from = a.value(now);
    let v = a.go(now, target, spring);
    match spring {
        Some(s) if !a.settled(now) => {
            let x = c.CreateSpringScalarAnimation()?;
            x.SetDampingRatio(s.zeta)?;
            x.SetPeriod(span(s.period()))?;
            x.SetInitialValue(&single(from)?)?;
            x.SetInitialVelocity(v)?;
            x.SetFinalValue(&single(target)?)?;
            props.StartAnimation(name, &x)
        }
        _ => {
            props.InsertScalar(name, target)?;
            put(props, name, target)
        }
    }
}

pub fn fade(v: &impl Interface, from: Option<f32>, to: f32, time: Duration, delay: Duration) -> Result<()> {
    fade_by(ease, v, from, to, time, delay)
}
/// Stays in sight for most of the time, for what should be seen leaving.
pub fn fade_late(v: &impl Interface, to: f32, time: Duration, delay: Duration) -> Result<()> {
    fade_by(|c| c.CreateCubicBezierEasingFunction(Vector2 { X: 0.4, Y: 0.0 }, Vector2 { X: 0.85, Y: 1.0 }), v, None, to, time, delay)
}
fn fade_by(ease: impl Fn(&Compositor) -> Result<CubicBezierEasingFunction>, v: &impl Interface, from: Option<f32>, to: f32, time: Duration, delay: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        v.SetOpacity(to)?;
        return put(&v, h!("Opacity"), to);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time))?;
    if !delay.is_zero() {
        a.SetDelayTime(span(delay))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    v.StartAnimation(h!("Opacity"), &a)
}

/// A fade that takes all of its time. `fade` is nearly done after a fifth of it, which is right for what gives way
/// to something else, and wrong for what leaves together with something that moves.
pub fn fade_even(v: &impl Interface, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        return fade(&v, None, to, time, Duration::ZERO);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrameWithEasingFunction(1.0, to, &c.CreateLinearEasingFunction()?)?;
    a.SetDuration(span(time))?;
    v.StartAnimation(h!("Opacity"), &a)
}

/// Both sides of a visual's size, each animated on its own: other movements touch only one of them.
const SIDES: [&HSTRING; 2] = [h!("Scale.X"), h!("Scale.Y")];

pub fn zoom(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &ease(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}

/// Set one number of something that may be moving, at once. An animation surely takes the place of
/// the one before. A value set after stopping that one can get lost, because the compositor skips
/// what it believes to be there already and does not know where the animation has got to.
pub fn put(o: &impl Interface, name: &HSTRING, v: f32) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let a = o.Compositor()?.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrame(0.0, v)?;
    a.InsertKeyFrame(1.0, v)?;
    a.SetDuration(span(Duration::from_millis(1)))?;
    o.StartAnimation(name, &a)
}

/// Send one number of something to a value: on a spring that starts from where it is, as fast as it
/// moves, or from `from`; without a spring at once. It sets out `after` a while.
pub fn go(o: &impl Interface, name: &HSTRING, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    go_at(o, name, from, to, on, after, None)
}
/// The same with a speed of its own to set out with.
pub fn go_at(o: &impl Interface, name: &HSTRING, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration, speed: Option<f32>) -> Result<()> {
    let o: CompositionObject = o.cast()?;
    let c = o.Compositor()?;
    // A spring without a way to go would not even start, and leave everything as it is.
    let Some(s) = on.filter(|_| from != Some(to)) else {
        return put(&o, name, to);
    };
    let a = c.CreateSpringScalarAnimation()?;
    a.SetDampingRatio(s.zeta)?;
    a.SetPeriod(span(s.period()))?;
    a.SetFinalValue(&single(to)?)?;
    if let Some(f) = from {
        a.SetInitialValue(&single(f)?)?;
    }
    if let Some(v) = speed {
        a.SetInitialVelocity(v)?;
    }
    if !after.is_zero() {
        a.SetDelayTime(span(after))?;
        a.SetDelayBehavior(AnimationDelayBehavior::SetInitialValueBeforeDelay)?;
    }
    o.StartAnimation(name, &a)
}
pub fn scale(v: &impl Interface, from: Option<f32>, to: f32, on: Option<Spring>, after: Duration) -> Result<()> {
    SIDES.iter().try_for_each(|n| go(v, n, from, to, on, after))
}

/// Quick start, long soft landing.
/// For what is large and slow: it sets off gently and arrives gently. `ease` does most of its way at once, which on a
/// whole screen is a jolt.
fn gentle(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.4, Y: 0.0 }, Vector2 { X: 0.2, Y: 1.0 })
}
/// Fade something large from what it is to `to`.
pub fn fade_gently(v: &impl Interface, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    if time.is_zero() {
        return fade(&v, None, to, time, Duration::ZERO);
    }
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    a.InsertKeyFrameWithEasingFunction(1.0, to, &gentle(&c)?)?;
    a.SetDuration(span(time))?;
    v.StartAnimation(h!("Opacity"), &a)
}
/// And let it grow or shrink the same way.
pub fn zoom_gently(v: &impl Interface, from: Option<f32>, to: f32, time: Duration) -> Result<()> {
    let v: Visual = v.cast()?;
    let c = v.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    if let Some(f) = from {
        a.InsertKeyFrame(0.0, f)?;
    }
    a.InsertKeyFrameWithEasingFunction(1.0, to, &gentle(&c)?)?;
    a.SetDuration(span(time.max(Duration::from_millis(1))))?;
    SIDES.iter().try_for_each(|n| v.StartAnimation(n, &a))
}
pub fn ease(c: &Compositor) -> Result<CubicBezierEasingFunction> {
    c.CreateCubicBezierEasingFunction(Vector2 { X: 0.16, Y: 1.0 }, Vector2 { X: 0.3, Y: 1.0 })
}
