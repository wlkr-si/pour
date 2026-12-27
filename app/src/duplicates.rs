use crate::{
    Pour,
    brand::*,
    library::{self, Item},
    studio::Studio,
    view::{action, image, link},
};
use rune::{El, Tx, col, row};
use serde::Deserialize;

#[derive(Deserialize)]
struct Hit {
    board: String,
    item: Item,
}

#[derive(Default)]
pub struct Review {
    groups: Vec<Vec<Hit>>,
    group: usize,
    copy: usize,
}

impl Review {
    fn pair(&self) -> Option<[&Hit; 2]> {
        let group = self.groups.get(self.group)?;
        Some([group.first()?, group.get(self.copy + 1)?])
    }

    fn set(&mut self, mut groups: Vec<Vec<Hit>>) {
        groups.retain(|group| group.len() > 1);
        self.group = self.group.min(groups.len().saturating_sub(1));
        self.copy = 0;
        self.groups = groups;
    }
}

impl Pour {
    pub fn open_duplicates(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.start_studio(trigger, Studio::Duplicates(Review::default()));
        self.refresh_duplicates();
    }

    pub fn refresh_duplicates(&mut self) {
        let Some(Studio::Duplicates(review)) = &mut self.studio else { return };
        review.groups.clear();
        if self.demo {
            let mut groups: Vec<Vec<Hit>> = vec![];
            for b in self.boards.iter().filter(|board| !board.smart()) {
                for item in b.items.iter().filter(|it| it.kind == "save" && it.phash != 0) {
                    let hit = Hit { board: b.slug.clone(), item: item.clone() };
                    if let Some(group) = groups.iter_mut().find(|g| (g[0].item.phash ^ item.phash).count_ones() <= 6) {
                        group.push(hit);
                    } else {
                        groups.push(vec![hit]);
                    }
                }
            }
            review.set(groups);
            return;
        }
        self.studio_request(
            |socket| {
                let mut report = library::call(socket, &["dedupe"])?;
                serde_json::from_value::<Vec<Vec<Hit>>>(report["clusters"].take()).map_err(|_| "Couldn’t read duplicate groups".into())
            },
            |s, mut groups| {
                for hit in groups.iter_mut().flatten() {
                    if let Some(p) = s.pick(&hit.board, &hit.item.id).filter(|&p| s.item(p).hash == hit.item.hash) {
                        hit.item.pixels = s.item(p).pixels.clone();
                    }
                }
                if let Some(Studio::Duplicates(review)) = &mut s.studio {
                    review.set(groups);
                }
            },
        );
    }

    fn trash_duplicate(&mut self, side: usize, tx: &mut Tx) {
        let Some(Studio::Duplicates(review)) = &self.studio else { return };
        let Some(pair) = review.pair() else { return };
        let (target, keep) = (pair[side], pair[1 - side]);
        if self.busy || (target.board == keep.board && target.item.id == keep.item.id) {
            return;
        }
        for hit in pair {
            let Some(p) = self.pick(&hit.board, &hit.item.id) else {
                self.message = "The library changed. Refresh before reviewing.".into();
                return;
            };
            if self.group(p).smart() || self.item(p).kind != "save" || self.item(p).hash != hit.item.hash {
                self.message = "This save has changed. Refresh before reviewing.".into();
                return;
            }
        }
        let keeper = (keep.board.clone(), keep.item.id.clone(), keep.item.hash.clone());
        self.trash(vec![(target.board.clone(), target.item.id.clone())], Some(keeper), tx);
    }
}

fn column(hit: &Hit, k: Theme, side: usize, w: f32, height: f32, busy: bool) -> El {
    let item = &hit.item;
    let pic_width = w.min(height / item.aspect());
    let pic_height = pic_width * item.aspect();
    let width = pic_width.max(w.min(304.));
    let name = format!("Move {} on {} to trash", item.title, hit.board);
    let trash = action(format!("dedupe-trash-{}-{}", hit.board, item.id), name, move |s, tx| s.trash_duplicate(side, tx))
        .disabled(busy)
        .h(36.)
        .px(12.)
        .hover_fill(k.tint)
        .press_fill(k.pressed)
        .radius(6.)
        .child(label("Move to trash", "label", k.danger).a11y_hidden());
    col()
        .w(w)
        .items_center()
        .gap(16.)
        .child(row().size(w, height).center().child(image(item, pic_width, pic_height, k).role("img").label(&item.title)))
        .child(col().w(width).gap(4.).child(label(&item.title, "heading", k.ink).truncate().max_w(width)).child(
            row().w_full().center_y().justify_between().gap(12.).child(label(&hit.board, "body", k.soft).truncate().min_w(0.)).child(label(
                format!("{} × {} px", item.width, item.height),
                "caption",
                k.soft,
            )),
        ))
        .child(trash)
}

pub fn view(s: &Pour, review: &Review, k: Theme, w: f32, h: f32) -> El {
    let Some([a, b]) = review.pair() else {
        let status = if s.busy {
            "Looking for duplicates…"
        } else if !s.message.is_empty() && s.undo.is_none() && s.message != "Restored" {
            "Review unavailable"
        } else {
            "No duplicates found."
        };
        return col()
            .w(w)
            .pt(24.)
            .gap(12.)
            .child(label(status, "heading", k.soft).role("status"))
            .child(link(k, "dedupe-refresh", "Check again", true, |s, _| s.refresh_duplicates()).disabled(s.busy));
    };
    let d = (a.item.phash ^ b.item.phash).count_ones();
    let similarity = if !a.item.hash.is_empty() && a.item.hash == b.item.hash { "Exact match" } else { "Near match" };
    let mut header = row()
        .w_full()
        .h(40.)
        .gap(24.)
        .center_y()
        .child(label(similarity, "label", k.ink))
        .child(label(format!("Hamming distance  {d} / 64"), "body", k.soft))
        .child(rune::el().grow(1.));
    let count = review.groups[review.group].len();
    if count > 2 {
        header = header.child(
            link(k, "dedupe-next-copy", &format!("Copy {} of {}  ›", review.copy + 2, count), false, |s, _| {
                if let Some(Studio::Duplicates(r)) = &mut s.studio {
                    r.copy = (r.copy + 1) % (r.groups[r.group].len() - 1);
                }
            })
            .disabled(s.busy),
        );
    }
    if review.groups.len() > 1 {
        for (key, title, forward) in [("dedupe-prev", "Previous", false), ("dedupe-next", "Next", true)] {
            header = header.child(
                link(k, key, title, false, move |s, _| {
                    if let Some(Studio::Duplicates(r)) = &mut s.studio {
                        r.group = (r.group + if forward { 1 } else { r.groups.len() - 1 }) % r.groups.len();
                        r.copy = 0;
                    }
                })
                .disabled(s.busy),
            );
        }
    }
    header = header.child(label(format!("Group {} of {}", review.group + 1, review.groups.len()), "caption", k.soft));
    let width = (w - 32.) / 2.;
    let height = (h - 232.).max(120.);
    col()
        .w(w)
        .gap(24.)
        .child(header)
        .child(row().w_full().gap(32.).child(column(a, k, 0, width, height, s.busy)).child(column(b, k, 1, width, height, s.busy)))
}
