use crate::{
    Pour,
    brand::*,
    library::{self, Board},
    share::export_path,
    view::{button, image, link},
};
use rune::{El, Key, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};

const LIMIT: usize = 32;
const BYTES: usize = 512;
const STALE: &str = "The selected references changed. Edit and preview the brief again.";

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Item(usize),
    Flow(usize),
}

impl Source {
    fn key(self, board: &Board) -> String {
        match self {
            Self::Item(i) => format!("item-{}", board.items[i].id),
            Self::Flow(i) => format!("flow-{}", board.flows[i].slug),
        }
    }

    fn entry(self) -> Entry {
        Entry { source: self, direction: TextEdit::new("") }
    }
}

struct Entry {
    source: Source,
    direction: TextEdit,
}

impl Entry {
    fn selection(&self, board: &Board) -> Value {
        let mut value = match self.source {
            Source::Item(i) => json!({"item_id":board.items[i].id}),
            Source::Flow(i) => json!({"flow_slug":board.flows[i].slug}),
        };
        if !self.direction.text.is_empty() {
            value["use_for"] = json!(self.direction.text);
        }
        value
    }
}

#[derive(Deserialize)]
struct ReviewItem {
    id: String,
    title: String,
    kind: String,
    hash: String,
}

#[derive(Deserialize)]
struct ReviewFlow {
    slug: String,
    title: String,
    steps: Vec<String>,
}

#[derive(Deserialize)]
struct Review {
    items: Vec<ReviewItem>,
    flows: Vec<ReviewFlow>,
}

impl Review {
    fn matches(&self, board: &Board, entries: &[Entry]) -> bool {
        let items: std::collections::HashMap<_, _> = self.items.iter().map(|it| (&it.id, it)).collect();
        let matches_item = |it: &library::Item| items.get(&it.id).is_some_and(|r| r.title == it.title && r.kind == it.kind && r.hash == it.hash);
        entries.iter().all(|entry| match entry.source {
            Source::Item(i) => matches_item(&board.items[i]),
            Source::Flow(i) => {
                let flow = &board.flows[i];
                self.flows
                    .iter()
                    .any(|r| r.slug == flow.slug && r.title == flow.title && r.steps.iter().eq(flow.steps.iter().map(|step| &step.item_id)))
                    && flow.steps.iter().all(|step| board.items.iter().find(|it| it.id == step.item_id).is_some_and(matches_item))
            }
        })
    }
}

#[derive(Deserialize)]
struct Pack {
    review: Option<Review>,
    revision: String,
    design_md: String,
    directory: String,
    files: Vec<String>,
    references: usize,
    flows: usize,
    selection: Vec<Value>,
}

pub struct Drawer {
    board: usize,
    entries: Vec<Entry>,
    focused: Option<Source>,
    pending: Option<Arc<()>>,
    pack: Option<Pack>,
    raw: bool,
    error: Option<String>,
}

impl Drawer {
    fn editing(&self) -> bool {
        self.pending.is_none() && self.pack.is_none()
    }

    fn selection(&self, board: &Board) -> Vec<Value> {
        self.entries.iter().map(|e| e.selection(board)).collect()
    }

    fn valid(&self) -> bool {
        (1..=LIMIT).contains(&self.entries.len()) && self.entries.iter().all(|e| e.direction.text.len() <= BYTES)
    }

    fn saved(&self) -> bool {
        self.pack.as_ref().is_some_and(|p| !p.directory.is_empty())
    }
}

pub fn open(s: &mut Pour, _: &mut Tx) {
    let Some(picks) = s.bulk.as_ref().filter(|ps| !ps.is_empty()) else { return };
    if s.busy || s.demo || s.read_only() {
        return;
    }
    let board = picks[0].b;
    if picks.iter().any(|&p| p.remote || p.b != board || !s.group(p).private_destination() || s.item(p).original.is_some()) {
        s.message = "Select references from one private board.".into();
        return;
    }
    if picks.len() > LIMIT {
        s.message = format!("Choose up to {LIMIT} references for a brief.");
        return;
    }
    s.message.clear();
    let entries = picks.iter().map(|p| Source::Item(p.i).entry()).collect();
    s.brief = Some(Drawer { board, entries, focused: None, pending: None, pack: None, raw: false, error: None });
}

pub fn close(s: &mut Pour, tx: &mut Tx) {
    if s.brief.as_ref().is_some_and(|d| d.pending.is_some() && d.pack.is_some()) {
        return;
    }
    s.brief = None;
    tx.focus("bulk-brief", tx.by_keys());
    tx.instant();
}

fn compile(socket: &Path, slug: &str, entries: &[Value], save: Option<(i64, String)>) -> Result<Pack, String> {
    let selection = json!(entries).to_string();
    let mut args = vec!["pack", slug, "--selection", &selection, "--require-private", "--json"];
    let path;
    let directory = if let Some((now, revision)) = &save {
        path = export_path(socket, &format!("{slug}-brief-{now}"))?;
        if path.symlink_metadata().is_ok() {
            return Err("That folder already exists. Save again to use a new folder.".into());
        }
        let out = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
        args.extend(["--out", out, "--if-revision", revision]);
        out
    } else {
        args.push("--dry-run");
        ""
    };
    let mut reply = library::call(socket, &args)
        .map_err(|e| if e.starts_with("The selected brief changed.") { STALE.into() } else { library::feature_error(e, "make a design brief") })?;
    let invalid = "Couldn’t confirm the selected brief. Check the library and try again.";
    let pack: Pack = serde_json::from_value(reply["pack"].take()).map_err(|_| invalid)?;
    if reply["dry_run"] != save.is_none()
        || pack.directory != directory
        || pack.design_md.is_empty()
        || pack.selection != entries
        || pack.revision.len() != 64
        || !pack.revision.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(invalid.into());
    }
    if let Some((_, revision)) = save {
        if pack.revision != revision {
            return Err(STALE.into());
        }
        if ["DESIGN.md", "tokens.json", "references.json"].iter().any(|file| {
            let target = Path::new(directory).join(file);
            !pack.files.iter().any(|name| Path::new(name) == target) || !target.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() > 0)
        }) {
            return Err(format!("Couldn’t verify the saved brief. Check {directory}."));
        }
    }
    Ok(pack)
}

fn start(s: &mut Pour, tx: &mut Tx, save: bool) {
    let Some(d) = &mut s.brief else { return };
    if d.pending.is_some() || !d.valid() || d.saved() || save != d.pack.is_some() {
        return;
    }
    let board = &s.boards[d.board];
    let entries = d.selection(board);
    let reviewed = d.pack.as_ref().map(|p| (tx.unix_ms(), p.revision.clone()));
    let job = Arc::new(());
    d.pending = Some(job.clone());
    d.error = None;
    let (handle, socket, slug) = (s.handle.clone(), s.socket.clone(), board.slug.clone());
    std::thread::spawn(move || {
        let result = compile(&socket, &slug, &entries, reviewed);
        handle.update(move |s, tx| {
            let Some(d) = &mut s.brief else { return };
            if !d.pending.as_ref().is_some_and(|active| Arc::ptr_eq(active, &job)) {
                return;
            }
            d.pending = None;
            match result {
                Ok(pack) if !save && d.selection(&s.boards[d.board]) != pack.selection => {
                    d.error = Some(STALE.into());
                }
                Ok(mut pack) => {
                    pack.review = pack.review.filter(|review| review.matches(&s.boards[d.board], &d.entries));
                    d.pack = Some(pack);
                    tx.focus(if save { "brief-done" } else { "brief-edit" }, false);
                }
                Err(error) => {
                    d.error = Some(error);
                    if save {
                        tx.focus("brief-edit", false);
                    }
                }
            }
            tx.scroll_to_instant("brief-scroll", 0., 0.);
            tx.instant();
        });
    });
}

fn entry_row(d: &Drawer, board: &Board, index: usize, k: Theme, width: f32) -> El {
    let entry = &d.entries[index];
    let source = entry.source;
    let id = source.key(board);
    let mut head = row().w(width).center_y().gap(12.);
    let (title, kind, item) = match source {
        Source::Item(i) => {
            let item = &board.items[i];
            let kind = match item.kind.as_str() {
                "styleguide" => "Style guide",
                "note" => "Note",
                _ => "Picture",
            };
            (&item.title, kind.to_owned(), Some(item))
        }
        Source::Flow(i) => {
            let flow = &board.flows[i];
            let cover = flow.steps.first().and_then(|step| board.items.iter().find(|it| it.id == step.item_id));
            let steps = flow.steps.len();
            (&flow.title, format!("Flow · {steps} step{}", if steps == 1 { "" } else { "s" }), cover)
        }
    };
    if let Some(item) = item {
        let aspect = (item.width.max(1) as f32 / item.height.max(1) as f32).clamp(0.25, 4.);
        head = head.child(el().size(48., 48.).center().child(image(item, 48. * aspect.min(1.), 48. / aspect.max(1.), k)));
    }
    let mut details = col().gap(4.).child(label(format!("{}  ·  {kind}", index + 1), "caption", k.soft));
    if let Some(pack) = &d.pack {
        let text_width = width - if item.is_some() { 60. } else { 0. };
        details = details.w(text_width).child(label(title, "label", k.ink).w(text_width).wrap_anywhere());
        if let Some(direction) = pack.selection[index]["use_for"].as_str().filter(|text| !text.trim().is_empty()) {
            details = details.child(label(direction, "body", k.ink).key(format!("brief-direction-{id}")).w(text_width).wrap_anywhere());
        }
        return head.key(format!("brief-review-{id}")).items_start().child(details);
    }
    head = head.child(details.grow(1.).min_w(0.).child(label(title, "label", k.ink).w_full().truncate()));
    let busy = d.pending.is_some();
    let mut controls = row().gap(12.).center_y();
    for (key, name, to) in
        [("up", "Up", index.checked_sub(1)), ("down", "Down", Some(index + 1).filter(|&i| i < d.entries.len())), ("remove", "Remove", None)]
    {
        let enabled = if key == "remove" { d.entries.len() > 1 } else { to.is_some() };
        if !enabled {
            continue;
        }
        let row_key = format!("brief-entry-{id}");
        let control = link(k, format!("brief-{key}-{id}"), name, false, move |s, tx| {
            let Some(d) = s.brief.as_mut().filter(|d| d.editing()) else { return };
            d.error = None;
            if let Some(to) = to {
                d.entries.swap(index, to);
                tx.scroll_into_view(row_key.clone());
            } else {
                d.entries.remove(index);
                tx.focus("brief-preview", tx.by_keys());
            }
        })
        .label(format!("{name} {title}"))
        .disabled(busy);
        controls = controls.child(control);
    }
    let narrow = width < 356.;
    let invalid = entry.direction.text.len() > BYTES;
    let focused = d.focused == Some(source);
    let field = text_input(&entry.direction, font("body"))
        .key(format!("brief-use-{id}"))
        .label(format!("Use for {title}"))
        .placeholder("Use for…", k.soft)
        .w(width)
        .min_h(32.)
        .color(k.ink)
        .selection_color(k.selected)
        .return_inserts_newline(true)
        .indent_with_tab(false)
        .disabled(busy)
        .no_focus_ring()
        .on_focus_change(move |s: &mut Pour, active, tx| {
            if let Some(d) = &mut s.brief
                && (active || d.focused == Some(source))
            {
                d.focused = active.then_some(source);
                tx.instant();
            }
        })
        .on_edit_opt(move |s: &mut Pour| {
            s.brief.as_mut().filter(|d| d.editing())?.entries.iter_mut().find(|e| e.source == source).map(|e| &mut e.direction)
        })
        .on_input_change(|s: &mut Pour, _| {
            if let Some(d) = &mut s.brief {
                d.error = None;
            }
        })
        .on_key_preview(|s: &mut Pour, event, tx| {
            if event.key != Key::Escape {
                return false;
            }
            close(s, tx);
            true
        });
    let block = col().key(format!("brief-entry-{id}")).w(width).gap(4.);
    let mut block = if narrow { block.child(head).child(controls) } else { block.child(head.child(controls)) };
    let viewport = rune::auto_grow(field, 1, 6).key(format!("brief-field-{id}")).w(width).pb(4.).border_sides(
        [0., 0., if invalid || focused { 2. } else { 1. }, 0.],
        if invalid {
            k.danger
        } else if focused {
            k.ink
        } else {
            k.soft
        },
    );
    block = block.child(viewport);
    if invalid {
        block = block.child(
            label(format!("Use up to {BYTES} bytes. This direction uses {}.", entry.direction.text.len()), "caption", k.danger)
                .role("alert")
                .w(width)
                .wrap(),
        );
    }
    block
}

fn editor(mut list: El, board: &Board, d: &Drawer, k: Theme, width: f32) -> El {
    list = list.child(label(format!("{}  ·  Private", board.title), "body", k.soft).w(width).wrap());
    for index in 0..d.entries.len() {
        list = list.child(entry_row(d, board, index, k, width));
    }
    for (i, flow) in board.flows.iter().enumerate() {
        let source = Source::Flow(i);
        if flow.steps.is_empty() || d.entries.iter().any(|e| e.source == source) {
            continue;
        }
        let input = format!("brief-use-{}", source.key(board));
        let add = link(k, format!("brief-add-flow-{}", flow.slug), "Add flow", true, move |s, tx| {
            let Some(d) = s.brief.as_mut().filter(|d| d.editing()) else { return };
            d.error = None;
            d.entries.push(source.entry());
            tx.focus(input.clone(), tx.by_keys());
            tx.scroll_into_view(input.clone());
        })
        .label(format!("Add flow {}", flow.title))
        .disabled(d.pending.is_some() || d.entries.len() >= LIMIT);
        list = list.child(
            row()
                .center_y()
                .w(width)
                .justify_between()
                .gap(12.)
                .child(col().min_w(0.).shrink().gap(4.).child(label(&flow.title, "label", k.ink).truncate()).child(label(
                    format!("{} steps", flow.steps.len()),
                    "caption",
                    k.soft,
                )))
                .child(add),
        );
    }
    list
}

pub fn view(s: &Pour, d: &Drawer, k: Theme, w: f32, h: f32) -> El {
    let width = w.min(if d.pack.is_some() { 560. } else { 508. });
    let inset = if w < 400. { 12. } else { 24. };
    let inside = width - inset * 2.;
    let busy = d.pending.is_some();
    let saved = d.saved();
    let saving = d.pack.is_some() && busy;
    let (key, name) = if saved { ("brief-done", "Done") } else { ("brief-cancel", "Cancel") };
    let head = row()
        .w(inside)
        .h(56.)
        .center_y()
        .justify_between()
        .child(label("Design brief", "heading", k.ink))
        .child(link(k, key, name, false, close).autofocus().disabled(saving));
    let notice = d.pack.is_some() && !saved;
    let notice_height = if !notice {
        0.
    } else if inside < 288. {
        40.
    } else {
        24.
    };
    let mut list = col()
        .key("brief-scroll")
        .w(inside)
        .h((h - if saved { 56. } else { 120. + notice_height }).max(16.))
        .scroll(ScrollSpec::default())
        .gap(16.)
        .pb(20.);
    let mut footer = row().w(inside).h(64.).border_sides([1., 0., 0., 0.], k.line).center_y().justify_between();
    if let Some(error) = &d.error {
        list = list.child(label(error, "body", k.danger).key("brief-error").role("alert").w(inside).wrap());
    }
    if let Some(pack) = &d.pack {
        if saved {
            list = list
                .child(label("Saved to a private folder", "label", k.ink).key("brief-saved").role("status"))
                .child(label(&pack.directory, "code", k.soft).key("brief-directory").w(inside).wrap());
        }
        let selections = pack.selection.len();
        let caption = format!(
            "{selections} selection{}  ·  {} item{}  ·  {} flow{}",
            if selections == 1 { "" } else { "s" },
            pack.references,
            if pack.references == 1 { "" } else { "s" },
            pack.flows,
            if pack.flows == 1 { "" } else { "s" }
        );
        let mut summary = row()
            .w(inside)
            .center_y()
            .justify_between()
            .gap(12.)
            .child(label(caption, "caption", k.soft).key("brief-summary").min_w(0.).shrink().wrap());
        if pack.review.is_some() {
            let toggle = link(k, "brief-toggle-design", if d.raw { "Show references" } else { "Show DESIGN.md" }, false, |s, tx| {
                if let Some(d) = &mut s.brief {
                    d.raw = !d.raw;
                    tx.scroll_to_instant("brief-scroll", 0., 0.);
                }
            })
            .disabled(busy);
            summary = summary.child(toggle);
        }
        list = list.child(summary);
        if d.raw || pack.review.is_none() {
            list = list.child(label(&pack.design_md, "body", k.ink).key("brief-design").w(inside).wrap_anywhere());
        } else {
            for index in 0..pack.selection.len() {
                list = list.child(entry_row(d, &s.boards[d.board], index, k, inside));
            }
        }
        footer = footer
            .child(
                link(k, "brief-edit", "Edit", false, |s, tx| {
                    if let Some(d) = &mut s.brief {
                        d.pack = None;
                        d.raw = false;
                        d.error = None;
                        tx.scroll_to_instant("brief-scroll", 0., 0.);
                        tx.focus("brief-preview", tx.by_keys());
                    }
                })
                .disabled(busy),
            )
            .child(button(k, "brief-save", if saving { "Saving…" } else { "Save brief" }, true, |s, tx| start(s, tx, true)).disabled(busy));
    } else {
        list = editor(list, &s.boards[d.board], d, k, inside);
        footer = footer.child(label(format!("{} of {LIMIT}", d.entries.len()), "caption", k.soft)).child(
            button(k, "brief-preview", if busy { "Preparing…" } else { "Preview" }, true, |s, tx| start(s, tx, false)).disabled(busy || !d.valid()),
        );
    }
    let panel = col()
        .absolute(w - width, shared("header", "height"))
        .size(width, h)
        .key("brief-drawer")
        .label("Design brief")
        .role("dialog")
        .focus_return("bulk-brief")
        .modal_tx(true, close)
        .fill(k.raised)
        .border_sides([1., 0., 0., 1.], k.line)
        .px(inset)
        .child(head)
        .child(list);
    if saved {
        return panel;
    }
    let panel = if notice {
        panel.child(
            label("Includes original files and embedded metadata.", "caption", k.soft).key("brief-originals").w(inside).h(notice_height).wrap(),
        )
    } else {
        panel
    };
    panel.child(footer)
}
