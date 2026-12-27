use crate::{
    Pick, Pour,
    brand::*,
    library::Item,
    view::{action, image, link},
};
use rune::{El, Pixels, SurfaceFit, col, el, row};

pub struct Pair {
    pub picks: [Pick; 2],
    pub originals: [Option<Pixels>; 2],
    candidates: Vec<Pick>,
    choosing: bool,
}

fn eligible(item: &Item) -> bool {
    item.kind == "save" && item.pixels.is_some() && item.width > 0 && item.height > 0 && !item.palette.is_empty()
}

impl Pour {
    fn pictures(&self, remote: bool) -> impl Iterator<Item = Pick> + '_ {
        let boards = if remote { self.remote_boards() } else { &self.boards };
        boards
            .iter()
            .enumerate()
            .flat_map(move |(b, board)| board.items.iter().enumerate().filter_map(move |(i, it)| eligible(it).then_some(Pick { remote, b, i })))
    }

    fn distinct(&self, p: Pick, q: Pick) -> bool {
        let (a, b) = (self.item(p), self.item(q));
        if a.hash.is_empty() || b.hash.is_empty() { a.id != b.id } else { a.hash != b.hash }
    }

    pub fn can_compare(&self, p: Pick) -> bool {
        eligible(self.item(p)) && self.pictures(p.remote).any(|q| self.distinct(p, q))
    }

    pub fn compare(&mut self, p: Pick) {
        let mut candidates: Vec<_> = self.pictures(p.remote).map(|q| (self.item(q).distance(self.item(p)), q)).collect();
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let Some(&(_, q)) = candidates.iter().find(|(_, q)| self.distinct(p, *q)) else { return };
        self.comparison =
            Some(Pair { picks: [p, q], originals: [None, None], candidates: candidates.into_iter().map(|(_, q)| q).collect(), choosing: false });
        self.load_original(p);
        self.load_original(q);
    }
}

fn column(s: &Pour, pair: &Pair, side: usize, k: Theme, [w, h]: [f32; 2], now: i64) -> El {
    let item = s.item(pair.picks[side]);
    let width = w.min(h / item.aspect());
    let height = width * item.aspect();
    let pic = if let Some(original) = &pair.originals[side] {
        el().size(width, height).pixels_fit(original, SurfaceFit::Fit).border(1., k.edge)
    } else {
        image(item, width, height, k)
    };
    let name = if side == 0 { "left" } else { "right" };
    let text_width = width.max(w.min(320.));
    let caption = row()
        .size(text_width, 24.)
        .center_y()
        .justify_between()
        .gap(12.)
        .child(label(&item.title, "heading", k.ink).min_w(0.).truncate())
        .child(label(format!("{} × {} px", item.width, item.height), "body", k.soft));
    let count = item.palette.len().min(5);
    let cell = text_width / count as f32;
    let mut strip = row().key(format!("compare-palette-{name}")).label("OkLab palette").w(text_width);
    for (i, swatch) in item.palette.iter().take(count).enumerate() {
        let hex = swatch.hex.to_lowercase();
        let key = format!("compare-copy-{name}-{i}");
        let copied = s.copied.as_ref().is_some_and(|(id, until)| *id == key && *until > now);
        let code = if copied { "Copied" } else { hex.trim_start_matches('#') }.to_owned();
        let color = rgb(&hex);
        strip = strip.child(
            action(key.clone(), format!("Copy {hex}"), move |s, tx| s.copy(&key, hex.clone(), tx)).w(cell).hover_group().child(
                col()
                    .w(cell)
                    .items_center()
                    .gap(8.)
                    .child(el().size(cell, shared("palette", "inspectorHeight")).fill(color).border(1., k.edge))
                    .child(label(code, "code", k.soft).group_color(k.ink)),
            ),
        );
    }
    col()
        .key(format!("compare-{name}"))
        .label(&item.title)
        .w(w)
        .items_center()
        .gap(16.)
        .child(col().size(w, h).items_center().justify_end().child(pic))
        .child(caption)
        .child(strip)
}

fn choices(pair: &Pair, k: Theme, w: f32) -> El {
    let items = row().key("compare-options").gap(12.).h_full().center_y().virtual_cols(
        pair.candidates.len(),
        72.,
        |s: &Pour, i| {
            let p = s.comparison.as_ref().unwrap().candidates[i];
            if p.remote { format!("compare-pick-{}-{}", s.group(p).owner, s.key(p)).into() } else { format!("compare-pick-{}", s.key(p)).into() }
        },
        move |s: &Pour, i| {
            let pair = s.comparison.as_ref().unwrap();
            let p = pair.candidates[i];
            let item = s.item(p);
            let active = p == pair.picks[1];
            let aspect = item.aspect();
            let width = 72_f32.min(64. / aspect);
            let mut chip = row()
                .size(72., 64.)
                .center()
                .role("button")
                .focusable(true)
                .label(&item.title)
                .a11y_selected(active)
                .disabled(!s.distinct(pair.picks[0], p))
                .child(image(item, width, width * aspect, k))
                .on_press(move |s: &mut Pour, tx: &mut rune::Tx| {
                    let Some(pair) = &mut s.comparison else { return };
                    pair.picks[1] = p;
                    pair.originals[1] = None;
                    pair.choosing = false;
                    s.load_original(p);
                    tx.instant();
                    tx.focus("btn-compare-change", false);
                });
            if active {
                chip = chip.outline(2., 3., k.focus);
            }
            chip
        },
    );
    row().key("compare-picker").label("Choose the second save").size(w, 88.).px(8.).scroll_x().scroll_x_wheel(true).child(items)
}

pub fn view(s: &Pour, pair: &Pair, k: Theme, w: f32, h: f32, now: i64) -> El {
    let margin = Grid::new(w).margin;
    let inner = w - 2. * margin;
    let column_width = (inner - margin) / 2.;
    let image_height = (h - 64. - 120. - margin - if pair.choosing { 104. } else { 0. }).max(96.);
    let available = image_height;
    let image_height = pair.picks.into_iter().map(|p| column_width * s.item(p).aspect()).fold(0., f32::max).min(available);
    let header = row()
        .size(inner, 64.)
        .gap(24.)
        .center_y()
        .child(label("Compare", "heading", k.ink))
        .child(el().grow(1.))
        .child(link(k, "btn-compare-change", "Change", pair.choosing, |s, _| {
            if let Some(pair) = &mut s.comparison {
                pair.choosing = !pair.choosing;
            }
        }))
        .child(link(k, "btn-compare-swap", "Swap", false, |s, _| {
            if let Some(pair) = &mut s.comparison {
                pair.picks.swap(0, 1);
                pair.originals.swap(0, 1);
            }
        }))
        .child(link(k, "btn-compare-close", "Close", true, |s, _| s.comparison = None).autofocus());
    let pictures = row().gap(margin).child(column(s, pair, 0, k, [column_width, image_height], now)).child(column(
        s,
        pair,
        1,
        k,
        [column_width, image_height],
        now,
    ));
    let mut surface = col()
        .key("compare-view")
        .role("dialog")
        .label("Compare saves")
        .modal_tx(false, |s: &mut Pour, tx| {
            s.comparison = None;
            tx.instant()
        })
        .focus_return("btn-compare")
        .absolute(0., 0.)
        .size(w, h)
        .px(margin)
        .fill(k.bg)
        .child(header)
        .child(pictures.mt((available - image_height) / 2.));
    if pair.choosing {
        surface = surface.child(choices(pair, k, inner).mt(16.));
    }
    surface
}
