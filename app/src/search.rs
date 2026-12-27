use crate::{
    Pour,
    brand::*,
    library::{Item, Smart},
    view::{field_rule, link},
};
use rune::{El, TextEdit, row, text_input};

mod promote;
pub use promote::Promotion;

pub fn min_width(value: &str) -> Result<u32, &'static str> {
    match value.trim() {
        "" => Ok(0),
        width => width.parse::<u32>().ok().filter(|n| (1..=40_000_000).contains(n)).ok_or("Enter a minimum width from 1 to 40,000,000 pixels."),
    }
}

impl Pour {
    pub fn has_filters(&self) -> bool {
        self.mood.is_some()
            || self.tag.is_some()
            || self.section.is_some()
            || self.kind.is_some()
            || self.orientation.is_some()
            || !self.camera.text.trim().is_empty()
            || !self.min_width.text.trim().is_empty()
    }

    pub fn has_search(&self) -> bool {
        self.page == 0 && (self.has_filters() || self.filter.is_some() || !self.query.text.trim().is_empty())
    }

    pub fn search_spec(&self) -> Result<Smart, &'static str> {
        let spec = Smart {
            ranked: true,
            query: if self.filter.is_some() { String::new() } else { self.query.text.trim().into() },
            color: self.filter.clone().unwrap_or_default(),
            mood: self.mood.unwrap_or_default().into(),
            kind: self.kind.unwrap_or_default().into(),
            tag: self.tag.clone().unwrap_or_default(),
            section: self.section.clone().unwrap_or_default(),
            orientation: self.orientation.unwrap_or_default().into(),
            camera: self.camera.text.trim().into(),
            min_width: min_width(&self.min_width.text)?,
        };
        if spec.rules().iter().any(|(_, value)| value.trim_start().starts_with("--")) {
            return Err("Search terms and filters can’t start with --.");
        }
        Ok(spec)
    }
}

pub fn oriented(item: &Item, orientation: &str) -> bool {
    item.width != 0
        && item.height != 0
        && match orientation {
            "portrait" => item.height > item.width,
            "landscape" => item.width > item.height,
            "square" => item.width == item.height,
            _ => false,
        }
}

fn close_word(a: &str, b: &str) -> bool {
    if !(4..=64).contains(&a.len()) || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let i = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[i..], &b[i..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Greater => &a[1..] == b,
        std::cmp::Ordering::Less => a == &b[1..],
        std::cmp::Ordering::Equal => a == b || a[1..] == b[1..] || (a.len() > 1 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..]),
    }
}

pub fn rank(item: &Item, slug: &str, query: &str) -> Option<usize> {
    if query.is_empty() {
        return Some(0);
    }
    let camera = item.exif.as_ref().map(|exif| exif.search_text()).unwrap_or_default();
    let fields = [
        (&*item.title, 12),
        (&item.author, 9),
        (&item.section, 8),
        (&camera, 8),
        (&item.caption, 8),
        (&item.note, 7),
        (&item.source_url, 5),
        (slug, 4),
        (&item.id, 3),
    ];
    let tags = item.tags.iter().map(|t| (t.as_str(), 10));
    let fonts = item.styleguide["fonts"].as_array().into_iter().flatten().filter_map(|v| Some((v.as_str()?, 9)));
    let terms: Vec<_> = query.split_whitespace().collect();
    let mut scores = vec![0; terms.len()];
    for (field, weight) in fields.into_iter().chain(tags).chain(fonts) {
        let field = field.to_lowercase();
        for (&term, score) in terms.iter().zip(&mut scores) {
            let mut relevance = if field == term {
                120
            } else if field.contains(term) {
                62
            } else {
                0
            };
            for word in field.split(|c: char| !c.is_alphanumeric()) {
                relevance = relevance.max(if word == term {
                    100
                } else if word.starts_with(term) {
                    85
                } else if relevance < 50 && close_word(term, word) {
                    50
                } else {
                    0
                });
            }
            *score = (*score).max(weight * relevance);
        }
    }
    (!scores.contains(&0)).then(|| scores.iter().sum())
}

pub fn filters(s: &Pour, k: Theme, g: Grid) -> El {
    let mut bar = row().w_full().h(48.).px(g.margin).center_y().gap(if g.margin < 48. { 20. } else { 32. }).scroll_x().scroll_x_wheel(true);
    for (group, title, selected, options) in [
        ("kind", "Kind", s.kind, [("all", "All"), ("save", "Images"), ("note", "Notes"), ("styleguide", "Guides")]),
        ("orientation", "Orientation", s.orientation, [("any", "Any"), ("portrait", "Portrait"), ("landscape", "Landscape"), ("square", "Square")]),
    ] {
        let mut choices = row().key(format!("search-{group}")).label(title).center_y().gap(10.).child(label(title, "caption", k.soft).mr(6.));
        for (i, (value, name)) in options.into_iter().enumerate() {
            let filter = (i != 0).then_some(value);
            if i != 0 {
                choices = choices.child(label("·", "body", k.soft).a11y_hidden());
            }
            choices = choices.child(link(k, format!("search-{group}-{value}"), name, selected == filter, move |s, tx| {
                if group == "kind" {
                    s.kind = filter;
                } else {
                    s.orientation = filter;
                }
                s.apply_filters();
                Pour::reflow(tx);
            }));
        }
        bar = bar.child(choices);
    }
    let field = |edit: &TextEdit, key: &'static str, title: &'static str, width, bind: fn(&mut Pour) -> &mut TextEdit| {
        let input = text_input(edit, font("body"))
            .key(key)
            .label(title)
            .placeholder("Any", k.soft)
            .single_line()
            .color(k.ink)
            .selection_color(k.selected)
            .w(width)
            .h(32.)
            .pt(6.)
            .on_edit(bind)
            .on_input_change(|s: &mut Pour, tx| {
                s.apply_filters();
                tx.instant();
                tx.scroll_to_instant("wall-scroll", 0., 0.);
            })
            .on_key_preview(|s: &mut Pour, event, tx| {
                if event.key == rune::Key::Command('k') {
                    s.open_commands(tx);
                    return true;
                }
                false
            });
        let invalid = if key == "search-min-width" { min_width(&edit.text).is_err() } else { edit.text.trim().starts_with("--") };
        row().gap(10.).center_y().child(label(title, "caption", k.soft)).child(field_rule(input, s, k, key, invalid))
    };
    bar.child(field(&s.camera, "search-camera", "Camera", 86., |s| &mut s.camera)).child(field(
        &s.min_width,
        "search-min-width",
        "Min width (px)",
        68.,
        |s| &mut s.min_width,
    ))
}
