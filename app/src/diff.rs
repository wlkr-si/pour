use crate::{
    Pour,
    brand::*,
    library::{self, Board, Item},
    palette::{Sample, visible},
    share,
    studio::Studio,
    view::{action, button, image, link},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use std::{
    collections::{BTreeSet, HashMap},
    path::PathBuf,
};

#[derive(Deserialize)]
struct Changes {
    added: Vec<String>,
    removed: Vec<String>,
    shared: Vec<String>,
}

#[derive(Deserialize)]
struct Color {
    hex: String,
    nearest: Option<String>,
    delta_e: Option<f64>,
}

#[derive(Deserialize)]
struct Report {
    saves: Changes,
    palette: Vec<Color>,
    reverse_palette: Vec<Color>,
    #[serde(skip)]
    similarity: Option<Similarity>,
}

#[derive(Deserialize)]
struct Similarity {
    similarity: f64,
    delta_l: f64,
    delta_c: f64,
}

impl Similarity {
    fn demo(left: &Board, right: &Board) -> Option<Self> {
        let a = visible::<5>(left.items.iter());
        let b = visible::<5>(right.items.iter());
        if a.is_empty() || b.is_empty() {
            return None;
        }
        let distance = |from: &[Sample], to: &[Sample]| {
            from.iter().map(|c| to.iter().map(|d| c.distance(d)).fold(f64::INFINITY, f64::min).sqrt()).sum::<f64>() / from.len() as f64
        };
        let mean = |colors: &[Sample], index: usize| colors.iter().map(|c| c.lch()[index]).sum::<f64>() / colors.len() as f64;
        let d = (distance(&a, &b) + distance(&b, &a)) / 2.;
        Some(Self { similarity: (1. - d / 0.5).clamp(0., 1.), delta_l: mean(&b, 0) - mean(&a, 0), delta_c: mean(&b, 1) - mean(&a, 1) })
    }

    fn summary(&self) -> String {
        let delta = |v: f64| match (v * 100.).round() as i32 {
            0 => "0%".into(),
            n => format!("{n:+}%"),
        };
        format!("Palette similarity {:.0}%  ·  Lightness {}  ·  Chroma {}", self.similarity * 100., delta(self.delta_l), delta(self.delta_c))
    }
}

fn identity(item: &Item) -> &str {
    if item.hash.is_empty() { &item.id } else { &item.hash }
}

fn demo_palette(board: &Board) -> Vec<Color> {
    let mut seen = BTreeSet::new();
    (0..5)
        .flat_map(|i| board.items.iter().filter_map(move |it| it.palette.get(i)))
        .filter(|sw| seen.insert(&sw.hex))
        .take(8)
        .map(|sw| Color { hex: sw.hex.clone(), nearest: None, delta_e: None })
        .collect()
}

fn sample(left: &Board, right: &Board) -> Report {
    let saves = |b: &Board| b.items.iter().filter(|it| it.kind == "save").map(|it| identity(it).to_owned()).collect::<BTreeSet<_>>();
    let (a, b) = (saves(left), saves(right));
    Report {
        saves: Changes {
            shared: a.intersection(&b).cloned().collect(),
            removed: a.difference(&b).cloned().collect(),
            added: b.difference(&a).cloned().collect(),
        },
        palette: demo_palette(left),
        reverse_palette: demo_palette(right),
        similarity: Similarity::demo(left, right),
    }
}

struct Source {
    remote: bool,
    index: usize,
    reference: String,
}

impl Source {
    fn board<'a>(&self, s: &'a Pour) -> &'a Board {
        if self.remote { &s.network[self.index] } else { &s.boards[self.index] }
    }
}

pub struct Comparison {
    choices: Vec<Source>,
    sides: [usize; 2],
    choosing: Option<usize>,
    report: Option<Report>,
    file: Option<PathBuf>,
    palette_file: Option<String>,
    dark: Option<bool>,
}

const SELECTORS: [&str; 2] = ["diff-choose-a", "diff-choose-b"];

impl Comparison {
    pub fn cancel_choice(&mut self) -> Option<String> {
        self.choosing.take().map(|side| SELECTORS[side].into())
    }
}

impl Pour {
    pub fn open_diff(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let mut choices: Vec<_> =
            self.boards.iter().enumerate().map(|(index, b)| Source { remote: false, index, reference: b.slug.clone() }).collect();
        choices.extend(self.network.iter().enumerate().filter(|(_, b)| b.following).map(|(index, b)| Source {
            remote: true,
            index,
            reference: format!("@{}/{}", b.owner, b.slug),
        }));
        let active = self
            .selection
            .and_then(|p| choices.iter().position(|c| c.remote == p.remote && c.index == p.b))
            .or_else(|| self.share.as_ref().and_then(|drawer| drawer.board))
            .or(self.board)
            .unwrap_or(0);
        let other = if self.demo && active == 0 && choices.len() > self.boards.len() { self.boards.len() } else { usize::from(active == 0) };
        self.start_studio(
            trigger,
            Studio::Diff(Comparison { choices, sides: [active, other], choosing: None, report: None, file: None, palette_file: None, dark: None }),
        );
        self.compare_boards();
    }

    fn export_diff(&mut self, tx: &mut Tx) {
        let Some(Studio::Diff(diff)) = &self.studio else { return };
        if self.busy || diff.report.is_none() || diff.choosing.is_some() {
            return;
        }
        if self.demo && !self.scene {
            self.message = "Connect to a library to export a diff PNG.".into();
            return;
        }
        let sides = diff.sides.map(|i| &diff.choices[i]);
        let sample = self.scene.then(|| {
            sides.map(|side| {
                let mut board = side.board(self).clone();
                board.flows.clear();
                board
            })
        });
        let [left, right] = sides.map(|side| side.reference.clone());
        let now = tx.unix_ms();
        self.copied = None;
        if let Some(Studio::Diff(diff)) = &mut self.studio {
            diff.file = None;
        }
        self.studio_request_tx(
            move |socket| {
                let root = library::root(socket);
                let dir = root.join("exports");
                let mut path = dir.join("diff-now.png");
                if path.exists() {
                    path = dir.join(format!("diff-{now}.png"));
                }
                let file = path.to_str().ok_or("Invalid export path")?;
                let args = ["diff", &left, &right, "--out", file];
                let reply = if let Some(mut boards) = sample {
                    boards[0].slug = "side-a".into();
                    boards[1].slug = "side-b".into();
                    share::sample_command(&boards, &["diff", "side-a", "side-b", "--out", file])
                } else {
                    match library::call(socket, &args) {
                        Ok(reply) if reply["file"].is_string() => Some(reply),
                        Err(e) if e != "Unsupported socket command" && !e.starts_with("Unknown option") => return Err(e),
                        _ => share::cli(&root, &args),
                    }
                };
                let reply = reply.filter(|r| r["file"].is_string()).ok_or("Update Pour and restart the daemon to export a diff PNG.")?;
                if !share::verified_png(&path, &reply) {
                    return Err("Couldn’t verify the exported PNG.".into());
                }
                Ok(path)
            },
            |s, tx, path| {
                if let Some(Studio::Diff(diff)) = &mut s.studio {
                    diff.file = Some(path);
                    tx.scroll_into_view("btn-copy-diff-path");
                    tx.focus("btn-copy-diff-path", true);
                }
            },
        );
    }

    fn export_palette_diff(&mut self, dark: bool, tx: &mut Tx) {
        let Some(Studio::Diff(diff)) = &mut self.studio else { return };
        if self.busy || diff.report.is_none() || diff.choosing.is_some() {
            return;
        }
        if self.demo {
            self.message = "Connect to a library to export a palette diff PNG.".into();
            return;
        }
        let [a, b] = diff.sides.map(|i| diff.choices[i].reference.clone());
        let theme = if dark { "dark" } else { "light" };
        let now = tx.unix_ms();
        diff.palette_file = None;
        self.copied = None;
        self.studio_request_tx(
            move |socket| {
                let path = share::export_path(socket, &format!("palette-diff-{theme}-{now}.png"))?;
                let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
                let reply = library::call(socket, &["palette-diff", &a, &b, "--out", file, "--theme", theme])
                    .map_err(|e| library::feature_error(e, "export a palette diff PNG"))?;
                if reply["board_a"] != a
                    || reply["board_b"] != b
                    || !share::verified_png(&path, &reply)
                    || share::png_size(&path) != Some((1600, 900))
                {
                    return Err("Couldn’t verify the palette diff PNG. Check the exports folder.".into());
                }
                Ok(file.to_owned())
            },
            |s, tx, file| {
                if let Some(Studio::Diff(d)) = &mut s.studio {
                    d.palette_file = Some(file);
                    tx.scroll_into_view("palette-diff-result");
                    tx.focus("btn-copy-palette-diff-path", true);
                }
            },
        );
    }

    fn compare_boards(&mut self) {
        let Some(Studio::Diff(diff)) = &self.studio else { return };
        if diff.choices.len() < 2 {
            return;
        }
        let [a, b] = diff.sides.map(|i| &diff.choices[i]);
        if self.demo {
            let report = sample(a.board(self), b.board(self));
            if let Some(Studio::Diff(d)) = &mut self.studio {
                d.report = Some(report);
            }
            return;
        }
        let (a, b) = (a.reference.clone(), b.reference.clone());
        self.studio_request(
            move |socket| {
                let args = ["diff", &a, &b];
                let mut reply = match library::call(socket, &args) {
                    Err(error) if error == "Unsupported socket command" => {
                        share::cli(&library::root(socket), &args).ok_or("Update Pour to compare boards")?
                    }
                    other => other?,
                };
                let mut report: Report = serde_json::from_value(reply["diff"].take()).map_err(|_| "Couldn’t read board differences")?;
                report.similarity = library::request(socket, &["palette-diff", &a, &b]).and_then(|value| serde_json::from_value(value).ok());
                Ok(report)
            },
            |s, report| {
                if let Some(Studio::Diff(diff)) = &mut s.studio {
                    diff.report = Some(report);
                }
            },
        );
    }
}

fn selector(s: &Pour, diff: &Comparison, k: Theme, side: usize, width: f32) -> El {
    let source = &diff.choices[diff.sides[side]];
    let board = source.board(s);
    let letter = ["A", "B"][side];
    let title = format!("Board {letter}  ·  {}", source.reference);
    let change = if diff.choosing == Some(side) { "Cancel" } else { "Change" };
    action(SELECTORS[side], format!("{title} {} {change}", board.title), move |s, tx| {
        if let Some(Studio::Diff(d)) = &mut s.studio {
            d.choosing = (d.choosing != Some(side)).then_some(side);
            tx.scroll_to_instant("diff-options", 0., 0.);
        }
    })
    .w(width)
    .h(64.)
    .aria_disabled(s.busy)
    .justify_between()
    .gap(16.)
    .border_sides([0., 0., 1., 0.], k.soft)
    .hover_group()
    .child(col().min_w(0.).grow(1.).gap(4.).child(label(title, "caption", k.soft).truncate()).child(label(&board.title, "heading", k.ink).truncate()))
    .child(label(change, "label", k.soft).group_color(k.ink))
}

fn options(s: &Pour, diff: &Comparison, side: usize, k: Theme, w: f32, h: f32) -> El {
    let mut list = col().key("diff-options").label("Choose board").w(w).max_h(h).scroll(ScrollSpec::default()).gap(4.);
    for (index, source) in diff.choices.iter().enumerate() {
        let b = source.board(s);
        let name = format!("{} · {}", b.title, source.reference);
        let selected = diff.sides[side] == index;
        let mut option = action(format!("diff-board-{}", source.reference), name, move |s, tx| {
            let Some(Studio::Diff(d)) = &mut s.studio else { return };
            if d.sides[1 - side] == index {
                d.sides.swap(0, 1);
            } else {
                d.sides[side] = index;
            }
            d.choosing = None;
            tx.focus(SELECTORS[side], tx.by_keys());
            d.report = None;
            d.file = None;
            d.palette_file = None;
            s.message.clear();
            s.compare_boards();
        })
        .w_full()
        .h(48.)
        .focus_ring(2., -2., k.focus)
        .gap(16.)
        .px(12.)
        .radius(6.)
        .hover_fill(k.tint)
        .press_fill(k.pressed)
        .a11y_selected(selected)
        .justify_start();
        if let Some(i) = b.cover_indices().next() {
            option = option.child(image(&b.items[i], 36., 36., k));
        }
        if selected {
            option = option.fill(k.pressed);
        }
        list = list.child(
            option
                .child(label(&b.title, "label", k.ink).min_w(0.).truncate())
                .child(label(&source.reference, "body", k.soft).max_w(w * 0.45).truncate()),
        );
    }
    list
}

fn palette(colors: &[Color], k: Theme, w: f32, side: &str) -> El {
    let mut strip = row().key(format!("diff-palette-{side}")).label("OkLab palette").w(w).h(40.).center_y();
    if colors.is_empty() {
        return strip.child(label("No palette", "body", k.soft));
    }
    for color in colors {
        let mut name = color.hex.clone();
        if let (Some(nearest), Some(delta)) = (&color.nearest, color.delta_e) {
            name.push_str(&format!(" · nearest {nearest} · ΔE {delta:.3}"));
        }
        strip = strip.child(el().label(name).grow(1.).h(40.).fill(rgb(&color.hex)).border(1., k.edge));
    }
    strip
}

fn strip(board: &Board, ids: &[String], title: &str, key: &str, k: Theme, w: f32, h: f32) -> El {
    let mut line = row().key(format!("diff-{key}")).w(w).h(h).scroll_x().scroll_x_wheel(true).gap(12.);
    let items: HashMap<_, _> = board.items.iter().filter(|it| it.kind == "save").map(|it| (identity(it), it)).collect();
    for id in ids {
        if let Some(it) = items.get(id.as_str()) {
            line = line.child(image(it, (h / it.aspect()).clamp(h * 0.55, h * 1.6), h, k).role("img").label(&it.title));
        } else {
            line = line.child(el().size(h, h).fill(k.tint).center().child(label("Unavailable", "caption", k.soft)));
        }
    }
    let heading = row().gap(12.).center_y().child(label(title, "heading", k.ink)).child(label(ids.len().to_string(), "body", k.soft));
    col().w(w).gap(12.).child(heading).child(line)
}

pub fn export_button(s: &Pour, diff: &Comparison, k: Theme) -> Option<El> {
    let title = if s.busy && diff.report.is_some() { "Exporting…" } else { "Export diff PNG" };
    (diff.choices.len() >= 2)
        .then(|| button(k, "btn-export-diff", title, true, Pour::export_diff).disabled(s.busy || diff.report.is_none() || diff.choosing.is_some()))
}

fn palette_actions(s: &Pour, diff: &Comparison, k: Theme) -> El {
    let dark = diff.dark.unwrap_or(k.dark);
    let themes = share::theme_picker(k, "palette-diff", "Palette diff theme", dark, s.busy, |s, value| {
        if let Some(Studio::Diff(d)) = &mut s.studio {
            d.dark = Some(value);
            d.palette_file = None;
            s.message.clear();
        }
    });
    row().center_y().gap(12.).child(themes).child(
        button(k, "btn-export-palette-diff", "Export palette diff PNG", false, move |s, tx| s.export_palette_diff(dark, tx))
            .border(1., k.strong)
            .disabled(s.busy),
    )
}

pub fn view(s: &Pour, diff: &Comparison, k: Theme, w: f32, h: f32, now: i64) -> El {
    let mut body = crate::studio::page(w, h).pt(6.).gap(if h < 600. { 16. } else { 24. }).pb(24.);
    if diff.choices.len() < 2 {
        return body.child(label("Choose two local or followed boards to compare.", "body", k.soft));
    }
    if let Some(path) = &diff.file {
        body = body.child(share::copy_button(s, k, now, "btn-copy-diff-path", "diff PNG path", path.display().to_string(), true));
    }
    let width = (w - 48.) / 2.;
    body = body.child(row().w_full().gap(48.).child(selector(s, diff, k, 0, width)).child(selector(s, diff, k, 1, width)));
    if let Some(side) = diff.choosing {
        return body.child(options(s, diff, side, k, w, h - 120.));
    }
    let Some(report) = &diff.report else {
        return if s.busy {
            body.child(label("Comparing boards…", "body", k.soft).role("status"))
        } else {
            body.child(link(k, "diff-retry", "Try again", true, |s, _| s.compare_boards()))
        };
    };
    let [a, b] = diff.sides.map(|i| diff.choices[i].board(s));
    let height = ((h - 348. - if diff.file.is_some() { 60. } else { 0. } - if diff.palette_file.is_some() { 48. } else { 0. }) / 2.).clamp(72., 182.);
    let summary = report.similarity.as_ref().map_or_else(|| "OkLab palettes".to_owned(), Similarity::summary);
    let title = label(summary, "label", k.ink).key("diff-palette-similarity");
    let header = if w < 820. { col().gap(8.) } else { row().center_y().justify_between() };
    let mut colors = col()
        .w(w)
        .gap(12.)
        .child(header.w_full().child(title).child(palette_actions(s, diff, k)))
        .child(row().gap(48.).child(palette(&report.palette, k, width, "a")).child(palette(&report.reverse_palette, k, width, "b")));
    if let Some(file) = &diff.palette_file {
        colors = colors.child(
            row()
                .key("palette-diff-result")
                .w_full()
                .gap(16.)
                .center_y()
                .pr(6.)
                .child(label("Saved  ·  1600 × 900", "label", k.ink).role("status"))
                .child(label(file, "code", k.soft).grow(1.).min_w(0.).wrap())
                .child(share::copy_path(s, k, now, "btn-copy-palette-diff-path", "palette diff", file)),
        );
    }
    body.child(colors)
        .child(row().w_full().gap(48.).child(strip(a, &report.saves.removed, "Only in A", "only-a", k, width, height)).child(strip(
            b,
            &report.saves.added,
            "Only in B",
            "only-b",
            k,
            width,
            height,
        )))
        .child(strip(a, &report.saves.shared, "Shared", "shared", k, w, height))
}
