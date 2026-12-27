use crate::{
    MOODS, Pour,
    brand::*,
    library::{self, Board, Item},
    share,
    studio::Studio as Panel,
    view::{action, button, link},
};
use rune::{El, Tx, col, el, row};
use serde::Deserialize;
use std::path::{Path, PathBuf};

mod cards;
mod contrast;
pub(crate) use contrast::Grade;
mod harmony;
mod theme;
mod vision;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Specimen,
    Harmonies,
    Card(cards::Kind),
}

pub struct Studio {
    board: Option<usize>,
    colors: Vec<Specimen>,
    file: Option<PathBuf>,
    mode: Mode,
    cvd: cards::State,
    contrast: cards::State,
    theme: cards::State,
    pub theme_focus: Option<String>,
    harmony: harmony::State,
}

#[derive(Deserialize)]
struct Specimen {
    hex: String,
    l: f64,
    c: f64,
    h: f64,
    mood: String,
    contrast_paper: f64,
    contrast_obsidian: f64,
}

fn linear(rgb: [u8; 3]) -> [f64; 3] {
    rgb.map(|v| {
        let x = f64::from(v) / 255.;
        if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
    })
}

fn luminance(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = linear(rgb);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

#[derive(Clone, Copy)]
pub struct Sample {
    rgb: [u8; 3],
    lab: [f64; 3],
    mass: u64,
}

impl Sample {
    pub fn from_hex(hex: &str) -> Option<Self> {
        let digits = hex.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let [_, r, g, b] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self::new([r, g, b], 1))
    }

    fn new(rgb: [u8; 3], mass: u64) -> Self {
        let [r, g, b] = linear(rgb);
        let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
        let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
        let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
        let lab = [
            0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s,
        ];
        Self { rgb, lab, mass }
    }

    pub fn distance(&self, other: &Self) -> f64 {
        (0..3).map(|i| (self.lab[i] - other.lab[i]).powi(2)).sum()
    }

    pub fn hex(self) -> String {
        let [r, g, b] = self.rgb;
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    pub fn mood(self) -> &'static str {
        let [l, c, h] = self.lch();
        if c >= 0.12 {
            "vivid"
        } else if l < 0.45 {
            "dark"
        } else if l >= 0.75 {
            "light"
        } else if c < 0.08 {
            "muted"
        } else if !(110.0..330.0).contains(&h) {
            "warm"
        } else {
            "cool"
        }
    }

    pub fn lch(self) -> [f64; 3] {
        let [l, a, b] = self.lab;
        let c = a.hypot(b);
        let h = if c < 0.000001 { 0. } else { b.atan2(a).to_degrees().rem_euclid(360.) };
        [l, c, h]
    }

    pub fn lightness(self) -> f64 {
        self.lab[0]
    }

    pub fn contrast(self, reference: [u8; 3]) -> f64 {
        let y = luminance(self.rgb);
        let other = luminance(reference);
        (y.max(other) + 0.05) / (y.min(other) + 0.05)
    }

    fn specimen(self) -> Specimen {
        let [l, c, h] = self.lch();
        Specimen {
            hex: self.hex(),
            l,
            c,
            h,
            mood: self.mood().into(),
            contrast_paper: self.contrast([247, 246, 243]),
            contrast_obsidian: self.contrast([11, 11, 12]),
        }
    }
}

pub fn samples<'a, const COUNT: usize>(items: impl Iterator<Item = &'a Item> + Clone) -> Vec<Sample> {
    let photos = items.clone().any(|it| it.kind == "save" && !it.palette.is_empty());
    let mut samples = Vec::new();
    for item in items.filter(|it| !photos || it.kind != "note") {
        let sum: f64 = item.palette.iter().map(|sw| sw.weight.max(0.)).sum();
        for sw in &item.palette {
            let Some(mut sample) = Sample::from_hex(&sw.hex) else { continue };
            if sw.weight <= 0. && sum > 0. {
                continue;
            }
            let weight = if sum > 0. { sw.weight / sum } else { 1. / item.palette.len() as f64 };
            sample.mass = ((weight * 1_000_000.).round() as u64).max(1);
            samples.push(sample);
        }
    }
    let Some(&first) = samples.first() else { return vec![] };
    let mut centers = vec![first];
    while centers.len() < COUNT {
        let mut farthest = -1.;
        let mut pick = first;
        for sample in &samples {
            let distance = centers.iter().map(|c| sample.distance(c)).fold(f64::INFINITY, f64::min);
            if distance > farthest {
                farthest = distance;
                pick = *sample;
            }
        }
        centers.push(pick);
    }
    for _ in 0..8 {
        let mut sums = [([0u64; 3], 0u64); COUNT];
        for sample in &samples {
            let i = (0..COUNT).min_by(|&a, &b| sample.distance(&centers[a]).total_cmp(&sample.distance(&centers[b]))).unwrap();
            let (channels, mass) = &mut sums[i];
            *mass += sample.mass;
            for (total, value) in channels.iter_mut().zip(sample.rgb) {
                *total += u64::from(value) * sample.mass;
            }
        }
        for (center, (channels, mass)) in centers.iter_mut().zip(sums) {
            center.mass = mass;
            if mass > 0 {
                *center = Sample::new(channels.map(|v| ((v + mass / 2) / mass) as u8), mass);
            }
        }
    }
    centers.sort_by_key(|c| std::cmp::Reverse(c.mass));
    centers
}

pub fn library_colors<'a>(items: impl Iterator<Item = &'a Item> + Clone) -> Vec<Sample> {
    visible::<6>(items)
}

pub fn visible<'a, const COUNT: usize>(items: impl Iterator<Item = &'a Item> + Clone) -> Vec<Sample> {
    let mut colors = samples::<COUNT>(items);
    colors.retain(|c| c.mass > 0);
    colors.sort_by(|a, b| a.lab[0].total_cmp(&b.lab[0]).then(a.rgb.cmp(&b.rgb)));
    colors
}

fn local(board: &Board) -> Vec<Specimen> {
    let mut colors: Vec<_> = samples::<5>(board.items.iter()).into_iter().map(Sample::specimen).collect();
    colors.sort_by(|a, b| a.l.total_cmp(&b.l).then(a.hex.cmp(&b.hex)));
    colors
}

fn palette(socket: &Path, args: &[&str]) -> Result<serde_json::Value, String> {
    match library::call(socket, args) {
        Err(error) if error == "Unsupported socket command" => {
            share::cli(&library::root(socket), args).ok_or_else(|| "Update Pour and restart the daemon to export palettes.".into())
        }
        reply => reply,
    }
}

fn export(socket: &Path, slug: &str, now: i64) -> Result<PathBuf, String> {
    let dir = library::root(socket).join("exports");
    let mut path = dir.join("palette-now.png");
    if path.exists() {
        path = dir.join(format!("palette-{now}.png"));
    }
    let file = path.to_str().ok_or("Invalid export path")?;
    let reply = palette(socket, &["palette", slug, "--out", file])?;
    if !share::verified_png(&path, &reply) {
        return Err("Couldn’t verify the exported PNG.".into());
    }
    Ok(path)
}

impl Pour {
    pub fn open_palette(&mut self, trigger: &str) {
        self.start_palette(trigger, Mode::Specimen);
    }

    pub fn open_ui_theme(&mut self, trigger: &str) {
        self.start_palette(trigger, Mode::Card(cards::Kind::Theme));
    }

    pub fn open_harmonies(&mut self, trigger: &str) {
        self.start_palette(trigger, Mode::Harmonies);
    }

    fn start_palette(&mut self, trigger: &str, mode: Mode) {
        if self.busy {
            return;
        }
        let board = self.active_board();
        self.start_studio(
            trigger,
            Panel::Palette(Box::new(Studio {
                board,
                colors: vec![],
                file: None,
                mode,
                cvd: Default::default(),
                contrast: Default::default(),
                theme: Default::default(),
                theme_focus: None,
                harmony: Default::default(),
            })),
        );
        let Some(board) = board else { return };
        if self.demo {
            self.palette_ready(local(&self.boards[board]));
        } else {
            let slug = self.boards[board].slug.clone();
            self.studio_request(
                move |socket| {
                    Ok(palette(socket, &["palette", &slug]).ok().and_then(|mut v| serde_json::from_value::<Vec<Specimen>>(v["swatches"].take()).ok()))
                },
                move |s, result| {
                    s.palette_ready(result.filter(|rows| (5..=8).contains(&rows.len())).unwrap_or_else(|| local(&s.boards[board])));
                },
            );
        }
    }

    fn palette_ready(&mut self, colors: Vec<Specimen>) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        p.harmony = harmony::State::new(&colors);
        p.colors = colors;
        match p.mode {
            Mode::Harmonies => self.match_harmony(),
            Mode::Card(kind) => self.load_card(kind),
            Mode::Specimen => {}
        }
    }

    fn palette_mode(&mut self, mode: Mode) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        if p.mode == mode || self.busy {
            return;
        }
        p.mode = mode;
        p.theme_focus = None;
        self.message.clear();
        self.copied = None;
        match mode {
            Mode::Harmonies => self.match_harmony(),
            Mode::Card(kind) => self.load_card(kind),
            Mode::Specimen => {}
        }
    }

    fn export_palette(&mut self, tx: &mut Tx) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        if self.demo {
            self.message = "Connect to a library to export a palette PNG.".into();
            return;
        }
        let now = tx.unix_ms();
        let Some(board) = p.board else { return };
        let slug = self.boards[board].slug.clone();
        p.file = None;
        self.studio_request_tx(
            move |socket| export(socket, &slug, now),
            |s, tx, file| {
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    p.file = Some(file);
                    tx.scroll_into_view("btn-copy-palette-path");
                    tx.focus("btn-copy-palette-path", true);
                }
            },
        );
    }
}

fn swatch(s: &Pour, sample: &Specimen, k: Theme, n: usize, width: f32, height: f32, now: i64) -> El {
    let hex = sample.hex.to_lowercase();
    let key = format!("palette-swatch-{n}");
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == &key && *until > now);
    let mood = MOODS.iter().find(|(id, _)| sample.mood == *id).map_or(sample.mood.as_str(), |(_, title)| *title);
    let code = if copied { "Copied" } else { hex.trim_start_matches('#') };
    let value = hex.clone();
    let pad = if width < 140. { 6. } else { 16. };
    let sample_label =
        row().w_full().h(56.).px(pad).justify_between().center_y().child(label(code, "code", k.ink)).child(label(mood, "caption", k.soft));
    let mut column = col().w(width).child(
        action(key.clone(), format!("Copy {hex} {mood}"), move |s, tx| s.copy(&key, value.clone(), tx))
            .w(width)
            .focus_ring(2., -2., k.focus)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .child(col().w(width).child(el().w(width).h(height).fill(rgb(&hex)).border(1., k.edge)).child(sample_label)),
    );
    for (name, value) in [
        ("L", format!("{:.3}", sample.l)),
        ("C", format!("{:.3}", sample.c)),
        ("H", format!("{:.1}°", sample.h)),
        ("Paper", format!("{:.2}:1", sample.contrast_paper)),
        ("Obsidian", format!("{:.2}:1", sample.contrast_obsidian)),
    ] {
        if name == "Paper" {
            column = column.child(el().w_full().h(1.).my(12.).fill(k.line));
        }
        column = column.child(
            row().w_full().h(24.).px(pad).center_y().justify_between().child(label(name, "caption", k.soft)).child(label(value, "body", k.ink)),
        );
    }
    let key = format!("palette-inspect-{n}");
    let title = format!("Inspect color {hex}");
    column.child(
        link(k, key.clone(), "Inspect color", false, move |s, _| s.open_color(&key, &hex))
            .press_on_return()
            .label(title)
            .mx(pad)
            .mt(8.)
            .disabled(s.busy),
    )
}

pub fn modes(p: &Studio, k: Theme, busy: bool, width: f32) -> El {
    let mut tabs = row()
        .gap(if width < 840. { 12. } else { 24. })
        .child(link(k, "palette-audit", "Audit", false, |s, _| s.open_audit("palette-audit")).disabled(busy || p.board.is_none()));
    for (mode, key, name) in [
        (Mode::Specimen, "specimen", "Specimen"),
        (Mode::Harmonies, "harmonies", "Harmonies"),
        (Mode::Card(cards::Kind::Theme), "theme", "UI theme"),
        (Mode::Card(cards::Kind::Cvd), "cvd", "Color vision"),
        (Mode::Card(cards::Kind::Contrast), "contrast", "Contrast matrix"),
    ] {
        tabs = tabs.child(link(k, format!("palette-mode-{key}"), name, p.mode == mode, move |s, _| s.palette_mode(mode)).aria_disabled(busy));
    }
    tabs
}

pub fn view(s: &Pour, p: &Studio, k: Theme, width: f32, height: f32, now: i64) -> El {
    match p.mode {
        Mode::Harmonies => return harmony::view(s, p, k, width, height, now),
        Mode::Card(kind) => return kind.view(s, p, k, width, height, now),
        Mode::Specimen => {}
    }
    let mut body = crate::studio::page(width, height).key("palette-specimen").pb(32.);
    let Some(board) = p.board.map(|i| &s.boards[i]) else {
        return body.child(label("No boards yet.", "body", k.soft));
    };
    let mut head = row()
        .w_full()
        .h(64.)
        .gap(24.)
        .center_y()
        .child(label(&board.title, "heading", k.ink).min_w(0.).truncate())
        .child(label("OkLab  ·  WCAG 2.1", "body", k.soft))
        .child(el().grow(1.));
    if !p.colors.is_empty() {
        head = head.child(
            button(k, "btn-export-palette", if s.busy { "Exporting…" } else { "Export palette PNG" }, true, Pour::export_palette).disabled(s.busy),
        );
    }
    body = body.child(head);
    if p.colors.is_empty() {
        return body.child(label(if s.busy { "Loading palette…" } else { "No colors in this board yet." }, "body", k.soft));
    }
    if let Some(path) = &p.file {
        body = body.child(share::copy_button(s, k, now, "btn-copy-palette-path", "palette path", path.display().to_string(), true).mb(12.));
    }
    let cell = (width / p.colors.len() as f32).max(128.);
    let block = (height - 396.).clamp(132., 420.);
    let mut strip = row().key("palette-colors").w_full().scroll_x().scroll_x_wheel(true).py(6.);
    for (n, color) in p.colors.iter().enumerate() {
        strip = strip.child(swatch(s, color, k, n, cell, block, now));
    }
    body.child(strip)
}
