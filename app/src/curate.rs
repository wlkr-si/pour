use crate::{
    Dialog, Pick, Pour,
    brand::*,
    library::{self, Board, Item},
    view::{action, button, field_rule, image, link, quiet_link},
};
use rune::{El, Key, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use std::{collections::BTreeMap, path::PathBuf};

pub mod intake;

pub enum Undo {
    Demo(Vec<Board>),
    Live(Vec<(String, String)>),
}

#[derive(Default)]
pub struct LinkDraft {
    pub url: TextEdit,
    pub title: TextEdit,
    pub caption: TextEdit,
}

pub struct Caption {
    pick: Pick,
    draft: TextEdit,
    error: Option<String>,
}

impl Caption {
    fn invalid(&self) -> Option<&'static str> {
        let text = self.draft.text.trim();
        if self.draft.text.len() > 2048 {
            Some("Use up to 2,048 bytes for a note.")
        } else if text.starts_with("--") || matches!(text, "-h" | "-V") {
            Some("A note can’t start with a command flag.")
        } else {
            None
        }
    }
}

pub fn caption(s: &Pour, k: Theme, p: Pick, width: f32) -> El {
    let item = s.item(p);
    let saved = &item.caption;
    let mut block = col().w(width).gap(8.);
    let mut heading = row().w(width).gap(12.).min_h(36.).center_y().justify_between();
    let titled = item.kind != "note" || !item.note.starts_with(&item.title);
    if titled {
        heading = heading.child(label(&item.title, "heading", k.ink).wrap().min_w(0.).shrink());
    }
    let Some(editor) = s.caption.as_ref().filter(|editor| editor.pick == p) else {
        let title = if saved.is_empty() { "Add note" } else { "Edit note" };
        let opener = quiet_link(k, "edit-caption", title, s.busy || !s.can_annotate(p), move |s, tx| {
            if !s.busy && s.can_annotate(p) {
                s.caption = Some(Caption { pick: p, draft: TextEdit::new(&s.item(p).caption), error: None });
                tx.focus("caption-input", false);
                tx.scroll_into_view("save-caption");
            }
        });
        block = block.child(if s.can_annotate(p) { heading.child(opener) } else { heading });
        if !saved.is_empty() {
            block = block.child(label(saved, "body", k.soft).key("inspector-caption").wrap().max_w(width));
        }
        return block;
    };
    if titled {
        block = block.child(heading);
    }
    let invalid = editor.invalid();
    let error = invalid.or(editor.error.as_deref());
    let field = text_input(&editor.draft, font("body"))
        .key("caption-input")
        .label("Design rationale")
        .placeholder("Add note", k.soft)
        .w(width)
        .h(84.)
        .color(k.ink)
        .selection_color(k.selected)
        .return_inserts_newline(true)
        .indent_with_tab(false)
        .disabled(s.busy)
        .on_edit(|s: &mut Pour| &mut s.caption.as_mut().unwrap().draft)
        .on_input_change(|s: &mut Pour, _| s.caption.as_mut().unwrap().error = None)
        .on_key_preview(|s: &mut Pour, event, tx| {
            if event.key != Key::Escape {
                return false;
            }
            s.cancel_caption(tx);
            tx.instant();
            true
        });
    block = block.child(field_rule(field, s, k, "caption-input", error.is_some()));
    if let Some(message) = error {
        block = block.child(label(message, "caption", k.danger).role("alert").max_w(width).wrap());
    }
    let disabled = s.busy || invalid.is_some() || editor.draft.text.trim().is_empty();
    let save = if disabled {
        action("save-caption", "Save", |_, _| {}).disabled(true).h(36.).px(14.).child(label("Save", "label", k.disabled))
    } else {
        button(k, "save-caption", "Save", true, |s, tx| s.save_caption(false, tx))
    };
    block.child(
        row()
            .w_full()
            .center_y()
            .gap(16.)
            .child(quiet_link(k, "clear-caption", "Clear", s.busy || saved.is_empty(), |s, tx| s.save_caption(true, tx)))
            .child(el().grow(1.))
            .child(quiet_link(k, "cancel-caption", "Cancel", s.busy, Pour::cancel_caption))
            .child(save),
    )
}

pub fn local_path(source: &str) -> PathBuf {
    match source.strip_prefix("~/") {
        Some(rest) => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(rest),
        None => crate::launch_path(source),
    }
}

fn tags(value: &str) -> Vec<String> {
    let mut out = vec![];
    for tag in value.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        if !out.iter().any(|t| t == tag) {
            out.push(tag.to_owned());
        }
    }
    out
}

#[derive(serde::Deserialize)]
struct Batch {
    saved: usize,
    unchanged: usize,
    failed: usize,
}

impl Batch {
    fn read(reply: Result<serde_json::Value, String>) -> Result<Self, String> {
        let value = reply.map_err(|e| library::feature_error(e, "save a batch list"))?;
        let error = "Couldn’t confirm the file list. Check the board before retrying.";
        if value["dry_run"] != false {
            return Err(error.into());
        }
        serde_json::from_value(value).map_err(|_| error.into())
    }

    fn summary(&self) -> String {
        format!("Saved {} · Unchanged {} · Failed {}", self.saved, self.unchanged, self.failed)
    }
}

impl Pour {
    fn can_annotate(&self, p: Pick) -> bool {
        !p.remote && !self.group(p).smart() && !self.viewing_smart_flow()
    }

    pub fn cancel_caption(&mut self, tx: &mut Tx) {
        if !self.busy {
            self.caption = None;
            tx.focus("edit-caption", true);
        }
    }

    fn apply_caption(&mut self, p: Pick, text: String, tx: &mut Tx) {
        self.boards[p.b].items[p.i].caption.clone_from(&text);
        for item in self.boards.iter_mut().filter(|b| b.smart()).flat_map(|b| &mut b.items).filter(|it| it.original == Some(p)) {
            item.caption.clone_from(&text);
        }
        self.saves.take();
        if self.selection == Some(p) && self.caption.as_ref().is_some_and(|editor| editor.pick == p) {
            self.cancel_caption(tx);
        }
    }

    fn save_caption(&mut self, clear: bool, tx: &mut Tx) {
        let Some(editor) = &self.caption else { return };
        let p = editor.pick;
        if self.busy || self.selection != Some(p) || !self.can_annotate(p) {
            return;
        }
        let text = if clear {
            String::new()
        } else {
            if editor.invalid().is_some() || editor.draft.text.trim().is_empty() {
                return;
            }
            editor.draft.text.clone()
        };
        if self.demo {
            self.apply_caption(p, text, tx);
            return;
        }
        let (slug, id) = (self.group(p).slug.clone(), self.item(p).id.clone());
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        self.busy = true;
        self.message.clear();
        std::thread::spawn(move || {
            let reply = library::call(&socket, &["annotate", &slug, &id, if clear { "--clear" } else { &text }]);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                let error = match reply {
                    Ok(v) if v["dry_run"] == false && v["item"]["id"] == id && v["item"]["caption"].as_str().unwrap_or_default() == text => {
                        if let Some(p) = s.pick(&slug, &id) {
                            s.apply_caption(p, text, tx);
                        }
                        return;
                    }
                    Err(e) if e == "Unsupported socket command" || e == "Unknown option --clear" || e.starts_with("Unknown command") => {
                        "Update Pour and restart the daemon to save notes.".into()
                    }
                    Err(e) => e,
                    Ok(_) => "Couldn’t confirm the note.".into(),
                };
                if let Some(editor) = s.caption.as_mut().filter(|editor| editor.pick == p) {
                    editor.error = Some(error);
                    tx.focus("caption-input", false);
                } else {
                    s.message = error;
                }
            });
        });
    }

    pub fn pick(&self, slug: &str, id: &str) -> Option<Pick> {
        let b = self.boards.iter().position(|b| b.slug == slug)?;
        let i = self.boards[b].items.iter().position(|item| item.id == id)?;
        Some(Pick { b, i, remote: false })
    }

    pub fn demo_id(&self, prefix: &str) -> String {
        let mut n = 1;
        loop {
            let id = format!("{prefix}-{n}");
            if !self.boards.iter().flat_map(|b| &b.items).any(|it| it.id == id) {
                return id;
            }
            n += 1;
        }
    }

    pub fn toggle_bulk(&mut self) {
        if self.busy {
            return;
        }
        if self.bulk.is_some() {
            self.clear_bulk();
            return;
        }
        if self.page != 0 {
            self.go(0);
        }
        self.selection = None;
        self.caption = None;
        self.show_boards = false;
        self.message.clear();
        self.undo = None;
        self.bulk = Some(vec![]);
    }

    pub fn clear_bulk(&mut self) {
        self.bulk = None;
        self.brief = None;
        self.message.clear();
    }

    pub fn toggle_pick(&mut self, p: Pick) {
        if self.busy {
            return;
        }
        self.message.clear();
        if let Some(picks) = &mut self.bulk {
            if let Some(i) = picks.iter().position(|&q| q == p) {
                picks.remove(i);
            } else {
                picks.push(p);
            }
        }
    }

    pub fn ordinal(&self, p: Pick) -> Option<usize> {
        self.bulk.as_ref()?.iter().position(|&q| q == p).map(|i| i + 1)
    }

    fn finish_bulk(&mut self) {
        if self.demo {
            crate::smart::resolve(&mut self.boards, true);
        }
        self.dialog = None;
        self.clear_bulk();
        self.selection = None;
        self.saves.take();
        self.sections.take();
        self.covers.take();
    }

    pub fn tag_selection(&mut self, value: &str) {
        let tags = tags(value);
        if tags.is_empty() {
            self.message = "Enter a tag".into();
            return;
        }
        if tags.iter().any(|tag| tag.starts_with("--")) {
            self.message = "Tags can’t start with --".into();
            return;
        }
        let Some(picks) = &self.bulk else { return };
        let count = picks.len();
        let message = if count == 1 { "Tagged 1 save".to_owned() } else { format!("Tagged {count} saves") };
        if self.demo {
            for p in picks {
                let current = &mut self.boards[p.b].items[p.i].tags;
                for tag in &tags {
                    if !current.contains(tag) {
                        current.push(tag.clone());
                    }
                }
            }
            self.finish_bulk();
            self.message = message;
            return;
        }
        let mut by_board: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for &p in picks {
            by_board.entry(self.group(p).slug.clone()).or_default().push(self.item(p).id.clone());
        }
        self.update_library(
            move |socket| {
                for (slug, ids) in by_board {
                    library::call(socket, &["tag", "add", &slug, &ids.join(","), "--tags", &tags.join(",")])?;
                }
                Ok(())
            },
            move |s, _, ()| {
                s.finish_bulk();
                s.message = message;
            },
        );
    }

    fn copy_sources(&self) -> Option<Vec<Pick>> {
        self.bulk
            .as_deref()
            .unwrap_or(self.selection.as_slice())
            .iter()
            .map(|&p| {
                if p.remote {
                    None
                } else if self.group(p).smart() {
                    self.item(p).original
                } else {
                    Some(p)
                }
            })
            .collect()
    }

    fn copy_selection(&mut self, b: usize, tx: &mut Tx) {
        let section = self.draft.text.trim().to_owned();
        let Some(picks) = self.copy_sources() else { return };
        if self.busy || picks.is_empty() || self.boards[b].smart() || section.starts_with("--") {
            return;
        }
        let title = self.boards[b].title.clone();
        let total = picks.len();
        let summary = move |copied: usize, skipped: usize| {
            if copied == 0 {
                return format!("Already on {title}");
            }
            let saves = if copied == 1 { "save" } else { "saves" };
            let mut message = format!("Copied {copied} {saves} to {title}");
            if skipped > 0 {
                message.push_str(&format!(" · {skipped} already there"));
            }
            message
        };
        let inspector = self.selection.map(|p| (self.group(p).slug.clone(), self.group(picks[0]).slug.clone(), self.item(p).id.clone()));
        let caption = self.caption.take();
        let finish = move |s: &mut Pour, tx: &mut Tx, (message, retry): (String, bool), fresh: bool| {
            if !retry {
                s.finish_bulk();
            }
            if let Some((view, from, id)) = inspector {
                s.selection = s.pick(&from, &id).and_then(|source| {
                    if view == from {
                        return Some(source);
                    }
                    let b = s.boards.iter().position(|board| board.slug == view)?;
                    let i = s.boards[b].items.iter().position(|item| item.original == Some(source))?;
                    Some(Pick { b, i, remote: false })
                });
                if let (Some(p), Some(mut draft)) = (s.selection, caption) {
                    draft.pick = p;
                    s.caption = Some(draft);
                }
            } else if !retry {
                tx.focus("btn-select-mode", true);
            }
            if retry {
                tx.focus("copy-section", false);
            }
            s.message = if fresh { message } else { format!("{message} · Refresh the library") };
        };
        if self.demo {
            let mut copied = 0;
            for p in picks {
                let mut item = self.item(p).clone();
                if self.boards[b].items.iter().any(|it| it.id == item.id) {
                    continue;
                }
                if !section.is_empty() {
                    item.section.clone_from(&section);
                }
                self.boards[b].items.push(item);
                copied += 1;
            }
            finish(self, tx, (summary(copied, total - copied), false), true);
            return;
        }
        let slug = self.boards[b].slug.clone();
        let private = self.boards[b].private_destination();
        let targets = picks.iter().map(|&p| (self.group(p).slug.clone(), self.item(p).id.clone())).collect::<Vec<_>>();
        self.refresh_after(
            move |socket| {
                let mut copied = 0;
                for (from, id) in &targets {
                    let mut args = vec!["copy", id, "--from", from, "--to", &slug];
                    if private {
                        args.push("--require-private");
                    }
                    if !section.is_empty() {
                        args.extend(["--section", &section]);
                    }
                    let result = library::call(socket, &args).and_then(|reply| {
                        if reply["dry_run"] == false
                            && reply["id"] == *id
                            && let Some(changed) = reply["changed"].as_bool()
                        {
                            return Ok(changed);
                        }
                        Err("Couldn’t confirm the copy. Check the destination board.".into())
                    });
                    match result {
                        Ok(true) => copied += 1,
                        Ok(false) => (),
                        Err(e) => {
                            let error = library::feature_error(e, "copy saves");
                            return Ok(if copied == 0 { (error, true) } else { (format!("Copied {copied} of {total}. {error}"), false) });
                        }
                    }
                }
                Ok((summary(copied, total - copied), false))
            },
            finish,
        );
    }

    fn move_selection(&mut self, b: usize) {
        let Some(picks) = &self.bulk else { return };
        let slug = self.boards[b].slug.clone();
        let targets = picks.iter().filter(|p| p.b != b).map(|&p| (self.group(p).slug.clone(), self.item(p).id.clone())).collect::<Vec<_>>();
        let mut unique = std::collections::HashSet::new();
        if targets.iter().any(|(_, id)| !unique.insert(id)) {
            self.message = "Choose one copy of each save to move".into();
            return;
        }
        if self.demo {
            for (from, id) in targets {
                let Some(p) = self.pick(&from, &id) else { continue };
                let board = &mut self.boards[p.b];
                if board.cover_item_id == id {
                    board.cover_item_id.clear();
                }
                for flow in &mut board.flows {
                    flow.steps.retain(|step| step.item_id != id);
                }
                let item = board.items.remove(p.i);
                self.boards[b].items.push(item);
            }
            self.finish_bulk();
            self.go(0);
            self.select_board(Some(b));
            return;
        }
        let private = self.boards[b].private_destination();
        self.update_library(
            move |socket| {
                for dry_run in [true, false] {
                    for (from, id) in &targets {
                        let mut args = vec!["move", id, "--from", from, "--to", &slug];
                        if private {
                            args.push("--require-private");
                        }
                        if dry_run {
                            args.push("--dry-run");
                        }
                        library::call(socket, &args)?;
                    }
                }
                Ok(slug)
            },
            |s, _, slug| {
                s.finish_bulk();
                s.go(0);
                s.select_board(s.boards.iter().position(|b| b.slug == slug));
            },
        );
    }

    fn delete_selection(&mut self, tx: &mut Tx) {
        let Some(picks) = &self.bulk else { return };
        if self.busy || picks.is_empty() {
            return;
        }
        let ids: Vec<_> = picks.iter().map(|&p| (self.group(p).slug.clone(), self.item(p).id.clone())).collect();
        self.trash(ids, None, tx);
    }

    pub fn trash(&mut self, ids: Vec<(String, String)>, keeper: Option<(String, String, String)>, tx: &mut Tx) {
        if self.busy || ids.is_empty() {
            return;
        }
        if self.demo {
            let before = self.boards.clone();
            for (slug, id) in &ids {
                for board in &mut self.boards {
                    if board.slug == *slug {
                        board.items.retain(|it| it.id != *id);
                        if board.cover_item_id == *id {
                            board.cover_item_id.clear();
                        }
                    }
                    for flow in &mut board.flows {
                        flow.steps.retain(|step| step.item_id != *id);
                    }
                }
            }
            self.deleted(Undo::Demo(before), ids.len(), tx);
            self.refresh_duplicates();
            return;
        }
        self.refresh_after(
            move |socket| {
                if let Some((slug, id, hash)) = keeper {
                    let keep = library::call(socket, &["board", "show", &slug])?;
                    if keep["board"]["smart"].is_object()
                        || keep["board"]["slug"] != slug
                        || !keep["board"]["items"]
                            .as_array()
                            .is_some_and(|items| items.iter().any(|it| it["id"] == id && it["hash"] == hash && it["kind"] == "save"))
                    {
                        return Err("The other copy is gone. Nothing moved to trash.".into());
                    }
                }
                for (board, id) in &ids {
                    let preview = library::call(socket, &["delete", id, "--board", board, "--dry-run"])?;
                    if preview["changed"] != true || preview["dry_run"] != true || preview["id"] != *id {
                        return Err("This selection changed. Nothing moved to trash.".into());
                    }
                }
                let mut removed = vec![];
                for (board, id) in ids {
                    match library::call(socket, &["delete", &id, "--board", &board]) {
                        Ok(v) if v["changed"] == true && v["dry_run"] == false && v["id"] == id => removed.push((board, id)),
                        Ok(_) => return Ok((removed, Some("Couldn’t confirm the change".into()))),
                        Err(e) => return Ok((removed, Some(e))),
                    }
                }
                Ok((removed, None))
            },
            |s, tx, (removed, error), fresh| {
                let n = removed.len();
                if n > 0 {
                    s.deleted(Undo::Live(removed), n, tx);
                    if fresh {
                        s.refresh_duplicates();
                    } else {
                        s.close_studio();
                    }
                } else {
                    s.finish_bulk();
                }
                if let Some(e) = error {
                    s.message = format!("{n} moved to trash. {e}");
                } else if !fresh {
                    s.message = format!("{n} moved to trash. Couldn’t refresh the library.");
                }
            },
        );
    }

    fn deleted(&mut self, undo: Undo, n: usize, tx: &mut Tx) {
        self.finish_bulk();
        self.undo = Some(undo);
        self.message = format!("{n} moved to trash");
        self.undo_hover = false;
        self.undo_until = tx.unix_ms() + shared("motion", "noticeStay") as i64;
        tx.wake_at_unix(self.undo_until);
        if tx.focus_visible() {
            tx.focus("bulk-undo", true);
        }
    }

    pub fn undo_delete(&mut self) {
        if self.busy {
            return;
        }
        match self.undo.take() {
            Some(Undo::Demo(boards)) => {
                self.boards = boards;
                self.finish_bulk();
                self.message = "Restored".into();
                self.refresh_duplicates();
            }
            Some(Undo::Live(mut ids)) => {
                self.refresh_after(
                    move |socket| {
                        while let Some((slug, id)) = ids.last() {
                            match library::call(socket, &["restore", id, "--board", slug]) {
                                Ok(v) if v["id"] == *id && v["dry_run"] == false && v["changed"].is_boolean() => (),
                                Ok(_) => return Ok(Some((ids, "Couldn’t confirm the restore".into()))),
                                Err(error) => return Ok(Some((ids, error))),
                            }
                            ids.pop();
                        }
                        Ok(None)
                    },
                    |s, tx, failure, fresh| {
                        if let Some((ids, error)) = failure {
                            s.undo_until = tx.unix_ms() + shared("motion", "noticeStay") as i64;
                            tx.wake_at_unix(s.undo_until);
                            s.undo = Some(Undo::Live(ids));
                            s.message = error;
                        } else {
                            if fresh {
                                s.refresh_duplicates();
                            } else {
                                s.close_studio();
                            }
                            s.message = if fresh { "Restored" } else { "Restored. Couldn’t refresh the library." }.into();
                        }
                    },
                );
            }
            None => (),
        }
    }

    pub fn choose_file(&mut self, tx: &mut Tx) {
        let mode = self.dialog;
        if mode == Some(Dialog::Save) && !self.demo {
            let options = rune::FileDialogOptions { title: "Save to Pour".into(), ..Default::default() }.confirm_label("Review");
            tx.open_files(options, move |s: &mut Self, result, tx| {
                if s.dialog != mode || s.busy || s.intake.is_some() {
                    return;
                }
                match result {
                    Ok(Some(paths)) => s.review_files(&paths, tx),
                    Ok(None) => (),
                    Err(_) => s.message = "Couldn’t open the file picker. Drop files on the Wall instead.".into(),
                }
                tx.instant();
            });
            return;
        }
        let options = if mode == Some(Dialog::WebImport) {
            rune::FileDialogOptions { title: "Import from web".into(), ..Default::default() }
                .filter("Pour references", &["json"])
                .confirm_label("Preview")
        } else {
            rune::FileDialogOptions { title: "Save to Pour".into(), ..Default::default() }
        };
        tx.open_file(options, move |s: &mut Self, result, tx| {
            if s.dialog != mode || s.busy {
                return;
            }
            match result {
                Ok(Some(path)) => {
                    if mode == Some(Dialog::WebImport) {
                        s.import_file(&path);
                    } else {
                        s.draft = TextEdit::new(path.to_string_lossy().as_ref());
                        s.message.clear();
                        tx.focus("submit-draft", true);
                    }
                }
                Ok(None) => {}
                Err(_) => s.message = "Couldn’t open the file picker. Enter the file path instead.".into(),
            }
            tx.instant();
        });
    }

    pub fn open_link(&mut self, url: &str, trigger: &str) -> bool {
        if self.busy || self.demo || self.dialog.is_some() || self.caption.is_some() {
            return false;
        }
        self.open_dialog(Dialog::Link, trigger);
        self.link.url = TextEdit::new(url);
        true
    }

    pub fn save_link(&mut self) {
        let url = self.link.url.text.trim().to_owned();
        if self.busy || self.demo || self.choosing_draft_board() || url.is_empty() {
            return;
        }
        if !url.starts_with("https://") && !url.starts_with("http://") {
            self.message = "Start the address with https:// or http://".into();
            return;
        }
        let title = self.link.title.text.trim().to_owned();
        let caption = self.link.caption.text.trim().to_owned();
        if title.starts_with("--") || caption.starts_with("--") {
            self.message = "The title and caption can’t start with --.".into();
            return;
        }
        let dest = match self.destination() {
            Ok(dest) => dest,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        let slug = dest.map_or_else(|| "inbox".to_owned(), |b| self.boards[b].slug.clone());
        self.update_library(
            move |socket| {
                let mut args = vec!["link", &url];
                if dest.is_some() {
                    args.extend(["--board", &slug]);
                }
                if !title.is_empty() {
                    args.extend(["--title", &title]);
                }
                if !caption.is_empty() {
                    args.extend(["--caption", &caption]);
                }
                let reply = library::call(socket, &args).map_err(|e| library::feature_error(e, "save links"))?;
                let different_title = !title.is_empty() && reply["item"]["title"] != title;
                let different_caption = !caption.is_empty() && reply["item"]["caption"] != caption;
                if reply["changed"] == false && (different_title || different_caption) {
                    return Err("This link is already on the board with different details. The original is unchanged.".into());
                }
                let id = reply["item"]["id"].as_str().ok_or("Couldn’t confirm the link")?.to_owned();
                Ok((slug, id, reply["changed"] == true))
            },
            Self::show_save,
        );
    }

    pub fn submit_save(&mut self, source: String, capture: bool) {
        let batch = self.dialog == Some(Dialog::Batch);
        let mut title = if batch { String::new() } else { self.title.text.trim().to_owned() };
        let section = self.note_section.text.trim().to_owned();
        let tags = tags(&self.tags.text);
        if [&title, &section, &source].into_iter().chain(tags.iter()).any(|s| s.starts_with("--") || matches!(s.as_str(), "-V" | "-h")) {
            self.message = "Choose text that doesn’t start with a command flag".into();
            return;
        }
        if self.dialog == Some(Dialog::Tokens) {
            self.import_tokens(source, title, tags.join(","), section);
            return;
        }
        let url = source.starts_with("http://") || source.starts_with("https://");
        if batch && (source.contains("://") || !source.to_ascii_lowercase().ends_with(".txt")) {
            self.message = "Choose a local .txt file with one image path per line.".into();
            return;
        }
        if (url && (source.chars().any(char::is_whitespace) || source.split_once("://").unwrap().1.split('/').next().unwrap_or_default().is_empty()))
            || (!url && source.contains("://"))
        {
            self.message = "Enter a file path or an HTTP or HTTPS URL".into();
            return;
        }
        let source = if url {
            source
        } else {
            let Some(path) = local_path(&source).canonicalize().ok().filter(|p| p.is_file()) else {
                self.message = "Couldn’t find that file".into();
                return;
            };
            path.display().to_string()
        };
        let dest = match self.destination() {
            Ok(dest) => dest,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        let slug = dest.map_or_else(|| "inbox".to_owned(), |b| self.boards[b].slug.clone());
        if batch {
            self.save_list(source, slug, dest, tags.join(","), section);
            return;
        }
        if self.demo {
            let Some(b) = dest else { return };
            if title.is_empty() {
                title = if url { source.clone() } else { source.rsplit('/').next().unwrap_or("Untitled").into() };
            }
            let mut item = Item { id: self.demo_id("save"), kind: "save".into(), title, section, tags, ..Default::default() };
            if url {
                item.source_url = source;
                item.width = 720;
                item.height = 480;
                let seed = item.source_url.bytes().fold(0u32, |v, b| v.wrapping_mul(31).wrapping_add(u32::from(b)));
                let palette = [0xe5e4dd, 0x345258, 0x181c23, 0xd0ccbd, seed & 0xffffff];
                item.pixels = Some(crate::art::render(8, &palette, item.width, item.height));
                item.palette = palette.into_iter().map(|v| library::Swatch::from_hex(format!("#{v:06x}"))).collect();
            } else {
                let decoded =
                    std::fs::metadata(&source).ok().filter(|m| m.len() <= 128_000_000).and_then(|_| std::fs::read(&source).ok()).and_then(|bytes| {
                        rune::image::raster_rgba_contain(&bytes, 960, 960, rune::image::ImageLimits::new())
                            .ok()
                            .or_else(|| rune::image::svg_rgba(&bytes, 960).ok())
                    });
                let Some((w, h, rgba)) = decoded else {
                    self.message = "Couldn’t read that image".into();
                    return;
                };
                item.width = w;
                item.height = h;
                item.pixels = Some(rune::Pixels::from_rgba(w, h, rgba));
            }
            self.boards[b].items.insert(0, item);
            crate::smart::resolve(&mut self.boards, true);
            self.go(0);
            self.select_board(Some(b));
            self.selection = Some(Pick { b, i: 0, remote: false });
            self.inspector_trigger = "btn-new-save".into();
            return;
        }
        let private = dest.is_none_or(|i| self.boards[i].private_destination());
        let work = move |socket: &std::path::Path| -> Result<_, String> {
            let csv = tags.join(",");
            let mut args = vec![if capture { "clip-url" } else { "save" }, &source, "--tags", &csv, "--section", &section];
            if private {
                args.push("--require-private");
            }
            if dest.is_some() {
                args.extend(["--board", &slug]);
            }
            if !title.is_empty() {
                args.extend(["--title", &title]);
            }
            let reply = if capture {
                crate::share::cli_result(&library::root(socket), &args)?
            } else if url {
                library::remote_command(socket, &args)?
            } else {
                library::call(socket, &args)?
            };
            let id = reply["item"]["id"].as_str().ok_or("Couldn’t confirm the save")?.to_owned();
            Ok((slug, id, reply["changed"] == true))
        };
        if !url {
            self.update_library(work, Self::show_save);
            return;
        }
        if self.busy || self.transfer.is_some() {
            self.message = "Wait for the current transfer to finish before saving another URL.".into();
            return;
        }
        let draft = [&self.draft, &self.title, &self.tags, &self.note_section].map(|edit| edit.text.clone());
        let link = std::mem::take(&mut self.link);
        let destination = self.draft_targets.take();
        let page = self.page;
        let board = self.board.map(|i| self.boards[i].slug.clone());
        self.close_dialog();
        self.background(
            if capture { "Capturing page…" } else { "Saving URL…" },
            move |socket| Ok(work(socket)),
            move |s, tx, result, fresh| match result {
                Err(error) => {
                    s.dialog = Some(Dialog::Save);
                    s.layer_trigger = if s.searching { "search-input" } else { "btn-new-save" }.into();
                    s.draft_targets = destination;
                    s.link = link;
                    [s.draft, s.title, s.tags, s.note_section] = draft.map(|value| TextEdit::new(&value));
                    s.message = error;
                    tx.focus("save-source", false);
                }
                Ok(_) if !fresh => (),
                Ok((slug, _, changed)) if s.searching || s.page != page || s.board.map(|i| &s.boards[i].slug) != board.as_ref() => {
                    let name = s.boards.iter().find(|b| b.slug == slug).map_or(&slug, |b| &b.title);
                    s.message = if changed { format!("Saved to {name}") } else { format!("Already saved in {name}") };
                }
                Ok(saved) => s.show_save(tx, saved),
            },
        );
    }

    fn show_save(&mut self, tx: &mut Tx, (slug, id, changed): (String, String, bool)) {
        self.go(0);
        if let Some(p) = self.pick(&slug, &id) {
            self.select_board(Some(p.b));
            self.inspect(p, "btn-new-save".into(), tx);
            tx.scroll_into_view(format!("save-{}", self.key(p)));
            if !changed {
                self.message = "Already saved".into();
            }
        } else {
            self.message = "Couldn’t find that save on the board".into();
        }
    }

    pub fn token_board(&self) -> Option<usize> {
        (self.page == 2)
            .then(|| self.current_flow().map(|(b, _)| b))
            .flatten()
            .or_else(|| self.selection.filter(|p| !p.remote).map(|p| p.b))
            .or_else(|| self.writable_board())
            .filter(|&b| !self.boards[b].smart())
    }

    fn import_tokens(&mut self, source: String, title: String, tags: String, section: String) {
        let dest = match self.destination() {
            Ok(dest) => dest,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        let file = source.to_ascii_lowercase();
        let flag = match file.rsplit_once('.') {
            Some((_, "css")) if !file.contains("://") => "--css",
            Some((_, "json")) if !file.contains("://") => "--tokens",
            _ => {
                self.message = "Choose a local .css or DTCG .json file.".into();
                return;
            }
        };
        let Ok(path) = std::path::absolute(local_path(&source)) else {
            self.message = "Check the file path.".into();
            return;
        };
        let slug = dest.map_or_else(|| "inbox".to_owned(), |b| self.boards[b].slug.clone());
        let mut args = vec!["import".to_owned(), flag.into(), path.display().to_string(), "--board".into(), slug.clone()];
        if !self.demo && dest.is_none_or(|i| self.boards[i].private_destination()) {
            args.push("--require-private".into());
        }
        for (key, value) in [("--title", title), ("--tags", tags), ("--section", section)] {
            if !value.is_empty() {
                args.extend([key.into(), value]);
            }
        }
        if self.demo {
            let Some(b) = dest else {
                self.message = "Choose a writable board for the preview.".into();
                return;
            };
            args.push("--dry-run".into());
            self.busy = true;
            self.message.clear();
            let handle = self.handle.clone();
            std::thread::spawn(move || {
                let result = crate::share::with_sample(&[], |root| {
                    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
                    let mut reply = crate::share::cli_result(root, &args)?;
                    serde_json::from_value::<Item>(reply["item"].take()).map_err(|_| "Couldn’t preview this style guide.".into())
                });
                handle.update(move |s, tx| {
                    tx.instant();
                    s.busy = false;
                    match result {
                        Err(error) => s.message = error,
                        Ok(mut item) => {
                            item.id = s.demo_id("styleguide");
                            s.boards[b].items.insert(0, item);
                            crate::smart::resolve(&mut s.boards, true);
                            s.go(0);
                            s.select_board(Some(b));
                            s.inspect(Pick { b, i: 0, remote: false }, "btn-new-save".into(), tx);
                            s.message = "Demo preview · Style guide not saved".into();
                        }
                    }
                });
            });
            return;
        }
        self.refresh_after(
            move |socket| {
                let explain = |e| library::feature_error(e, "import design tokens");
                if dest.is_none() {
                    args.push("--dry-run".into());
                    library::command(socket, &args).map_err(explain)?;
                    args.pop();
                    library::call(socket, &["board", "create", &slug, "--title", "Inbox"])?;
                }
                let reply = library::command(socket, &args).map_err(explain)?;
                if reply["board"] != slug || reply["dry_run"] != false || reply["item"]["kind"] != "styleguide" || !reply["changed"].is_boolean() {
                    return Err("Couldn’t confirm the style guide import.".into());
                }
                let id = reply["item"]["id"].as_str().ok_or("Missing style guide ID.")?.to_owned();
                Ok((slug, id, reply["changed"] == true))
            },
            |s, tx, (slug, id, changed), fresh| {
                s.go(0);
                let board = s.pick(&slug, &id).map(|p| p.b).filter(|&b| !s.boards[b].smart());
                s.select_board(board);
                tx.scroll_to_instant("wall-scroll", 0., 0.);
                let name = board.map_or(slug.as_str(), |i| &s.boards[i].title);
                s.message = if changed { format!("Imported style guide to {name}") } else { format!("Style guide already in {name}") };
                if !fresh || board.is_none() {
                    s.message.push_str(" · Refresh the library");
                }
            },
        );
    }

    fn save_list(&mut self, path: String, slug: String, dest: Option<usize>, tags: String, section: String) {
        let mut args = vec!["save".to_owned(), "--from-list".into(), path, "--tags".into(), tags, "--section".into(), section];
        if !self.demo && dest.is_none_or(|i| self.boards[i].private_destination()) {
            args.push("--require-private".into());
        }
        if self.demo || dest.is_some() {
            args.extend(["--board".into(), slug.clone()]);
        }
        if self.demo {
            let Some(b) = dest else { return };
            self.busy = true;
            self.message.clear();
            let handle = self.handle.clone();
            std::thread::spawn(move || {
                let result = sample_list(&slug, &args);
                handle.update(move |s, tx| {
                    tx.instant();
                    s.busy = false;
                    match result {
                        Err(error) => s.message = error,
                        Ok((mut counts, items)) => {
                            let board = &mut s.boards[b];
                            for item in items {
                                if board.items.iter().any(|i| i.hash == item.hash) {
                                    counts.saved -= 1;
                                    counts.unchanged += 1;
                                } else {
                                    board.items.push(item);
                                }
                            }
                            crate::smart::resolve(&mut s.boards, true);
                            s.go(0);
                            s.select_board(Some(b));
                            s.message = counts.summary();
                        }
                    }
                });
            });
            return;
        }
        self.refresh_after(
            move |socket| Batch::read(library::command(socket, &args)).map(|counts| (slug, counts)),
            |s, tx, (slug, counts), fresh| {
                s.go(0);
                s.select_board(s.boards.iter().position(|b| b.slug == slug));
                tx.scroll_to_instant("wall-scroll", 0., 0.);
                s.message = counts.summary();
                if !fresh {
                    s.message.push_str(" · Refresh the library");
                }
            },
        );
    }
}

fn sample_list(slug: &str, args: &[String]) -> Result<(Batch, Vec<Item>), String> {
    let board = Board { slug: slug.into(), title: slug.into(), ..Default::default() };
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    crate::share::with_sample(&[board], |root| {
        let counts = Batch::read(crate::share::cli_result(root, &args))?;
        let mut reply = crate::share::cli_result(root, &["board", "show", slug])?;
        let mut items: Vec<Item> = serde_json::from_value(reply["board"]["items"].take()).map_err(|_| "Couldn’t read the sample saves.")?;
        if items.len() != counts.saved {
            return Err("Couldn’t confirm the sample saves.".into());
        }
        for item in &mut items {
            item.pixels = library::thumbnail(root, "", &item.hash);
        }
        Ok((counts, items))
    })
}

pub fn bar(s: &Pour, k: Theme, width: f32, height: f32, picks: &[Pick]) -> El {
    let n = picks.len();
    let idle = n == 0 || s.busy;
    let compact = width < 960.;
    let pad = if compact { 8. } else { 14. };
    let mut panel = row()
        .key("bulk-bar")
        .label(format!("{n} selected"))
        .role("toolbar")
        .h(52.)
        .pl(20.)
        .pr(8.)
        .gap(4.)
        .center_y()
        .fill(k.raised)
        .border(1., k.strong)
        .radius(10.)
        .child(label(format!("{n} selected"), "label", k.ink))
        .child(el().size(1., 20.).mx(12.).fill(k.strong));
    if !s.read_only() {
        panel = panel
            .child(button(k, "bulk-tag", "Tag", false, |s, _| s.open_dialog(Dialog::Tag, "bulk-tag")).px(pad).disabled(idle))
            .child(button(k, "bulk-move", "Move", false, |s, _| s.open_dialog(Dialog::Move, "bulk-move")).px(pad).disabled(idle));
    }
    panel = panel.child(button(k, "bulk-copy", "Copy to board", false, |s, _| s.open_dialog(Dialog::Copy, "bulk-copy")).px(pad).disabled(idle));
    if !s.read_only() {
        panel = panel.child(button(k, "bulk-flow", "New flow", false, Pour::new_flow).px(pad).disabled(idle));
        if !s.demo {
            panel = panel
                .child(button(k, "bulk-brief", if compact { "Brief" } else { "Design brief" }, false, crate::brief::open).px(pad).disabled(idle));
        }
        panel = panel.child(
            action("bulk-delete", "Delete", Pour::delete_selection)
                .h(36.)
                .radius(6.)
                .hover_fill(k.tint)
                .press_fill(k.pressed)
                .px(pad)
                .disabled(idle)
                .child(label("Delete", "label", if idle { k.disabled } else { k.danger }).a11y_hidden()),
        );
    }
    panel = panel.child(link(k, "bulk-clear", "Clear", false, |s, _| s.clear_bulk()).px(12.).disabled(s.busy));
    row().absolute(0., height - 76.).w_full().pr(if compact { 104. } else { 0. }).center().child(panel)
}

pub fn picker(s: &Pour, k: Theme, d: Dialog, h: f32) -> El {
    let adding = d == Dialog::AddStep;
    let copying = d == Dialog::Copy;
    let choosing = s.choosing_draft_board();
    let (title, key) = match d {
        _ if choosing => ("Choose a private board", "draft-board-picker"),
        Dialog::AddStep => ("Add step", "step-picker"),
        Dialog::Copy => ("Copy to board", "copy-picker"),
        _ => ("Move to board", "move-picker"),
    };
    let invalid = copying && s.draft.text.trim().starts_with("--");
    let sources = copying.then(|| s.copy_sources()).flatten();
    let mut list =
        col().key(format!("{key}-list")).w_full().max_h((h - if copying { 244. } else { 200. }).min(360.)).scroll(ScrollSpec::default()).gap(4.);
    let mut count = 0;
    type Press = Box<dyn Fn(&mut Pour, &mut Tx)>;
    let mut option = |key: String, title: &str, picture: Option<&Item>, f: Press| {
        let mut line = action(key, title, f)
            .h(56.)
            .w_full()
            .justify_start()
            .gap(12.)
            .px(8.)
            .radius(6.)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .disabled(s.busy || invalid);
        if let Some(it) = picture {
            line = line.child(image(it, 48., 44., k));
        } else if copying {
            line = line.child(el().size(48., 44.).fill(k.sunken).border(1., k.line));
        }
        count += 1;
        line.child(label(title, "body", k.ink).min_w(0.).truncate().a11y_hidden())
    };
    if choosing {
        if d == Dialog::Link && !s.boards.iter().any(|b| b.slug == "inbox") {
            list = list.child(option("draft-board-inbox".into(), "Inbox", None, Box::new(|s, _| s.choose_draft_board("inbox"))));
        }
        for board in s.boards.iter().filter(|b| b.private_destination()) {
            let slug = board.slug.clone();
            list = list.child(option(
                format!("draft-board-{slug}"),
                &board.title,
                board.cover_indices().next().map(|i| &board.items[i]),
                Box::new(move |s, _| s.choose_draft_board(&slug)),
            ));
        }
    } else if adding {
        if let Some((b, _)) = s.current_flow() {
            for (i, item) in s.boards[b].items.iter().enumerate().filter(|(_, it)| it.kind == "save") {
                list = list.child(option(format!("add-step-{}", item.id), &item.title, Some(item), Box::new(move |s, tx| s.add_step(i, tx))));
            }
        }
    } else {
        let picks = if copying { sources.as_deref() } else { s.bulk.as_deref() }.unwrap_or_default();
        for (b, board) in s.boards.iter().enumerate().filter(|(b, board)| !board.smart() && picks.iter().any(|p| p.b != *b)) {
            let title = if s.demo || board.private_destination() { board.title.clone() } else { format!("{} · {}", board.visibility, board.title) };
            if copying {
                let n = board.items.len();
                let name = if n == 1 { "1 save".into() } else { format!("{n} saves") };
                let choice = option(
                    format!("copy-to-{}", board.slug),
                    &title,
                    board.cover_indices().next().map(|i| &board.items[i]),
                    Box::new(move |s, tx| s.copy_selection(b, tx)),
                );
                list = list.child(choice.label(format!("{title} · {name}")).child(el().grow(1.)).child(label(name, "caption", k.soft)));
                continue;
            }
            let steps = picks
                .iter()
                .filter(|p| p.b != b)
                .map(|&p| s.group(p).flows.iter().flat_map(|f| &f.steps).filter(|step| step.item_id == s.item(p).id).count())
                .sum::<usize>();
            let mut choice = option(
                format!("move-to-{}", board.slug),
                &title,
                board.cover_indices().next().map(|i| &board.items[i]),
                Box::new(move |s, _| s.move_selection(b)),
            );
            if steps > 0 {
                let note = if steps == 1 { "Removes 1 flow step".to_string() } else { format!("Removes {steps} flow steps") };
                choice = choice.label(format!("{title} · {note}")).child(label(note, "caption", k.danger));
            }
            list = list.child(choice);
        }
    }
    if count == 0 {
        let empty = if choosing {
            "No private boards available."
        } else if adding {
            "No screens on this board."
        } else if copying && sources.is_none() {
            "Couldn’t find the original board. Refresh the library."
        } else {
            "No other boards yet."
        };
        list = list.child(label(empty, "body", k.soft).wrap().max_w(350.));
    }
    let mut panel = col()
        .key(key)
        .label(title)
        .role("dialog")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.close_dialog();
            tx.instant()
        })
        .focus_return(if choosing { "draft-destination" } else { &s.layer_trigger })
        .w(400.)
        .px(24.)
        .py(20.)
        .gap(16.)
        .fill(k.raised)
        .radius(10.)
        .border(1., k.strong)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(label(title, "heading", k.ink))
                .child(link(k, "picker-close", if choosing { "Back" } else { "Cancel" }, false, |s, _| s.close_dialog()).autofocus()),
        );
    if copying && count > 0 {
        let field = text_input(&s.draft, font("body"))
            .key("copy-section")
            .label("Section (optional)")
            .placeholder("Keep original section", k.soft)
            .w_full()
            .h(36.)
            .single_line()
            .color(k.ink)
            .selection_color(k.selected)
            .on_edit(|s: &mut Pour| &mut s.draft)
            .on_input_change(|_: &mut Pour, tx| tx.instant())
            .disabled(s.busy);
        panel = panel.child(col().w_full().gap(4.).child(label("Section (optional)", "caption", k.soft)).child(field_rule(
            field,
            s,
            k,
            "copy-section",
            invalid,
        )));
        if invalid {
            panel = panel.child(label("A section can’t start with a command flag.", "caption", k.danger).role("alert"));
        } else if s.busy {
            panel = panel.child(label("Copying…", "caption", k.soft).role("status"));
        }
    }
    panel = panel.child(list);
    if choosing {
        panel = panel.child(
            link(k, "draft-refresh-boards", if s.busy { "Refreshing…" } else { "Refresh boards" }, true, Pour::retry_library).disabled(s.busy),
        );
    } else if !s.message.is_empty() {
        panel = panel.child(label(&s.message, "body", k.danger).max_w(350.).wrap().role("alert"));
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel)
}
