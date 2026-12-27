//! Where pictures come from. A key is an app id, a path, or one of these prefixes.
use smooth_platform::image::Pixels;
use smooth_platform::{apps, image, wins};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Pixels of an app icon; depends on how fine the screens are.
pub static SIZE: AtomicI32 = AtomicI32::new(64);

/// Pictures that came with notifications.
pub const FACE: &str = "face:";

/// Pictures to look at closely: only a few of them are kept.
pub const BIG: &str = "big:";

/// A file shown large in the search, without opening it.
pub const PEEK: &str = "peek:";

/// The usual icon for that kind of file, without looking into it.
pub const KIND: &str = "kind:";
/// The Recycle Bin; what follows says whether there is something in it, so the picture is drawn anew when that changes.
pub const BIN: &str = "bin:";

/// Slow; runs on a worker thread. `window` is one of the app's, if it has any.
pub fn load(key: &str, window: Option<isize>) -> Option<Pixels> {
    if let Some(p) = key.strip_prefix("preview:") {
        return apps::preview(p, 256);
    }
    if let Some(p) = key.strip_prefix(PEEK) {
        return apps::preview(p, 900);
    }
    if let Some(p) = key.strip_prefix(BIG) {
        return image::load(p, crate::jobs::BIG).ok().or_else(|| apps::preview(p, 256));
    }
    if let Some(p) = key.strip_prefix("wall:") {
        return image::load(p, 280).ok();
    }
    if let Some(p) = key.strip_prefix(FACE) {
        return image::load(p, 128).ok();
    }
    if key.starts_with(BIN) {
        // The shell draws it full or empty, as it is right now.
        return apps::icon(smooth_platform::files::BIN, SIZE.load(Relaxed));
    }
    if let Some(p) = key.strip_prefix(KIND) {
        return apps::icon(p, SIZE.load(Relaxed));
    }
    if key.starts_with("tray:") || key.is_empty() {
        return None;
    }
    let ext = std::path::Path::new(key).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    // A drawing from a set of icons.
    if key.contains(":\\") && ext == "svg" {
        let text = std::fs::read_to_string(key).ok().filter(|t| smooth_core::iconpack::is_svg(t))?;
        return image::svg(&text, 96).ok();
    }
    // An icon chosen by the user.
    if key.contains(":\\") && ["png", "jpg", "jpeg", "ico", "webp", "bmp"].contains(&ext.as_str()) {
        return image::load(key, 96).ok();
    }
    // Without an icon in the program Windows would only give a blank one.
    let own = window.filter(|_| ext == "exe" && !apps::has_icon(key)).and_then(wins::icon);
    own.or_else(|| apps::icon(key, SIZE.load(Relaxed))).or_else(|| apps::sender_icon(key))
}
