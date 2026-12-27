use crate::{
    Dialog, Pour,
    brand::{Theme, label},
    flows::NewFlow,
    library, references,
    view::{button, composer, link},
};
use rune::{El, Pixels, ScrollSpec, SurfaceFit, TextEdit, Tx, col, el, row};
#[cfg(target_os = "macos")]
use std::{
    fs::{OpenOptions, symlink_metadata},
    io::Read,
    os::unix::fs::OpenOptionsExt,
    process::{Command, Stdio},
};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

const PREVIEWS: usize = 12;

#[derive(serde::Deserialize)]
struct Entry {
    path: String,
    id: String,
    changed: bool,
}

#[derive(serde::Deserialize)]
struct Failure {
    path: String,
    message: String,
}

#[derive(serde::Deserialize)]
struct Report {
    dry_run: bool,
    items: Vec<Entry>,
    errors: Vec<Failure>,
}

enum Outcome {
    Pending,
    Saved(Entry),
    Failed(String),
}

struct File {
    path: String,
    preview: Option<Pixels>,
    outcome: Outcome,
}

pub struct Review {
    files: Vec<File>,
    flow: Option<NewFlow>,
}

fn is_link_url(url: &str) -> bool {
    let Some(address) = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")) else { return false };
    let authority = address.split(['/', '?', '#']).next().unwrap_or_default();
    url.len() <= 8192
        && !authority.is_empty()
        && !authority.contains('@')
        && !url.contains(['\\', '<', '>'])
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

#[cfg(target_os = "macos")]
fn is_webloc(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("webloc"))
}

#[cfg(target_os = "macos")]
fn read_webloc(path: &Path) -> Option<String> {
    const MAX_BYTES: u64 = 64 * 1024;
    const O_NOFOLLOW: i32 = 0x100;
    const O_NONBLOCK: i32 = 0x4;
    let meta = symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    let file = OpenOptions::new().read(true).custom_flags(O_NOFOLLOW | O_NONBLOCK).open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    let mut parser = Command::new("/usr/bin/plutil")
        .args(["-extract", "URL", "raw", "-expect", "string", "-n", "-o", "-", "--", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let sent = parser.stdin.take().is_some_and(|mut input| input.write_all(&bytes).is_ok());
    let output = parser.wait_with_output().ok()?;
    if !sent || !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok().filter(|url| is_link_url(url))
}

fn preview(path: &str) -> Option<Pixels> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 16_000_000 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let (w, h, pixels) = rune::image::raster_rgba_contain(&bytes, 112, 112, rune::image::ImageLimits::new()).ok()?;
    Some(Pixels::from_rgba(w, h, pixels))
}

fn save(socket: &Path, now: i64, paths: &[String], slug: &str, tags: &str, section: &str) -> Result<Vec<Outcome>, String> {
    let (list, mut file) = library::Staged::reserve(socket, now)?;
    for path in paths {
        writeln!(file, "{path}").map_err(|_| "Couldn’t prepare the selected files.")?;
    }
    drop(file);
    let source = list.0.to_str().ok_or("Invalid library path.")?;
    let args = ["save", "--from-list", source, "--require-private", "--board", slug, "--tags", tags, "--section", section];
    let value = library::call(socket, &args).map_err(|e| library::feature_error(e, "save several images"))?;
    let error = "Couldn’t confirm these saves. Check the board before retrying.";
    let report: Report = serde_json::from_value(value).map_err(|_| error)?;
    if report.dry_run || report.items.len() + report.errors.len() != paths.len() {
        return Err(error.into());
    }
    let mut items = report.items.into_iter().peekable();
    let mut errors = report.errors.into_iter();
    let mut outcomes = Vec::with_capacity(paths.len());
    for path in paths {
        if let Some(item) = items.next_if(|item| item.path == *path && !item.id.is_empty()) {
            outcomes.push(Outcome::Saved(item));
        } else {
            let failure = errors.next().filter(|e| e.path == *path).ok_or(error)?;
            let message = failure.message.strip_suffix(path).unwrap_or(&failure.message).trim_end_matches(" at ").trim_end();
            outcomes.push(Outcome::Failed(if message == "Missing" { "File not found" } else { message }.into()));
        }
    }
    Ok(outcomes)
}

impl Pour {
    fn can_review_link_drop(&self) -> bool {
        self.page == 0
            && !self.demo
            && !self.busy
            && !self.lightbox
            && !self.show_boards
            && self.caption.is_none()
            && self.dialog.is_none()
            && self.intake.is_none()
            && self.bulk.is_none()
            && self.studio.is_none()
            && self.share.is_none()
            && self.commands.is_none()
            && self.brief.is_none()
    }

    pub fn review_link_text(&mut self, text: &str, tx: &mut Tx) {
        if !self.can_review_link_drop() {
            return;
        }
        tx.instant();
        let url = text.trim();
        if is_link_url(url) {
            self.open_link(url, "tab-wall");
        } else {
            self.message = "Drop one HTTP or HTTPS link without credentials.".into();
        }
    }

    #[cfg(target_os = "macos")]
    fn review_webloc(&mut self, paths: &[PathBuf]) {
        if !self.can_review_link_drop() {
            return;
        }
        let [path] = paths else {
            self.message = "Drop one web location at a time, separately from other files.".into();
            return;
        };
        let path = path.clone();
        let board = self.board;
        let handle = self.handle.clone();
        self.busy = true;
        std::thread::spawn(move || {
            let url = read_webloc(&path);
            handle.update(move |s, tx| {
                s.busy = false;
                tx.instant();
                if s.board != board || !s.can_review_link_drop() {
                    return;
                }
                if let Some(url) = url {
                    s.open_link(&url, "tab-wall");
                } else {
                    s.message = "Couldn’t read an HTTP or HTTPS link from that web location.".into();
                }
            });
        });
    }

    pub fn review_files(&mut self, paths: &[PathBuf], tx: &mut Tx) {
        if self.demo || self.busy || paths.is_empty() || self.intake.is_some() || !matches!(self.dialog, None | Some(Dialog::Save)) {
            return;
        }
        tx.instant();
        if paths.len() > 500 {
            self.message = "Choose up to 500 files at once.".into();
            return;
        }
        if paths.iter().any(|p| !p.is_absolute() || p.to_str().is_none_or(|v| v.trim_end() != v || v.contains(['\r', '\n', '\0']))) {
            self.message = "Choose local files with absolute UTF-8 paths, without line breaks or trailing spaces.".into();
            return;
        }
        #[cfg(target_os = "macos")]
        if self.dialog.is_none() && paths.iter().any(|p| is_webloc(p)) {
            self.review_webloc(paths);
            return;
        }
        if !paths.iter().any(|p| references::is_json(p)) {
            self.review_images(paths, tx);
            return;
        }
        let paths = paths.to_vec();
        let context = (self.dialog, self.page, self.board);
        let handle = self.handle.clone();
        self.busy = true;
        std::thread::spawn(move || {
            let saved = paths.iter().any(|p| references::is_export(p));
            handle.update(move |s, tx| {
                s.busy = false;
                tx.instant();
                if (s.dialog, s.page, s.board) != context {
                    return;
                }
                if !saved {
                    s.review_images(&paths, tx);
                } else if let [path] = paths.as_slice() {
                    s.import_file(path);
                } else {
                    s.message = "Open the web export separately from your images.".into();
                }
            });
        });
    }

    fn review_images(&mut self, paths: &[PathBuf], tx: &mut Tx) {
        if self.read_only() {
            self.message = "Smart boards are read-only. Choose an original board.".into();
            return;
        }
        if self.dialog.is_none() {
            self.open_dialog(Dialog::Save, "btn-new-save");
        }
        self.message.clear();
        if let [path] = paths {
            self.draft = TextEdit::new(path.to_string_lossy().as_ref());
            tx.focus("submit-draft", true);
            return;
        }
        if super::tags(&self.tags.text).iter().any(|tag| tag.starts_with("--")) || self.note_section.text.trim().starts_with("--") {
            self.message = "Choose tags and a section that don’t start with a command flag.".into();
            return;
        }
        if let Some(targets) = &mut self.draft_targets
            && !targets.regular.1
        {
            targets.regular = ("inbox".into(), true);
        }
        let files = paths.iter().map(|p| File { path: p.to_string_lossy().into_owned(), preview: None, outcome: Outcome::Pending }).collect();
        self.intake = Some(Review { files, flow: None });
        tx.focus("cancel-draft", false);
        let handle = self.handle.clone();
        let first: Vec<_> = paths.iter().take(PREVIEWS).cloned().collect();
        std::thread::spawn(move || {
            let previews: Vec<_> = first.iter().map(|p| p.to_str().and_then(preview)).collect();
            handle.update(move |s, tx| {
                if let Some(review) = &mut s.intake {
                    for ((file, path), pixels) in review.files.iter_mut().zip(first).zip(previews) {
                        if Path::new(&file.path) == path {
                            file.preview = pixels;
                        }
                    }
                    tx.instant();
                }
            });
        });
    }

    fn save_selection(&mut self, tx: &mut Tx) {
        let Some(review) = &self.intake else { return };
        let Ok(dest) = self.destination() else {
            self.message = "Choose a private board.".into();
            return;
        };
        let slug = dest.map_or_else(|| "inbox".into(), |b| self.boards[b].slug.clone());
        let tags = super::tags(&self.tags.text).join(",");
        let section = self.note_section.text.trim().to_owned();
        let paths: Vec<_> = review.files.iter().filter(|f| !matches!(f.outcome, Outcome::Saved(_))).map(|f| f.path.clone()).collect();
        if paths.is_empty() || self.busy {
            return;
        }
        let now = tx.unix_ms();
        self.refresh_after(
            move |socket| save(socket, now, &paths, &slug, &tags, &section).map(|outcomes| (slug, outcomes)),
            |s, tx, (slug, outcomes), _| {
                let Some(review) = &mut s.intake else { return };
                let pending = review.files.iter_mut().filter(|f| !matches!(f.outcome, Outcome::Saved(_)));
                for (file, outcome) in pending.zip(outcomes) {
                    file.outcome = outcome;
                }
                let mut screens = vec![];
                for file in &review.files {
                    if let Outcome::Saved(entry) = &file.outcome
                        && !screens.contains(&entry.id)
                    {
                        screens.push(entry.id.clone());
                    }
                }
                if let Some(id) = screens.first() {
                    let first = s
                        .boards
                        .iter()
                        .find(|b| b.slug == slug)
                        .and_then(|b| b.items.iter().find(|item| item.id == *id))
                        .map_or("New", |item| item.title.as_str());
                    review.flow = Some(NewFlow::new(slug, first, screens, true, tx.unix_ms()));
                }
                tx.focus("cancel-draft", false);
            },
        );
    }

    fn finish_selection(&mut self, tx: &mut Tx) {
        if self.busy {
            return;
        }
        let Ok(Some(b)) = self.destination() else {
            self.close_dialog();
            return;
        };
        self.go(0);
        self.select_board(Some(b));
        tx.scroll_to_instant("wall-scroll", 0., 0.);
    }

    fn selection_flow(&mut self, _: &mut Tx) {
        if let Some(flow) = self.intake.as_ref().and_then(|review| review.flow.clone()) {
            self.create_flow(flow, vec![]);
        }
    }
}

impl Review {
    pub fn view(&self, s: &Pour, k: Theme, height: f32) -> El {
        let mut saved = 0;
        let mut duplicates = 0;
        let mut failed = 0;
        let mut list = col().key("save-files-list").w_full().max_h((height - 300.).clamp(132., 396.)).scroll(ScrollSpec::default());
        for (i, file) in self.files.iter().enumerate() {
            let n = i + 1;
            let name = file.path.rsplit('/').next().unwrap_or(&file.path);
            let mut line =
                row().key(format!("save-file-{n}")).w_full().center_y().gap(12.).py(6.).child(label(n.to_string(), "caption", k.soft).w(24.));
            if i < PREVIEWS {
                let thumb = el().size(48., 56.);
                line = line.child(if let Some(p) = &file.preview { thumb.pixels_fit(p, SurfaceFit::Fit) } else { thumb.fill(k.sunken) });
            }
            line = line.child(label(name, "body", k.ink).min_w(0.).truncate().grow(1.));
            match &file.outcome {
                Outcome::Pending => (),
                Outcome::Saved(entry) => {
                    let status = if entry.changed {
                        saved += 1;
                        "Saved"
                    } else {
                        duplicates += 1;
                        "Already saved"
                    };
                    line = line.child(label(status, "caption", k.soft));
                }
                Outcome::Failed(message) => {
                    failed += 1;
                    line = line.child(label(message, "caption", k.danger).max_w(196.).wrap().role("alert"));
                }
            }
            list = list.child(line);
        }
        let complete = saved + duplicates > 0;
        let reviewed = complete || failed > 0;
        let count = self.files.len();
        let title = if reviewed {
            let noun = if duplicates == 1 { "duplicate" } else { "duplicates" };
            format!("{saved} saved · {duplicates} {noun} · {failed} failed")
        } else {
            format!("{count} files")
        };
        let stale = s.destination().is_err();
        let mut header = col().w_full().gap(4.).child(label(&title, "heading", k.ink).key("save-files-counts").role("status"));
        let mut target = row().w_full().center_y().gap(12.).justify_between();
        if !stale {
            target = target.child(label(format!("Private · {}", s.destination_name()), "body", k.soft).key("save-files-board").min_w(0.).truncate());
        }
        if !complete {
            target = target.child(
                link(k, "draft-destination", if stale { "Choose a private board" } else { "Change" }, false, |s, _| {
                    if let Some(targets) = &mut s.draft_targets {
                        targets.choosing = true;
                    }
                })
                .disabled(s.busy),
            );
        } else if stale {
            target = target.child(label("The destination changed.", "body", k.danger));
        }
        header = header.child(target);
        let details = [s.note_section.text.trim(), s.tags.text.trim()].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>();
        if !details.is_empty() {
            header = header.child(label(details.join(" · "), "caption", k.soft).max_w(452.).truncate());
        }
        let mut panel = composer(s, k, "save-files", &title, height, 504.).gap(16.).child(header).child(list);
        if !s.message.is_empty() {
            panel = panel.child(label(&s.message, "body", k.danger).max_w(452.).wrap().role("alert"));
        }
        let mut actions = row().w_full().center_y().justify_end().gap(8.).child(
            button(k, "cancel-draft", if complete { "Done" } else { "Cancel" }, false, move |s, tx| {
                if complete { s.finish_selection(tx) } else { s.close_dialog() }
            })
            .disabled(s.busy),
        );
        if failed > 0 || !reviewed {
            let send = if s.busy {
                "Saving…".into()
            } else if reviewed {
                format!("Retry {failed}")
            } else {
                format!("Save {count} files")
            };
            actions = actions.child(button(k, "submit-draft", &send, !stale && !s.busy, Pour::save_selection).disabled(stale || s.busy));
        }
        if let Some(flow) = &self.flow {
            let name = format!("New flow · {}", flow.count());
            actions = actions.child(button(k, "save-files-flow", &name, failed == 0, Pour::selection_flow).disabled(s.busy));
        }
        el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel.child(actions))
    }
}
