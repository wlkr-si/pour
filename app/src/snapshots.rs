use crate::{
    Pour,
    brand::*,
    library::{self, Board, valid_name},
    studio::Studio,
    view::{button, field_rule, image, link},
};
use rune::{El, ScrollSpec, TextEdit, Tx, col, row, text_input};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::HashMap, path::Path};

const UPDATE: &str = "Update Pour and restart the daemon to use snapshots.";
const CHANGED: &str = "The board or snapshot changed. Reopen snapshots before restoring.";
const UNVERIFIED: &str = "Couldn’t verify the restored board. Refresh the library before retrying.";

#[derive(Clone, Deserialize, PartialEq)]
struct Info {
    name: String,
    created_at: u64,
    note: String,
    sha256: String,
    items: usize,
    flows: usize,
    visibility: String,
}

struct Entry {
    info: Info,
    added: usize,
    removed: usize,
}

struct Plan {
    target: Info,
    before: Value,
}

#[derive(Default)]
pub struct Timeline {
    slug: String,
    name: TextEdit,
    note: TextEdit,
    entries: Option<Vec<Entry>>,
    plan: Option<Plan>,
}

impl Timeline {
    pub fn cancel_restore(&mut self) -> Option<String> {
        self.plan.take().map(|plan| format!("snapshot-restore-{}", plan.target.name))
    }
}

#[derive(Default)]
pub struct Samples(HashMap<String, Vec<(Info, Board)>>);

fn sample(board: Board, name: &str, note: &str, created_at: u64) -> (Info, Board) {
    let info = Info {
        name: name.into(),
        created_at,
        note: note.into(),
        sha256: String::new(),
        items: board.items.len(),
        flows: board.flows.len(),
        visibility: board.visibility.clone(),
    };
    (info, board)
}

impl Samples {
    pub fn rename(&mut self, old: &str, slug: &str) {
        if let Some(mut versions) = self.0.remove(old) {
            for (_, board) in &mut versions {
                board.slug = slug.into();
            }
            self.0.insert(slug.into(), versions);
        }
    }

    pub fn count(&self, board: &Board) -> usize {
        self.0.get(&board.slug).map_or_else(|| if board.items.len() < 3 { 0 } else { 3 }, Vec::len)
    }

    fn entries(&mut self, board: &Board) -> Vec<Entry> {
        let versions = self.0.entry(board.slug.clone()).or_insert_with(|| {
            if board.items.len() < 3 {
                return vec![];
            }
            let mut study = board.clone();
            study.items.retain(|it| it.kind != "note");
            let mut first = study.clone();
            first.items.truncate(2);
            first.flows.clear();
            let mut draft = first.clone();
            draft.items.push(crate::demo::note("draft".into(), "Look for a closer crop.".into(), String::new(), String::new()));
            vec![
                sample(study, "image-edit", "Kept the pictures together before adding notes.", 1798211100000),
                sample(draft, "second-pass", "A tighter edit for the opening spread.", 1797958200000),
                sample(first, "first-look", "The first two references.", 1797484500000),
            ]
        });
        versions
            .iter()
            .map(|(info, saved)| {
                let difference = |a: &Board, b: &Board| a.items.iter().filter(|it| !b.items.iter().any(|other| other.id == it.id)).count();
                Entry { info: info.clone(), added: difference(board, saved), removed: difference(saved, board) }
            })
            .collect()
    }
}

fn load(socket: &Path, slug: &str) -> Result<Vec<Entry>, String> {
    let mut list =
        library::call(socket, &["snapshot", "list", slug]).map_err(|e| if e == "Unsupported socket command" { UPDATE.to_string() } else { e })?;
    let mut infos: Vec<Info> = serde_json::from_value(list["snapshots"].take()).map_err(|_| UPDATE)?;
    infos.sort_by_key(|info| std::cmp::Reverse(info.created_at));
    infos
        .into_iter()
        .map(|info| {
            if !valid_name(&info.name) || info.sha256.len() != 64 || !info.sha256.bytes().all(|v| v.is_ascii_hexdigit()) {
                return Err("Invalid snapshot record.".into());
            }
            let reply = library::call(socket, &["snapshot", "diff", slug, &info.name])?;
            let items = &reply["diff"]["items"];
            let count = |key: &str| items[key].as_array().map(Vec::len).ok_or("Couldn’t read snapshot changes.");
            Ok(Entry { info, added: count("added")?, removed: count("removed")? })
        })
        .collect()
}

#[derive(Deserialize)]
struct Receipt {
    dry_run: bool,
    changed: bool,
    missing_blobs: Vec<String>,
    snapshot: Info,
    backup: String,
}

fn receipt(reply: Value, target: &Info, dry: bool) -> Result<Receipt, String> {
    let result: Receipt = serde_json::from_value(reply).map_err(|_| "Incomplete restore check. Update Pour before restoring.")?;
    if result.dry_run != dry || result.snapshot != *target || (result.changed && result.backup.is_empty()) {
        return Err(CHANGED.into());
    }
    if !result.missing_blobs.is_empty() {
        return Err("Originals are missing. Repair the library before restoring.".into());
    }
    Ok(result)
}

fn preview(socket: &Path, slug: &str, target: &Info) -> Result<Receipt, String> {
    receipt(library::call(socket, &["snapshot", "restore", slug, &target.name, "--dry-run"])?, target, true)
}

fn current(socket: &Path, slug: &str) -> Result<Value, String> {
    let board = library::call(socket, &["board", "show", slug])?["board"].take();
    if board["slug"] != slug || !board["smart"].is_null() || !board["items"].is_array() || !board["flows"].is_array() {
        return Err(CHANGED.into());
    }
    Ok(board)
}

fn restore(socket: &Path, slug: &str, plan: &Plan) -> Result<String, String> {
    if current(socket, slug)? != plan.before {
        return Err(CHANGED.into());
    }
    let target = &plan.target;
    let check = preview(socket, slug, target)?;
    let result = library::call(socket, &["snapshot", "restore", slug, &target.name])?;
    let result = receipt(result, target, false).map_err(|_| UNVERIFIED)?;
    if check.changed != result.changed || !preview(socket, slug, target).is_ok_and(|v| !v.changed) {
        return Err(UNVERIFIED.into());
    }
    Ok(result.backup)
}

impl Pour {
    pub fn open_snapshots(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let board = self.active_board();
        self.show_boards = false;
        if self.demo && !self.scene {
            self.message = "Connect to the library to use snapshots.".into();
            return;
        }
        let Some(b) = board else {
            self.message = "Choose a regular board for snapshots.".into();
            return;
        };
        if self.boards[b].smart() {
            self.message = "Smart boards are read-only. Choose a regular board for snapshots.".into();
            return;
        }
        let slug = self.boards[b].slug.clone();
        self.start_studio(trigger, Studio::Snapshots(Box::new(Timeline { slug: slug.clone(), ..Default::default() })));
        if self.scene {
            let entries = self.sample_snapshots.entries(&self.boards[b]);
            self.timeline().entries = Some(entries);
        } else {
            self.studio_request(move |socket| load(socket, &slug), |s, entries| s.timeline().entries = Some(entries));
        }
    }

    fn timeline(&mut self) -> &mut Timeline {
        let Some(Studio::Snapshots(timeline)) = &mut self.studio else { unreachable!() };
        timeline
    }

    fn create_snapshot(&mut self, tx: &mut Tx) {
        let Some(Studio::Snapshots(t)) = &self.studio else { return };
        let (name, note) = (t.name.text.trim().to_owned(), t.note.text.trim().to_owned());
        if self.busy || t.plan.is_some() || t.entries.is_none() || !valid_name(&name) || note.starts_with("--") {
            return;
        }
        let slug = t.slug.clone();
        let Some(board) = self.boards.iter().find(|b| b.slug == slug && !b.smart()) else { return };
        if t.entries.as_ref().is_some_and(|entries| entries.iter().any(|e| e.info.name == name)) {
            self.message = "Choose a new snapshot name.".into();
            return;
        }
        let finish = |s: &mut Self, entries| {
            let timeline = s.timeline();
            timeline.name = TextEdit::default();
            timeline.note = TextEdit::default();
            timeline.entries = Some(entries);
            s.message = "Snapshot created".into();
        };
        tx.scroll_to_instant("snapshot-list", 0., 0.);
        if self.scene {
            self.sample_snapshots.0.entry(slug).or_default().insert(0, sample(board.clone(), &name, &note, tx.unix_ms() as u64));
            let entries = self.sample_snapshots.entries(board);
            finish(self, entries);
        } else {
            self.studio_request(
                move |socket| {
                    let mut args = vec!["snapshot", "create", &slug, &name];
                    if !note.is_empty() {
                        args.extend(["--note", &note]);
                    }
                    let out = library::call(socket, &args)?;
                    let entries = load(socket, &slug)?;
                    if out["dry_run"] != false
                        || out["changed"] != true
                        || !entries.iter().any(|e| e.info.name == name && e.info.note == note && out["snapshot"]["sha256"] == e.info.sha256)
                    {
                        return Err("Couldn’t confirm the new snapshot.".into());
                    }
                    Ok(entries)
                },
                finish,
            );
        }
    }

    fn check_snapshot(&mut self, name: &str, tx: &mut Tx) {
        let Some(Studio::Snapshots(t)) = &self.studio else { return };
        if self.busy || t.plan.is_some() {
            return;
        }
        let Some(entry) = t.entries.iter().flatten().find(|e| e.info.name == name) else { return };
        let slug = t.slug.clone();
        let target = entry.info.clone();
        if !self.boards.iter().any(|b| b.slug == slug && !b.smart()) {
            return;
        }
        self.message.clear();
        let ready = |s: &mut Pour, tx: &mut Tx, plan| {
            s.timeline().plan = Some(plan);
            tx.focus("snapshot-cancel", true);
        };
        if self.scene {
            ready(self, tx, Plan { target, before: Value::Null });
        } else {
            self.studio_request_tx(
                move |socket| {
                    let before = current(socket, &slug)?;
                    preview(socket, &slug, &target)?;
                    Ok(Plan { target, before })
                },
                ready,
            );
        }
    }

    fn confirm_restore(&mut self, tx: &mut Tx) {
        if self.busy {
            return;
        }
        let Some(Studio::Snapshots(t)) = &mut self.studio else { return };
        let Some(plan) = t.plan.take() else { return };
        let slug = t.slug.clone();
        let Some(b) = self.boards.iter().position(|b| b.slug == slug && !b.smart()) else { return };
        if self.scene {
            let Some(versions) = self.sample_snapshots.0.get_mut(&slug) else { return };
            let Some((_, saved)) = versions.iter().find(|(info, _)| *info == plan.target) else { return };
            let old = std::mem::replace(&mut self.boards[b], saved.clone());
            let now = tx.unix_ms() as u64;
            versions.insert(0, sample(old, &format!("pre-restore-{now}"), "Before restoring", now));
            crate::smart::resolve(&mut self.boards, true);
            self.finish_restore(b, &plan.target, "");
            return;
        }
        self.refresh_after(
            move |socket| {
                let backup = restore(socket, &slug, &plan)?;
                Ok((slug, plan.target, backup))
            },
            |s, _, (slug, target, backup), fresh| {
                if fresh && let Some(b) = s.boards.iter().position(|b| b.slug == slug && !b.smart()) {
                    s.finish_restore(b, &target, &backup);
                } else {
                    s.message = UNVERIFIED.into();
                }
            },
        );
    }

    fn finish_restore(&mut self, b: usize, target: &Info, backup: &str) {
        let board = &self.boards[b];
        if board.items.len() != target.items || board.flows.len() != target.flows || board.visibility != target.visibility {
            self.message = UNVERIFIED.into();
            return;
        }
        self.go(0);
        self.select_board(Some(b));
        self.message = format!("Restored {}  ·  {}", target.name, counts(target.items, target.flows));
        if !backup.is_empty() {
            self.message.push_str(&format!(" · Backup {backup}"));
        }
    }
}

pub fn timestamp(ms: u64) -> String {
    let (day, time) = date_time(ms);
    if time.is_empty() { day } else { format!("{day}  ·  {time} UTC") }
}

pub fn date_time(ms: u64) -> (String, String) {
    let Ok(date) = rune_time::CivilDateTime::from_unix_millis(ms as i64) else { return ("Unknown date".into(), String::new()) };
    let month = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][date.month as usize - 1];
    (format!("{month} {}, {}", date.day, date.year), format!("{:02}:{:02}", date.hour, date.minute))
}

pub fn counts(items: usize, flows: usize) -> String {
    format!("{items} item{}  ·  {flows} flow{}", if items == 1 { "" } else { "s" }, if flows == 1 { "" } else { "s" })
}

fn compose(s: &Pour, t: &Timeline, k: Theme, width: f32) -> El {
    let name = t.name.text.trim();
    let invalid = !name.is_empty() && !valid_name(name);
    let bad_note = t.note.text.trim().starts_with("--");
    let locked = s.busy || t.entries.is_none() || t.plan.is_some();
    let field = |id: &'static str, title: &'static str, edit: &TextEdit, bind: fn(&mut Timeline) -> &mut TextEdit, bad| {
        let input = text_input(edit, font("body"))
            .key(id)
            .label(title)
            .single_line()
            .h(40.)
            .w_full()
            .color(k.ink)
            .placeholder(title, k.soft)
            .selection_color(k.selected)
            .disabled(locked)
            .on_edit(move |s: &mut Pour| bind(s.timeline()))
            .on_input_change(|s: &mut Pour, tx| {
                s.message.clear();
                tx.instant()
            })
            .on_submit(Pour::create_snapshot);
        field_rule(input, s, k, id, bad)
    };
    let mut form = col()
        .w(width)
        .gap(16.)
        .child(label("New snapshot", "heading", k.ink))
        .child(field("snapshot-name", "Snapshot name", &t.name, |t| &mut t.name, invalid))
        .child(field("snapshot-note", "Note (optional)", &t.note, |t| &mut t.note, bad_note));
    if invalid || bad_note {
        form = form.child(
            label(
                if invalid { "Use 1–64 lowercase letters, numbers, underscores or internal hyphens." } else { "Notes can’t start with --." },
                "body",
                k.danger,
            )
            .max_w(width)
            .wrap()
            .role("alert"),
        );
    }
    let disabled = locked || name.is_empty() || invalid || bad_note;
    let create = if disabled {
        crate::view::action("snapshot-create", "Create snapshot", |_, _| {}).disabled(true).h(36.).px(14.).child(label(
            "Create snapshot",
            "label",
            k.disabled,
        ))
    } else {
        button(k, "snapshot-create", "Create snapshot", true, Pour::create_snapshot)
    };
    form.child(row().pt(4.).child(create))
}

fn history(s: &Pour, t: &Timeline, k: Theme, width: f32, height: f32) -> El {
    let mut list = col().key("snapshot-list").size(width, height).scroll(ScrollSpec::default()).gap(32.).pb(72.);
    if let Some(plan) = &t.plan {
        let info = &plan.target;
        let summary = format!("{}  ·  {}  ·  {}", timestamp(info.created_at), counts(info.items, info.flows), info.visibility);
        return list.child(
            col()
                .w_full()
                .gap(16.)
                .child(label(format!("Restore {}?", info.name), "heading", k.ink).max_w(width).wrap())
                .child(label(summary, "body", k.soft).wrap().max_w(width))
                .child(
                    label("This replaces the current board, including its visibility. Pour saves a backup before making changes.", "body", k.ink)
                        .max_w(width.min(420.))
                        .wrap(),
                )
                .child(label(if s.scene { "Sample snapshot ready" } else { "All originals verified" }, "caption", k.soft).role("status"))
                .child(row().gap(8.).child(button(k, "snapshot-cancel", "Cancel", false, Pour::dismiss_studio)).child(button(
                    k,
                    "snapshot-confirm",
                    "Confirm restore",
                    true,
                    Pour::confirm_restore,
                ))),
        );
    }
    let Some(entries) = &t.entries else {
        return if s.busy { list.child(label("Loading snapshots…", "body", k.soft).role("status")) } else { list };
    };
    if entries.is_empty() {
        return list.child(label("No snapshots yet.", "heading", k.ink));
    }
    list = list.child(row().w_full().center_y().justify_between().child(label("History", "heading", k.ink)).child(label(
        if s.busy { "Checking…" } else { "Changes since each snapshot" },
        "caption",
        k.soft,
    )));
    for entry in entries {
        let info = &entry.info;
        let name = info.name.clone();
        let summary = format!("{}  ·  {}", timestamp(info.created_at), counts(info.items, info.flows));
        let mut item = col().w_full().gap(8.).child(
            row().w_full().justify_between().center_y().gap(16.).child(label(&name, "heading", k.ink).min_w(0.).truncate()).child(
                link(k, format!("snapshot-restore-{name}"), "Restore", true, move |s, tx| s.check_snapshot(&name, tx))
                    .label(format!("Restore snapshot {}", info.name))
                    .disabled(s.busy),
            ),
        );
        if !info.note.is_empty() {
            item = item.child(label(&info.note, "body", k.ink).max_w(width).wrap());
        }
        let diff = label(format!("+{} added / -{} removed", entry.added, entry.removed), "caption", k.soft);
        let detail = if width >= 470. { row().w_full().justify_between() } else { col().gap(4.) };
        list = list.child(item.child(detail.child(label(summary, "caption", k.soft)).child(diff)));
    }
    list
}

pub fn view(s: &Pour, timeline: &Timeline, k: Theme, width: f32, height: f32) -> El {
    let Some(board) = s.boards.iter().find(|b| b.slug == timeline.slug && !b.smart()) else {
        return label("This board is no longer available.", "body", k.soft);
    };
    let gap = if width > 900. { 80. } else { 36. };
    let left = (width * 0.36).min(384.);
    let mut summary = col().w(left).h(height - 24.).scroll(ScrollSpec::default()).gap(24.).child(
        row().w_full().gap(8.).center_y().justify_between().child(label(&board.title, "heading", k.ink).min_w(0.).truncate()).child(label(
            counts(board.items.len(), board.flows.len()),
            "caption",
            k.soft,
        )),
    );
    let covers: Vec<_> = board.cover_indices().filter(|i| board.items[*i].pixels.is_some()).take(3).collect();
    if !covers.is_empty() {
        let cell = (left + 8.) / covers.len() as f32 - 8.;
        let mut pictures = row().w_full().gap(8.);
        for i in covers {
            pictures = pictures.child(image(&board.items[i], cell, (left * 0.42).min(height * 0.25), k));
        }
        summary = summary.child(pictures);
    }
    summary = summary.child(compose(s, timeline, k, left).mt(12.));
    row().w(width).h(height).pt(24.).gap(gap).child(summary).child(history(s, timeline, k, width - left - gap, height - 24.))
}
