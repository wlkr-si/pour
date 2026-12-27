use crate::{
    MOODS, Pick, Pour,
    brand::*,
    library::{self, Board, Flow, Item, Smart},
    view::{field_rule, filter_button},
};
use rune::{El, TextEdit, col, row, text_input};

#[derive(Default)]
pub struct Criteria {
    color: TextEdit,
    camera: TextEdit,
    min_width: TextEdit,
    orientation: &'static str,
    mood: &'static str,
    kind: &'static str,
}

impl Smart {
    pub fn rules(&self) -> [(&'static str, &str); 8] {
        [
            ("Mood", &self.mood),
            ("Tag", &self.tag),
            ("Section", &self.section),
            ("Color", &self.color),
            ("Kind", &self.kind),
            ("Query", &self.query),
            ("Orientation", &self.orientation),
            ("Camera", &self.camera),
        ]
    }

    pub fn add_rules(&self, args: &mut Vec<String>) {
        for (name, value) in self.rules().into_iter().filter(|(_, value)| !value.is_empty()) {
            args.extend([format!("--{}", name.to_ascii_lowercase()), value.into()]);
        }
        if self.min_width > 0 {
            args.extend(["--min-width".into(), self.min_width.to_string()]);
        }
    }

    pub fn description(&self) -> String {
        let mut summary = vec!["Smart".to_string()];
        for (label, value) in self.rules().into_iter().filter(|(_, v)| !v.is_empty()) {
            let value = MOODS.iter().find(|(id, _)| label == "Mood" && *id == value).map_or(value, |(_, title)| title);
            summary.push(format!("{label}: {value}"));
        }
        if self.min_width > 0 {
            summary.push(format!("Min width: {} px", self.min_width));
        }
        summary.join("  ·  ")
    }

    fn matches_metadata(&self, item: &Item) -> bool {
        item.width >= self.min_width
            && (self.orientation.is_empty() || crate::search::oriented(item, &self.orientation))
            && (self.camera.is_empty()
                || item.exif.as_ref().is_some_and(|exif| {
                    let camera = exif.search_text();
                    let query = self.camera.trim().to_lowercase();
                    if self.ranked { query.split_whitespace().all(|term| camera.contains(term)) } else { camera.contains(&query) }
                }))
    }

    pub fn matches(&self, item: &Item) -> bool {
        (self.kind.is_empty() || self.kind == item.kind)
            && self.matches_metadata(item)
            && (self.section.is_empty() || self.section == item.section)
            && (self.tag.is_empty() || item.tags.contains(&self.tag))
            && (self.mood.is_empty() || item.matches_mood(&self.mood))
            && self.color.split(',').filter(|s| !s.is_empty()).all(|color| item.matches("", rune::hex(color.trim())))
    }

    pub fn demo_matches(&self, boards: &[Board]) -> (Vec<Item>, Vec<Flow>) {
        let mut items = Vec::new();
        let mut flows = Vec::new();
        let query = self.query.to_lowercase();
        for (b, board) in boards.iter().enumerate().filter(|(_, b)| !b.smart()) {
            let score = |it: &Item| self.matches(it).then(|| crate::search::rank(it, &board.slug, &query)).flatten();
            for (i, it) in board.items.iter().enumerate() {
                if let Some(rank) = score(it) {
                    let pick = Pick { b, i, remote: false };
                    items.push((rank, Item { original: Some(pick), ..it.clone() }));
                }
            }
            if self.kind == "flow" || self.kind.is_empty() {
                for flow in &board.flows {
                    let palette = flow
                        .steps
                        .iter()
                        .filter_map(|step| board.items.iter().find(|it| it.id == step.item_id))
                        .flat_map(|it| it.palette.iter().cloned())
                        .collect();
                    let item = Item {
                        id: flow.id.clone(),
                        title: flow.title.clone(),
                        kind: "flow".into(),
                        tags: flow.tags.clone(),
                        palette,
                        ..Default::default()
                    };
                    if let Some(rank) = score(&item) {
                        flows.push((rank, flow.clone()));
                    }
                }
            }
        }
        items.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
        flows.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
        (items.into_iter().map(|(_, it)| it).collect(), flows.into_iter().map(|(_, flow)| flow).collect())
    }
}

pub fn resolve(boards: &mut [Board], demo: bool) {
    let mut sources = std::collections::HashMap::<String, Vec<Pick>>::new();
    if !demo && boards.iter().any(Board::smart) {
        for (b, board) in boards.iter().enumerate().filter(|(_, b)| !b.smart()) {
            for (i, it) in board.items.iter().enumerate() {
                sources.entry(it.id.clone()).or_default().push(Pick { b, i, remote: false });
            }
        }
    }
    for index in 0..boards.len() {
        let Some(spec) = boards[index].smart.as_ref() else { continue };
        if demo {
            let (items, flows) = spec.demo_matches(boards);
            boards[index].items = items;
            boards[index].flows = flows;
        } else {
            let mut used = std::collections::HashSet::new();
            let mut origins = vec![];
            for item in &boards[index].items {
                let origin = sources.get(&item.id).into_iter().flatten().find_map(|&p| {
                    let src = &boards[p.b];
                    let it = &src.items[p.i];
                    if it.hash != item.hash
                        || it.title != item.title
                        || it.tags != item.tags
                        || it.section != item.section
                        || it.caption != item.caption
                        || it.note != item.note
                        || it.source_url != item.source_url
                        || !spec.matches_metadata(it)
                        || used.contains(&(p.b, p.i))
                    {
                        return None;
                    }
                    if !spec.query.is_empty() && sources[&item.id].len() > 1 {
                        let matched = if spec.ranked {
                            crate::search::rank(it, &src.slug, &spec.query.to_lowercase()).is_some()
                        } else {
                            format!(
                                "{} {} {} {} {} {} {} {} {}",
                                it.title,
                                it.note,
                                it.caption,
                                it.author,
                                it.section,
                                it.source_url,
                                it.tags.join(" "),
                                src.slug,
                                it.id
                            )
                            .to_ascii_lowercase()
                            .contains(&spec.query.to_ascii_lowercase())
                        };
                        if !matched {
                            return None;
                        }
                    }
                    used.insert((p.b, p.i));
                    Some((p, it.pixels.clone(), it.width, it.height))
                });
                origins.push(origin);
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
        let min_width = match crate::search::min_width(&self.criteria.min_width.text) {
            Ok(n) => n,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        let spec = Smart {
            color: self.criteria.color.text.trim().to_owned(),
            mood: self.criteria.mood.into(),
            kind: self.criteria.kind.into(),
            orientation: self.criteria.orientation.into(),
            camera: self.criteria.camera.text.trim().to_owned(),
            min_width,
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
                spec.add_rules(&mut args);
                args.push("--dry-run".into());
                let preview = library::command(socket, &args).map_err(|error| {
                    if error.starts_with("Unknown option") || error == "Unsupported socket command" {
                        "Update Pour and restart the daemon to use these rules.".into()
                    } else {
                        error
                    }
                })?;
                if preview["dry_run"] != true
                    || preview["changed"] != true
                    || preview["board"]["slug"] != slug
                    || serde_json::from_value::<Smart>(preview["board"]["smart"].clone()).ok().as_ref() != Some(&spec)
                {
                    return Err("Couldn’t confirm every rule. Update Pour and restart the daemon.".into());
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
    let choices = |name: &str, selected: &str, choices: &[(&'static str, &str)], bind: fn(&mut Criteria) -> &mut &'static str| {
        let mut options = row().w_full().center_y().gap(2.).child(label(name, "caption", k.soft).w(72.));
        for &(id, title) in choices {
            let active = selected == id;
            let key = format!("smart-{}-{}", name.to_ascii_lowercase(), if id.is_empty() { "any" } else { id });
            options = options.child(filter_button(k, key, title, active, move |s, _| {
                *bind(&mut s.criteria) = if active { "" } else { id };
                s.message.clear();
            }));
        }
        options
    };
    form = form
        .child(choices("Mood", s.criteria.mood, &MOODS, |c| &mut c.mood))
        .child(choices("Kind", s.criteria.kind, &[("save", "Save"), ("note", "Note"), ("flow", "Flow"), ("styleguide", "Style guide")], |c| {
            &mut c.kind
        }))
        .child(choices(
            "Orientation",
            s.criteria.orientation,
            &[("", "Any"), ("portrait", "Portrait"), ("landscape", "Landscape"), ("square", "Square")],
            |c| &mut c.orientation,
        ));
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
            .pt(8.)
            .on_edit(bind)
            .on_input_change(|s: &mut Pour, _| s.message.clear())
            .on_submit(|s: &mut Pour, _| s.submit());
        row().w_full().center_y().gap(12.).child(label(title, "caption", k.soft).w(72.)).child(field_rule(input, s, k, key, false))
    };
    form.child(field(&s.criteria.camera, "smart-camera", "Camera", "e.g. Leica", |s| &mut s.criteria.camera))
        .child(field(&s.criteria.min_width, "smart-min-width", "Min width", "e.g. 1200", |s| &mut s.criteria.min_width))
        .child(field(&s.criteria.color, "smart-color", "Color", "#rrggbb", |s| &mut s.criteria.color))
        .child(field(&s.tags, "smart-tag", "Tag", "", |s| &mut s.tags))
        .child(field(&s.note_section, "smart-section", "Section", "", |s| &mut s.note_section))
}
