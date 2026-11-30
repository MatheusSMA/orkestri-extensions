//! Orkestri's theme (added by github.com/MatheusSMA/orkestri-extensions, tools/craft).
//!
//! When ORKESTRI_THEME_FILE names a "craft-design-theme" JSON file, its colours replace the app's
//! own: [`palette`] gives them for the light or the dark mode, and is checked again (the file's
//! modified time) at most once a second, so a change Orkestri writes shows while the app runs.
//! Without the variable, or with a file that can't be read, [`palette`] is None and the app looks
//! exactly as upstream.

use egui::Color32;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

/// The theme's colours for one mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub accent: Color32,
    pub border: Color32,
    pub focus: Color32,
    pub selected: Color32,
    pub background: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub muted: Color32,
    pub text: Color32,
    pub on_accent: Color32,
    pub bad: Color32,
    pub good: Color32,
    pub info: Color32,
    pub warn: Color32,
}

/// `a` moved towards `b` by `t` (0..1).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

impl Palette {
    /// A control under the pointer.
    pub fn hover(&self) -> Color32 {
        mix(self.panel, self.text, 0.08)
    }
    /// A control held down.
    pub fn pressed(&self) -> Color32 {
        mix(self.panel, self.text, 0.14)
    }
    /// Dim text: hints, disabled controls.
    pub fn faint(&self) -> Color32 {
        mix(self.muted, self.panel, 0.35)
    }
    /// A border a step stronger than `border`.
    pub fn border_strong(&self) -> Color32 {
        mix(self.border, self.text, 0.15)
    }
    /// The accent under the pointer.
    pub fn accent_hover(&self) -> Color32 {
        mix(self.accent, self.text, 0.15)
    }
}

struct State {
    checked: Option<Instant>,
    stamp: Option<SystemTime>,
    generation: u64,
    theme: Option<(Palette, Palette)>,
}

static STATE: Mutex<State> = Mutex::new(State { checked: None, stamp: None, generation: 0, theme: None });

fn path() -> Option<&'static std::path::PathBuf> {
    static PATH: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| std::env::var_os("ORKESTRI_THEME_FILE").filter(|p| !p.is_empty()).map(Into::into)).as_ref()
}

/// Read the file again when its modified time changed, at most once a second. A file that can't be
/// read or parsed (Orkestri may be writing it) keeps the last good theme and is tried again.
fn refresh(s: &mut State) {
    let Some(path) = path() else { return };
    if s.checked.is_some_and(|at| at.elapsed() < Duration::from_secs(1)) {
        return;
    }
    s.checked = Some(Instant::now());
    let stamp = std::fs::metadata(path).and_then(|m| m.modified()).ok();
    if stamp.is_none() || stamp == s.stamp {
        return;
    }
    if let Some(theme) = std::fs::read_to_string(path).ok().and_then(|text| parse(&text)) {
        s.stamp = stamp;
        if s.theme != Some(theme) {
            s.theme = Some(theme);
            s.generation += 1;
        }
    }
}

fn state() -> std::sync::MutexGuard<'static, State> {
    let mut s = STATE.lock().unwrap_or_else(|e| e.into_inner());
    refresh(&mut s);
    s
}

/// Orkestri's colours for the dark or light mode, or None (the app's own look).
pub fn palette(dark: bool) -> Option<Palette> {
    path()?;
    state().theme.map(|(light, d)| if dark { d } else { light })
}

/// Counts the theme's changes: a new value means the colours changed.
pub fn generation() -> u64 {
    if path().is_none() {
        return 0;
    }
    state().generation
}

/// Call once a frame: true once after the theme changed, when the app should apply its look again.
/// While a theme file is set, also wakes the app once a second to look for changes.
pub fn changed(ctx: &egui::Context) -> bool {
    if path().is_none() {
        return false;
    }
    ctx.request_repaint_after(Duration::from_secs(1));
    let now = generation();
    let id = egui::Id::unique("orkestri-theme-generation");
    let before = ctx.data_mut(|d| {
        let before = d.get_temp::<u64>(id);
        d.insert_temp(id, now);
        before
    });
    before.is_some_and(|before| before != now)
}

/// The interface size Orkestri wants (ORKESTRI_SCALE_FILE: a multiple of the monitor's own, such as
/// "1.25", written as the canvas zooms), read at most four times a second; None without the variable or
/// a number in the file. While the variable is set the app is woken that often to look.
pub fn scale(ctx: &egui::Context) -> Option<f32> {
    static FILE: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    static LAST: Mutex<(Option<Instant>, Option<f32>)> = Mutex::new((None, None));
    let path = FILE.get_or_init(|| std::env::var_os("ORKESTRI_SCALE_FILE").filter(|p| !p.is_empty()).map(Into::into)).as_ref()?;
    ctx.request_repaint_after(Duration::from_millis(250));
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if last.0.is_none_or(|at| at.elapsed() >= Duration::from_millis(250)) {
        last.0 = Some(Instant::now());
        if let Some(v) = std::fs::read_to_string(path).ok().and_then(|t| t.trim().parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.0) {
            last.1 = Some(v.clamp(0.25, 4.0));
        }
    }
    last.1
}

fn hex(s: &str) -> Option<Color32> {
    let s = s.strip_prefix('#')?;
    let b = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    match s.len() {
        6 | 8 => Some(Color32::from_rgb(b(0)?, b(2)?, b(4)?)),
        _ => None,
    }
}

/// The light and dark palettes of a "craft-design-theme" file; a file with one mode uses it for both.
fn parse(text: &str) -> Option<(Palette, Palette)> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    if v.get("schema")?.as_str()? != "craft-design-theme" {
        return None;
    }
    let status = v.get("seeds").and_then(|s| s.get("status"));
    let seed = |key: &str, fallback: u32| {
        status.and_then(|s| s.get(key)).and_then(|c| c.as_str()).and_then(hex).unwrap_or(Color32::from_rgb((fallback >> 16) as u8, (fallback >> 8) as u8, fallback as u8))
    };
    let mode = |key: &str| -> Option<Palette> {
        let m = v.get(key)?;
        let c = |k: &str| m.get(k).and_then(|c| c.as_str()).and_then(hex);
        Some(Palette {
            accent: c("accent.solid")?,
            border: c("line.border")?,
            focus: c("line.focus")?,
            selected: c("state.selected")?,
            background: c("surface.background")?,
            panel: c("surface.panel")?,
            raised: c("surface.raised")?,
            muted: c("text.muted")?,
            text: c("text.normal")?,
            on_accent: c("text.on_accent")?,
            bad: seed("bad", 0xff453a),
            good: seed("good", 0x30d158),
            info: seed("info", 0x0a84ff),
            warn: seed("warn", 0xff9f0a),
        })
    };
    match (mode("light"), mode("dark")) {
        (Some(l), Some(d)) => Some((l, d)),
        (Some(x), None) | (None, Some(x)) => Some((x, x)),
        (None, None) => None,
    }
}

#[cfg(test)]
mod orkestri_tests {
    #[test]
    fn parses_both_modes_and_seeds() {
        let tokens = r##"{"accent.solid":"#0a84ff","line.border":"#3a3a3c","line.focus":"#0a84ff","state.selected":"#1c3a5e","surface.background":"#1c1c1e","surface.panel":"#2c2c2e","surface.raised":"#3a3a3c","text.muted":"#98989d","text.normal":"#ffffff","text.on_accent":"#ffffff"}"##;
        let file = format!(r##"{{"schema":"craft-design-theme","schema_version":1,"seeds":{{"status":{{"bad":"#ff0000"}}}},"light":{tokens},"dark":{tokens}}}"##);
        let (l, d) = super::parse(&file).unwrap();
        assert_eq!(l, d);
        assert_eq!(d.panel, egui::Color32::from_rgb(0x2c, 0x2c, 0x2e));
        assert_eq!(d.bad, egui::Color32::from_rgb(0xff, 0, 0));
        assert_eq!(d.good, egui::Color32::from_rgb(0x30, 0xd1, 0x58));
        assert!(super::parse(r#"{"schema":"other"}"#).is_none());
        assert!(super::parse("not json").is_none());
    }
}
