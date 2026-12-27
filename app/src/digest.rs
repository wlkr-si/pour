use crate::{
    Pour,
    brand::*,
    library::{self, Item, Swatch},
    palette, share,
    studio::Studio,
    taste::{self, Entry, Taste},
    view::{button, image, radio},
};
use rune::{El, ScrollSpec, Tx, col, row};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Highlight {
    board: String,
    id: String,
    title: String,
    kind: String,
}

#[derive(Deserialize)]
struct Report {
    #[serde(skip)]
    local: bool,
    saves: usize,
    boards_touched: usize,
    flows: usize,
    top_tags: Vec<Entry>,
    top_domains: Vec<Entry>,
    swatches: Vec<Swatch>,
    highlights: Vec<Highlight>,
}

pub struct Digest {
    pub back: Option<Box<Taste>>,
    days: usize,
    dark: Option<bool>,
    report: Option<Result<Report, String>>,
    file: Option<String>,
}

fn local(s: &Pour, days: usize, now: u64) -> Report {
    let age = |it: &Item| {
        if s.demo {
            it.demo_order as u64 * 86_400_000
        } else if it.created_at == 0 || it.created_at > now {
            u64::MAX
        } else {
            now - it.created_at
        }
    };
    let mut recent = vec![];
    let mut boards_touched = 0;
    let mut flows = 0;
    for board in s.boards.iter().filter(|b| !b.smart()) {
        let items = board.items.iter().filter(|it| age(it) <= days as u64 * 86_400_000);
        let ids = items.clone().map(|it| &it.id).collect::<std::collections::BTreeSet<_>>();
        if ids.is_empty() {
            continue;
        }
        boards_touched += 1;
        flows += board.flows.iter().filter(|f| f.steps.iter().any(|step| ids.contains(&step.item_id))).count();
        recent.extend(items.map(|it| (board, it)));
    }
    recent.sort_by(|(a, x), (b, y)| (age(x), &a.slug, &x.id).cmp(&(age(y), &b.slug, &y.id)));
    let items = recent.iter().map(|(_, it)| *it);
    Report {
        local: true,
        saves: recent.len(),
        boards_touched,
        flows,
        top_tags: taste::tags(items.clone().map(|it| &it.tags), 8),
        top_domains: taste::ranked(items.clone().filter_map(|it| taste::domain(&it.source_url)), 5),
        swatches: palette::library_colors(items).into_iter().map(|c| Swatch::from_hex(c.hex())).collect(),
        highlights: recent
            .into_iter()
            .take(6)
            .map(|(board, it)| Highlight { board: board.slug.clone(), id: it.id.clone(), title: it.title.clone(), kind: it.kind.clone() })
            .collect(),
    }
}

fn read(socket: &Path, days: usize) -> Result<Report, String> {
    let reply = library::call(socket, &["digest", "--days", &days.to_string()])?;
    let invalid = "Couldn’t read the digest for this period.";
    if reply["days"] != days || reply["changed"] != false || reply["dry_run"] != false {
        return Err(invalid.into());
    }
    serde_json::from_value(reply).map_err(|_| invalid.into())
}

fn export(socket: &Path, days: usize, dark: bool, now: i64) -> Result<String, String> {
    let theme = if dark { "dark" } else { "light" };
    let path = share::export_path(socket, &format!("digest-{days}d-{theme}-{now}.png"))?;
    let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
    let reply = library::call(socket, &["digest", "--days", &days.to_string(), "--out", file, "--theme", theme])
        .map_err(|e| library::feature_error(e, "export digest cards"))?;
    if reply["days"] != days
        || reply["file"] != file
        || reply["changed"] != true
        || reply["dry_run"] != false
        || share::png_size(&path) != Some((1600, 900))
    {
        return Err("Couldn’t verify the digest card. Check the exports folder.".into());
    }
    Ok(file.into())
}

impl Pour {
    pub fn open_digest(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let back = match self.studio.take() {
            Some(Studio::Taste(taste)) => Some(taste),
            _ => None,
        };
        self.start_studio(trigger, Studio::Digest(Box::new(Digest { back, days: 7, dark: None, report: None, file: None })));
        self.digest_period(7);
    }

    fn digest_period(&mut self, days: usize) {
        if self.busy {
            return;
        }
        let report = self.demo.then(|| Ok(local(self, days, 0)));
        let Some(Studio::Digest(d)) = &mut self.studio else { return };
        d.days = days;
        d.report = report;
        d.file = None;
        self.copied = None;
        if !self.demo {
            self.studio_request_tx(
                move |socket| Ok(read(socket, days)),
                move |s, tx, report| {
                    let report = match report {
                        Err(e) if library::unsupported(&e) => Ok(local(s, days, tx.unix_ms() as u64)),
                        other => other,
                    };
                    if let Some(Studio::Digest(d)) = &mut s.studio {
                        d.report = Some(report);
                    }
                },
            );
        }
    }

    fn export_digest(&mut self, dark: bool, tx: &mut Tx) {
        let Some(Studio::Digest(d)) = &mut self.studio else { return };
        if self.busy || !matches!(&d.report, Some(Ok(report)) if !report.local) {
            return;
        }
        let days = d.days;
        let now = tx.unix_ms();
        d.file = None;
        self.copied = None;
        self.studio_request_tx(
            move |socket| export(socket, days, dark, now),
            |s, tx, file| {
                if let Some(Studio::Digest(d)) = &mut s.studio {
                    d.file = Some(file);
                    tx.scroll_into_view("digest-result");
                    tx.focus("btn-copy-digest-path", true);
                }
            },
        );
    }
}

pub fn periods(s: &Pour, d: &Digest, k: Theme) -> El {
    let mut group = row().role("radiogroup").label("Digest period").gap(4.);
    for days in [7, 30, 90] {
        let active = d.days == days;
        let option = radio(k, format!("digest-days-{days}"), &format!("{days} days"), active, move |s, tx| {
            if !active {
                s.digest_period(days);
                tx.scroll_to_instant("digest-overview", 0., 0.);
            }
        });
        group = group.child(option.disabled(s.busy && !active));
    }
    group
}

fn actions(s: &Pour, d: &Digest, data: &Report, k: Theme) -> El {
    if data.local {
        let notice = if s.demo {
            "Connect to your library to export a digest card."
        } else {
            "Local preview. Update Pour and restart the daemon to export cards."
        };
        return label(notice, "body", k.soft).role("status").max_w(360.).wrap();
    }
    let dark = d.dark.unwrap_or(k.dark);
    let themes = share::theme_picker(k, "digest", "Digest card theme", dark, s.busy, |s, value| {
        if let Some(Studio::Digest(d)) = &mut s.studio {
            d.dark = Some(value);
            d.file = None;
        }
    });
    let caption = if s.busy { "Exporting…" } else { "Export digest card" };
    row()
        .center_y()
        .gap(16.)
        .child(themes)
        .child(button(k, "btn-export-digest", caption, true, move |s, tx| s.export_digest(dark, tx)).disabled(s.busy))
}

fn highlights(s: &Pour, entries: &[Highlight], k: Theme, width: f32) -> El {
    let mut list = col().key("digest-highlights").w(width).gap(8.).child(label("Recent highlights", "heading", k.ink));
    if entries.is_empty() {
        return list.child(label("No saves in this period.", "body", k.soft));
    }
    for entry in entries {
        let board = s.boards.iter().find(|b| b.slug == entry.board);
        let item = board.and_then(|b| b.items.iter().find(|it| it.id == entry.id));
        let title = if entry.title.trim().is_empty() { &entry.id } else { &entry.title };
        let board_name = board.map_or(&entry.board, |b| &b.title);
        let source = if entry.kind == "save" { board_name.clone() } else { format!("{board_name}  ·  {}", entry.kind) };
        let mut line = row().w_full().center_y().gap(12.);
        if let Some(item) = item.filter(|it| it.pixels.is_some() || it.kind == "note" || it.kind == "styleguide") {
            line = line.child(image(item, 48., 36., k).a11y_hidden());
        }
        list = list.child(
            line.child(col().min_w(0.).grow(1.).child(label(title, "label", k.ink).truncate()).child(label(source, "caption", k.soft).truncate())),
        );
    }
    list
}

pub fn view(s: &Pour, d: &Digest, k: Theme, width: f32, height: f32, now: i64) -> El {
    let mut page = col().key("digest-overview").w(width).h(height).pt(8.).pb(24.).scroll(ScrollSpec::default());
    let data = match &d.report {
        None => return page.child(label("Reading library…", "body", k.soft).role("status")),
        Some(Err(error)) => return page.child(label(error, "body", k.soft).role("status").wrap().max_w(width)),
        Some(Ok(data)) => data,
    };
    let mut summary = row().key("digest-summary").center_y().gap(if width < 900. { 16. } else { 32. });
    for (count, noun, suffix) in [(data.saves, "save", ""), (data.boards_touched, "board", " touched"), (data.flows, "flow", "")] {
        let plural = if count == 1 { "" } else { "s" };
        let caption = format!("{noun}{plural}{suffix}");
        summary = summary.child(
            row()
                .gap(8.)
                .center_y()
                .label(format!("{count} {caption}"))
                .child(label(count.to_string(), "title", k.ink).a11y_hidden())
                .child(label(caption, "body", k.soft).a11y_hidden()),
        );
    }
    let controls = actions(s, d, data, k);
    let header = if width < 840. {
        col().w_full().gap(12.).child(summary).child(controls)
    } else {
        row().w_full().center_y().justify_between().child(summary).child(controls)
    };
    page = page.child(header);
    if let Some(file) = &d.file {
        page = page.child(
            row()
                .key("digest-result")
                .w_full()
                .pr(6.)
                .mt(8.)
                .gap(16.)
                .center_y()
                .child(label("Saved  ·  1600 × 900", "label", k.ink).role("status"))
                .child(label(file, "code", k.soft).grow(1.).min_w(0.).wrap())
                .child(share::copy_path(s, k, now, "btn-copy-digest-path", "digest card", file)),
        );
    }
    let gap = if width < 900. { 32. } else { 64. };
    let column = (width - gap * 2.) * 0.29;
    let strip_height = (height - 440. - if d.file.is_some() { 44. } else { 0. }).clamp(64., 260.);
    page.child(taste::strip(s, &data.swatches, "digest", k, width, strip_height, now).mt(24.)).child(
        row()
            .mt(24.)
            .gap(gap)
            .child(taste::top(k, "Top tags", &data.top_tags, column))
            .child(taste::top(k, "Top domains", &data.top_domains, column))
            .child(highlights(s, &data.highlights, k, width - 2. * (column + gap))),
    )
}
