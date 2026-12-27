use crate::{
    MOODS, Pour,
    brand::*,
    library::{self, Exif, Swatch},
    palette::Sample,
    search, share,
    studio::Studio,
    view::{action, button, link},
};
use rune::{El, Tx, col, el, row};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

mod facets;

#[derive(Deserialize)]
struct Counts {
    boards: usize,
    saves: usize,
    notes: usize,
    styleguides: usize,
    flows: usize,
    snapshots: Option<usize>,
}

#[derive(Deserialize)]
struct Orientations {
    portrait: usize,
    landscape: usize,
    square: usize,
}

#[derive(Deserialize)]
struct Storage {
    blobs: u64,
    thumbs: u64,
    mirrored: u64,
}

#[derive(Deserialize)]
pub struct Entry {
    #[serde(alias = "tag", alias = "camera", alias = "domain", alias = "mood", alias = "value")]
    pub name: String,
    count: usize,
}

#[derive(Deserialize)]
struct Stats {
    counts: Counts,
    bytes: Option<Storage>,
    palette: Vec<Swatch>,
    moods: Vec<Entry>,
    orientations: Orientations,
    top_tags: Vec<Entry>,
    top_cameras: Vec<Entry>,
    top_domains: Vec<Entry>,
}

pub struct Taste {
    stats: Option<Stats>,
    facets: Option<facets::Facets>,
    show_facets: bool,
    scope: Option<usize>,
    dark: Option<bool>,
    result: Option<Result<String, String>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Export {
    Card,
    Palette,
    Cvd,
}

impl Export {
    fn save(self, socket: &Path, dark: bool, now: i64) -> Result<String, String> {
        let theme = if dark { "dark" } else { "light" };
        let (name, mut args, action) = match self {
            Self::Card => ("taste-now.png".into(), vec!["stats"], "export taste cards"),
            Self::Palette => (format!("library-palette-{theme}-{now}.png"), vec!["palette", "--all"], "export the library palette"),
            Self::Cvd => (format!("library-cvd-{theme}-{now}.png"), vec!["palette", "--all", "--cvd"], "export library CVD cards"),
        };
        let mut path = share::export_path(socket, &name)?;
        if self == Self::Card && path.exists() {
            path.set_file_name(format!("taste-{now}.png"));
        }
        let file = path.to_str().ok_or("Invalid export path")?;
        args.extend(["--out", file, "--theme", theme]);
        let reply = library::call(socket, &args).map_err(|e| library::feature_error(e, action))?;
        if (self != Self::Card && reply["board"] != "all") || !share::verified_png(&path, &reply) {
            return Err("Couldn’t verify the exported PNG. Check the exports folder.".into());
        }
        Ok(file.to_owned())
    }
}

pub fn ranked(names: impl Iterator<Item = String>, limit: usize) -> Vec<Entry> {
    let mut counts = BTreeMap::new();
    for name in names.filter(|n| !n.is_empty()) {
        *counts.entry(name).or_default() += 1;
    }
    let mut entries: Vec<_> = counts.into_iter().map(|(name, count)| Entry { name, count }).collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.count));
    entries.truncate(limit);
    entries
}

pub fn tags<'a>(values: impl Iterator<Item = &'a Vec<String>>, limit: usize) -> Vec<Entry> {
    ranked(values.flat_map(|v| v.iter().map(|t| t.trim()).collect::<std::collections::BTreeSet<_>>()).map(str::to_owned), limit)
}

pub fn domain(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let host = rest.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    let host = if host.starts_with('[') { host.split_once(']')?.0.trim_start_matches('[') } else { host.split(':').next()? };
    Some(host.trim_end_matches('.').to_ascii_lowercase())
}

fn folders(dir: &Path) -> Option<Vec<PathBuf>> {
    if !dir.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        if entry.file_type().ok()?.is_dir() {
            paths.push(entry.path());
        }
    }
    Some(paths)
}

fn bytes(dir: &Path) -> Option<u64> {
    if !dir.try_exists().ok()? {
        return Some(0);
    }
    if !dir.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let mut size = 0;
    for entry in fs::read_dir(dir).ok()? {
        let entry = entry.ok()?;
        if entry.file_type().ok()?.is_file() {
            size += entry.metadata().ok()?.len();
        }
    }
    Some(size)
}

fn disk_usage(root: &Path) -> Option<(Storage, usize)> {
    let blobs = folders(&root.join("blobs"))?.iter().map(|dir| bytes(dir)).sum::<Option<u64>>()?;
    let thumbs = bytes(&root.join("thumbs"))?;
    let mirrored = folders(&root.join("following"))?.iter().map(|dir| bytes(&dir.join("blobs"))).sum::<Option<u64>>()?;
    let snapshots = folders(&root.join("boards"))?.iter().map(|dir| crate::health::files(&dir.join("snapshots"), "json")).sum::<Option<usize>>()?;
    Some((Storage { blobs, thumbs, mirrored }, snapshots))
}

fn local(s: &Pour) -> Stats {
    let boards = s.boards.iter().filter(|b| !b.smart());
    let items = boards.clone().flat_map(|b| &b.items);
    let saves = items.clone().filter(|it| it.kind == "save");
    let oriented = |kind| saves.clone().filter(|it| search::oriented(it, kind)).count();
    let palette = crate::palette::library_colors(items.clone()).into_iter().map(|c| Swatch::from_hex(c.hex())).collect();
    Stats {
        counts: Counts {
            boards: boards.clone().count(),
            saves: saves.clone().count(),
            notes: items.clone().filter(|it| it.kind == "note").count(),
            styleguides: items.clone().filter(|it| it.kind == "styleguide").count(),
            flows: boards.clone().map(|b| b.flows.len()).sum(),
            snapshots: s.demo.then(|| boards.map(|b| s.sample_snapshots.count(b)).sum()),
        },
        bytes: None,
        palette,
        moods: ranked(saves.clone().filter_map(|it| Some(Sample::from_hex(&it.palette.first()?.hex)?.mood().into())), 6),
        orientations: Orientations { portrait: oriented("portrait"), landscape: oriented("landscape"), square: oriented("square") },
        top_tags: tags(items.clone().map(|it| &it.tags), 8),
        top_cameras: ranked(saves.filter_map(|it| it.exif.as_ref().map(Exif::camera)), 5),
        top_domains: ranked(items.filter_map(|it| domain(&it.source_url)), 5),
    }
}

impl Pour {
    pub fn open_taste(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let stats = self.demo.then(|| local(self));
        let facets = self.demo.then(|| facets::local(&self.boards, None));
        self.start_studio(trigger, Studio::Taste(Box::new(Taste { stats, facets, show_facets: false, scope: None, dark: None, result: None })));
        if !self.demo {
            self.studio_request(
                |socket| {
                    let stats = library::request(socket, &["stats"]).and_then(|v| serde_json::from_value::<Stats>(v).ok());
                    let usage = if stats.is_none() { disk_usage(&library::root(socket)) } else { None };
                    Ok((stats, usage, facets::read(socket, None).ok()))
                },
                |s, (reply, usage, facets)| {
                    let mut stats = reply.unwrap_or_else(|| local(s));
                    if let Some((storage, snapshots)) = usage {
                        stats.bytes = Some(storage);
                        stats.counts.snapshots = Some(snapshots);
                    }
                    if let Some(Studio::Taste(t)) = &mut s.studio {
                        t.stats = Some(stats);
                        t.facets = facets;
                    }
                },
            );
        }
    }

    fn export_taste(&mut self, kind: Export, dark: bool, tx: &mut Tx) {
        let Some(Studio::Taste(t)) = &mut self.studio else { return };
        if self.busy || t.stats.is_none() {
            return;
        }
        if self.demo {
            t.result = Some(Err("Connect to your library to export PNGs.".into()));
            return;
        }
        t.result = None;
        self.copied = None;
        let now = tx.unix_ms();
        self.studio_request_tx(
            move |socket| Ok(kind.save(socket, dark, now)),
            |s, tx, result| {
                if let Some(Studio::Taste(t)) = &mut s.studio {
                    if result.is_ok() {
                        tx.focus("btn-copy-taste-path", true);
                    }
                    t.result = Some(result);
                    tx.scroll_into_view("taste-result");
                }
            },
        );
    }
}

const INLINE_EXPORTS: f32 = 960.;

fn exports(s: &Pour, t: &Taste, k: Theme) -> El {
    let dark = t.dark.unwrap_or(k.dark);
    let themes = share::theme_picker(k, "taste", "Library export theme", dark, s.busy, |s, value| {
        if let Some(Studio::Taste(t)) = &mut s.studio {
            t.dark = Some(value);
            t.result = None;
        }
    });
    let mut actions = row().role("group").label("PNG exports").center_y().gap(12.).child(themes);
    for (kind, key, title) in [
        (Export::Palette, "btn-export-library-palette", "Export library palette"),
        (Export::Cvd, "btn-export-library-cvd", "Export library CVD"),
        (Export::Card, "btn-export-taste", "Export Taste Card"),
    ] {
        let primary = kind == Export::Card;
        let export = button(k, key, title, primary, move |s, tx| s.export_taste(kind, dark, tx)).press_on_return().aria_disabled(s.busy);
        actions = actions.child(if primary { export } else { export.px(4.) });
    }
    actions
}

pub fn controls(s: &Pour, t: &Taste, k: Theme, width: f32) -> El {
    let mut controls = row().center_y().ml(24.).grow(1.).gap(16.);
    if t.facets.is_some() {
        for (key, name, facets) in [("taste-show-overview", "Overview", false), ("taste-show-facets", "Facets", true)] {
            controls = controls.child(
                link(k, key, name, t.show_facets == facets, move |s, _| {
                    if let Some(Studio::Taste(t)) = &mut s.studio {
                        t.show_facets = facets;
                    }
                })
                .disabled(s.busy),
            );
        }
    }
    controls = controls.child(link(k, "taste-digest", "Digest", false, |s, _| s.open_digest(&s.layer_trigger.clone())).disabled(s.busy));
    if !t.show_facets && width >= INLINE_EXPORTS {
        controls = controls.child(el().grow(1.)).child(exports(s, t, k));
    }
    controls
}

pub fn strip(s: &Pour, palette: &[Swatch], prefix: &str, k: Theme, width: f32, height: f32, now: i64) -> El {
    let mut colors = row().key(format!("{prefix}-palette")).label("Dominant OkLab palette").w_full();
    if palette.is_empty() {
        return colors.child(label("No colors recorded.", "body", k.soft));
    }
    let cell = width / palette.len() as f32;
    for (i, swatch) in palette.iter().enumerate() {
        let hex = swatch.hex.to_ascii_lowercase();
        let ink = if Sample::from_hex(&hex).is_some_and(|c| c.contrast([0; 3]) >= 4.5) { rune::Color::BLACK } else { rune::Color::WHITE };
        let inspect_key = format!("{prefix}-inspect-{i}");
        let value = hex.clone();
        let inspect = action(inspect_key.clone(), format!("Inspect {hex}"), move |s, _| s.open_color(&inspect_key, &value))
            .press_on_return()
            .size(cell, height)
            .fill(rgb(&hex))
            .border(1., k.edge)
            .hover_border(ink)
            .focus_ring(2., -5., ink)
            .disabled(s.busy);
        let key = format!("{prefix}-swatch-{i}");
        let copied = s.copied.as_ref().is_some_and(|(id, until)| id == &key && *until > now);
        let code = if copied { "Copied" } else { hex.trim_start_matches('#') };
        let value = hex.clone();
        let copy = action(key.clone(), format!("Copy {hex}"), move |s, tx| s.copy(&key, value.clone(), tx))
            .press_on_return()
            .size(cell, 32.)
            .focus_ring(2., -3., k.focus)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .child(label(code, "code", k.soft).a11y_hidden());
        colors = colors.child(col().w(cell).child(inspect).child(copy));
    }
    colors
}

fn table(k: Theme, title: &str, width: f32) -> El {
    col().w(width).child(label(title, "heading", k.ink).mb(8.))
}

fn line(k: Theme, name: &str, value: impl ToString) -> El {
    row().w_full().h(24.).gap(8.).center_y().justify_between().child(label(name, "body", k.soft).min_w(0.).truncate()).child(label(
        value.to_string(),
        "body",
        k.ink,
    ))
}

pub fn top(k: Theme, title: &str, entries: &[Entry], width: f32, row_height: f32) -> El {
    let mut list = table(k, title, width);
    if entries.is_empty() {
        return list.child(label("None recorded", "body", k.soft));
    }
    for entry in entries {
        list = list.child(line(k, &entry.name, entry.count).h(row_height));
    }
    list
}

fn percent(count: usize, total: usize) -> String {
    let value = format!("{:.2}", 100. * count as f64 / total.max(1) as f64);
    format!("{}%", value.trim_end_matches('0').trim_end_matches('.'))
}

fn moods(k: Theme, data: &Stats, width: f32) -> El {
    let total = data.moods.iter().map(|m| m.count).sum::<usize>();
    let mut list = table(k, "Mood", width);
    let track = (width - 126.).max(1.);
    for (id, title) in MOODS {
        let count = data.moods.iter().find(|m| m.name == id).map_or(0, |m| m.count);
        let ratio = count as f32 / total.max(1) as f32;
        let value = percent(count, total);
        list = list.child(
            row()
                .key(format!("taste-mood-{id}"))
                .label(format!("{title} · {count} of {total} · {value}"))
                .w_full()
                .h(24.)
                .center_y()
                .justify_between()
                .child(label(title, "body", k.soft).w(52.))
                .child(row().size(track, 6.).fill(k.line).child(el().size(track * ratio, 6.).fill(k.ink)))
                .child(row().w(58.).justify_end().child(label(value, "body", k.ink))),
        );
    }
    list
}

pub fn view(s: &Pour, t: &Taste, k: Theme, width: f32, height: f32, now: i64) -> El {
    if t.show_facets
        && let Some(data) = &t.facets
    {
        return facets::view(s, data, t.scope, k, width, height);
    }
    let compact = height < 624.;
    let row_height = if compact { 20. } else { 24. };
    let mut page = crate::studio::page(width, height).key("taste-overview").pt(16.).pb(if compact { 12. } else { 32. });
    let Some(data) = &t.stats else { return page.child(label("Reading library…", "body", k.soft)) };
    if width < INLINE_EXPORTS {
        page = page.child(exports(s, t, k).mb(16.));
    }
    if let Some(result) = &t.result {
        let receipt = row().key("taste-result").w_full().min_h(36.).center_y().gap(16.).mb(16.);
        page = page.child(match result {
            Ok(file) => receipt
                .child(label("Saved", "label", k.ink).role("status"))
                .child(label(file, "code", k.soft).grow(1.).min_w(0.).max_lines(2))
                .child(share::copy_path(s, k, now, "btn-copy-taste-path", "export", file).press_on_return()),
            Err(message) => receipt.child(label(message, "body", k.soft).role("status").max_w(width).wrap()),
        });
    } else if s.busy {
        page = page.child(label("Exporting…", "body", k.soft).role("status").h(36.).mb(16.));
    }
    let gap = if width < 900. { 32. } else { 64. };
    let col_width = (width - gap * 2.) / 3.;
    let counts = &data.counts;
    let totals = table(k, "Library", col_width)
        .child(line(k, "Boards", counts.boards))
        .child(line(k, "Saves", counts.saves))
        .child(line(k, "Notes", counts.notes))
        .child(line(k, "Style guides", counts.styleguides))
        .child(line(k, "Flows", counts.flows))
        .child(line(k, "Snapshots", counts.snapshots.map_or_else(|| "—".into(), |n| n.to_string())));
    let o = &data.orientations;
    let mut dimensions = table(k, "Orientations", col_width);
    for (title, n) in [("Portrait", o.portrait), ("Landscape", o.landscape), ("Square", o.square)] {
        dimensions = dimensions.child(line(k, title, format!("{n}  ·  {}", percent(n, o.portrait + o.landscape + o.square))));
    }
    let storage = data
        .bytes
        .as_ref()
        .map_or_else(|| if s.demo { "In memory".into() } else { "—".into() }, |v| library::byte_size(v.blobs + v.thumbs + v.mirrored));
    dimensions = dimensions.child(label("Storage", "heading", k.ink).mt(16.).mb(8.)).child(line(k, "Media", storage));
    let ranked_rows = data.top_tags.len().max(data.top_cameras.len()).max(data.top_domains.len()).max(5);
    let fixed = if compact { 300. } else { 344. };
    let toolbar = if width < INLINE_EXPORTS { 52. } else { 0. };
    let receipt = if t.result.is_some() || s.busy { 52. } else { 0. };
    let strip_height = (height - fixed - toolbar - receipt - row_height * ranked_rows as f32).clamp(40., 300.);
    page.child(strip(s, &data.palette, "taste", k, width, strip_height, now))
        .child(row().mt(if compact { 16. } else { 24. }).gap(gap).child(moods(k, data, col_width)).child(totals).child(dimensions))
        .child(
            row()
                .mt(if compact { 16. } else { 32. })
                .gap(gap)
                .child(top(k, "Top tags", &data.top_tags, col_width, row_height))
                .child(top(k, "Top cameras", &data.top_cameras, col_width, row_height))
                .child(top(k, "Top source domains", &data.top_domains, col_width, row_height)),
        )
}
