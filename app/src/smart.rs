use crate::{
    MOODS, Pick, Pour,
    brand::*,
    library::{self, Board, Item, Smart},
    view::{field_rule, filter_button},
};
use rune::{El, TextEdit, col, row, text_input};

#[derive(Default)]
pub struct Criteria {
    color: TextEdit,
    mood: &'static str,
    kind: &'static str,
}

impl Smart {
    fn rules(&self) -> [(&'static str, &str); 6] {
        [("Mood", &self.mood), ("Tag", &self.tag), ("Section", &self.section), ("Color", &self.color), ("Kind", &self.kind), ("Query", &self.query)]
    }

    pub fn description(&self) -> String {
        let mut summary = vec!["Smart".to_string()];
        for (label, value) in self.rules().into_iter().filter(|(_, v)| !v.is_empty()) {
            let value = MOODS.iter().find(|(id, _)| label == "Mood" && *id == value).map_or(value, |(_, title)| title);
            summary.push(format!("{label}: {value}"));
        }
        summary.join("  ·  ")
    }

    fn matches(&self, item: &Item) -> bool {
        (self.kind.is_empty() || self.kind == item.kind)
            && (self.section.is_empty() || self.section == item.section)
            && (self.tag.is_empty() || item.tags.contains(&self.tag))
            && (self.mood.is_empty() || item.matches_mood(&self.mood))
            && self.color.split(',').filter(|s| !s.is_empty()).all(|color| item.matches("", rune::hex(color.trim())))
    }
}

pub fn resolve(boards: &mut [Board], demo: bool) {
    for index in 0..boards.len() {
        let Some(spec) = boards[index].smart.as_ref() else { continue };
        let mut sources = boards
            .iter()
            .enumerate()
            .filter(|(_, b)| !b.smart())
            .flat_map(|(b, board)| board.items.iter().enumerate().map(move |(i, item)| (Pick { b, i, remote: false }, item)));
        if demo {
            let items = sources.filter(|(_, item)| spec.matches(item)).map(|(p, it)| Item { original: Some(p), ..it.clone() }).collect();
            let mut flows = Vec::new();
            if spec.kind == "flow" || spec.kind.is_empty() {
                for board in boards.iter().filter(|b| !b.smart()) {
                    for flow in &board.flows {
                        let palette = flow
                            .steps
                            .iter()
                            .filter_map(|step| board.items.iter().find(|it| it.id == step.item_id))
                            .flat_map(|it| it.palette.iter().cloned())
                            .collect();
                        if spec.matches(&Item { kind: "flow".into(), tags: flow.tags.clone(), palette, ..Default::default() }) {
                            flows.push(flow.clone());
                        }
                    }
                }
            }
            boards[index].items = items;
            boards[index].flows = flows;
        } else {
            let mut origins = vec![];
            for item in &boards[index].items {
                let origin = sources.find(|(p, it)| {
                    it.id == item.id
                        && it.hash == item.hash
                        && it.title == item.title
                        && it.tags == item.tags
                        && it.section == item.section
                        && (spec.query.is_empty()
                            || format!(
                                "{} {} {} {} {} {} {} {}",
                                it.title,
                                it.note,
                                it.author,
                                it.section,
                                it.source_url,
                                it.tags.join(" "),
                                boards[p.b].slug,
                                it.id
                            )
                            .to_ascii_lowercase()
                            .contains(&spec.query.to_ascii_lowercase()))
                });
                origins.push(origin.map(|(p, it)| (p, it.pixels.clone(), it.width, it.height)));
            }
            for (item, origin) in boards[index].items.iter_mut().zip(origins) {
                if let Some((pick, pixels, width, height)) = origin {
                    item.original = Some(pick);
                    item.pixels = pixels;
                    item.width = width;
                    item.height = height;
                }
            }
        }
    }
}

impl Pour {
    pub fn read_only(&self) -> bool {
        self.board.and_then(|b| self.boards.get(b)).is_some_and(Board::smart) || self.viewing_smart_flow()
    }

    pub fn viewing_smart_flow(&self) -> bool {
        self.page == 2 && self.current_flow().is_some_and(|(b, _)| self.boards[b].smart())
    }

    pub fn create_smart(&mut self, slug: String, title: String) {
        let spec = Smart {
            color: self.criteria.color.text.trim().to_owned(),
            mood: self.criteria.mood.into(),
            kind: self.criteria.kind.into(),
            section: self.note_section.text.trim().to_owned(),
            tag: self.tags.text.trim().to_owned(),
            ..Default::default()
        };
        if self.boards.iter().any(|b| b.slug == slug) {
            self.message = "That board name is taken".into();
            return;
        }
        if !spec.color.is_empty() && spec.color.split(',').map(str::trim).any(|v| !v.starts_with('#') || v.len() != 7 || rune::hex(v).is_none()) {
            self.message = "Use colors like #cc7744, separated by commas".into();
            return;
        }
        if title.starts_with("--") || spec.rules().iter().any(|(_, value)| value.starts_with("--")) {
            self.message = "Names and rules can’t start with --".into();
            return;
        }
        if self.demo {
            self.boards.push(Board { title, slug, smart: Some(spec), ..Default::default() });
            resolve(&mut self.boards, true);
            self.board_created(self.boards.len() - 1);
            return;
        }
        self.update_library(
            move |socket| {
                let mut args = vec!["board".into(), "create".into(), slug.clone(), "--smart".into(), "--title".into(), title];
                for (name, value) in spec.rules().into_iter().filter(|(_, value)| !value.is_empty()) {
                    args.extend([format!("--{}", name.to_ascii_lowercase()), value.into()]);
                }
                args.push("--dry-run".into());
                let preview = library::command(socket, &args)?;
                if preview["dry_run"] != true
                    || preview["changed"] != true
                    || preview["board"]["slug"] != slug
                    || serde_json::from_value::<Smart>(preview["board"]["smart"].clone()).ok().as_ref() != Some(&spec)
                {
                    return Err("Couldn’t confirm every rule. Check the board name and Pour version.".into());
                }
                args.pop();
                library::command(socket, &args)?;
                Ok((slug, spec))
            },
            |s, _, (slug, spec)| {
                if let Some(b) = s.boards.iter().position(|b| b.slug == slug && b.smart.as_ref() == Some(&spec)) {
                    s.board_created(b);
                } else {
                    s.message = "Couldn’t confirm the smart board".into();
                }
            },
        );
    }
}

pub fn fields(s: &Pour, k: Theme) -> El {
    let mut form = col().w_full().gap(16.);
    for (name, mood, choices) in
        [("Mood", true, MOODS.as_slice()), ("Kind", false, &[("save", "Save"), ("note", "Note"), ("flow", "Flow"), ("styleguide", "Style guide")])]
    {
        let mut options = row().w_full().center_y().gap(2.).child(label(name, "caption", k.soft).w(64.));
        for &(id, title) in choices {
            let active = (if mood { s.criteria.mood } else { s.criteria.kind }) == id;
            let key = format!("smart-{}-{id}", name.to_ascii_lowercase());
            options = options.child(filter_button(k, key, title, active, move |s, _| {
                let field = if mood { &mut s.criteria.mood } else { &mut s.criteria.kind };
                *field = if active { "" } else { id };
                s.message.clear();
            }));
        }
        form = form.child(options);
    }
    let field = |edit: &TextEdit, key: &'static str, title: &'static str, hint: &'static str, bind: fn(&mut Pour) -> &mut TextEdit| {
        let input = text_input(edit, font("body"))
            .key(key)
            .label(title)
            .placeholder(hint, k.soft)
            .single_line()
            .color(k.ink)
            .selection_color(k.selected)
            .grow(1.)
            .min_w(0.)
            .h(36.)
            .on_edit(bind)
            .on_input_change(|s: &mut Pour, _| s.message.clear())
            .on_submit(|s: &mut Pour, _| s.submit());
        row().w_full().center_y().gap(12.).child(label(title, "caption", k.soft).w(64.)).child(field_rule(input, s, k, key, false))
    };
    form.child(field(&s.criteria.color, "smart-color", "Color", "#rrggbb", |s| &mut s.criteria.color))
        .child(field(&s.tags, "smart-tag", "Tag", "", |s| &mut s.tags))
        .child(field(&s.note_section, "smart-section", "Section", "", |s| &mut s.note_section))
}
