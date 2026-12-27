use crate::{
    Pick, Pour,
    brand::*,
    library::{self, Board, Item},
    smart,
    studio::Studio,
    view::{action, button, field_rule, image, link},
};
use rune::{El, Key, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};

#[derive(Clone, Copy, PartialEq)]
enum Field {
    Tag,
    Section,
}

impl Field {
    fn command(self) -> &'static str {
        match self {
            Self::Tag => "tag",
            Self::Section => "section",
        }
    }

    fn values(self, item: &Item) -> &[String] {
        match self {
            Self::Tag => &item.tags,
            Self::Section => std::slice::from_ref(&item.section),
        }
    }
}

#[derive(Deserialize)]
struct Term {
    #[serde(alias = "tag", alias = "section")]
    name: String,
    count: usize,
    #[serde(skip)]
    picture: Option<Pick>,
}

#[derive(Deserialize, PartialEq)]
struct Impact {
    items_updated: usize,
    boards_updated: usize,
}

struct Rename {
    field: Field,
    old: String,
    name: TextEdit,
    preview: Option<Impact>,
}

pub struct Manager {
    pub trigger: String,
    tags: Vec<Term>,
    sections: Vec<Term>,
    edit: Option<Rename>,
    writable: bool,
}

fn list(socket: &Path, field: Field) -> Option<Vec<Term>> {
    let cmd = field.command();
    let mut result = library::request(socket, &[cmd, "list"])?;
    serde_json::from_value(result[format!("{cmd}s")].take()).ok()
}

fn terms(boards: &[Board], field: Field, live: Option<Vec<Term>>) -> Vec<Term> {
    let mut by_name = HashMap::new();
    for (b, board) in boards.iter().enumerate().filter(|(_, board)| !board.smart()) {
        for (i, item) in board.items.iter().enumerate() {
            let values = field.values(item);
            for (n, name) in values.iter().enumerate() {
                if name.is_empty() || values[..n].contains(name) {
                    continue;
                }
                let entry = by_name.entry(name.as_str()).or_insert_with(|| Term { name: name.clone(), count: 0, picture: None });
                entry.count += 1;
                if (entry.picture.is_none() || entry.count == n + 1) && (item.pixels.is_some() || item.kind == "note") {
                    entry.picture = Some(Pick { b, i, remote: false });
                }
            }
        }
    }
    if let Some(mut rows) = live {
        for term in &mut rows {
            term.picture = by_name.get(term.name.as_str()).and_then(|row| row.picture);
        }
        return rows;
    }
    let mut rows = by_name.into_values().collect::<Vec<_>>();
    rows.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));
    rows
}

fn rename(socket: &Path, field: Field, old: &str, name: &str, dry: bool) -> Result<Impact, String> {
    let mut args = vec![field.command(), "rename", old, name];
    if dry {
        args.push("--dry-run");
    }
    let reply = library::call(socket, &args)?;
    if reply["dry_run"] != dry || reply["changed"] != true {
        return Err("No changes found. Reopen tags and sections.".into());
    }
    serde_json::from_value(reply).map_err(|_| "Couldn’t confirm the rename.".into())
}

fn sample_rename(boards: &mut [Board], field: Field, old: &str, name: &str, dry: bool) -> Impact {
    let mut impact = Impact { items_updated: 0, boards_updated: 0 };
    for board in boards.iter_mut().filter(|board| !board.smart()) {
        let before = impact.items_updated;
        for item in &mut board.items {
            if !field.values(item).iter().any(|v| v == old) {
                continue;
            }
            impact.items_updated += 1;
            if !dry {
                match field {
                    Field::Tag => {
                        let mut merged = false;
                        item.tags.retain_mut(|tag| {
                            if tag != old && tag != name {
                                return true;
                            }
                            name.clone_into(tag);
                            !std::mem::replace(&mut merged, true)
                        });
                    }
                    Field::Section => name.clone_into(&mut item.section),
                }
            }
        }
        impact.boards_updated += usize::from(impact.items_updated > before);
    }
    impact
}

impl Pour {
    pub fn open_taxonomy(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.start_studio(Studio::Taxonomy(Box::new(Manager {
            trigger: trigger.into(),
            tags: vec![],
            sections: vec![],
            edit: None,
            writable: self.scene,
        })));
        if self.demo {
            self.set_terms(None, None);
        } else {
            self.studio_request(
                |socket| Ok((list(socket, Field::Tag), list(socket, Field::Section))),
                |s, (tags, sections)| {
                    s.manager().writable = tags.is_some() && sections.is_some();
                    s.set_terms(tags, sections);
                },
            );
        }
    }

    fn manager(&mut self) -> &mut Manager {
        let Some(Studio::Taxonomy(t)) = &mut self.studio else { unreachable!() };
        t
    }

    fn set_terms(&mut self, tags: Option<Vec<Term>>, sections: Option<Vec<Term>>) {
        let tags = terms(&self.boards, Field::Tag, tags);
        let sections = terms(&self.boards, Field::Section, sections);
        let manager = self.manager();
        manager.tags = tags;
        manager.sections = sections;
        manager.edit = None;
    }

    fn filter_term(&mut self, field: Field, name: String, tx: &mut Tx) {
        self.go(0);
        self.select_board(None);
        match field {
            Field::Tag => self.tag = Some(name),
            Field::Section => self.section = Some(name),
        }
        self.apply_filters();
        tx.scroll_to_instant("wall-scroll", 0., 0.);
    }

    fn begin_rename(&mut self, field: Field, old: &str, tx: &mut Tx) {
        if !self.manager().writable {
            self.message = "Connect to an updated Pour daemon to rename tags and sections.".into();
            return;
        }
        self.message.clear();
        self.manager().edit = Some(Rename { field, old: old.into(), name: TextEdit::new(""), preview: None });
        tx.focus("taxonomy-name", true);
        tx.scroll_into_view("taxonomy-editor");
    }

    fn submit_rename(&mut self, tx: &mut Tx) {
        if self.busy {
            return;
        }
        let Some(edit) = &mut self.manager().edit else { return };
        let (field, old, name) = (edit.field, edit.old.clone(), edit.name.text.trim().to_owned());
        if name.is_empty() || name.starts_with("--") || name == old {
            return;
        }
        let plan = edit.preview.take();
        let dry = plan.is_none();
        if self.scene {
            let impact = sample_rename(&mut self.boards, field, &old, &name, dry);
            if dry {
                self.show_impact(tx, impact);
            } else {
                smart::resolve(&mut self.boards, true);
                self.clear_search();
                self.sections.take();
                self.finish_rename(&name, tx);
            }
        } else if dry {
            self.studio_request_tx(move |socket| rename(socket, field, &old, &name, true), Self::show_impact);
        } else {
            let target = name.clone();
            self.update_library(
                move |socket| {
                    if Some(rename(socket, field, &old, &target, true)?) != plan {
                        return Err("The library changed. Preview the rename again.".into());
                    }
                    rename(socket, field, &old, &target, false)
                },
                move |s, tx, _| s.finish_rename(&name, tx),
            );
        }
    }

    fn show_impact(&mut self, tx: &mut Tx, impact: Impact) {
        if let Some(edit) = &mut self.manager().edit {
            edit.preview = Some(impact);
            tx.focus("taxonomy-confirm", true);
        }
    }

    fn finish_rename(&mut self, name: &str, tx: &mut Tx) {
        let field = self.manager().edit.as_ref().unwrap().field;
        self.set_terms(None, None);
        self.message = format!("Renamed to {name}");
        let key = format!("taxonomy-{}-{name}", field.command());
        tx.scroll_into_view(&key);
        tx.focus(key, true);
    }
}

fn editor(s: &Pour, edit: &Rename, terms: &[Term], k: Theme) -> El {
    let name = edit.name.text.trim();
    let invalid = name.starts_with("--") || (!edit.name.text.is_empty() && name.is_empty());
    let mut content = col().key("taxonomy-editor").w_full().gap(8.).pb(12.);
    if let Some(plan) = &edit.preview {
        let (n, m) = (plan.items_updated, plan.boards_updated);
        let saves = if n == 1 { "save" } else { "saves" };
        let boards = if m == 1 { "board" } else { "boards" };
        let title =
            if terms.iter().any(|term| term.name == name) { format!("Merge {} into {name}", edit.old) } else { format!("{} → {name}", edit.old) };
        content = content
            .child(label(title, "heading", k.ink).w_full().truncate())
            .child(label(format!("Updates {n} {saves} across {m} {boards}"), "body", k.soft).role("status"));
    } else {
        let input = text_input(&edit.name, font("body"))
            .key("taxonomy-name")
            .label("New name")
            .placeholder("New name", k.soft)
            .color(k.ink)
            .selection_color(k.selected)
            .single_line()
            .w_full()
            .h(36.)
            .disabled(s.busy)
            .on_edit(|s: &mut Pour| &mut s.manager().edit.as_mut().unwrap().name)
            .on_key_preview(|s: &mut Pour, e, tx| {
                if e.key != Key::Enter {
                    return false;
                }
                s.submit_rename(tx);
                tx.instant();
                true
            });
        content = content.child(label(format!("Rename {}", edit.old), "label", k.ink).w_full().truncate()).child(field_rule(
            input,
            s,
            k,
            "taxonomy-name",
            invalid,
        ));
        if invalid {
            content = content.child(label("Enter a name that doesn’t start with --.", "caption", k.danger).role("alert"));
        }
    }
    let (key, title) = if edit.preview.is_some() { ("taxonomy-confirm", "Confirm rename") } else { ("taxonomy-preview", "Preview rename") };
    let disabled = s.busy || invalid || name.is_empty() || name == edit.old;
    content.child(
        row().w_full().center_y().gap(16.).child(button(k, key, title, !disabled, Pour::submit_rename).disabled(disabled)).child(
            link(k, "taxonomy-cancel", "Cancel", false, |s, tx| {
                if let Some(edit) = s.manager().edit.take() {
                    tx.focus(format!("rename-{}-{}", edit.field.command(), edit.old), true);
                }
                s.message.clear();
            })
            .disabled(s.busy),
        ),
    )
}

fn column(s: &Pour, t: &Manager, field: Field, k: Theme, w: f32, h: f32) -> El {
    let (title, terms) = match field {
        Field::Tag => ("Tags", &t.tags),
        Field::Section => ("Sections", &t.sections),
    };
    let mut list =
        col().key(format!("taxonomy-{}", title.to_lowercase())).label(title).w(w).h(h - 64.).px(4.).py(8.).gap(8.).scroll(ScrollSpec::default());
    if terms.is_empty() {
        let msg = if s.busy { "Loading…".into() } else { format!("No {} yet.", title.to_lowercase()) };
        list = list.child(label(msg, "body", k.soft));
    }
    for term in terms {
        if let Some(edit) = t.edit.as_ref().filter(|e| e.field == field && e.old == term.name) {
            list = list.child(editor(s, edit, terms, k));
            continue;
        }
        let name = term.name.clone();
        let key = format!("{}-{name}", field.command());
        let count = format!("{} {}", term.count, if term.count == 1 { "save" } else { "saves" });
        let mut filter =
            action(format!("taxonomy-{key}"), format!("Filter by {name} · {count}"), move |s, tx| s.filter_term(field, name.clone(), tx))
                .grow(1.)
                .min_w(0.)
                .h(52.)
                .justify_start()
                .gap(16.)
                .hover_fill(k.tint)
                .press_fill(k.pressed)
                .disabled(s.busy);
        let thumb = term.picture.map_or_else(|| el().size(40., 40.).fill(k.tint), |p| image(s.item(p), 40., 40., k));
        filter = filter
            .child(thumb.a11y_hidden())
            .child(label(&term.name, "label", k.ink).min_w(0.).grow(1.).truncate().a11y_hidden())
            .child(label(count, "body", k.soft).a11y_hidden());
        let old = term.name.clone();
        list = list.child(
            row().w_full().gap(32.).center_y().child(filter).child(
                link(k, format!("rename-{key}"), "Rename", false, move |s, tx| s.begin_rename(field, &old, tx))
                    .label(format!("Rename {} {}", field.command(), term.name))
                    .disabled(s.busy),
            ),
        );
    }
    col()
        .w(w)
        .h(h)
        .child(row().w_full().h(56.).px(4.).center_y().border_sides([0., 0., 1., 0.], k.line).child(label(title, "heading", k.ink)))
        .child(list)
}

pub fn view(s: &Pour, t: &Manager, k: Theme, width: f32, height: f32) -> El {
    let gap = if width >= 960. { 96. } else { 48. };
    let w = (width - gap) * 0.5;
    row().w(width).h(height).gap(gap).child(column(s, t, Field::Tag, k, w, height)).child(column(s, t, Field::Section, k, w, height))
}
