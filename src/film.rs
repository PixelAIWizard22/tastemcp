//! `tastemcp film` — code-made films, inspired by lemo-opuscar's approach,
//! rebuilt clean-room in Rust (their prompts/docs are CC BY-NC and are NOT
//! reused — see ATTRIBUTION.md).
//!
//! Design goals that beat the reference on ergonomics:
//! - **styles are data**: a style is palette × texture × motion grammar in
//!   TOML, composable (`base = "volt"` + overrides) — not a prompt essay;
//! - **projects are one file**: `film.toml` = style + shots. Text and frames;
//! - **one binary**: renders frames in pure Rust (tiny-skia + ab_glyph),
//!   encodes H.264 via ffmpeg when present, and falls back to an animated GIF
//!   (pure Rust) so it works on a machine with nothing installed;
//! - **the motion dogfoods our own tokens**: canonical curves from
//!   `tokens::EASINGS` and the reconciled exit ratio.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use ab_glyph::{Font, ScaleFont};
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, RadialGradient,
    Rect, SpreadMode, Transform,
};

pub const BUILTIN_STYLES: &[(&str, &str)] = &[
    ("volt", include_str!("../styles/volt.toml")),
    ("graphite", include_str!("../styles/graphite.toml")),
    ("ivory", include_str!("../styles/ivory.toml")),
    ("blueprint", include_str!("../styles/blueprint.toml")),
    ("riso", include_str!("../styles/riso.toml")),
    ("bauhaus", include_str!("../styles/bauhaus.toml")),
    ("terminal", include_str!("../styles/terminal.toml")),
    ("ember", include_str!("../styles/ember.toml")),
];

// ---------------------------------------------------------------- style ----

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
pub struct Palette {
    pub bg_top: Option<String>,
    pub bg_bottom: Option<String>,
    pub accent: Option<String>,
    pub accent2: Option<String>,
    pub text: Option<String>,
    pub muted: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
pub struct Texture {
    pub grain: Option<f64>,
    pub scanlines: Option<f64>,
    pub vignette: Option<f64>,
    pub grid: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
pub struct Motion {
    /// rise | pop | wipe
    pub enter: Option<String>,
    /// seconds between letters
    pub stagger: Option<f64>,
    /// token easing name ("ease-out", "ease-in-out", "ease-drawer", …)
    pub ease: Option<String>,
    /// exit duration as a fraction of enter (the reconciled cross-corpus token)
    pub exit_ratio: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize, Default, Clone)]
pub struct StylePatch {
    pub name: Option<String>,
    pub description: Option<String>,
    /// compose over another style
    pub base: Option<String>,
    #[serde(default)]
    pub palette: Palette,
    #[serde(default)]
    pub texture: Texture,
    #[serde(default)]
    pub motion: Motion,
}

#[derive(Debug, Clone)]
pub struct Style {
    pub name: String,
    pub description: String,
    pub palette: Palette,
    pub texture: Texture,
    pub motion: Motion,
}

fn merge_str(dst: &mut Option<String>, src: &Option<String>) {
    if src.is_some() {
        *dst = src.clone();
    }
}

fn merge_f64(dst: &mut Option<f64>, src: &Option<f64>) {
    if src.is_some() {
        *dst = *src;
    }
}

impl StylePatch {
    fn onto(self, mut base: Style) -> Style {
        base.name = self.name.unwrap_or(base.name);
        if let Some(d) = self.description {
            base.description = d;
        }
        merge_str(&mut base.palette.bg_top, &self.palette.bg_top);
        merge_str(&mut base.palette.bg_bottom, &self.palette.bg_bottom);
        merge_str(&mut base.palette.accent, &self.palette.accent);
        merge_str(&mut base.palette.accent2, &self.palette.accent2);
        merge_str(&mut base.palette.text, &self.palette.text);
        merge_str(&mut base.palette.muted, &self.palette.muted);
        merge_f64(&mut base.texture.grain, &self.texture.grain);
        merge_f64(&mut base.texture.scanlines, &self.texture.scanlines);
        merge_f64(&mut base.texture.vignette, &self.texture.vignette);
        merge_f64(&mut base.texture.grid, &self.texture.grid);
        merge_str(&mut base.motion.enter, &self.motion.enter);
        merge_f64(&mut base.motion.stagger, &self.motion.stagger);
        merge_str(&mut base.motion.ease, &self.motion.ease);
        merge_f64(&mut base.motion.exit_ratio, &self.motion.exit_ratio);
        base
    }
}

fn parse_patch(toml_text: &str) -> Result<StylePatch, String> {
    toml::from_str(toml_text).map_err(|e| format!("style parse error: {e}"))
}

impl Style {
    /// Load a builtin by name, or a `.toml` file (which may set `base` to a
    /// builtin name and override any subset of fields).
    pub fn load(reference: &str) -> Result<Style, String> {
        if let Some((_, text)) = BUILTIN_STYLES.iter().find(|(n, _)| *n == reference) {
            return Self::from_toml(text, reference);
        }
        let path = Path::new(reference);
        if path.exists() {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read style {reference}: {e}"))?;
            return Self::from_toml(&text, reference);
        }
        let names: Vec<&str> = BUILTIN_STYLES.iter().map(|(n, _)| *n).collect();
        Err(format!(
            "unknown style '{reference}' (builtins: {})",
            names.join(", ")
        ))
    }

    fn from_toml(text: &str, reference: &str) -> Result<Style, String> {
        let patch = parse_patch(text)?;
        let base = match &patch.base {
            Some(b) if b != reference => Style::load(b)?,
            _ => Style {
                name: reference.to_string(),
                description: String::new(),
                palette: Palette::default(),
                texture: Texture::default(),
                motion: Motion::default(),
            },
        };
        let mut style = patch.onto(base);
        // defaults so a partial file still renders
        merge_str(&mut style.palette.bg_top, &Some("#101014".into()));
        merge_str(&mut style.palette.bg_bottom, &Some("#08080c".into()));
        merge_str(&mut style.palette.accent, &Some("#d8d2c4".into()));
        merge_str(&mut style.palette.accent2, &Some("#8a8578".into()));
        merge_str(&mut style.palette.text, &Some("#f4f2ee".into()));
        merge_str(&mut style.palette.muted, &Some("#8a8578".into()));
        merge_f64(&mut style.motion.stagger, &Some(0.03));
        merge_str(&mut style.motion.ease, &Some("ease-out".into()));
        // the reconciled token: exits run 60–70% of entrance (tokens::PERF)
        merge_f64(&mut style.motion.exit_ratio, &Some(0.65));
        Ok(style)
    }
}

// ------------------------------------------------------------- project ----

#[derive(Debug, Deserialize)]
struct FilmFile {
    film: FilmMeta,
    shot: Vec<ShotFile>,
}

#[derive(Debug, Deserialize)]
struct FilmMeta {
    style: Option<String>,
    fps: Option<u32>,
    width: Option<u32>,
    height: Option<u32>,
    out: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ShotFile {
    /// title | kinetic | outro | counter | draw
    kind: String,
    text: String,
    subtitle: Option<String>,
    secs: Option<f64>,
    /// counter: start value (default 0)
    from: Option<i64>,
    /// counter: end value
    to: Option<i64>,
    /// counter: appended to the number (e.g. "%", "k")
    suffix: Option<String>,
    /// draw: diamond | ring | star | chevron | rule
    mark: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShotKind {
    Title,
    Kinetic,
    Outro,
    /// number ticker — counts `from` → `to` (the pack's optimistic-counter pattern)
    Counter,
    /// stroke-draw a mark (the svg pack's draw-on math), then the text
    Draw,
}

#[derive(Debug, Clone)]
pub struct Shot {
    pub kind: ShotKind,
    pub text: String,
    pub subtitle: Option<String>,
    /// counter: start value
    pub from: i64,
    /// counter: end value
    pub to: i64,
    /// counter: appended to the number
    pub suffix: String,
    /// draw: diamond | ring | star | chevron | rule
    pub mark: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Debug)]
pub struct Film {
    pub style: Style,
    pub fps: u32,
    pub width: u32,
    pub height: u32,
    pub out: String,
    pub shots: Vec<Shot>,
}

impl Film {
    pub fn load(path: &str) -> Result<Film, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
        let f: FilmFile = toml::from_str(&text).map_err(|e| format!("film.toml parse error: {e}"))?;
        if f.shot.is_empty() {
            return Err("film.toml needs at least one [[shot]]".into());
        }
        let style = Style::load(f.film.style.as_deref().unwrap_or("graphite"))?;
        let mut shots = Vec::new();
        let mut t = 0.0;
        for s in &f.shot {
            let kind = match s.kind.as_str() {
                "title" => ShotKind::Title,
                "kinetic" => ShotKind::Kinetic,
                "outro" => ShotKind::Outro,
                "counter" => ShotKind::Counter,
                "draw" => ShotKind::Draw,
                other => {
                    return Err(format!(
                        "unknown shot kind '{other}' (title | kinetic | outro | counter | draw)"
                    ))
                }
            };
            let default_secs = match kind {
                ShotKind::Kinetic | ShotKind::Draw => 3.2,
                ShotKind::Counter => 3.0,
                _ => 3.5,
            };
            let secs = s.secs.unwrap_or(default_secs).max(1.0);
            shots.push(Shot {
                kind,
                text: s.text.clone(),
                subtitle: s.subtitle.clone(),
                from: s.from.unwrap_or(0),
                to: s.to.unwrap_or(100),
                suffix: s.suffix.clone().unwrap_or_default(),
                mark: s.mark.clone().unwrap_or_else(|| "diamond".into()),
                start: t,
                end: t + secs,
            });
            t += secs;
        }
        Ok(Film {
            style,
            fps: f.film.fps.unwrap_or(30),
            width: f.film.width.unwrap_or(1920),
            height: f.film.height.unwrap_or(1080),
            out: f.film.out.unwrap_or_else(|| "film.mp4".into()),
            shots,
        })
    }

    pub fn total(&self) -> f64 {
        self.shots.last().map(|s| s.end).unwrap_or(0.0)
    }

    pub fn shot_at(&self, t: f64) -> (&Shot, f64) {
        for s in &self.shots {
            if t < s.end {
                return (s, (t - s.start).max(0.0));
            }
        }
        let s = self.shots.last().expect("non-empty");
        (s, s.end - s.start)
    }
}

// -------------------------------------------------------------- easing ----

/// Cubic-bézier solver (CSS semantics) over our canonical token curves.
pub fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
    let bx = |t: f64| {
        let u = 1.0 - t;
        3.0 * u * u * t * x1 + 3.0 * u * t * t * x2 + t * t * t
    };
    let by = |t: f64| {
        let u = 1.0 - t;
        3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t
    };
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    let mut t = x;
    for _ in 0..24 {
        let err = bx(t) - x;
        if err.abs() < 1e-6 {
            break;
        }
        if err > 0.0 {
            hi = t;
        } else {
            lo = t;
        }
        t = (lo + hi) / 2.0;
    }
    by(t)
}

/// Resolve an easing name through the token service (dogfood).
fn ease_fn(name: &str) -> impl Fn(f64) -> f64 {
    let b = crate::tokens::EASINGS
        .iter()
        .find(|e| e.name == name)
        .map(|e| e.bezier)
        .unwrap_or((0.23, 1.0, 0.32, 1.0));
    move |x: f64| cubic_bezier(b.0, b.1, b.2, b.3, x)
}

// --------------------------------------------------------------- fonts ----

struct Fonts {
    bold: ab_glyph::FontRef<'static>,
    reg: ab_glyph::FontRef<'static>,
}

fn leak_font(bytes: Vec<u8>) -> Option<ab_glyph::FontRef<'static>> {
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    ab_glyph::FontRef::try_from_slice(leaked).ok()
}

fn load_fonts() -> Result<Fonts, String> {
    const BOLD: &[&str] = &[
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold Italic.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        "C:\\Windows\\Fonts\\arialbd.ttf",
    ];
    const REG: &[&str] = &[
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];
    let pick = |list: &[&str], env: &str| -> Option<ab_glyph::FontRef<'static>> {
        if let Ok(p) = std::env::var(env) {
            if let Ok(b) = std::fs::read(&p) {
                if let Some(f) = leak_font(b) {
                    return Some(f);
                }
            }
        }
        for p in list {
            if let Ok(b) = std::fs::read(p) {
                if let Some(f) = leak_font(b) {
                    return Some(f);
                }
            }
        }
        None
    };
    let bold = pick(BOLD, "TASTEMCP_FONT_BOLD");
    let reg = pick(REG, "TASTEMCP_FONT");
    match (bold, reg) {
        (Some(bold), Some(reg)) => Ok(Fonts { bold, reg }),
        // zero-dependency fallback: bundled OFL Manrope (variable — renders its
        // default instance), so `film` works on a bare container with no fonts.
        _ => {
            let f = leak_font(include_bytes!("assets/Manrope.ttf").to_vec()).ok_or(
                "no usable font: the bundled fallback failed to parse",
            )?;
            Ok(Fonts {
                bold: f.clone(),
                reg: f,
            })
        }
    }
}

// ------------------------------------------------------------ rendering ----

fn parse_color(s: &str, alpha: f32) -> Color {
    let s = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0x808080);
    let (r, g, b) = ((v >> 16) & 255, (v >> 8) & 255, v & 255);
    Color::from_rgba8(r as u8, g as u8, b as u8, (alpha * 255.0) as u8)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Deterministic noise (LCG) so every render of the same film is identical.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) & 0xffff) as f64 / 65535.0
    }
}

fn fill_rect(px: &mut Pixmap, x: f32, y: f32, w: f32, h: f32, color: Color) {
    let Some(rect) = Rect::from_xywh(x, y, w.max(0.0), h.max(0.0)) else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.anti_alias = false;
    px.fill_rect(rect, &paint, Transform::identity(), None);
}

/// Blend one glyph-coverage pixel into the premultiplied buffer.
fn blend_px(data: &mut [u8], width: usize, height: usize, x: i32, y: i32, col: [f32; 4], cov: f32) {
    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
        return;
    }
    let a = (cov * col[3]).clamp(0.0, 1.0);
    if a <= 0.0 {
        return;
    }
    let idx = ((y as usize * width + x as usize) * 4) as usize;
    if idx + 3 >= data.len() {
        return;
    }
    for c in 0..3 {
        let src = col[c] * 255.0 * a;
        let dst = data[idx + c] as f32;
        data[idx + c] = (src + dst * (1.0 - a)).min(255.0) as u8;
    }
    let da = data[idx + 3] as f32;
    data[idx + 3] = (a * 255.0 + da * (1.0 - a)).min(255.0) as u8;
}

struct CharDraw {
    ch: char,
    /// vertical offset in px (rise animation)
    dy: f32,
    /// 0..1
    alpha: f32,
    scale: f32,
}

fn measure(font: &ab_glyph::FontRef, text: &str, px_size: f32, tracking: f32) -> f32 {
    let sf = font.as_scaled(ab_glyph::PxScale::from(px_size));
    let mut w = 0.0f32;
    for (i, c) in text.chars().enumerate() {
        w += sf.h_advance(font.glyph_id(c));
        if i + 1 < text.chars().count() {
            w += tracking;
        }
    }
    w
}

/// Draw per-character (so each letter can animate), baseline-anchored.
fn draw_chars(
    px: &mut Pixmap,
    font: &ab_glyph::FontRef,
    draws: &[CharDraw],
    x0: f32,
    baseline: f32,
    px_size: f32,
    tracking: f32,
    color: [f32; 4],
) {
    let sf = font.as_scaled(ab_glyph::PxScale::from(px_size));
    let mut x = x0;
    for d in draws {
        let gid = font.glyph_id(d.ch);
        let glyph = ab_glyph::Glyph {
            id: gid,
            scale: ab_glyph::PxScale::from(px_size * d.scale),
            position: ab_glyph::point(x, baseline + d.dy),
        };
        if let Some(outlined) = font.outline_glyph(glyph) {
            let b = outlined.bounds();
            let wpx = px.width() as usize;
            let hpx = px.height() as usize;
            outlined.draw(|gx, gy, cov| {
                let px_x = b.min.x as i32 + gx as i32;
                let px_y = b.min.y as i32 + gy as i32;
                blend_px(px.data_mut(), wpx, hpx, px_x, px_y, color, cov * d.alpha);
            });
        }
        x += sf.h_advance(gid) + tracking;
    }
}

fn color4(c: &str, alpha: f32) -> [f32; 4] {
    let s = c.trim().trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).unwrap_or(0x808080);
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
        alpha,
    ]
}

fn draw_string(
    px: &mut Pixmap,
    font: &ab_glyph::FontRef,
    text: &str,
    baseline: f32,
    px_size: f32,
    tracking: f32,
    color: &str,
    alpha: f32,
    center_x: f32,
) {
    let w = measure(font, text, px_size, tracking);
    let draws: Vec<CharDraw> = text
        .chars()
        .map(|ch| CharDraw { ch, dy: 0.0, alpha, scale: 1.0 })
        .collect();
    draw_chars(px, font, &draws, center_x - w / 2.0, baseline, px_size, tracking, color4(color, alpha));
}

/// One film frame at time `t` seconds.
pub fn render_frame(film: &Film, fonts: &Fonts, t: f64) -> Pixmap {
    let (w, h) = (film.width, film.height);
    let mut px = Pixmap::new(w, h).expect("frame buffer");
    let s = &film.style;
    let pal = &s.palette;
    let scale = h as f32 / 1080.0;

    // --- background gradient
    let stops = vec![
        GradientStop::new(0.0, parse_color(pal.bg_top.as_deref().unwrap_or("#101014"), 1.0)),
        GradientStop::new(1.0, parse_color(pal.bg_bottom.as_deref().unwrap_or("#08080c"), 1.0)),
    ];
    if let Some(shader) = LinearGradient::new(
        Point::from_xy(0.0, 0.0),
        Point::from_xy(0.0, h as f32),
        stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        if let Some(r) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) {
            px.fill_rect(r, &paint, Transform::identity(), None);
        }
    }

    // --- drifting accent glow
    let gx = w as f32 * (0.5 + 0.22 * (t * 0.25).sin()) as f32;
    let gy = h as f32 * (0.42 + 0.08 * (t * 0.17).cos()) as f32;
    let glow_stops = vec![
        GradientStop::new(0.0, parse_color(pal.accent.as_deref().unwrap_or("#d8d2c4"), 0.13)),
        GradientStop::new(1.0, parse_color(pal.accent.as_deref().unwrap_or("#d8d2c4"), 0.0)),
    ];
    if let Some(shader) = RadialGradient::new(
        Point::from_xy(gx, gy),
        0.0,
        Point::from_xy(gx, gy),
        (w as f32 * 0.55).max(1.0),
        glow_stops,
        SpreadMode::Pad,
        Transform::identity(),
    ) {
        let mut paint = Paint::default();
        paint.shader = shader;
        if let Some(r) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) {
            px.fill_rect(r, &paint, Transform::identity(), None);
        }
    }

    // --- blueprint grid
    let grid = s.texture.grid.unwrap_or(0.0) as f32;
    if grid > 0.0 {
        let step = 64.0 * scale;
        let mut x = 0.0;
        while x < w as f32 {
            fill_rect(&mut px, x, 0.0, 1.0, h as f32, parse_color("#ffffff", grid * 0.35));
            x += step;
        }
        let mut y = 0.0;
        while y < h as f32 {
            fill_rect(&mut px, 0.0, y, w as f32, 1.0, parse_color("#ffffff", grid * 0.35));
            y += step;
        }
    }

    // --- shot content
    let (shot, local) = film.shot_at(t);
    let ease = ease_fn(s.motion.ease.as_deref().unwrap_or("ease-out"));
    let enter_dur = 0.55f64.min((shot.end - shot.start) * 0.3).max(0.25);
    let exit_ratio = s.motion.exit_ratio.unwrap_or(0.65);
    let exit_dur = enter_dur * exit_ratio;
    let out_start = (shot.end - shot.start) - exit_dur;
    let p_out = ease(((local - out_start) / exit_dur.max(1e-6)).clamp(0.0, 1.0));

    // light sweep across at shot start
    let sweep = ease((local / (enter_dur * 1.6)).clamp(0.0, 1.0));
    let sweep_x = lerp(-0.3, 1.3, sweep) as f32 * w as f32;
    let sweep_stops = vec![
        GradientStop::new(0.0, parse_color("#ffffff", 0.0)),
        GradientStop::new(0.5, parse_color("#ffffff", 0.05)),
        GradientStop::new(1.0, parse_color("#ffffff", 0.0)),
    ];
    if local < enter_dur * 1.6 {
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(sweep_x - 260.0 * scale, 0.0),
            Point::from_xy(sweep_x + 260.0 * scale, h as f32 * 0.3),
            sweep_stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = shader;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) {
                px.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }

    let stagger = s.motion.stagger.unwrap_or(0.03);
    let enter_kind = s.motion.enter.as_deref().unwrap_or("rise");
    let text_c = pal.text.as_deref().unwrap_or("#f4f2ee");
    let muted_c = pal.muted.as_deref().unwrap_or("#8a8578");
    let accent_c = pal.accent.as_deref().unwrap_or("#d8d2c4");
    let cx = w as f32 / 2.0;

    match shot.kind {
        ShotKind::Title | ShotKind::Outro => {
            let title_size = 128.0 * scale * (1.6 / (1.0 + shot.text.chars().count() as f32 * 0.02));
            let baseline = h as f32 * 0.52;
            let chars: Vec<char> = shot.text.chars().collect();
            let total_w = measure(&fonts.bold, &shot.text, title_size, 2.0 * scale);
            let mut draws: Vec<CharDraw> = Vec::new();
            let mut adv_x = cx - total_w / 2.0;
            let sf = fonts.bold.as_scaled(ab_glyph::PxScale::from(title_size));
            for (i, ch) in chars.iter().enumerate() {
                let d0 = i as f64 * stagger;
                let pi = ease(((local - d0) / enter_dur).clamp(0.0, 1.0));
                let (dy, alpha, scale_f) = match enter_kind {
                    "pop" => (0.0, pi as f32, (0.94 + 0.06 * pi) as f32),
                    "wipe" => (0.0, pi as f32, 1.0),
                    _ => (((1.0 - pi) * 26.0) as f32 * scale, pi as f32, 1.0),
                };
                draws.push(CharDraw {
                    ch: *ch,
                    dy: dy - (p_out * 30.0) as f32 * scale,
                    alpha: (alpha * (1.0 - p_out as f32)).clamp(0.0, 1.0),
                    scale: scale_f,
                });
                adv_x += sf.h_advance(fonts.bold.glyph_id(*ch)) + 2.0 * scale;
            }
            let x0 = cx - total_w / 2.0;
            draw_chars(&mut px, &fonts.bold, &draws, x0, baseline, title_size, 2.0 * scale, color4(text_c, 1.0));
            let _ = adv_x;

            // accent rule: wipes in below the title (the "drawn" move)
            let rule_w = (total_w * 0.4).min(360.0 * scale);
            let rule_p = ease(((local - enter_dur * 0.5) / enter_dur).clamp(0.0, 1.0));
            let rw = rule_w * rule_p as f32 * (1.0 - p_out as f32);
            fill_rect(
                &mut px,
                cx - rw / 2.0,
                baseline + 34.0 * scale,
                rw.max(0.0),
                3.0 * scale.max(1.0),
                parse_color(accent_c, 0.9),
            );

            if let Some(sub) = &shot.subtitle {
                let a = (ease(((local - enter_dur * 0.7) / enter_dur).clamp(0.0, 1.0)) * (1.0 - p_out))
                    as f32;
                draw_string(
                    &mut px,
                    &fonts.reg,
                    sub,
                    baseline + 92.0 * scale,
                    34.0 * scale,
                    8.0 * scale,
                    muted_c,
                    a.clamp(0.0, 1.0),
                    cx,
                );
            }
        }
        ShotKind::Kinetic => {
            // words appear as a wave (the sanctioned stagger shape)
            let words: Vec<&str> = shot.text.split_whitespace().collect();
            let size = 72.0 * scale * (1.5 / (1.0 + words.len() as f32 * 0.06));
            let line_gap = size * 1.35;
            let per_line = ((words.len() + 1) / 2).max(1);
            let mut idx = 0;
            for li in 0..2 {
                if idx >= words.len() {
                    break;
                }
                let end = (idx + per_line).min(words.len());
                let line = words[idx..end].join(" ");
                let baseline = h as f32 * 0.46 + li as f32 * line_gap;
                let line_w = measure(&fonts.bold, &line, size, 1.0);
                let mut x = cx - line_w / 2.0;
                for wtxt in words[idx..end].iter() {
                    let d0 = (idx as f64) * stagger * 3.0;
                    let pi = ease(((local - d0) / enter_dur).clamp(0.0, 1.0));
                    let draws: Vec<CharDraw> = wtxt
                        .chars()
                        .map(|ch| CharDraw {
                            ch,
                            dy: 0.0,
                            alpha: pi as f32 * (1.0 - p_out as f32),
                            scale: (0.94 + 0.06 * pi) as f32,
                        })
                        .collect();
                    draw_chars(&mut px, &fonts.bold, &draws, x, baseline, size, 1.0, color4(text_c, 1.0));
                    x += measure(&fonts.bold, wtxt, size, 1.0) + size * 0.32;
                    idx += 1;
                }
            }
        }
        ShotKind::Counter => {
            // optimistic counter: eased count-up over the first 60%, then hold
            let count_dur = (shot.end - shot.start) * 0.6;
            let p = ease((local / count_dur.max(1e-6)).clamp(0.0, 1.0));
            let num = counter_value(shot.from, shot.to, p).to_string();
            let label = format!("{}{}", num, shot.suffix);
            let size = 180.0 * scale * (1.4 / (1.0 + label.chars().count() as f32 * 0.05));
            let baseline = h as f32 * 0.52;
            let alpha = (ease((local / enter_dur).clamp(0.0, 1.0)) * (1.0 - p_out)) as f32;
            draw_string(
                &mut px,
                &fonts.bold,
                &label,
                baseline,
                size,
                2.0 * scale,
                text_c,
                alpha.clamp(0.0, 1.0),
                cx,
            );
            if !shot.text.is_empty() {
                let a = (ease(((local - enter_dur * 0.5) / enter_dur).clamp(0.0, 1.0)) * (1.0 - p_out))
                    as f32;
                draw_string(
                    &mut px,
                    &fonts.reg,
                    &shot.text,
                    baseline + 86.0 * scale,
                    32.0 * scale,
                    8.0 * scale,
                    muted_c,
                    a.clamp(0.0, 1.0),
                    cx,
                );
            }
        }
        ShotKind::Draw => {
            // stroke-draw the mark first (draw phase), text lands after —
            // the choreography rule: the accent lands as the draw completes.
            let (pts, closed) = mark_points(&shot.mark, cx, h as f32 * 0.42, (h as f32 * 0.14).min(120.0 * scale).max(28.0));
            let draw_dur = ((shot.end - shot.start) * 0.45).min(0.9).max(0.3);
            let draw_ease = ease_fn("ease-in-out"); // on-screen movement token
            let dp = draw_ease((local / draw_dur).clamp(0.0, 1.0));
            stroke_progressive(&mut px, &pts, closed, dp * (1.0 - p_out), accent_c, 5.0 * scale.max(1.2));

            let text_p = ease(((local - draw_dur * 1.2) / enter_dur).clamp(0.0, 1.0));
            if !shot.text.is_empty() {
                let size = 56.0 * scale;
                draw_string(
                    &mut px,
                    &fonts.bold,
                    &shot.text,
                    h as f32 * 0.72,
                    size,
                    1.5 * scale,
                    text_c,
                    (text_p as f32 * (1.0 - p_out as f32)).clamp(0.0, 1.0),
                    cx,
                );
            }
            if let Some(sub) = &shot.subtitle {
                let a = (ease(((local - draw_dur * 1.5) / enter_dur).clamp(0.0, 1.0)) * (1.0 - p_out))
                    as f32;
                draw_string(
                    &mut px,
                    &fonts.reg,
                    sub,
                    h as f32 * 0.72 + 52.0 * scale,
                    28.0 * scale,
                    7.0 * scale,
                    muted_c,
                    a.clamp(0.0, 1.0),
                    cx,
                );
            }
        }
    }

    // --- texture pass: vignette, scanlines, grain
    let vig = s.texture.vignette.unwrap_or(0.0) as f32;
    if vig > 0.0 {
        let stops = vec![
            GradientStop::new(0.0, parse_color("#000000", 0.0)),
            GradientStop::new(0.7, parse_color("#000000", vig * 0.35)),
            GradientStop::new(1.0, parse_color("#000000", vig)),
        ];
        if let Some(shader) = RadialGradient::new(
            Point::from_xy(cx, h as f32 / 2.0),
            0.0,
            Point::from_xy(cx, h as f32 / 2.0),
            (w as f32 * 0.72).max(1.0),
            stops,
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            let mut paint = Paint::default();
            paint.shader = shader;
            if let Some(r) = Rect::from_xywh(0.0, 0.0, w as f32, h as f32) {
                px.fill_rect(r, &paint, Transform::identity(), None);
            }
        }
    }
    let scan = s.texture.scanlines.unwrap_or(0.0) as f32;
    if scan > 0.0 {
        let mut y = 0.0;
        while y < h as f32 {
            fill_rect(&mut px, 0.0, y, w as f32, 1.0, parse_color("#000000", scan));
            y += 3.0;
        }
    }
    let grain = s.texture.grain.unwrap_or(0.0);
    if grain > 0.0 {
        let mut rng = Rng((t * 1000.0) as u64 + 0x9E3779B9);
        let n = (w * h / 2600) as u32;
        for _ in 0..n {
            let gx = (rng.next() * w as f64) as f32;
            let gy = (rng.next() * h as f64) as f32;
            let v = rng.next();
            let (c, a) = if v > 0.5 {
                ("#ffffff", grain as f32 * 0.5)
            } else {
                ("#000000", grain as f32 * 0.5)
            };
            fill_rect(&mut px, gx, gy, 2.0, 2.0, parse_color(c, a));
        }
    }

    let _ = FillRule::Winding;
    let _ = PathBuilder::new();
    px
}

/// Marks for `kind = "draw"` — unit outlines, stroke-drawn with the
/// svg pack's draw-on math (progress = drawn arc length).
fn mark_points(mark: &str, cx: f32, cy: f32, r: f32) -> (Vec<(f32, f32)>, bool) {
    match mark {
        "ring" => {
            let mut pts = Vec::new();
            for i in 0..=64 {
                let a = (i as f32 / 64.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                pts.push((cx + r * a.cos(), cy + r * a.sin()));
            }
            (pts, false) // full loop already closed by its own points
        }
        "star" => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = (i as f32 / 10.0) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let rr = if i % 2 == 0 { r } else { r * 0.45 };
                pts.push((cx + rr * a.cos(), cy + rr * a.sin()));
            }
            (pts, true)
        }
        "chevron" => (vec![(cx - r, cy - r * 0.5), (cx, cy + r * 0.5), (cx + r, cy - r * 0.5)], false),
        "rule" => (vec![(cx - r * 1.4, cy), (cx + r * 1.4, cy)], false),
        // diamond (default)
        _ => (vec![(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)], true),
    }
}

/// Stroke `progress` (0..1) of the polyline by arc length.
fn stroke_progressive(
    px: &mut Pixmap,
    pts: &[(f32, f32)],
    closed: bool,
    progress: f64,
    color: &str,
    width: f32,
) {
    let mut segs: Vec<((f32, f32), (f32, f32))> = Vec::new();
    for i in 0..pts.len().saturating_sub(1) {
        segs.push((pts[i], pts[i + 1]));
    }
    if closed && pts.len() > 2 {
        segs.push((*pts.last().unwrap(), pts[0]));
    }
    let total: f64 = segs
        .iter()
        .map(|(a, b)| (((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()) as f64)
        .sum();
    let target = total * progress.clamp(0.0, 1.0);
    let mut pb = PathBuilder::new();
    let mut walked = 0.0;
    let mut started = false;
    for (a, b) in segs {
        let len = (((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt()) as f64;
        if walked + len <= target {
            if !started {
                pb.move_to(a.0, a.1);
                started = true;
            }
            pb.line_to(b.0, b.1);
            walked += len;
        } else {
            let remain = (target - walked).max(0.0);
            if len > 0.0 && remain > 0.0 && started {
                let f = (remain / len) as f32;
                pb.line_to(a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            }
            break;
        }
    }
    if !started {
        return;
    }
    if let Some(path) = pb.finish() {
        let mut paint = Paint::default();
        paint.set_color(parse_color(color, 0.95));
        paint.anti_alias = true;
        let stroke = tiny_skia::Stroke {
            width,
            ..Default::default()
        };
        px.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

/// The number ticker: eased interpolation from → to.
pub fn counter_value(from: i64, to: i64, p: f64) -> i64 {
    let v = from as f64 + (to - from) as f64 * p.clamp(0.0, 1.0);
    v.round() as i64
}

// ------------------------------------------------------------- output ----

fn find_ffmpeg() -> Option<String> {
    let mut candidates: Vec<String> = vec![
        "/opt/homebrew/bin/ffmpeg".into(),
        "/usr/local/bin/ffmpeg".into(),
        "/usr/bin/ffmpeg".into(),
        "ffmpeg".into(),
    ];
    if let Ok(p) = std::env::var("TASTEMCP_FFMPEG") {
        candidates.insert(0, p);
    }
    if let Some(home) = std::env::var_os("HOME") {
        candidates.insert(1, format!("{}/bin/ffmpeg", std::path::Path::new(&home).display()));
    }
    for p in candidates {
        if std::process::Command::new(&p)
            .arg("-version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
        {
            return Some(p);
        }
    }
    None
}

/// What this ffmpeg build can actually encode (probed from `-encoders`).
/// Capability detection, so the ladder never asks for an encoder that isn't
/// there — the wrap-don't-rebuild philosophy applied to error handling.
pub struct EncoderSet {
    pub path: String,
    pub encoders: Vec<String>,
}

pub fn probe_encoders(ff: &str) -> Option<EncoderSet> {
    let out = std::process::Command::new(ff)
        .arg("-encoders")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut encoders = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let flags = it.next().unwrap_or("");
        if !flags.starts_with('V') {
            continue;
        }
        if let Some(name) = it.next() {
            encoders.push(name.to_string());
        }
    }
    Some(EncoderSet {
        path: ff.to_string(),
        encoders,
    })
}

/// The recovery ladder: best quality first, each rung widely available.
/// Automatic recovery — a failing rung falls to the next, and the last
/// resort is the pure-Rust GIF (no encoder at all).
pub const LADDER: &[(&str, &[&str])] = &[
    ("libx264", &["-c:v", "libx264", "-crf", "17", "-preset", "medium"]),
    ("h264_videotoolbox", &["-c:v", "h264_videotoolbox", "-b:v", "6M"]),
    ("mpeg4", &["-c:v", "mpeg4", "-q:v", "3"]),
];

/// Map ffmpeg's cryptic stderr to actual fixes — the "error interpreter"
/// idea as a small high-hit-rate table rather than a product. Deterministic.
pub fn interpret_ffmpeg_error(stderr: &str) -> Vec<String> {
    let s = stderr.to_ascii_lowercase();
    let mut hints: Vec<String> = Vec::new();
    let mut push = |h: &str| {
        let h = h.to_string();
        if !hints.contains(&h) {
            hints.push(h);
        }
    };
    if s.contains("unknown encoder") {
        push("this ffmpeg build lacks that encoder (libx264 needs a GPL build) — the engine falls to the next rung automatically");
    }
    if s.contains("no such filter") {
        push("filter names differ between ffmpeg majors — check `ffmpeg -version`");
    }
    if s.contains("height not divisible") || s.contains("width not divisible") {
        push("yuv420p needs even dimensions — this engine rounds to even; a custom filter chain may not");
    }
    if s.contains("invalid argument") || s.contains("invalid data found") {
        push("often a pixel-format or codec mismatch — this pipeline pins -pix_fmt yuv420p for compatibility");
    }
    if s.contains("moov atom") {
        push("the input is a truncated/incomplete file (streamed download without faststart?)");
    }
    if s.contains("no space left") {
        push("frames are large PNGs — drop --keep or point the workdir at a bigger volume");
    }
    if s.contains("permission denied") {
        push("the output or workdir is not writable");
    }
    if s.contains("does not contain any stream") {
        push("the input has no video stream");
    }
    if s.contains("pixel format") {
        push("that encoder rejects the pixel format — the fallback rungs convert to yuv420p");
    }
    drop(push);
    if hints.is_empty() {
        hints.push("raw ffmpeg output above — re-run with --keep to inspect frames/ and the failing command".into());
    }
    hints
}

fn write_gif(frames: &[Pixmap], fps: u32, out: &Path) -> Result<(), String> {
    let scale = 2; // half-size preview keeps files sane
    let (w, h) = (
        (frames[0].width() / scale).max(1),
        (frames[0].height() / scale).max(1),
    );
    let file = std::fs::File::create(out).map_err(|e| format!("gif create: {e}"))?;
    let mut enc = gif::Encoder::new(file, w as u16, h as u16, &[]).map_err(|e| format!("gif: {e}"))?;
    let delay = (100.0 / fps as f64).round().max(2.0) as u16;
    for f in frames {
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let src = ((y * scale * f.width() + x * scale) * 4) as usize;
                let dst = ((y * w + x) * 4) as usize;
                let d = f.data();
                if src + 3 < d.len() && dst + 3 < rgba.len() {
                    // tiny-skia buffers are premultiplied — un-premultiply for gif
                    let a = d[src + 3].max(1) as f32 / 255.0;
                    rgba[dst] = (d[src] as f32 / a).min(255.0) as u8;
                    rgba[dst + 1] = (d[src + 1] as f32 / a).min(255.0) as u8;
                    rgba[dst + 2] = (d[src + 2] as f32 / a).min(255.0) as u8;
                    rgba[dst + 3] = d[src + 3];
                }
            }
        }
        let mut frame = gif::Frame::from_rgba_speed(w as u16, h as u16, &mut rgba, 10);
        frame.delay = delay;
        enc.write_frame(&frame).map_err(|e| format!("gif frame: {e}"))?;
    }
    Ok(())
}

/// One encode attempt; stderr tail on failure (for the interpreter).
fn encode_attempt(
    ff: &str,
    enc_args: &[&str],
    workdir: &Path,
    fps: u32,
    out: &str,
) -> Result<(), String> {
    let mut cmd = std::process::Command::new(ff);
    cmd.args(["-y", "-framerate", &fps.to_string(), "-i"])
        .arg(format!("{}/f_%05d.png", workdir.display()))
        .args(enc_args)
        .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"])
        .arg(out)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped());
    let res = cmd.output().map_err(|e| e.to_string())?;
    if res.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&res.stderr)
            .lines()
            .rev()
            .take(12)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

/// Structured render result (feeds `--json` and the human summary alike).
pub struct RenderOutcome {
    pub outputs: Vec<PathBuf>,
    pub encoder: Option<String>,
    pub frames: u32,
    pub seconds: f64,
    /// true when the pure-Rust GIF path was used (no encoder available/all failed)
    pub fallback: bool,
    pub hints: Vec<String>,
}

/// Render a project end to end. Returns what was written, how, and anything
/// the output should know (interpreted errors, fallbacks).
pub fn render(
    film: &Film,
    out: &str,
    mut keep_frames: bool,
    gif_only: bool,
) -> Result<RenderOutcome, String> {
    let fonts = load_fonts()?;
    let total = film.total();
    let n_frames = (total * film.fps as f64).round() as u32;
    let out_path = PathBuf::from(out);
    let workdir = out_path
        .parent()
        .map(|p| p.join(".film-frames"))
        .unwrap_or_else(|| PathBuf::from(".film-frames"));
    std::fs::create_dir_all(&workdir).map_err(|e| format!("frames dir: {e}"))?;

    let mut frames: Vec<Pixmap> = Vec::new();
    for i in 0..n_frames {
        let t = i as f64 / film.fps as f64;
        let px = render_frame(film, &fonts, t);
        let path = workdir.join(format!("f_{i:05}.png"));
        px.save_png(&path).map_err(|e| format!("png write: {e}"))?;
        frames.push(px);
    }

    let mut outcome = RenderOutcome {
        outputs: Vec::new(),
        encoder: None,
        frames: n_frames,
        seconds: total,
        fallback: false,
        hints: Vec::new(),
    };

    let gif_fallback = |outcome: &mut RenderOutcome, keep: &mut bool| -> Result<(), String> {
        let gif_path = out_path.with_extension("gif");
        write_gif(&frames, film.fps, &gif_path)?;
        outcome.outputs.push(gif_path);
        outcome.fallback = true;
        *keep = true;
        Ok(())
    };

    if gif_only {
        gif_fallback(&mut outcome, &mut keep_frames)?;
    } else if let Some(ff) = find_ffmpeg() {
        let caps = probe_encoders(&ff);
        let mut done = false;
        for (name, args) in LADDER {
            if let Some(c) = &caps {
                if !c.encoders.iter().any(|e| e == name) {
                    continue;
                }
            }
            match encode_attempt(&ff, args, &workdir, film.fps, out) {
                Ok(()) => {
                    outcome.encoder = Some(name.to_string());
                    outcome.outputs.push(out_path.clone());
                    done = true;
                    break;
                }
                Err(tail) => {
                    for h in interpret_ffmpeg_error(&tail) {
                        if !outcome.hints.contains(&h) {
                            outcome.hints.push(h);
                        }
                    }
                }
            }
        }
        if !done {
            outcome
                .hints
                .insert(0, "every H.264 rung failed — wrote the pure-Rust GIF instead".into());
            gif_fallback(&mut outcome, &mut keep_frames)?;
        }
    } else {
        gif_fallback(&mut outcome, &mut keep_frames)?;
        outcome
            .hints
            .push("ffmpeg not found — `brew install ffmpeg` or `TASTEMCP_FFMPEG=/path/to/ffmpeg` for H.264".into());
    }

    if !keep_frames {
        let _ = std::fs::remove_dir_all(&workdir);
    }
    Ok(outcome)
}

// ----------------------------------------------------------------- cli ----

pub fn cli(args: &[String]) -> anyhow::Result<()> {
    match args.first().map(String::as_str) {
        Some("styles") => {
            println!("builtin styles (compose any of them with `base = \"<name>\"` in your own .toml):\n");
            for (name, text) in BUILTIN_STYLES {
                let s = Style::from_toml(text, name).map_err(anyhow::Error::msg)?;
                println!("  {name:<10} {}", s.description);
            }
            println!("\nmotion grammar: enter = rise | pop | wipe · ease = token name · stagger · exit_ratio");
            Ok(())
        }
        Some("style") if args.get(1).map(String::as_str) == Some("new") => {
            let name = args.get(2).cloned().unwrap_or_else(|| "my-style".into());
            let mut base = "graphite".to_string();
            let mut i = 3;
            while i < args.len() {
                if args[i] == "--from" {
                    if let Some(b) = args.get(i + 1) {
                        base = b.clone();
                    }
                    i += 2;
                } else {
                    i += 1;
                }
            }
            Style::load(&base).map_err(anyhow::Error::msg)?;
            let dir = PathBuf::from("styles");
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(format!("{name}.toml"));
            if path.exists() {
                anyhow::bail!("{} already exists", path.display());
            }
            std::fs::write(
                &path,
                format!(
                    "base = \"{base}\"
name = \"{name}\"
description = \"composed from {base}\"\n\n# override any subset — everything else inherits from \"{base}\":\n# [palette]  bg_top bg_bottom accent accent2 text muted\n# [texture]  grain scanlines vignette grid\n# [motion]   enter = rise | pop | wipe · stagger · ease = token name · exit_ratio\n\n[motion]\n"
                ),
            )?;
            println!("wrote {} — use it with `style = \"{}\"` in film.toml", path.display(), path.display());
            Ok(())
        }
        Some("style") => {
            let name = args.get(1).map(String::as_str).unwrap_or("volt");
            let s = Style::load(name).map_err(anyhow::Error::msg)?;
            println!("{}", toml::to_string_pretty(&StylePatch {
                name: Some(s.name.clone()),
                description: Some(s.description.clone()),
                base: None,
                palette: s.palette.clone(),
                texture: s.texture.clone(),
                motion: s.motion.clone(),
            })?);
            Ok(())
        }
        Some("init") => {
            let dir = args.get(1).cloned().unwrap_or_else(|| ".".into());
            let dir = PathBuf::from(dir);
            std::fs::create_dir_all(&dir)?;
            let film_toml = dir.join("film.toml");
            if film_toml.exists() {
                println!("{} already exists — leaving it alone", film_toml.display());
            } else {
                std::fs::write(
                    &film_toml,
                    r#"[film]
style = "volt"          # tastemcp film styles
fps = 30
width = 1920
height = 1080
out = "film.mp4"

[[shot]]
kind = "title"
text = "Your title"
subtitle = "a small line beneath"
secs = 3.5

[[shot]]
kind = "kinetic"
text = "One point per shot Words carry the beat"
secs = 3.2

[[shot]]
kind = "outro"
text = "fin"
subtitle = "made with tastemcp film"
secs = 3.0
"#,
                )?;
                println!("wrote {}", film_toml.display());
            }
            println!("next: tastemcp film render {}", film_toml.display());
            Ok(())
        }
        Some("render") => {
            let mut path = "film.toml".to_string();
            let mut out: Option<String> = None;
            let mut keep = false;
            let mut gif_only = false;
            let mut json_out = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" => {
                        out = args.get(i + 1).cloned();
                        i += 2;
                    }
                    "--keep" | "--keep-frames" => {
                        keep = true;
                        i += 1;
                    }
                    "--gif" | "--gif-only" => {
                        gif_only = true;
                        i += 1;
                    }
                    "--json" => {
                        json_out = true;
                        i += 1;
                    }
                    other => {
                        path = other.to_string();
                        i += 1;
                    }
                }
            }
            let film = Film::load(&path).map_err(anyhow::Error::msg)?;
            let out = out.unwrap_or_else(|| film.out.clone());
            if !json_out {
                println!(
                    "style: {} · {} shot(s) · {}x{} @ {}fps",
                    film.style.name,
                    film.shots.len(),
                    film.width,
                    film.height,
                    film.fps
                );
            }
            let res = render(&film, &out, keep, gif_only).map_err(anyhow::Error::msg)?;
            if json_out {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "ok": true,
                        "output": res.outputs.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
                        "encoder": res.encoder,
                        "frames": res.frames,
                        "seconds": res.seconds,
                        "fallback_gif": res.fallback,
                        "hints": res.hints,
                    }))?
                );
            } else {
                for p in &res.outputs {
                    println!("✓ {}", p.display());
                }
                if res.fallback {
                    println!("note: no usable H.264 encoder — pure-Rust GIF written instead");
                }
                for h in &res.hints {
                    println!("  → {h}");
                }
            }
            Ok(())
        }
        _ => {
            println!(
                "tastemcp film — code-made films\n\n  film init [dir]              scaffold film.toml\n  film styles                  list builtin styles\n  film style <name>            print a style's TOML (compose with base=)\n  film render [film.toml]      render (--out x.mp4 --keep --gif)\n\nStyles are data: palette × texture × motion grammar. Projects are one file."
            );
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bezier_endpoints_and_shape() {
        assert!((cubic_bezier(0.23, 1.0, 0.32, 1.0, 0.0) - 0.0).abs() < 1e-6);
        assert!((cubic_bezier(0.23, 1.0, 0.32, 1.0, 1.0) - 1.0).abs() < 1e-6);
        // strong ease-out front-loads the movement: mid-progress > linear
        assert!(cubic_bezier(0.23, 1.0, 0.32, 1.0, 0.5) > 0.5);
    }

    #[test]
    fn eight_builtin_styles_parse() {
        assert_eq!(BUILTIN_STYLES.len(), 8);
        for (name, text) in BUILTIN_STYLES {
            Style::from_toml(text, name).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }

    #[test]
    fn style_composition_overrides_one_field() {
        let mut composed = Style::load("volt").unwrap();
        let patch: StylePatch = toml::from_str(
            "base = \"volt\"\n[motion]\nenter = \"pop\"\n[palette]\naccent = \"#ff0000\"",
        )
        .unwrap();
        composed = patch.onto(composed);
        assert_eq!(composed.motion.enter.as_deref(), Some("pop"));
        assert_eq!(composed.palette.accent.as_deref(), Some("#ff0000"));
        // untouched fields survive
        assert_eq!(composed.motion.exit_ratio, Some(0.65));
    }

    #[test]
    fn timeline_lookup() {
        let toml_text = "[film]\nstyle = \"graphite\"\n[[shot]]\nkind = \"title\"\ntext = \"a\"\nsecs = 2\n[[shot]]\nkind = \"outro\"\ntext = \"b\"\nsecs = 3\n";
        let f: FilmFile = toml::from_str(toml_text).unwrap();
        assert_eq!(f.shot.len(), 2);
    }

    #[test]
    fn counter_interpolates_with_ease_domain() {
        assert_eq!(counter_value(0, 100, 0.0), 0);
        assert_eq!(counter_value(0, 100, 1.0), 100);
        assert_eq!(counter_value(20, 30, 0.5), 25);
    }

    #[test]
    fn marks_have_geometry() {
        let (d, closed) = mark_points("diamond", 0.0, 0.0, 10.0);
        assert_eq!(d.len(), 4);
        assert!(closed);
        let (r, closed) = mark_points("ring", 0.0, 0.0, 10.0);
        assert!(r.len() > 32);
        assert!(!closed);
        let (s, _) = mark_points("star", 0.0, 0.0, 10.0);
        assert_eq!(s.len(), 10);
    }

    #[test]
    fn draws_and_counters_render() {
        let fonts = load_fonts().expect("font available in CI/dev");
        let toml_text = "[film]\nstyle = \"volt\"\nwidth = 320\nheight = 180\n[[shot]]\nkind = \"counter\"\ntext = \"rules\"\nfrom = 0\nto = 85\nsecs = 2\n[[shot]]\nkind = \"draw\"\nmark = \"star\"\ntext = \"hi\"\nsecs = 2\n";
        let dir = std::env::temp_dir().join("tastemcp-film-test2");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.toml");
        std::fs::write(&p, toml_text).unwrap();
        let film = Film::load(p.to_str().unwrap()).unwrap();
        let a = render_frame(&film, &fonts, 0.7);   // mid counter
        let b = render_frame(&film, &fonts, 2.7);   // mid draw
        assert!(a.encode_png().unwrap().len() > 800);
        assert!(b.encode_png().unwrap().len() > 800);
    }

    #[test]
    fn ffmpeg_error_interpreter_has_hits() {
        let h = interpret_ffmpeg_error("Unknown encoder 'libx264'\nError while opening encoder");
        assert!(h.iter().any(|x| x.contains("lacks that encoder")), "{h:?}");
        let h = interpret_ffmpeg_error("[mp4 @] Height not divisible by two");
        assert!(h.iter().any(|x| x.contains("even dimensions")), "{h:?}");
        let h = interpret_ffmpeg_error("weird unknown noise");
        assert_eq!(h.len(), 1, "unmatched errors still get the generic hint");
    }

    #[test]
    fn recovery_ladder_is_quality_ordered() {
        assert_eq!(LADDER[0].0, "libx264");
        assert_eq!(LADDER.last().unwrap().0, "mpeg4");
    }

    #[test]
    fn bundled_fallback_font_parses() {
        // the zero-dependency path: no system fonts needed for `film`
        let f = leak_font(include_bytes!("assets/Manrope.ttf").to_vec()).expect("bundled Manrope parses");
        let _ = f.as_scaled(ab_glyph::PxScale::from(32.0));
    }

    #[test]
    fn renders_a_frame() {
        let fonts = load_fonts().expect("font available in CI/dev");
        let toml_text = "[film]\nstyle = \"volt\"\nwidth = 320\nheight = 180\n[[shot]]\nkind = \"title\"\ntext = \"hi\"\nsecs = 2\n";
        let dir = std::env::temp_dir().join("tastemcp-film-test");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.toml");
        std::fs::write(&p, toml_text).unwrap();
        let film = Film::load(p.to_str().unwrap()).unwrap();
        let px = render_frame(&film, &fonts, 0.5);
        assert_eq!(px.width(), 320);
        let png = px.encode_png().unwrap();
        assert!(png.len() > 1000, "png suspiciously small: {}", png.len());
    }
}
