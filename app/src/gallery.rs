use crate::{
    Pick, Pour,
    brand::*,
    library::{Board, Item, Swatch},
    spatial::{Camera, Card},
    view::{action, canvas_width, image, link, outside_canvas, picture_name},
};
use rune::{Cursor, Drag, El, GrowthSpec, Key, Phase, ScrollSpec, Tx, col, el, row};
use std::collections::HashSet;

type RepourKey<'a> = (&'a str, &'a str, &'a str, &'a str);

impl Item {
    pub(super) fn repour_key(&self) -> Option<RepourKey<'_>> {
        let source = self.source.as_ref()?;
        if source.node_url.is_empty() || source.board_slug.is_empty() || source.item_id.is_empty() || self.hash.is_empty() {
            return None;
        }
        Some((&source.node_url, &source.board_slug, &source.item_id, &self.hash))
    }

    pub(super) fn published_key<'a>(&'a self, board: &'a Board) -> RepourKey<'a> {
        (&board.node_url, &board.slug, &self.id, &self.hash)
    }
}

#[derive(Default)]
pub struct Explorer {
    camera: Camera,
    travel: Option<Travel>,
    map: std::cell::RefCell<Option<Map>>,
    pointer: [f32; 2],
    dragged: bool,
    pub(crate) list: bool,
    row: usize,
    offset: f32,
    hovered: Option<Pick>,
    focused: Option<Pick>,
}

struct Map {
    camera: Camera,
    count: usize,
    viewport: [f32; 2],
    dark: bool,
    pixels: rune::Pixels,
}

struct Travel {
    start: Camera,
    end: Camera,
    at: f64,
}

pub fn poll(s: &mut Pour, now: f64, tx: &mut Tx) -> bool {
    if s.undo.is_some() && !s.busy && tx.unix_ms() >= s.undo_until && !s.undo_hover && !matches!(tx.focused(), Some("bulk-undo" | "dismiss-notice")) {
        s.undo = None;
        s.message.clear();
        tx.instant();
        return true;
    }
    let e = s.explorer_mut();
    let Some(travel) = &e.travel else { return false };
    let t = ((now - travel.at) * 1000. / f64::from(shared("motion", "travel"))).clamp(0., 1.);
    if t >= 1. {
        e.camera = travel.end;
        e.travel = None;
    } else {
        let progress = f64::from(rune::Easing::cubic(0.2, 0., 0., 1.).eval(t as f32));
        e.camera.x = travel.start.x + (travel.end.x - travel.start.x) * progress;
        e.camera.y = travel.start.y + (travel.end.y - travel.start.y) * progress;
        tx.wake_at(now + 1. / 120.);
    }
    tx.instant();
    true
}

impl Explorer {
    pub fn invalidate(&mut self) {
        self.map.take();
        self.hovered = None;
        self.focused = None;
    }

    pub fn center(&mut self) {
        self.invalidate();
        self.travel = None;
        self.camera.x = 0.;
        self.camera.y = 0.;
        self.row = 0;
        self.offset = 0.;
    }

    fn clicked(&self, tx: &Tx) -> bool {
        self.list || !self.dragged || tx.press_point().is_none()
    }

    fn zoom(&mut self, factor: f32) {
        self.travel = None;
        self.camera.magnify(factor, self.pointer);
    }
}

pub struct Cover {
    board: usize,
    pictures: Vec<usize>,
    strip: std::cell::OnceCell<rune::Pixels>,
    saved: bool,
    first_follow: bool,
}

impl Pour {
    pub fn show_minimap(&self) -> bool {
        self.minimap.unwrap_or(!self.pictures.recent)
    }

    pub fn toggle_minimap(&mut self) {
        self.minimap = Some(!self.show_minimap());
    }

    fn explorer(&self) -> &Explorer {
        if self.pictures.active() {
            &self.pictures.explorer
        } else if self.page == 3 {
            &self.discover
        } else {
            &self.wall
        }
    }

    fn explorer_mut(&mut self) -> &mut Explorer {
        if self.pictures.active() {
            &mut self.pictures.explorer
        } else if self.page == 3 {
            &mut self.discover
        } else {
            &mut self.wall
        }
    }

    pub fn toggle_layout(&mut self, tx: &mut Tx) {
        let e = self.explorer_mut();
        e.travel = None;
        e.list = !e.list;
        e.row = 0;
        e.pointer = [0., 0.];
        if e.list {
            tx.focus("entry-0", true);
        }
        self.scrolled = false;
    }

    pub fn position_canvas(&mut self, scale: Option<f32>) {
        self.scrolled = false;
        let e = self.explorer_mut();
        e.list = false;
        e.travel = None;
        if let Some(z) = scale {
            e.camera.zoom = z;
        } else {
            e.center();
        }
    }

    pub fn restore_feed(&mut self, tx: &mut Tx) {
        self.scrolled = self.discover.list && self.discover.offset > 0.;
        if self.discover.list {
            tx.scroll_to_instant("discover-stream", 0., self.discover.offset);
        }
    }

    pub fn filter_feed(&mut self, color: Option<&'static str>, tx: &mut Tx) {
        self.pictures.clear();
        self.scrolled = false;
        self.feed_color = color;
        self.covers.take();
        self.discover.center();
        self.selection = None;
        tx.scroll_to_instant("discover-stream", 0., 0.);
    }

    pub fn show_following(&mut self, tx: &mut Tx) {
        self.following = true;
        self.filter_feed(None, tx);
        self.pictures.recent = !self.demo;
        self.refresh_peers();
    }

    pub fn select_followed(&mut self, b: usize, tx: &mut Tx) {
        let refresh = self.page != 3 && !self.demo;
        self.go_cached(3);
        self.following = true;
        self.filter_feed(None, tx);
        if refresh {
            let (owner, slug) = (self.network[b].owner.clone(), self.network[b].slug.clone());
            self.update_library(
                |_| Ok(()),
                move |s, tx, ()| {
                    if s.page == 3
                        && s.following
                        && let Some(b) = s.network.iter().position(|b| b.following && b.owner == owner && b.slug == slug)
                    {
                        s.focus_cover(b, tx);
                    }
                },
            );
        } else {
            self.refresh_peers();
            self.focus_cover(b, tx);
        }
    }

    fn focus_cover(&mut self, b: usize, tx: &mut Tx) {
        if let Some(n) = self.covers().iter().position(|cover| cover.board == b) {
            self.covers.get_mut().unwrap()[..=n].rotate_right(1);
        }
        let board = &self.network[b];
        let cover = board.cover_indices().next().or_else(|| (!board.items.is_empty()).then_some(0));
        if let Some(i) = cover {
            self.selection = Some(Pick { b, i, remote: true });
            self.inspector_trigger = "feed-following".into();
            tx.scroll_to_instant("inspector-drawer", 0., 0.);
            tx.focus("close-inspector", false);
        }
    }

    pub fn covers(&self) -> &[Cover] {
        self.covers.get_or_init(|| {
            let filter = self.feed_color.and_then(rune::hex);
            let mut unfollowed = true;
            let saved_keys: HashSet<_> = self.writable_board().into_iter().flat_map(|b| &self.boards[b].items).filter_map(Item::repour_key).collect();
            self.network
                .iter()
                .enumerate()
                .filter(|(_, b)| !self.following || b.following)
                .filter(|(_, b)| {
                    filter.is_none_or(|c| crate::library::matches_color(&b.palette, c) || b.items.iter().any(|it| it.matches("", Some(c))))
                })
                .map(|(b, board)| {
                    let first_follow = !board.following && std::mem::take(&mut unfollowed);
                    let saved = !board.items.is_empty()
                        && !board.item_count_partial
                        && board.item_count <= board.items.len()
                        && board
                            .items
                            .iter()
                            .enumerate()
                            .all(|(i, it)| if self.demo { self.already_saved(b, i) } else { saved_keys.contains(&it.published_key(board)) });
                    let pictures = board.cover_indices().take(3).collect();
                    Cover { board: b, pictures, saved, first_follow, strip: Default::default() }
                })
                .collect()
        })
    }

    pub fn inspect_first_match(&mut self, tx: &mut Tx) -> bool {
        let Some(&pick) = self.pictures.results.as_ref().and_then(|results| results.picks.first()) else { return false };
        let trigger = if self.explorer().list { "entry-0".into() } else { format!("remote-{}-{}", self.group(pick).owner, self.key(pick)) };
        self.inspect(pick, trigger, tx);
        tx.instant();
        true
    }

    fn length(&self) -> usize {
        if let Some(results) = &self.pictures.results {
            results.picks.len()
        } else if self.pictures.active() {
            0
        } else if self.page == 3 {
            self.covers().len()
        } else {
            self.saves().len()
        }
    }

    fn entry(&self, index: usize) -> Pick {
        if let Some(results) = &self.pictures.results {
            results.picks[index]
        } else if self.page == 3 {
            let cover = &self.covers()[index];
            Pick { remote: true, b: cover.board, i: cover.pictures.first().copied().unwrap_or(0) }
        } else {
            self.saves()[index]
        }
    }

    pub fn close_inspector(&mut self, tx: &mut Tx) {
        self.pictures.report = None;
        self.caption = None;
        self.selection = None;
        tx.focus(std::mem::take(&mut self.inspector_trigger), tx.by_keys());
    }

    pub fn inspect(&mut self, p: Pick, trigger: String, tx: &mut Tx) {
        if self.bulk.is_some() && !p.remote {
            self.toggle_pick(p);
            return;
        }
        self.pictures.report = None;
        self.inspector_trigger = trigger;
        self.show_pick(p, tx);
        if self.pictures.active() {
            tx.focus("close-inspector", tx.by_keys());
        }
    }

    fn show_pick(&mut self, p: Pick, tx: &mut Tx) {
        if self.selection != Some(p) {
            self.pictures.report = None;
            self.caption = None;
        }
        self.selection = Some(p);
        tx.scroll_to_instant("inspector-drawer", 0., 0.);
    }

    pub fn restore_picture_focus(&mut self, tx: &mut Tx) {
        let (Some(p), Some(results)) = (self.selection, &self.pictures.results) else { return };
        if self.pictures.explorer.list {
            let Some(i) = results.picks.iter().position(|&pick| pick == p) else { return };
            self.pictures.explorer.row = i;
            self.inspector_trigger = format!("entry-{i}");
            tx.scroll_into_view(self.inspector_trigger.clone());
        } else {
            self.inspector_trigger = format!("remote-{}-{}", self.group(p).owner, self.key(p));
        }
    }
}

pub fn key(s: &mut Pour, key: &Key, tx: &mut Tx) -> bool {
    let back = matches!(key, Key::Left | Key::Up);
    let arrow = back || matches!(key, Key::Right | Key::Down);
    let next = |i: usize, count: usize| if back { i.saturating_sub(1) } else { (i + 1).min(count - 1) };
    if arrow && let Some(p) = s.selection {
        let p = if s.lightbox && s.page == 2 {
            let Some(pick) = s.step_preview(back, tx) else { return true };
            pick
        } else if let Some(results) = &s.pictures.results {
            let Some(index) = results.picks.iter().position(|&pick| pick == p) else { return false };
            results.picks[next(index, results.picks.len())]
        } else if p.remote {
            Pick { i: next(p.i, s.group(p).items.len()), ..p }
        } else {
            let items = s.saves();
            let Some(current) = items.iter().position(|q| *q == p) else { return false };
            items[next(current, items.len())]
        };
        if s.selection == Some(p) {
            return true;
        }
        s.show_pick(p, tx);
        s.restore_picture_focus(tx);
        if s.lightbox {
            s.original = None;
            s.load_original(p);
        }
        if s.page == 0 && s.wall.list {
            tx.scroll_into_view(format!("save-{}", s.key(p)));
        }
    } else if s.lightbox || s.length() == 0 {
        return false;
    } else if s.explorer().list {
        if !arrow {
            return false;
        }
        let i = next(s.explorer().row.min(s.length() - 1), s.length());
        s.explorer_mut().row = i;
        tx.scroll_into_view(format!("entry-{i}"));
        tx.focus(format!("entry-{i}"), true);
    } else {
        let explorer = s.explorer_mut();
        explorer.travel = None;
        match key {
            Key::Left => explorer.camera.pan(144., 0.),
            Key::Right => explorer.camera.pan(-144., 0.),
            Key::Up => explorer.camera.pan(0., 144.),
            Key::Down => explorer.camera.pan(0., -144.),
            Key::Text(ch) if ch == "+" || ch == "=" => explorer.zoom(1.25),
            Key::Text(ch) if ch == "-" => explorer.zoom(0.8),
            Key::Text(ch) if ch == "0" => explorer.camera = Camera::default(),
            Key::Command('+' | '=') => explorer.zoom(1.25),
            Key::Command('-') => explorer.zoom(0.8),
            Key::Command('0') => explorer.camera = Camera::default(),
            _ => return false,
        }
    }
    tx.instant();
    true
}

fn drag(s: &mut Pour, d: &mut Drag, tx: &mut Tx) {
    let e = s.explorer_mut();
    e.travel = None;
    if d.phase == Phase::Down {
        e.dragged = false;
        d.data_xy = [0., 0.];
    } else if d.cancelled() {
        e.camera.pan(-d.data_xy[0], -d.data_xy[1]);
    } else if e.dragged || d.dx.hypot(d.dy) > 6. {
        e.dragged = true;
        e.camera.pan(d.dx - d.data_xy[0], d.dy - d.data_xy[1]);
        d.data_xy = [d.dx, d.dy];
    }
    tx.instant();
}

fn target(el: El, key: String, name: String, p: Pick) -> El {
    el.key(key.clone())
        .label(name)
        .role("button")
        .focusable(true)
        .on_press(move |s: &mut Pour, tx: &mut Tx| {
            if s.explorer().clicked(tx) {
                tx.instant();
                s.inspect(p, key.clone(), tx);
            }
        })
        .click_slop(6.)
        .on_drag(drag)
}

fn hud(s: &Pour, k: Theme, w: f32, h: f32) -> El {
    let e = s.explorer();
    let mut bar = row().key("spatial-controls").label("View controls").h(40.).px(4.).center_y().fill(k.raised).border(1., k.strong).radius(10.);
    let control = |key: &'static str, name: &'static str, text: &str, width, f: fn(&mut Explorer)| {
        action(key, name, move |s, _| f(s.explorer_mut()))
            .size(width, 32.)
            .radius(6.)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .child(label(text, if width == 32. { "heading" } else { "caption" }, k.ink).a11y_hidden())
    };
    let compact = s.bulk.is_some();
    let width = if e.list || compact { 80. } else { 288. };
    if !e.list && !compact {
        bar = bar
            .child(control("spatial-zoom-out", "Zoom out", "−", 32., |e| e.zoom(0.8)))
            .child(control("spatial-zoom-reset", "Reset zoom", &format!("{:.0}%", e.camera.zoom * 100.), 52., |e| {
                e.travel = None;
                e.camera = Camera::default();
            }))
            .child(control("spatial-zoom-in", "Zoom in", "+", 32., |e| e.zoom(1.25)))
            .child(control("spatial-center", "Center", "Center", 64., Explorer::center))
            .child(el().size(1., 16.).fill(k.line))
            .child(
                action("btn-minimap", if s.show_minimap() { "Hide minimap" } else { "Show minimap" }, |s, _| s.toggle_minimap())
                    .a11y_selected(s.show_minimap())
                    .size(48., 32.)
                    .radius(6.)
                    .hover_fill(k.tint)
                    .press_fill(k.pressed)
                    .child(label("Map", "caption", if s.show_minimap() { k.ink } else { k.soft }).a11y_hidden()),
            );
    }
    let toggle = if e.list { "Spatial" } else { "List" };
    bar.w(width).absolute(w - width - 24., h - 64.).child(
        action("spatial-mode-toggle", toggle, Pour::toggle_layout)
            .h(32.)
            .grow(1.)
            .radius(6.)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .child(label(toggle, "caption", k.ink).a11y_hidden()),
    )
}

fn minimap(s: &Pour, k: Theme, [w, h]: [f32; 2], aspect: impl Fn(usize) -> f32, reduced: bool) -> El {
    const W: f32 = 136.;
    const H: f32 = 88.;
    let cam = s.explorer().camera;
    let scale = (1. / 28_f32).min(cam.zoom * (W / w).min(H / h) * 0.55);
    let anchor = |v: f64, size: f32| {
        let step = f64::from(size * 0.3 / scale);
        (v / step).round() * step
    };
    let map = Camera { x: anchor(cam.x, W), y: anchor(cam.y, H), zoom: scale };
    let mut cache = s.explorer().map.borrow_mut();
    let count = s.length();
    if cache.as_ref().is_none_or(|c| c.camera != map || c.count != count || c.viewport != [w, h] || c.dark != k.dark) {
        let cards = map.cards([W, H], [w, h], count, s.page == 3, aspect);
        let color = |c: rune::Color| c.premul_srgb(1.).map(|v| (v * 255.).round() as u8);
        let mut data = color(k.raised).repeat((4. * W * H) as usize);
        let ink = color(k.selected);
        for card in cards {
            let edge = |v: f32, limit: f32| (2. * v).round().clamp(12., 2. * limit - 12.) as usize;
            let left = edge(card.x, W);
            let right = edge(card.x + card.w, W);
            for y in edge(card.y, H)..edge(card.y + card.h, H) {
                let offset = y * (2. * W) as usize;
                data.as_chunks_mut::<4>().0[offset + left..offset + right].fill(ink);
            }
        }
        let pixels = rune::Pixels::from_rgba((W * 2.) as u32, (H * 2.) as u32, data);
        *cache = Some(Map { camera: map, count, viewport: [w, h], dark: k.dark, pixels });
    }
    let vw = w * scale / cam.zoom;
    let vh = h * scale / cam.zoom;
    let x = (W - vw) * 0.5 + (cam.x - map.x) as f32 * scale;
    let y = (H - vh) * 0.5 + (cam.y - map.y) as f32 * scale;
    action("spatial-minimap", "Move canvas to point on map", move |s, tx| {
        let e = s.explorer_mut();
        let (x, y) = tx.press_point().map_or((W / 2., H / 2.), |p| (p.x, p.y));
        let end = Camera { x: map.x + f64::from((x - W / 2.) / scale), y: map.y + f64::from((y - H / 2.) / scale), zoom: e.camera.zoom };
        if reduced {
            e.camera = end;
            e.travel = None;
        } else {
            e.travel = Some(Travel { start: e.camera, end, at: tx.clock() });
            tx.wake_at(tx.clock());
        }
    })
    .absolute(24., h - H - 24.)
    .size(W, H)
    .pixels(&cache.as_ref().unwrap().pixels)
    .clip_rounded(10.)
    .border(1., k.strong)
    .child(el().key("minimap-viewport").label("Viewport").absolute(x, y).size(vw, vh).border(1., k.ink))
}

pub fn explore(s: &Pour, k: Theme, w: f32, h: f32, reduced: bool) -> El {
    let explorer = s.explorer();
    let community = s.page == 3;
    let matches = s.pictures.results.is_some();
    let key = if matches {
        "discover-results"
    } else if community {
        "discover-stream"
    } else {
        "wall-scroll"
    };
    let mut outer = el().size(w, h);
    if community && !matches && !s.following && s.discovering && !s.offline {
        outer = outer.label("Loading community previews");
    }
    let visible = canvas_width(s, w);
    let outer = if visible <= 0. { outer.inert() } else { outer };
    let available = if visible <= 0. { w } else { visible };
    let controls = hud(s, k, available, h);
    let viewport = [visible, h];
    if explorer.list {
        let entries = col().key("spatial-list").w_full().growth(GrowthSpec::default()).virtual_rows(
            s.length(),
            104.,
            |_: &Pour, i| format!("entry-{i}").into(),
            move |s: &Pour, i| list_row(s, k, i, available),
        );
        let list = col()
            .key(key)
            .size(available, (h - 80.).max(0.))
            .scroll(ScrollSpec::default())
            .on_scroll_offset_state(|s: &mut Pour, pos, _| {
                s.scrolled = pos.offset[1] > 0.;
                s.explorer_mut().offset = pos.offset[1];
            })
            .child(entries);
        return outer.child(list).child(controls);
    }
    let cam = explorer.camera;
    let aspect = |i| {
        let p = s.entry(i);
        if !community || matches {
            s.item(p).aspect()
        } else if s.group(p).listed {
            0.78
        } else {
            s.group(p).items.get(p.i).map_or(0.86, |it| 0.50 + 0.28 * it.aspect().min(1.8))
        }
    };
    let cards = cam.cards([w, h], [w, h], s.length(), community, aspect);
    let mut canvas = el()
        .key("spatial-canvas")
        .label(format!("{} cards rendered · {} results · camera {:.1}, {:.1} · {:.1}% zoom", cards.len(), s.length(), cam.x, cam.y, cam.zoom * 100.))
        .size(w, h)
        .clip_rounded(0.)
        .cursor(Cursor::Grab)
        .on_drag(drag)
        .on_pointer_move_local(move |s: &mut Pour, p, tx| {
            s.explorer_mut().pointer = [p.x - w / 2., p.y - h / 2.];
            tx.live_only();
        })
        .on_wheel(move |s: &mut Pour, e, tx| {
            let explorer = s.explorer_mut();
            explorer.travel = None;
            explorer.pointer = [e.x - w / 2., e.y - h / 2.];
            if e.mods.cmd || e.mods.ctrl {
                explorer.zoom((e.dy / 200.).exp());
            } else {
                explorer.camera.pan(e.dx, e.dy);
            }
            tx.instant();
            true
        })
        .on_magnify(move |s: &mut Pour, e, tx| {
            let explorer = s.explorer_mut();
            explorer.travel = None;
            explorer.pointer = [e.x - w / 2., e.y - h / 2.];
            explorer.zoom(1. + e.delta);
            tx.instant();
            true
        });
    let caption = w >= shared("wall", "captionFrom") && cam.zoom >= 0.8;
    for card in cards {
        let tile = if matches {
            picture(s, k, card)
        } else if community {
            collage(s, k, card, viewport)
        } else {
            save(s, k, card, caption)
        };
        let outside = outside_canvas(viewport, card.x, card.y, card.w, card.h);
        let tile = if outside { tile.inert() } else { tile };
        canvas = canvas.child(tile.absolute(card.x, card.y));
    }
    let mut outer = outer.key(key).child(canvas).child(controls);
    if s.show_minimap() && s.bulk.is_none() {
        outer = outer.child(minimap(s, k, [w, h], aspect, reduced));
    }
    outer
}

fn save(s: &Pour, k: Theme, card: Card, caption: bool) -> El {
    let Card { item: index, w, h, .. } = card;
    let p = s.saves()[index];
    let item = s.item(p);
    let order = s.ordinal(p);
    let selected = order.is_some() || s.selection == Some(p);
    let photo = image(item, w, h, k);
    let frame = if caption || order.is_some() { el().size(w, h).child(photo) } else { photo };
    let mut tile = target(frame, format!("save-{}", s.key(p)), picture_name(item), p).a11y_selected(selected);
    if let Some(n) = order {
        tile = marked(tile, k, n);
    } else if selected {
        tile = tile.outline(2., 3., k.focus);
    }
    if caption {
        tile = tile
            .on_hover_change(move |s: &mut Pour, active, tx| {
                if active || s.wall.hovered == Some(p) {
                    s.wall.hovered = active.then_some(p);
                }
                tx.instant();
            })
            .on_focus_change(move |s: &mut Pour, active, tx| {
                if active || s.wall.focused == Some(p) {
                    s.wall.focused = (active && tx.focus_visible()).then_some(p);
                }
                tx.instant();
            });
    }
    if caption && order.is_none() && (s.wall.hovered == Some(p) || s.wall.focused == Some(p)) {
        let dots = item.palette.iter().take(5).fold(row().gap(4.), |r, c| r.child(el().size(8., 8.).radius(4.).fill(rgb(&c.hex)).border(1., k.edge)));
        tile = tile.child(
            row()
                .absolute(0., h + 6.)
                .size(w, 16.)
                .center_y()
                .justify_between()
                .gap(8.)
                .child(label(&item.title, "caption", k.soft).min_w(0.).truncate())
                .child(dots),
        );
    }
    tile
}

fn palette(colors: &[Swatch], k: Theme, w: f32, h: f32) -> El {
    let mut strip = row().size(w, h).label("OkLab palette").fill(k.tint);
    for sw in colors.iter().take(5) {
        strip = strip.child(el().grow(1.).h(h).fill(rgb(&sw.hex)).border(1., k.edge));
    }
    strip
}

fn picture_details(s: &Pour, k: Theme, p: Pick, w: f32) -> El {
    let board = s.group(p);
    let item = s.item(p);
    let saved = s.already_saved(p.b, p.i);
    let key = format!("repour-{}-{}", board.owner, s.key(p));
    let mut save = link(k, key, if saved { "Saved" } else { "Repour" }, !saved, move |s, tx| {
        if s.explorer().clicked(tx) {
            s.repour(p.b, Some(p.i));
        }
    })
    .disabled(saved || s.busy || s.transfer.is_some());
    if !s.explorer().list {
        save = save.click_slop(6.).on_drag(drag);
    }
    let credit = format!("@{} · {}", board.owner, board.title);
    let name = label(&item.title, "heading", k.ink).min_w(0.).truncate();
    let by = label(credit, "body", k.soft).max_w(w).truncate();
    if s.explorer().list {
        return row().size(w, 64.).center_y().gap(8.).child(col().min_w(0.).grow(1.).gap(4.).child(name).child(by)).child(save);
    }
    let title = row().size(w, 36.).center_y().justify_between().gap(8.).child(name).child(save);
    col().size(w, 64.).child(title).child(by)
}

fn picture(s: &Pour, k: Theme, card: Card) -> El {
    let Card { item: index, w, h, .. } = card;
    let p = s.entry(index);
    let item = s.item(p);
    let board = s.group(p);
    let captions = w >= 176. && h >= 156. && s.explorer().camera.zoom >= 0.72;
    let high = if captions { h - 68. } else { h };
    let width = w.min(high / item.aspect());
    let key = format!("remote-{}-{}", board.owner, s.key(p));
    let name = format!("{} · @{} · {}", item.title, board.owner, board.title);
    let selected = s.selection == Some(p);
    let mut photo = target(image(item, width, width * item.aspect(), k), key, name, p).a11y_selected(selected);
    if selected {
        photo = photo.outline(2., 3., k.focus);
    }
    let mut tile = col().size(w, h).center().child(row().size(w, high).center().child(photo));
    if captions {
        tile = tile.child(picture_details(s, k, p, width.max(208.).min(w)));
    }
    tile
}

fn social(s: &Pour, k: Theme, cover: &Cover, w: f32) -> El {
    let b = cover.board;
    let board = &s.network[b];
    let disabled = s.busy || s.transfer.is_some() || (board.listed && s.offline);
    let suffix = if b == 0 { String::new() } else { format!("-{}-{}", board.owner, board.slug) };
    let pannable = |control: El| if s.discover.list { control } else { control.click_slop(6.).on_drag(drag) };
    let mut head = row().size(w, 32.).center_y().justify_between().gap(8.).child(label(&board.title, "heading", k.ink).truncate().min_w(0.));
    if !board.items.is_empty() || !board.following {
        let saved = cover.saved;
        head = head.child(pannable(
            link(k, format!("btn-repour{suffix}"), if saved { "Saved" } else { "Repour" }, !saved, move |s, tx| {
                if s.discover.clicked(tx) {
                    s.repour(b, None);
                }
            })
            .h(32.)
            .disabled(saved || disabled),
        ));
    }
    let handle = format!("@{}", board.owner.trim_start_matches('@'));
    let follow = if board.following {
        label("Following", "body", k.soft)
    } else {
        let key = if cover.first_follow { "btn-follow".to_string() } else { format!("btn-follow{suffix}") };
        pannable(
            action(key, format!("Follow {handle}"), move |s, tx| {
                if s.discover.clicked(tx) {
                    s.follow(b);
                }
            })
            .h(32.)
            .disabled(disabled)
            .child(label("Follow", "label", k.ink)),
        )
    };
    let mut by = row().size(w, 32.).center_y().gap(12.).child(label(handle, "body", k.soft).min_w(0.).grow(1.).truncate());
    if !s.demo && board.has_public_flows() {
        let key = format!("board-flows-{}-{}", board.owner, board.slug);
        by = by.child(pannable(
            link(k, key.clone(), if board.flow_count.max(board.flows.len()) == 1 { "Flow" } else { "Flows" }, true, move |s, tx| {
                if s.discover.clicked(tx) {
                    s.open_public_flow(b, &key);
                }
            })
            .h(32.)
            .disabled(disabled),
        ));
    }
    col().size(w, 64.).child(head).child(by.child(follow))
}

fn collage(s: &Pour, k: Theme, card: Card, viewport: [f32; 2]) -> El {
    let place = |child: El, x, y, w, h| {
        let child = child.absolute(x, y);
        if outside_canvas(viewport, card.x + x, card.y + y, w, h) { child.inert() } else { child }
    };
    let Card { item: index, w, h, .. } = card;
    let cover = &s.covers()[index];
    let b = cover.board;
    let board = &s.network[b];
    let zoom = s.discover.camera.zoom;
    let captions = w >= 196. && h >= 176. && zoom >= 0.72;
    let bar = (zoom * 10.).clamp(3., 14.);
    let gap = (zoom * 4.).clamp(1., 6.);
    let high = h - bar - gap - if captions { 68. } else { 0. };
    let colors = if board.palette.is_empty() {
        cover.pictures.first().and_then(|&i| board.items.get(i)).map(|it| it.palette.as_slice()).unwrap_or_default()
    } else {
        &board.palette
    };
    let mut tile = el().size(w, h).label(&board.title).key(format!("collage-{}-{}", board.owner, board.slug));
    if cover.pictures.is_empty() {
        let swatches = palette(colors, k, w, high);
        let frame = if board.items.is_empty() {
            swatches
        } else {
            let p = Pick { b, i: 0, remote: true };
            target(swatches, format!("remote-{}-{}", board.owner, s.key(p)), board.title.clone(), p)
        };
        tile = tile.child(place(frame, 0., 0., w, high));
    }
    for (n, &i) in cover.pictures.iter().enumerate() {
        let p = Pick { b, i, remote: true };
        let item = s.item(p);
        let large = w * 0.60 - gap / 2.;
        let small = w - large - gap;
        let band = (high - gap) / 2.;
        let (x, y, iw, ih) = match (n, cover.pictures.len()) {
            (_, 1) => (0., 0., w, high),
            (0, _) => (0., 0., large, high),
            (_, 2) => (large + gap, 0., small, high),
            _ => (large + gap, (n - 1) as f32 * (band + gap), small, band),
        };
        let key = format!("remote-{}-{}", board.owner, s.key(p));
        tile = tile.child(place(target(image(item, iw, ih, k), key, picture_name(item), p), x, y, iw, ih));
    }
    if !colors.is_empty() {
        let pixels = cover.strip.get_or_init(|| {
            let bytes = colors.iter().take(5).flat_map(|sw| rgb(&sw.hex).premul_srgb(1.).map(|c| (c * 255.).round() as u8)).collect();
            rune::Pixels::from_rgba(colors.len().min(5) as u32, 1, bytes)
        });
        tile = tile.child(
            el().label("OkLab palette")
                .absolute(0., high + gap)
                .size(w, bar)
                .pixels(pixels)
                .image_filter(rune::ImageFilter::Nearest)
                .border(1., k.edge),
        );
    }
    if captions {
        tile = tile.child(place(social(s, k, cover, w), 0., h - 64., w, 64.));
    }
    tile
}

fn marked(tile: El, k: Theme, n: usize) -> El {
    tile.outline(2., 3., k.olive).child(
        row().absolute(-10., -10.).min_w(24.).px(5.).h(24.).radius(6.).center().fill(k.raised).border(1., k.olive).child(label(
            n.to_string(),
            "caption",
            k.ink,
        )),
    )
}

fn list_row(s: &Pour, k: Theme, index: usize, w: f32) -> El {
    let p = s.entry(index);
    let board = s.group(p);
    let margin = Grid::new(w).margin;
    let mut line = row().size(w, 104.).center_y().px(margin).gap(24.).hover_fill(k.tint).focusable(true).role("button").on_focus_change(
        move |s: &mut Pour, active, _| {
            if active {
                s.explorer_mut().row = index;
            }
        },
    );
    if let Some(it) = board.items.get(p.i) {
        let name = if p.remote && !s.pictures.active() { board.title.clone() } else { picture_name(it) };
        let key = if p.remote { format!("remote-{}-{}", board.owner, s.key(p)) } else { format!("save-{}", s.key(p)) };
        let is_note = !p.remote && it.kind == "note";
        let width = if is_note { w - 2. * margin - 204. } else { 104. };
        let picture = if s.pictures.active() {
            let fitted = width.min(80. / it.aspect());
            row().size(width, 80.).center().child(image(it, fitted, fitted * it.aspect(), k))
        } else {
            image(it, width, 80., k)
        };
        let mut pic = action(key, &name, move |s, tx| s.inspect(p, format!("entry-{index}"), tx)).focusable(false).child(picture);
        if let Some(n) = s.ordinal(p) {
            line = line.a11y_selected(true);
            pic = marked(pic.a11y_selected(true), k, n);
        }
        line = line
            .label(if p.remote { name.clone() } else { format!("{name} {}", board.title) })
            .on_press(move |s: &mut Pour, tx: &mut Tx| s.inspect(p, format!("entry-{index}"), tx))
            .on_key(move |s: &mut Pour, event, tx| {
                if tx.key_on_focused() && event.key == Key::Enter {
                    s.inspect(p, format!("entry-{index}"), tx);
                    tx.instant();
                    return true;
                }
                false
            })
            .child(pic);
        if s.pictures.active() {
            return line.child(picture_details(s, k, p, w - margin * 2. - 128.));
        }
        if is_note {
            return line.child(label(&board.title, "body", k.soft).max_w(180.).truncate());
        }
        if !p.remote {
            return line
                .child(
                    col()
                        .gap(4.)
                        .min_w(0.)
                        .grow(1.)
                        .child(label(name, "heading", k.ink).truncate())
                        .child(label(&board.title, "body", k.soft).truncate()),
                )
                .child(palette(&it.palette, k, 180., 24.));
        }
    } else {
        line = line.label(&board.title).child(palette(&board.palette, k, 104., 80.));
    }
    line.child(social(s, k, &s.covers()[index], w - margin * 2. - 128.))
}
