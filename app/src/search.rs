use crate::{Pour, brand::*, library::Item, view::link};
use rune::{El, row};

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
    let fields = [
        (&*item.title, 12),
        (&item.author, 9),
        (&item.section, 8),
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
    let mut bar = row().w_full().h(48.).px(g.margin).center_y().gap(32.).scroll_x().scroll_x_wheel(true);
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
    bar
}
