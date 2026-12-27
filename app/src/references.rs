use crate::{
    Dialog, Pour,
    brand::*,
    curate, library,
    view::{button, composer, field_rule, link},
};
use rune::{El, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Board {
    title: String,
    slug: String,
    references: usize,
    saved: usize,
    failed: usize,
    #[serde(default)]
    flows: Vec<ImportedFlow>,
}

#[derive(Deserialize)]
struct ImportedFlow {
    handle: String,
    flow_slug: String,
    local_slug: String,
    step_count: usize,
}

#[derive(Deserialize)]
struct Failure {
    board: String,
    index: usize,
    message: String,
}

#[derive(Deserialize)]
struct Report {
    dry_run: bool,
    #[serde(default)]
    reindex: bool,
    references: usize,
    saved: usize,
    failed: usize,
    boards: Vec<Board>,
    #[serde(default)]
    errors: Vec<Failure>,
}

pub struct Review {
    report: Report,
    file: Option<(PathBuf, Vec<u8>)>,
}

#[derive(Deserialize)]
struct SavedExport {
    format: String,
    version: u64,
    #[serde(rename = "boards")]
    _boards: Vec<serde::de::IgnoredAny>,
}

pub fn is_json(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
}

pub fn is_export(path: &Path) -> bool {
    if !is_json(path) {
        return false;
    }
    if path.file_name().and_then(|v| v.to_str()).is_some_and(|name| name.to_ascii_lowercase().starts_with("pour-references")) {
        return true;
    }
    read(path)
        .is_ok_and(|bytes| serde_json::from_slice::<SavedExport>(&bytes).is_ok_and(|file| file.format == "pour-references" && file.version == 1))
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    library::read_json(path, 4_000_000, "Choose a local JSON export from Saved of up to 4 MB.")
}

fn request(socket: &Path, path: &Path, preview: bool) -> Result<Report, String> {
    let mut args = vec!["import", path.to_str().ok_or("Invalid file path.")?, "--from", "pour"];
    let value = if preview {
        args.push("--dry-run");
        library::call(socket, &args)?
    } else {
        library::remote_command(socket, &args)?
    };
    let error = "Couldn’t verify the import counts. Check your library before trying again.";
    let report: Report = serde_json::from_value(value).map_err(|_| error)?;
    if report.dry_run != preview
        || report.boards.iter().map(|b| b.references).sum::<usize>() != report.references
        || report.boards.iter().map(|b| b.saved).sum::<usize>() != report.saved
        || report.boards.iter().map(|b| b.failed).sum::<usize>() != report.failed
        || report.failed != report.errors.len()
        || (preview && (report.saved != 0 || report.failed != 0))
    {
        return Err(error.into());
    }
    Ok(report)
}

impl Pour {
    pub fn import_file(&mut self, path: &Path) {
        if self.demo || self.busy || self.transfer.is_some() {
            return;
        }
        if self.dialog != Some(Dialog::WebImport) {
            self.open_dialog(Dialog::WebImport, "btn-command");
        }
        self.draft = TextEdit::new(path.to_string_lossy().as_ref());
        self.web_import = None;
        self.preview_import();
    }

    pub fn preview_import(&mut self) {
        if self.busy || self.demo || self.dialog != Some(Dialog::WebImport) || self.web_import.is_some() || self.draft.text.trim().is_empty() {
            return;
        }
        let file = curate::local_path(self.draft.text.trim());
        let (socket, handle) = (self.socket.clone(), self.handle.clone());
        self.message.clear();
        self.busy = true;
        std::thread::spawn(move || {
            let review = (|| -> Result<Review, String> {
                let path = std::path::absolute(file).map_err(|_| "Invalid file path.")?;
                let bytes = read(&path)?;
                let report = request(&socket, &path, true)?;
                if read(&path)? != bytes {
                    return Err("The file changed. Preview it again.".into());
                }
                Ok(Review { file: Some((path, bytes)), report })
            })();
            handle.update(move |s, tx| {
                s.busy = false;
                match review {
                    Ok(review) => {
                        s.web_import = Some(review);
                        tx.focus("import-cancel", false);
                    }
                    Err(error) if s.managed && error == library::UNAVAILABLE => {
                        s.startup_error = Some("Couldn’t reach the library. Reconnect to preview your file.".into());
                    }
                    Err(error) => {
                        s.message = error;
                        tx.focus("import-path", false);
                    }
                }
                tx.instant();
            });
        });
    }

    fn refresh_import_search(&mut self, _: &mut Tx) {
        self.update_library(
            |socket| {
                let reply = crate::share::cli_result(&library::root(socket), &["reindex"])?;
                if reply["index"] != "index.sqlite" || reply["dry_run"] != false {
                    return Err("Couldn’t confirm the search refresh.".into());
                }
                Ok(())
            },
            |s, tx, ()| {
                if let Some(review) = &mut s.web_import {
                    review.report.reindex = false;
                }
                tx.focus("import-cancel", true);
            },
        );
    }

    fn confirm_import(&mut self, tx: &mut Tx) {
        if self.busy || self.transfer.is_some() || self.demo || self.dialog != Some(Dialog::WebImport) {
            return;
        }
        let Some(review) = &mut self.web_import else { return };
        if !review.report.dry_run || review.report.references == 0 {
            return;
        }
        let Some((original, bytes)) = review.file.take() else { return };
        let now = tx.unix_ms();
        let path = self.draft.text.clone();
        self.close_dialog();
        let apply = move |socket: &Path| {
            if read(&original)? != bytes {
                return Err("The file changed. Preview it again.".into());
            }
            let (staged, mut file) = library::Staged::reserve(socket, now)?;
            file.write_all(&bytes).map_err(|_| "Couldn’t prepare the confirmed file.")?;
            drop(file);
            request(socket, &staged.0, false)
        };
        self.background(
            "Importing web saves…",
            move |socket| Ok(apply(socket)),
            move |s, tx, result, fresh| {
                s.open_dialog(Dialog::WebImport, if s.searching { "search-input" } else { "btn-command" });
                match result {
                    Ok(report) => {
                        s.web_import = Some(Review { report, file: None });
                        if !fresh {
                            s.message = "Refresh the library to see the latest saves.".into();
                        }
                        tx.focus("import-cancel", true);
                    }
                    Err(error) => {
                        s.draft = TextEdit::new(&path);
                        s.message = error;
                        tx.focus("import-path", false);
                    }
                }
            },
        );
    }
}

fn links(count: usize) -> String {
    if count == 1 { "1 link".into() } else { format!("{count} links") }
}

fn references(count: usize, flows: usize) -> String {
    if flows == 0 {
        return links(count);
    }
    let mut text = if flows == 1 { "1 flow".into() } else { format!("{flows} flows") };
    if count > flows {
        text.push_str(&format!(" and {}", links(count - flows)));
    }
    text
}

fn totals(saved: usize, failed: usize) -> String {
    let mut text = match saved {
        0 => "No new items saved".into(),
        1 => "1 new item saved".into(),
        n => format!("{n} new items saved"),
    };
    match failed {
        0 => {}
        1 => text.push_str(" · 1 reference failed"),
        n => text.push_str(&format!(" · {n} references failed")),
    }
    text
}

fn results(s: &Pour, k: Theme, report: &Report, height: f32) -> El {
    let summary = if !report.dry_run {
        totals(report.saved, report.failed)
    } else if report.references == 0 {
        "No links in this export".into()
    } else {
        let count = report.boards.len();
        let summary = references(report.references, report.boards.iter().map(|b| b.flows.len()).sum());
        format!("{summary} in {count} {}", if count == 1 { "board" } else { "boards" })
    };
    let mut content = col().w_full().gap(12.).child(label(summary, "heading", k.ink).key("import-counts").role("status"));
    if report.dry_run && report.references > 0 {
        content = content.child(
            label(
                "Pour downloads originals from the creators’ sites to this private library. A board or flow can include several items.",
                "body",
                k.soft,
            )
            .max_w(452.)
            .wrap(),
        );
    }
    if report.reindex && !report.dry_run {
        content = content.child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .gap(12.)
                .child(label("Your saves are on disk. Search is out of date.", "body", k.soft).max_w(284.).wrap().role("status"))
                .child(
                    link(k, "import-reindex", if s.busy { "Refreshing…" } else { "Refresh search" }, true, Pour::refresh_import_search)
                        .disabled(s.busy),
                ),
        );
    }
    let mut list = col().key("import-boards").w_full().max_h((height - 350.).clamp(132., 320.)).scroll(ScrollSpec::default());
    for board in &report.boards {
        let counts = if report.dry_run { references(board.references, board.flows.len()) } else { totals(board.saved, board.failed) };
        let mut line = row().w_full().gap(12.).center_y().justify_between().min_h(44.).border_sides([1., 0., 0., 0.], k.line);
        let index = s.boards.iter().position(|b| b.slug == board.slug && b.private_destination() && board.failed < board.references);
        if let Some(i) = index.filter(|_| !report.dry_run) {
            line = line.child(
                crate::view::action(format!("import-open-{}", board.slug), format!("Open {}", board.title), move |s, tx| {
                    s.close_dialog();
                    s.go(0);
                    s.select_board(Some(i));
                    tx.scroll_to_instant("wall-scroll", 0., 0.);
                })
                .disabled(s.busy)
                .min_w(0.)
                .shrink()
                .h(36.)
                .child(label(format!("{} →", board.title), "label", k.ink).truncate()),
            );
        } else {
            line = line.child(label(&board.title, "label", k.ink).min_w(0.).truncate());
        }
        list = list.child(line.child(label(counts, "body", if board.failed > 0 { k.danger } else { k.soft })));
        let mut opened = std::collections::HashSet::new();
        for flow in &board.flows {
            let local = index.filter(|_| !report.dry_run).and_then(|i| s.boards[i].flows.iter().find(|f| f.slug == flow.local_slug));
            if local.is_some() && !opened.insert(&flow.local_slug) {
                continue;
            }
            let title = local.map(|f| &f.title).filter(|t| !t.is_empty()).unwrap_or(&flow.flow_slug);
            let mut detail = format!("{title}  ·  @{}", flow.handle);
            match flow.step_count {
                0 => {}
                1 => detail.push_str("  ·  1 step"),
                n => detail.push_str(&format!("  ·  {n} steps")),
            }
            let mut entry = row().w_full().gap(12.).center_y().pb(8.).child(label(detail, "body", k.soft).min_w(0.).grow(1.).wrap());
            if let Some(f) = local {
                let (dest, slug) = (board.slug.clone(), f.slug.clone());
                entry = entry.child(
                    link(k, format!("import-open-flow-{dest}-{slug}"), "Open this flow", true, move |s, tx| {
                        let Some(i) = s.flow_index(&dest, &slug) else { return };
                        s.close_dialog();
                        s.go(2);
                        s.flow = i;
                        tx.scroll_to_instant("flow-strip", 0., 0.);
                        tx.scroll_to_instant("flow-jumps", 0., 0.);
                        tx.scroll_into_view(format!("flow-{dest}-{slug}"));
                    })
                    .disabled(s.busy),
                );
            }
            list = list.child(entry);
        }
        for error in report.errors.iter().filter(|e| e.board == board.slug) {
            list = list.child(label(format!("Reference {} · {}", error.index + 1, error.message), "body", k.danger).max_w(452.).wrap().pb(12.));
        }
    }
    content.child(list)
}

pub fn view(s: &Pour, k: Theme, h: f32) -> El {
    let report = s.web_import.as_ref().map(|state| &state.report);
    let done = report.is_some_and(|r| !r.dry_run);
    let title = if done { "Import results" } else { "Import from web" };
    let mut panel = composer(s, k, "import-web", title, h, 504.).gap(20.);
    let mut header = row().w_full().center_y().justify_between().child(label(title, "title", k.ink));
    if !done {
        header = header.child(link(k, "import-choose-file", "Choose file…", true, Pour::choose_file).disabled(s.busy));
    }
    panel = panel.child(header);
    if let Some(r) = report {
        panel = panel.child(results(s, k, r, h));
    } else {
        let field = text_input(&s.draft, font("code"))
            .key("import-path")
            .label("Saved export path")
            .single_line()
            .w_full()
            .h(36.)
            .color(k.ink)
            .selection_color(k.selected)
            .placeholder("~/Downloads/pour-references.json", k.soft)
            .disabled(s.busy)
            .on_edit(|s: &mut Pour| &mut s.draft)
            .on_input_change(Pour::draft_changed)
            .on_submit(|s: &mut Pour, _| s.preview_import())
            .autofocus();
        panel = panel
            .child(
                label("Choose the JSON file you exported from Saved on the web. Previewing it stays on this Mac.", "body", k.soft).max_w(452.).wrap(),
            )
            .child(field_rule(field, s, k, "import-path", !s.message.is_empty()));
    }
    if !s.message.is_empty() {
        panel = panel.child(label(&s.message, "body", k.danger).max_w(452.).wrap().role("alert"));
    }
    let mut bar = row()
        .w_full()
        .justify_end()
        .gap(12.)
        .child(button(k, "import-cancel", if done { "Done" } else { "Cancel" }, done, |s, _| s.close_dialog()).disabled(s.busy));
    if report.is_none() {
        let ready = !s.busy && !s.draft.text.trim().is_empty();
        bar = bar.child(button(k, "import-preview", if s.busy { "Reading…" } else { "Preview" }, ready, |s, _| s.preview_import()).disabled(!ready));
    } else if report.is_some_and(|r| r.dry_run && r.references > 0) {
        bar = bar.child(button(k, "import-confirm", "Import to private boards", true, Pour::confirm_import).disabled(s.transfer.is_some()));
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel.child(bar))
}
