use crate::{
    Pour,
    brand::*,
    demo,
    library::{self, Board},
    snapshots,
    studio::Studio,
    view::{button, link},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Deserialize, PartialEq)]
struct TrashedBoard {
    slug: String,
    title: String,
    items: usize,
    flows: usize,
    deleted_at: u64,
    restorable: bool,
    conflict: bool,
}

#[derive(Clone, Deserialize, PartialEq)]
struct TrashedSave {
    board: String,
    id: String,
    kind: String,
    title: String,
    deleted_at: u64,
    restorable: bool,
    conflict: bool,
}

#[derive(Default, Deserialize)]
struct Inventory {
    boards: Vec<TrashedBoard>,
    items: Vec<TrashedSave>,
    changed: bool,
}

fn list(socket: &Path) -> Result<Inventory, String> {
    let reply = library::call(socket, &["trash", "list"]).map_err(|e| library::feature_error(e, "view Trash"))?;
    serde_json::from_value::<Inventory>(reply).ok().filter(|v| !v.changed).ok_or_else(|| "Couldn’t verify the Trash list.".into())
}

#[derive(Clone)]
enum Target {
    Board(TrashedBoard),
    Save(TrashedSave),
}

impl Target {
    fn available(&self, inventory: &Inventory) -> bool {
        match self {
            Self::Board(b) => b.restorable && !b.conflict && inventory.boards.contains(b),
            Self::Save(i) => i.restorable && !i.conflict && inventory.items.contains(i),
        }
    }

    fn restore(&self, socket: &Path) -> Result<(), String> {
        if !self.available(&list(socket)?) {
            return Err("Trash changed. Check the updated list before restoring.".into());
        }
        let (mut args, field, expected) = match self {
            Self::Board(b) => (vec!["board", "restore", b.slug.as_str()], "slug", &b.slug),
            Self::Save(i) => (vec!["item", "restore", i.id.as_str(), "--board", i.board.as_str()], "id", &i.id),
        };
        args.push("--dry-run");
        for dry in [true, false] {
            let command = if dry { &args[..] } else { &args[..args.len() - 1] };
            let receipt = library::call(socket, command).map_err(|e| library::feature_error(e, "restore from Trash"))?;
            if receipt["dry_run"] != dry || receipt["changed"] != true || receipt[field] != *expected {
                return Err(if dry {
                    "Couldn’t verify the restore check. Review Trash before retrying."
                } else {
                    "Couldn’t confirm the restore. Check the library."
                }
                .into());
            }
        }
        Ok(())
    }

    fn confirmed(&self, boards: &[Board], inventory: &Inventory) -> bool {
        match self {
            Self::Board(b) => boards.iter().any(|v| v.slug == b.slug) && !inventory.boards.iter().any(|v| v.slug == b.slug),
            Self::Save(i) => {
                boards.iter().any(|v| v.slug == i.board && v.items.iter().any(|it| it.id == i.id))
                    && !inventory.items.iter().any(|v| v.board == i.board && v.id == i.id)
            }
        }
    }

    fn success(&self) -> String {
        match self {
            Self::Board(b) => format!("Restored board {}", b.slug),
            Self::Save(i) => format!("Restored save to {}", i.board),
        }
    }
}

#[derive(Default)]
pub struct Samples {
    restored_board: bool,
    restored_save: bool,
}

impl Samples {
    fn list(&self, boards: &[Board]) -> Inventory {
        let mut inventory = Inventory::default();
        if !self.restored_board {
            let conflict = boards.iter().any(|b| b.slug == "field-notes");
            inventory.boards.push(TrashedBoard {
                slug: "field-notes".into(),
                title: "Field notes".into(),
                items: 1,
                flows: 0,
                deleted_at: 1_798_302_240_000,
                restorable: !conflict,
                conflict,
            });
        }
        if !self.restored_save {
            let conflict = !boards.iter().any(|b| b.slug == "nature" && !b.smart() && !b.items.iter().any(|it| it.id == "sea-glass"));
            inventory.items.push(TrashedSave {
                board: "nature".into(),
                id: "sea-glass".into(),
                kind: "note".into(),
                title: "Sea glass at low tide".into(),
                deleted_at: 1_798_294_980_000,
                restorable: !conflict,
                conflict,
            });
        }
        inventory
    }

    fn restore(&mut self, target: &Target, boards: &mut Vec<Board>) {
        match target {
            Target::Board(b) => {
                boards.push(Board {
                    slug: b.slug.clone(),
                    title: b.title.clone(),
                    visibility: "private".into(),
                    items: vec![demo::note("tideline".into(), "A pencil line where the tide was.".into(), String::new(), String::new())],
                    ..Default::default()
                });
                self.restored_board = true;
            }
            Target::Save(i) => {
                if let Some(b) = boards.iter_mut().find(|b| b.slug == i.board) {
                    b.items.insert(0, demo::note(i.id.clone(), i.title.clone(), String::new(), String::new()));
                    self.restored_save = true;
                }
            }
        }
    }
}

pub struct Bin {
    trigger: String,
    inventory: Option<Inventory>,
    success: Option<String>,
}

impl Pour {
    pub fn open_trash(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let inventory = self.demo.then(|| self.sample_trash.list(&self.boards));
        self.start_studio(Studio::Trash(Bin { trigger: trigger.into(), inventory, success: None }));
        if !self.demo {
            self.studio_request(list, |s, inventory| {
                if let Some(Studio::Trash(bin)) = &mut s.studio {
                    bin.inventory = Some(inventory);
                }
            });
        }
    }

    fn reload_trash(&mut self, target: Option<Target>) {
        let Some(Studio::Trash(bin)) = &mut self.studio else { return };
        if self.busy || target.as_ref().is_some_and(|t| !bin.inventory.as_ref().is_some_and(|v| t.available(v))) {
            return;
        }
        bin.success = None;
        if self.demo {
            if let Some(t) = target {
                self.sample_trash.restore(&t, &mut self.boards);
                crate::smart::resolve(&mut self.boards, true);
                bin.inventory = Some(self.sample_trash.list(&self.boards));
                bin.success = Some(t.success());
                self.select_board(self.board);
            }
            return;
        }
        self.refresh_after(
            move |socket| {
                let result = target.as_ref().map(|t| t.restore(socket)).transpose();
                Ok((target, result, list(socket)))
            },
            |s, tx, (target, result, inventory), fresh| {
                let Some(Studio::Trash(bin)) = &mut s.studio else { return };
                tx.focus("trash-refresh", tx.focus_visible());
                let error = inventory.as_ref().err().cloned();
                bin.inventory = inventory.ok();
                if let Err(e) = result {
                    s.message = e;
                } else if !fresh || error.is_some() {
                    let scope = match (fresh, error.is_some()) {
                        (false, true) => "the library and Trash",
                        (false, false) => "the library",
                        _ => "Trash",
                    };
                    let prefix = target.map_or_else(String::new, |t| format!("{}. ", t.success()));
                    s.message = format!("{prefix}Couldn’t refresh {scope}. {}", error.unwrap_or_default());
                } else if let Some(t) = target {
                    if bin.inventory.as_ref().is_some_and(|v| t.confirmed(&s.boards, v)) {
                        bin.success = Some(t.success());
                    } else {
                        s.message = "Couldn’t verify the restore in the refreshed library and Trash.".into();
                    }
                }
            },
        );
    }
}

fn section(k: Theme, name: &str, count: usize) -> El {
    row().w_full().center_y().gap(8.).pb(8.).border_sides([0., 0., 1., 0.], k.line).child(label(name, "heading", k.ink)).child(label(
        count.to_string(),
        "body",
        k.soft,
    ))
}

fn entry(k: Theme, target: Target, busy: bool) -> El {
    let (key, name, title, detail, deleted, reason) = match &target {
        Target::Board(b) => (
            format!("trash-restore-board-{}", b.slug),
            format!("Restore board {}", b.slug),
            if b.title.is_empty() { &b.slug } else { &b.title },
            format!("{}  ·  {}", b.slug, snapshots::counts(b.items, b.flows)),
            b.deleted_at,
            if b.conflict {
                Some("Slug already exists")
            } else if !b.restorable {
                Some("Damaged record")
            } else {
                None
            },
        ),
        Target::Save(i) => (
            format!("trash-restore-save-{}:{}", i.board, i.id),
            format!("Restore save {} to {}", i.id, i.board),
            if i.title.is_empty() { &i.id } else { &i.title },
            [i.kind.as_str(), &i.board, &i.id].into_iter().filter(|v| !v.is_empty()).collect::<Vec<_>>().join("  ·  "),
            i.deleted_at,
            if i.conflict {
                Some("Target board missing or ID exists")
            } else if !i.restorable && i.kind.is_empty() {
                Some("Damaged record")
            } else if !i.restorable {
                Some("Restore newer steps first")
            } else {
                None
            },
        ),
    };
    let time = if deleted == 0 { "Unknown date".into() } else { snapshots::timestamp(deleted) };
    let line = row()
        .w_full()
        .center_y()
        .gap(20.)
        .py(12.)
        .child(col().grow(1.).min_w(0.).gap(4.).child(label(title, "label", k.ink).truncate()).child(label(detail, "caption", k.soft).wrap()))
        .child(label(time, "caption", k.soft).w(164.));
    let control = if let Some(reason) = reason {
        label(reason, "body", k.soft).max_w(168.).wrap().role("status")
    } else {
        button(k, key, "Restore", false, move |s, _| {
            s.reload_trash(Some(target.clone()));
        })
        .label(name)
        .disabled(busy)
        .border(1., k.strong)
    };
    line.child(row().w(168.).justify_end().child(control))
}

pub fn view(s: &Pour, bin: &Bin, k: Theme, width: f32, height: f32) -> El {
    let width = (width - 48.).min(836.);
    let mut header = row().w_full().center_y().gap(24.).child(label("Trash", "title", k.ink)).child(el().grow(1.));
    if s.demo {
        header = header.child(label("Sample library", "caption", k.soft));
    } else {
        header = header.child(link(k, "trash-refresh", "Refresh", false, |s, _| s.reload_trash(None)).disabled(s.busy));
    }
    let mut panel = col()
        .key("trash-studio")
        .role("dialog")
        .label("Trash")
        .modal_tx(true, |s: &mut Pour, tx: &mut Tx| {
            s.close_studio();
            tx.instant()
        })
        .focus_return(&bin.trigger)
        .w(width)
        .max_h(height - 48.)
        .gap(20.)
        .px(32.)
        .py(24.)
        .radius(shared("radius", "panel"))
        .fill(k.raised)
        .border(1., k.strong)
        .child(header.child(link(k, "trash-close", "Close", true, |s, _| s.close_studio()).autofocus().disabled(s.busy)));
    if let Some(inventory) = &bin.inventory {
        let reserve = if s.busy || !s.message.is_empty() || bin.success.is_some() { 212. } else { 152. };
        let mut body = col().key("trash-list").w_full().max_h(height - reserve).scroll(ScrollSpec::default()).child(section(
            k,
            "Trashed Boards",
            inventory.boards.len(),
        ));
        if inventory.boards.is_empty() {
            body = body.child(label("No trashed boards", "body", k.soft).py(12.));
        }
        for b in &inventory.boards {
            body = body.child(entry(k, Target::Board(b.clone()), s.busy));
        }
        body = body.child(section(k, "Trashed Saves", inventory.items.len()).mt(16.));
        if inventory.items.is_empty() {
            body = body.child(label("No trashed saves", "body", k.soft).py(12.));
        }
        for i in &inventory.items {
            body = body.child(entry(k, Target::Save(i.clone()), s.busy));
        }
        panel = panel.child(body);
    }
    if s.busy {
        panel = panel.child(label("Checking Trash…", "body", k.soft).role("status"));
    } else if !s.message.is_empty() {
        panel = panel.child(label(&s.message, "body", k.danger).max_w(width - 64.).wrap().role("alert"));
    } else if let Some(success) = &bin.success {
        panel = panel.child(label(success, "body", k.ink).role("status"));
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel)
}
