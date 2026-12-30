use crate::{
    Pour,
    brand::*,
    library, share,
    studio::Studio,
    view::{action, button, link},
};
use rune::{El, Tx, col, row};
use serde::Deserialize;
use std::{fs, path::Path};

#[derive(Default, Deserialize)]
struct Diagnosis {
    ok: bool,
    index_ok: bool,
    pending_move: bool,
    checked_blobs: usize,
    missing_blobs: Vec<String>,
    missing_thumbs: Vec<String>,
    corrupt_blobs: Vec<String>,
    corrupt_thumbs: Vec<String>,
    invalid_records: Vec<String>,
    orphan_scan_complete: bool,
    orphan_blobs: usize,
    orphan_thumbs: usize,
}

pub struct Report {
    check: Diagnosis,
    boards: Option<usize>,
    saves: Option<usize>,
    thumbs: Option<usize>,
    trash: Option<usize>,
    repair: Option<String>,
    backup: Backup,
}

enum Backup {
    Idle,
    Creating,
    Verified { path: String, files: u64, blobs: u64 },
    Failed(String),
}

fn backup(socket: &Path, now: i64) -> Result<Backup, String> {
    let root = library::root(socket);
    let dir = root.join("exports");
    let mut path = dir.join("library-now.pourbackup");
    if path.exists() {
        path = dir.join(format!("library-{now}.pourbackup"));
    }
    let file = path.to_str().ok_or("Invalid backup path")?;
    let created = share::cli_result(&root, &["backup", "create", "--out", file])
        .map_err(|message| if message.starts_with("Unknown command") { "Update Pour to create verified backups.".into() } else { message })?;
    if created["file"] != file || created["dry_run"] != false || !path.is_file() {
        return Err("Couldn’t confirm the backup file.".into());
    }
    let verified = share::cli_result(&root, &["backup", "verify", file])?;
    let (Some(files), Some(blobs)) = (verified["files"].as_u64(), verified["blobs"].as_u64()) else {
        return Err("Missing backup verification counts.".into());
    };
    if verified["ok"] != true || verified["dry_run"] != false || created["blobs"] != blobs {
        return Err("Backup verification failed.".into());
    }
    Ok(Backup::Verified { path: file.into(), files, blobs })
}

pub fn files(dir: &Path, extension: &str) -> Option<usize> {
    if !dir.try_exists().ok()? {
        return Some(0);
    }
    if !dir.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let mut count = 0;
    for file in fs::read_dir(dir).ok()? {
        let file = file.ok()?;
        if file.file_type().ok()?.is_file() && file.path().extension().is_some_and(|ext| ext == extension) {
            count += 1;
        }
    }
    Some(count)
}

fn trash(root: &Path) -> Option<usize> {
    let dir = root.join("trash");
    let mut count = 0;
    for file in fs::read_dir(dir).ok()? {
        let file = file.ok()?;
        if !file.file_type().ok()?.is_dir() {
            continue;
        }
        if file.file_name() == "items" {
            for board in fs::read_dir(file.path()).ok()? {
                let board = board.ok()?;
                if board.file_type().ok()?.is_dir() {
                    count += files(&board.path(), "json")?;
                }
            }
        } else if file.file_name().to_string_lossy().starts_with("board-") {
            count += 1;
        }
    }
    Some(count)
}

fn check(socket: &Path, fix: bool) -> Result<Report, String> {
    let repair = if fix {
        let response = library::call(socket, &["doctor", "--fix"])?;
        let n = response["repaired_thumbs"].as_array().ok_or("Couldn’t confirm repairs")?.len();
        let index = response["index_rebuilt"] == true;
        Some(match (n, index) {
            (0, false) => "No repairs made".into(),
            (0, true) => "Index rebuilt".into(),
            (1, false) => "1 thumbnail repaired".into(),
            (n, false) => format!("{n} thumbnails repaired"),
            (n, true) => format!("Index rebuilt · Thumbnails repaired  {n}"),
        })
    } else {
        None
    };
    let check = serde_json::from_value(library::call(socket, &["doctor"])?).map_err(|_| "Couldn’t read the integrity report")?;
    let list = library::request(socket, &["board", "list"]);
    let boards = list.as_ref().and_then(|v| v["boards"].as_array());
    let saves = boards.map(|bs| {
        bs.iter()
            .filter(|b| !b["smart"].is_object())
            .flat_map(|b| b["items"].as_array().into_iter().flatten())
            .filter(|it| it["kind"] == "save")
            .count()
    });
    let root = library::root(socket);
    Ok(Report {
        check,
        boards: boards.map(Vec::len),
        saves,
        thumbs: files(&root.join("thumbs"), "png"),
        trash: trash(&root),
        repair,
        backup: Backup::Idle,
    })
}

impl Pour {
    pub fn open_health(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.start_studio(trigger, Studio::Health(None));
        if self.scene {
            let items: Vec<_> = self.boards.iter().filter(|b| !b.smart()).flat_map(|b| &b.items).collect();
            let check = Diagnosis {
                ok: true,
                index_ok: true,
                checked_blobs: items.len(),
                orphan_scan_complete: true,
                orphan_thumbs: 2,
                ..Default::default()
            };
            self.studio = Some(Studio::Health(Some(Report {
                check,
                boards: Some(self.boards.len()),
                saves: Some(items.iter().filter(|it| it.kind == "save").count()),
                thumbs: Some(items.len() * 2 + 2),
                trash: Some(0),
                repair: None,
                backup: Backup::Idle,
            })));
            return;
        }
        self.studio_request(|socket| check(socket, false), |s, r| s.studio = Some(Studio::Health(Some(r))));
    }

    fn create_backup(&mut self, tx: &mut Tx) {
        let Some(Studio::Health(Some(report))) = &mut self.studio else { return };
        if self.demo {
            report.backup = Backup::Failed("Connect to a local library to create a backup.".into());
            return;
        }
        let now = tx.unix_ms();
        self.copied = None;
        report.backup = Backup::Creating;
        self.studio_request_tx(
            move |socket| Ok(backup(socket, now).unwrap_or_else(Backup::Failed)),
            |s, tx, result| {
                if let Some(Studio::Health(Some(report))) = &mut s.studio {
                    report.backup = result;
                    tx.scroll_into_view(if matches!(report.backup, Backup::Verified { .. }) { "doctor-copy-restore" } else { "doctor-backup-error" });
                }
            },
        );
    }

    fn repair(&mut self) {
        if self.scene {
            if let Some(Studio::Health(Some(report))) = &mut self.studio {
                report.repair = Some("No repairs needed".into());
            }
            return;
        }
        self.refresh_after(
            |socket| check(socket, true),
            |s, _, report, _| {
                if matches!(s.studio, Some(Studio::Health(_))) {
                    s.studio = Some(Studio::Health(Some(report)));
                }
            },
        );
    }
}

pub fn view(s: &Pour, report: Option<&Report>, k: Theme, now: i64, compact: bool) -> El {
    let mut body = col().w_full().gap(if compact { 12. } else { 20. }).child(
        link(k, "app-version", concat!("Pour v", env!("CARGO_PKG_VERSION")), false, |s, _| s.open_updates(&s.layer_trigger.clone()))
            .justify_start()
            .disabled(s.busy),
    );
    let Some(report) = report else {
        return if s.busy {
            body.child(label("Checking the library…", "body", k.soft).role("status"))
        } else {
            body.child(label(&s.message, "body", k.danger).wrap().max_w(344.).role("alert")).child(link(
                k,
                "doctor-retry",
                "Check again",
                true,
                |s, _| s.open_health(&s.layer_trigger.clone()),
            ))
        };
    };
    let d = &report.check;
    let missing = d.missing_blobs.len() + d.missing_thumbs.len();
    let corrupt = d.corrupt_blobs.len() + d.corrupt_thumbs.len();
    let orphans = d.orphan_blobs + d.orphan_thumbs;
    let index = if d.pending_move {
        "Move interrupted"
    } else if d.index_ok {
        "Index verified"
    } else {
        "Index needs repair"
    };
    let source = if s.scene { "Sample library" } else { "Local library" };
    body = body.child(
        col()
            .gap(8.)
            .child(label(if d.ok { "Integrity verified" } else { "Needs attention" }, "title", if d.ok { k.ink } else { k.danger }))
            .child(label(format!("{source}  ·  {index}"), "body", k.soft)),
    );
    let mut metrics = col().w_full().gap(if compact { 4. } else { 8. }).py(8.);
    let blobs = d.checked_blobs.saturating_sub(d.missing_blobs.len()) + d.orphan_blobs;
    for (title, n) in [
        ("Boards", report.boards),
        ("Saves", report.saves),
        ("Blobs", Some(blobs)),
        ("Thumbnails", report.thumbs),
        ("Trash items", report.trash),
        ("Missing files", Some(missing)),
        ("Corrupt files", Some(corrupt)),
        ("Invalid records", Some(d.invalid_records.len())),
        ("Orphans", d.orphan_scan_complete.then_some(orphans)),
    ] {
        metrics = metrics.child(row().w_full().center_y().justify_between().child(label(title, "body", k.soft)).child(label(
            n.map_or_else(|| "Unknown".into(), |count| count.to_string()),
            "label",
            k.ink,
        )));
    }
    let creating = matches!(report.backup, Backup::Creating);
    let repair_title = if s.busy && !creating { "Repairing…" } else { "Repair thumbnails & index" };
    let backup_title = if creating { "Creating and verifying…" } else { "Create verified backup" };
    body = body.child(metrics).child(
        col()
            .w_full()
            .gap(8.)
            .child(button(k, "doctor-fix", repair_title, true, |s, _| s.repair()).disabled(s.busy))
            .child(button(k, "doctor-backup", backup_title, false, Pour::create_backup).border(1., k.strong).disabled(s.busy)),
    );
    if !s.message.is_empty() {
        body = body.child(label(&s.message, "body", k.danger).max_w(344.).wrap().role("alert"));
    } else if let Some(note) = &report.repair {
        body = body.child(label(note, "body", k.soft).role("status"));
    }
    match &report.backup {
        Backup::Verified { path, files, blobs } => {
            let relative = std::env::home_dir().and_then(|home| Path::new(path).strip_prefix(home).ok()).and_then(Path::to_str);
            let shown = relative.map_or_else(|| path.clone(), |p| format!("~/{p}"));
            let file = relative.unwrap_or(path);
            let prefix = if relative.is_some() { "~/" } else { "" };
            let arg = if file.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-._".contains(&b)) {
                file.to_owned()
            } else {
                format!("'{}'", file.replace('\'', "'\\''"))
            };
            let restore = format!("pour backup restore {prefix}{arg} --into <empty-dir>");
            let line = label(shown, "code", k.ink).wrap().min_w(0.).grow(1.);
            body = body.child(
                col()
                    .w_full()
                    .gap(8.)
                    .child(label(format!("Verified  ·  {files} files  ·  {blobs} blobs"), "label", k.ink).role("status"))
                    .child(share::copy_row(s, k, now, "doctor-copy-backup", "Copy backup path", path.clone(), line))
                    .child(label("Restore in Terminal", "caption", k.soft))
                    .child(share::copy_button(s, k, now, "doctor-copy-restore", "restore command", restore, true)),
            );
        }
        Backup::Failed(error) => {
            body = body.child(label(error, "body", k.danger).key("doctor-backup-error").max_w(344.).wrap().role("alert"));
        }
        _ => {}
    }
    if d.orphan_scan_complete && orphans > 0 {
        let copied = s.copied.as_ref().is_some_and(|(key, until)| key == "doctor-copy-gc" && *until > now);
        body = body.child(
            col().w_full().gap(4.).child(label("Permanently remove orphans in Terminal", "caption", k.soft)).child(
                action("doctor-copy-gc", "Copy pour gc --yes", |s, tx| s.copy("doctor-copy-gc", "pour gc --yes".into(), tx))
                    .w_full()
                    .h(36.)
                    .justify_between()
                    .hover_group()
                    .child(label("pour gc --yes", "code", k.ink))
                    .child(label(if copied { "Copied" } else { "Copy" }, "label", k.soft).group_color(k.ink)),
            ),
        );
    }
    body
}
