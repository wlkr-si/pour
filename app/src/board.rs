use crate::{
    Pour,
    brand::*,
    library,
    studio::Studio,
    view::{button, field_rule},
};
use rune::{El, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use std::path::Path;

pub struct Editor {
    original: String,
    title: TextEdit,
    description: TextEdit,
    tags: TextEdit,
    slug: TextEdit,
    confirming: bool,
}

impl Editor {
    fn error(&self) -> Option<(&'static str, &'static str)> {
        if self.title.text.trim().is_empty() {
            return Some(("edit-board-title", "Give the board a title."));
        }
        if !library::valid_name(&self.slug.text) {
            return Some(("edit-board-slug", "Use 1–64 lowercase letters, digits or underscores. Hyphens go inside the slug."));
        }
        for (key, field) in [("edit-board-title", &self.title), ("edit-board-description", &self.description)] {
            if field.text.trim().starts_with("--") {
                return Some((key, "Text can’t start with a command flag."));
            }
        }
        if self.tags.text.split(',').map(str::trim).any(|s| s.starts_with("--")) {
            return Some(("edit-board-tags", "Text can’t start with a command flag."));
        }
        None
    }
}

struct Edit {
    old: String,
    slug: String,
    title: String,
    description: String,
    tags: Vec<String>,
}

impl Edit {
    fn send(&self, socket: &Path, dry: bool) -> Result<(), String> {
        let tags = self.tags.join(",");
        let mut args = vec!["board", "edit", &self.old, "--title", &self.title, "--description", &self.description, "--tags", &tags];
        if self.slug != self.old {
            args.extend(["--rename", &self.slug]);
        }
        if dry {
            args.push("--dry-run");
        }
        let reply = library::call(socket, &args).map_err(|e| library::feature_error(e, "edit boards"))?;
        let board = &reply["board"];
        if reply["dry_run"] != dry
            || (dry && reply["changed"] != true)
            || board["slug"] != self.slug
            || board["title"] != self.title
            || board["description"] != self.description
            || board["tags"] != serde_json::json!(self.tags)
        {
            return Err("Couldn’t confirm the board edit. Refresh the library before retrying.".into());
        }
        Ok(())
    }
}

impl Pour {
    pub fn editable_board(&self) -> Option<usize> {
        self.active_board().filter(|_| !self.selection.is_some_and(|p| p.remote))
    }

    pub fn open_board_editor(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let Some(b) = self.editable_board() else { return };
        let board = &self.boards[b];
        self.field_focus = None;
        self.start_studio(
            trigger,
            Studio::Board(Box::new(Editor {
                original: board.slug.clone(),
                title: TextEdit::new(&board.title),
                description: TextEdit::new(&board.description),
                tags: TextEdit::new(board.tags.join(", ")),
                slug: TextEdit::new(&board.slug),
                confirming: false,
            })),
        );
    }

    fn board_editor(&mut self) -> &mut Editor {
        let Some(Studio::Board(editor)) = &mut self.studio else { unreachable!() };
        editor
    }

    fn confirm_rename(&mut self, tx: &mut Tx) {
        self.board_editor().confirming = true;
        tx.scroll_into_view("confirm-rename");
        tx.focus("edit-board-cancel", true);
    }

    fn submit_board(&mut self, confirm: bool, tx: &mut Tx) {
        let Some(Studio::Board(editor)) = &mut self.studio else { return };
        if self.busy || editor.error().is_some() || editor.confirming != confirm {
            return;
        }
        let edit = Edit {
            old: editor.original.clone(),
            slug: editor.slug.text.clone(),
            title: editor.title.text.trim().into(),
            description: editor.description.text.trim().into(),
            tags: editor.tags.text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect(),
        };
        let rename = edit.old != edit.slug;
        editor.confirming = false;
        self.message.clear();
        if self.demo {
            if rename && self.boards.iter().any(|b| b.slug == edit.slug) {
                self.message = "Another board already uses that slug.".into();
                return;
            }
            if rename && !confirm {
                self.confirm_rename(tx);
                return;
            }
            let Some(board) = self.boards.iter_mut().find(|b| b.slug == edit.old) else { return };
            board.slug.clone_from(&edit.slug);
            board.title = edit.title;
            board.description = edit.description;
            board.tags = edit.tags;
            if rename {
                self.sample_snapshots.rename(&edit.old, &edit.slug);
                for pin in &mut self.sample_profile.pinned_boards {
                    if *pin == edit.old {
                        pin.clone_from(&edit.slug);
                    }
                }
            }
            self.board_edited(&edit.slug, rename, tx);
        } else if rename && !confirm {
            self.studio_request_tx(move |socket| edit.send(socket, true), |s, tx, ()| s.confirm_rename(tx));
        } else {
            self.refresh_after(
                move |socket| edit.send(socket, false).map(|_| edit.slug),
                move |s, tx, slug, fresh| {
                    if fresh {
                        s.board_edited(&slug, rename, tx);
                    } else {
                        s.close_studio();
                        s.message = "Board saved. Couldn’t refresh the library.".into();
                    }
                },
            );
        }
    }

    fn board_edited(&mut self, slug: &str, rename: bool, tx: &mut Tx) {
        self.go(0);
        let board = self.boards.iter().position(|b| b.slug == slug);
        self.select_board(board);
        tx.scroll_to_instant("wall-scroll", 0., 0.);
        self.message = if board.is_none() {
            "Board saved. Refresh the library to see it."
        } else if rename {
            "Board renamed"
        } else {
            "Board saved"
        }
        .into();
    }
}

pub fn view(s: &Pour, editor: &Editor, k: Theme, height: f32) -> El {
    let error = editor.error();
    let field = |key: &'static str, title: &'static str, value: &TextEdit, bind: fn(&mut Editor) -> &mut TextEdit| {
        let mut input = text_input(value, font("body"))
            .key(key)
            .label(title)
            .w_full()
            .color(k.ink)
            .selection_color(k.selected)
            .on_edit(move |s: &mut Pour| bind(s.board_editor()))
            .on_input_change(|s: &mut Pour, tx| {
                s.message.clear();
                s.board_editor().confirming = false;
                tx.instant();
            })
            .disabled(s.busy);
        if key == "edit-board-description" {
            input = input.h(60.).return_inserts_newline(true).indent_with_tab(false);
        } else {
            input = input.h(36.).single_line().on_submit(|s: &mut Pour, tx| s.submit_board(false, tx));
        }
        if key == "edit-board-title" {
            input = input.autofocus();
        }
        let invalid = error.is_some_and(|(field, _)| field == key);
        col().w_full().gap(4.).child(label(title, "caption", k.soft)).child(field_rule(input, s, k, key, invalid))
    };
    let mut panel = col()
        .key("edit-board-modal")
        .role("dialog")
        .label("Edit board")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.close_studio();
            tx.instant()
        })
        .focus_return(&s.layer_trigger)
        .w(shared("dialog", "width"))
        .max_h(height - 32.)
        .scroll(ScrollSpec::default())
        .px(shared("dialog", "padding"))
        .py(shared("dialog", "padding"))
        .gap(if height < 600. { 12. } else { 16. })
        .fill(k.raised)
        .border(1., k.strong)
        .radius(shared("radius", "panel"))
        .child(label("Edit board", "heading", k.ink))
        .child(field("edit-board-title", "Title", &editor.title, |e| &mut e.title))
        .child(field("edit-board-description", "Description", &editor.description, |e| &mut e.description))
        .child(field("edit-board-tags", "Tags, separated by commas", &editor.tags, |e| &mut e.tags))
        .child(field("edit-board-slug", "Slug", &editor.slug, |e| &mut e.slug));
    let confirm = editor.confirming;
    if let Some(message) = error.map(|(_, text)| text).or_else(|| (!s.message.is_empty()).then_some(&s.message)) {
        panel = panel.child(label(message, "body", k.danger).role("alert").max_w(350.).wrap());
    } else if confirm {
        panel = panel.child(label("Renames board, snapshots, and pinned links", "body", k.soft).role("status").max_w(350.).wrap());
    }
    let (key, name) = if confirm {
        ("confirm-rename", "Confirm rename")
    } else if editor.slug.text != editor.original {
        ("edit-board-save", "Review rename")
    } else {
        ("edit-board-save", "Save changes")
    };
    let actions =
        row().w_full().gap(8.).justify_end().child(button(k, "edit-board-cancel", "Cancel", false, |s, _| s.close_studio()).disabled(s.busy)).child(
            button(k, key, if s.busy { "Working…" } else { name }, true, move |s, tx| s.submit_board(confirm, tx))
                .disabled(s.busy || error.is_some()),
        );
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel.child(actions))
}
