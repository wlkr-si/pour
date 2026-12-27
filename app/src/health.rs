use crate::{
    Pour,
    brand::*,
    library,
    studio::Studio,
    view::{action, button, link},
};
use rune::{El, col, row};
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
}

fn files(dir: &Path, extension: &str) -> Option<usize> {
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
    Ok(Report { check, boards: boards.map(Vec::len), saves, thumbs: files(&root.join("thumbs"), "png"), trash: trash(&root), repair })
}

impl Pour {
    pub fn open_health(&mut self) {
        if self.busy {
            return;
        }
        self.start_studio(Studio::Health(None));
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
            })));
            return;
        }
        self.studio_request(|socket| check(socket, false), |s, r| s.studio = Some(Studio::Health(Some(r))));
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

pub fn view(s: &Pour, report: Option<&Report>, k: Theme, now: i64) -> El {
    let mut body = col().w_full().gap(20.);
    let Some(report) = report else {
        return if s.busy {
            body.child(label("Checking the library…", "body", k.soft).role("status"))
        } else {
            body.child(label(&s.message, "body", k.danger).wrap().max_w(344.).role("alert")).child(link(
                k,
                "doctor-retry",
                "Check again",
                true,
                |s, _| s.open_health(),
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
    let mut metrics = col().w_full().gap(12.).py(8.);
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
    body = body
        .child(metrics)
        .child(button(k, "doctor-fix", if s.busy { "Repairing…" } else { "Repair thumbnails & index" }, true, |s, _| s.repair()).disabled(s.busy));
    if !s.message.is_empty() {
        body = body.child(label(&s.message, "body", k.danger).max_w(344.).wrap().role("alert"));
    } else if let Some(note) = &report.repair {
        body = body.child(label(note, "body", k.soft).role("status"));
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
