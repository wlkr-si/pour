use crate::{Dialog, Pick, Pour, brand::*, gallery, view::*};
use rune::{Drag, El, Key, KeyEvent, Mods, Phase, Tx, col, el, row};

const GRID: f32 = 24.;
pub const PIN_BAR: f32 = 64.;

fn base_scale(w: f32, h: f32) -> f32 {
    (w / 1280.).min(h / 672.)
}

pub fn zoom(s: &mut Pour, f: f32, cx: f32, cy: f32) {
    let z = (s.zoom * f).clamp(0.2, 4.);
    for (offset, center) in s.pan.iter_mut().zip([cx, cy]) {
        *offset = center + (*offset - center) * z / s.zoom;
    }
    s.zoom = z;
}

fn move_pin(s: &mut Pour, p: Pick, d: &mut Drag, tx: &mut rune::Tx, origin: [f32; 2], scale: f32) {
    if d.phase == Phase::Down {
        d.data = if s.busy { 0. } else { 1. };
        d.data_xy = origin;
        return;
    }
    if d.data == 0. || s.busy {
        return;
    }
    if d.dx.hypot(d.dy) < 3. || d.cancelled() {
        if origin != d.data_xy {
            s.set_pin(p, d.data_xy);
        }
        if d.phase == Phase::Up && !d.cancelled() {
            s.inspect(p, format!("pin-{}", s.key(p)), tx);
        }
        return;
    }
    if s.group(p).smart() {
        s.message = "Smart boards are read-only. Move pins on the original board.".into();
        return;
    }
    s.place_pin(p, d.data_xy, [d.dx / scale, d.dy / scale], d.phase == Phase::Up);
}

struct Pin {
    pick: Pick,
    origin: [f32; 2],
    width: f32,
    height: f32,
}

#[derive(Clone, Copy)]
enum Arrangement {
    Tidy,
    Lightness,
}

impl Pour {
    fn pins(&self) -> impl Iterator<Item = Pin> + '_ {
        let mut tracks = [32., 96., 48., 80., 32.];
        let widths = [224., 192., 256., 192., 192.];
        self.saves().iter().enumerate().map(move |(n, &pick)| {
            let item = self.item(pick);
            let column = n % widths.len();
            let width = widths[column];
            let height = width * item.aspect();
            let x = 48. + widths[..column].iter().sum::<f32>() + 32. * column as f32;
            let origin = [item.x.unwrap_or(x), item.y.unwrap_or(tracks[column])];
            tracks[column] += height + 32.;
            Pin { pick, origin, width, height }
        })
    }

    pub fn pin_origin(&self, p: Pick) -> Option<[f32; 2]> {
        let item = self.item(p);
        match (item.x, item.y) {
            (Some(x), Some(y)) => Some([x, y]),
            _ => self.pins().find(|pin| pin.pick == p).map(|pin| pin.origin),
        }
    }

    fn set_pin(&mut self, p: Pick, [x, y]: [f32; 2]) {
        let item = &mut self.boards[p.b].items[p.i];
        item.x = Some(x);
        item.y = Some(y);
    }

    fn place_pin(&mut self, p: Pick, [x, y]: [f32; 2], [dx, dy]: [f32; 2], commit: bool) {
        let mut position = [x + dx, y + dy];
        if self.snap {
            position = position.map(|v| (v / GRID).round() * GRID);
        }
        self.set_pin(p, position);
        if commit && !self.demo && self.saving_pin.is_none() && position != [x, y] {
            self.save_position(p, [x, y], position);
        }
    }

    pub fn pin_key(&mut self, e: &KeyEvent, tx: &mut Tx) -> bool {
        if !matches!(e.mods, Mods::NONE | Mods::SHIFT) {
            return false;
        }
        let step = match (self.snap, e.mods.shift) {
            (true, true) => GRID * 3.,
            (true, false) => GRID,
            (false, true) => 64.,
            (false, false) => 16.,
        };
        let delta = match &e.key {
            Key::Left => [-step, 0.],
            Key::Right => [step, 0.],
            Key::Up => [0., -step],
            Key::Down => [0., step],
            Key::Text(ch) if ch == "0" && !e.mods.shift => {
                self.fit_pins();
                return true;
            }
            _ => return false,
        };
        let pick = match tx.focused().and_then(|key| key.strip_prefix("pin-")) {
            Some(key) => self.saves().iter().copied().find(|&p| self.key(p) == key),
            None => self.selection,
        };
        let Some(p) = pick else { return false };
        if self.group(p).smart() {
            self.message = "Smart boards are read-only. Move pins on the original board.".into();
        } else if (!self.busy || self.saving_pin == Some(p))
            && let Some(origin) = self.pin_origin(p)
        {
            if self.selection != Some(p) {
                self.inspect(p, format!("pin-{}", self.key(p)), tx);
            }
            self.place_pin(p, origin, delta, true);
        }
        true
    }

    fn fit_pins(&mut self) {
        let [w, h] = self.pin_viewport.get();
        let (mut x, mut y, mut right, mut bottom) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for pin in self.pins() {
            x = x.min(pin.origin[0]);
            y = y.min(pin.origin[1]);
            right = right.max(pin.origin[0] + pin.width);
            bottom = bottom.max(pin.origin[1] + pin.height);
        }
        if !x.is_finite() {
            return;
        }
        if w < shared("inspector", "pageBelow") {
            self.selection = None;
        }
        let visible = if self.selection.is_some() { w - inspector_width(w) } else { w };
        let fit = base_scale(w, h);
        let z = ((visible - Grid::new(w).margin * 2.) / (right - x)).min((h - 64.) / (bottom - y));
        self.zoom = (z / fit).clamp(0.25, 2.);
        let scale = fit * self.zoom;
        self.pan = [(visible - (right + x) * scale) / 2., (h - (bottom + y) * scale) / 2.];
    }

    fn arrange(&mut self, order: Arrangement) {
        if self.busy || self.read_only() || self.saves().is_empty() {
            return;
        }
        let [w, h] = self.pin_viewport.get();
        let mut pins: Vec<_> = self.pins().collect();
        let gap = 32.;
        let track = pins.iter().map(|pin| pin.width).fold(0., f32::max) + gap;
        let total = pins.iter().map(|pin| pin.height + gap).sum::<f32>();
        let ratio = (w - Grid::new(w).margin * 2.) / (h - 64.);
        match order {
            Arrangement::Tidy => {
                let columns = ((total * ratio / track).sqrt().round() as usize).clamp(1, pins.len());
                let mut tops = vec![32_f32; columns];
                for pin in &mut pins {
                    let (col, top) = tops.iter_mut().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).unwrap();
                    let x = 48. + col as f32 * track + (track - gap - pin.width) / 2.;
                    pin.origin = [x, *top];
                    *top += (pin.height / 16.).ceil() * 16. + gap;
                }
            }
            Arrangement::Lightness => {
                let rows = ((total / (ratio * track)).sqrt().round() as usize).clamp(1, pins.len());
                let columns = pins.len().div_ceil(rows);
                pins.sort_by(|a, b| self.item(a.pick).lightness().total_cmp(&self.item(b.pick).lightness()));
                let mut y = 32.;
                for row in pins.chunks_mut(columns) {
                    let width = row.iter().map(|pin| pin.width + gap).sum::<f32>();
                    let mut x = 48. + (columns as f32 * track - width) / 2.;
                    let mut tallest = 0_f32;
                    for pin in row {
                        pin.origin = [x, y];
                        x += pin.width + gap;
                        tallest = tallest.max(pin.height);
                    }
                    y += (tallest / 16.).ceil() * 16. + gap;
                }
            }
        }
        let feedback = match order {
            Arrangement::Tidy => "Layout reset",
            Arrangement::Lightness => "Sorted by lightness",
        };
        if self.demo {
            for pin in pins {
                self.set_pin(pin.pick, pin.origin);
            }
            self.selection = None;
            self.fit_pins();
            self.message = feedback.into();
            return;
        }
        let positions =
            pins.into_iter().map(|pin| (self.group(pin.pick).slug.clone(), self.item(pin.pick).id.clone(), pin.origin)).collect::<Vec<_>>();
        let board = self.board;
        self.update_library(
            move |socket| {
                for (index, (slug, id, pos)) in positions.iter().enumerate() {
                    crate::library::pin(socket, slug, id, *pos).map_err(|error| format!("Arranged {index} of {}. {error}", positions.len()))?;
                }
                Ok(())
            },
            move |s, _, ()| {
                if s.page == 1 && s.board == board {
                    s.fit_pins();
                    s.message = feedback.into();
                }
            },
        );
    }
}

pub fn pinboard(s: &Pour, k: Theme, w: f32, h: f32) -> El {
    let margin = Grid::new(w).margin;
    let height = h - PIN_BAR;
    s.pin_viewport.set([w, height]);
    let scale = base_scale(w, height) * s.zoom;
    let mut canvas = el()
        .key("pinboard-canvas")
        .label("Pan canvas")
        .size(w, height)
        .fill(k.sunken)
        .clip_rounded(0.)
        .on_magnify(|s: &mut Pour, e, tx| {
            tx.instant();
            zoom(s, 1. + e.delta, e.x, e.y);
            true
        })
        .on_drag(|s: &mut Pour, d, tx| {
            tx.instant();
            if d.phase == Phase::Down {
                d.data_xy = s.pan;
            }
            s.pan = if d.cancelled() { d.data_xy } else { [d.data_xy[0] + d.dx, d.data_xy[1] + d.dy] };
        })
        .on_wheel(|s: &mut Pour, w, tx| {
            tx.instant();
            s.pan[0] += w.dx;
            s.pan[1] += w.dy;
            true
        });
    let viewport = [canvas_width(s, w), height];
    for Pin { pick: p, origin: anchor, width, height } in s.pins() {
        let item = s.item(p);
        let (width, height) = (width * scale, height * scale);
        let x = s.pan[0] + anchor[0] * scale;
        let y = s.pan[1] + anchor[1] * scale;
        let mut card = action(format!("pin-{}", s.key(p)), picture_name(item), move |s, tx| s.inspect(p, format!("pin-{}", s.key(p)), tx))
            .absolute(x, y)
            .size(width, height)
            .on_drag(move |s: &mut Pour, d, tx| {
                tx.instant();
                move_pin(s, p, d, tx, anchor, scale)
            })
            .child(image(item, width, height, k));
        if outside_canvas(viewport, x, y, width, height) {
            card = card.tab_index(-1);
        }
        if s.selection == Some(p) {
            card = card.outline(2., 3., k.focus);
        }
        canvas = canvas.child(card);
    }
    let disabled = s.busy || s.read_only() || s.saves().is_empty() || s.caption.is_some();
    let snap = button(k, "btn-snap-grid", "Snap 24px", false, |s, _| s.snap = !s.snap).role("checkbox").checked(s.snap).px(10.);
    let mut controls = row()
        .gap(if w < 900. { 8. } else { 16. })
        .center_y()
        .child(if s.snap { snap.fill(k.selected) } else { snap })
        .child(quiet_link(k, "btn-fit-board", "Fit", s.saves().is_empty() || s.caption.is_some(), |s, _| s.fit_pins()));
    for (key, name, order) in
        [("btn-tidy-grid", "Reset layout", Arrangement::Tidy), ("btn-sort-lightness", "Sort by lightness", Arrangement::Lightness)]
    {
        controls = controls.child(quiet_link(k, key, name, disabled, move |s, _| s.arrange(order)));
    }
    for (key, name, caption, f) in [
        ("zoom-out", "Zoom out", "−".to_owned(), 0.8),
        ("zoom-reset", "Reset zoom", format!("{:.0}%", s.zoom * 100.), 1.),
        ("zoom-in", "Zoom in", "+".to_owned(), 1.25),
    ] {
        let reset = f == 1.;
        controls = controls.child(
            action(key, format!("{name} · {caption}"), move |s, _| {
                if reset {
                    s.zoom = 1.;
                    s.pan = [0., 0.]
                } else {
                    zoom(s, f, w / 2., height / 2.)
                }
            })
            .size(if reset { 48. } else { 32. }, 36.)
            .radius(6.)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .child(label(caption, if reset { "caption" } else { "heading" }, k.soft)),
        );
    }
    col()
        .w_full()
        .h_full()
        .child(row().w_full().h(PIN_BAR).px(margin).gap(24.).justify_between().center_y().child(boards(s, k)).child(controls))
        .child(canvas)
}

impl Pour {
    pub fn split_discovery(&self, width: f32) -> bool {
        !self.demo && !self.following && width < 1280.
    }
}

pub fn discover(s: &Pour, k: Theme, width: f32, height: f32, reduced: bool) -> El {
    let g = Grid::new(width);
    let mut tabs = row().gap(if width < 980. { 12. } else { 24. }).px(g.margin).h(64.).center_y().w_full();
    for (on, title) in [(false, "Community"), (true, "Following")] {
        tabs = tabs.child(link(k, format!("feed-{}", title.to_lowercase()), title, on == s.following, move |s, tx| {
            if on {
                s.show_following(tx);
            } else {
                s.following = false;
                s.load_discover();
                s.filter_feed(s.feed_color, tx);
            }
        }));
    }
    if !s.demo {
        tabs = tabs
            .child(link(k, "follow-node", "Follow node", false, |s, _| s.open_dialog(Dialog::Follow, "follow-node")).disabled(s.transfer.is_some()));
    }
    tabs = tabs.child(link(k, "btn-starter-packs", "Starter packs", false, |s, _| s.open_starter("btn-starter-packs")).disabled(s.busy));
    let split = s.split_discovery(width);
    let search = !s.following && !s.demo;
    if search && !split {
        tabs = tabs.child(crate::discovery::field(s, k));
    }
    if !split && !s.pictures.active() && (!s.following || s.demo) {
        tabs = tabs.child(colors(s, k));
    }
    if !search || split {
        tabs = tabs.child(el().grow(1.));
    }
    let title = if s.destination().is_ok() { format!("Repour to {}", s.destination_name()) } else { "Choose a board".into() };
    let destination = action("repour-destination", &title, |s, _| s.show_boards = !s.show_boards)
        .h(36.)
        .gap(6.)
        .min_w(0.)
        .shrink()
        .hover_group()
        .a11y_selected(s.show_boards)
        .disabled(s.busy)
        .child(label(if width < 900. { s.destination_name() } else { title }, "label", k.soft).group_color(k.ink).min_w(0.).truncate())
        .child(label("⌄", "body", k.soft).a11y_hidden());
    tabs = tabs.child(destination.max_w(if search { 172. } else { width }));
    let mut page = col().w_full().h_full().child(tabs);
    let mut available = height - 64.;
    if split {
        let mut bar = row().h(48.).center_y().w_full().gap(24.).px(g.margin).child(crate::discovery::field(s, k));
        if !s.pictures.active() {
            bar = bar.child(colors(s, k));
        }
        page = page.child(bar);
        available -= 48.;
    }
    if s.following {
        available -= s.following_height();
        if !s.demo {
            page = page.child(crate::peers::toolbar(s, k, width, g.margin));
        }
        if !s.pictures.recent && !s.peers.is_empty() {
            page = page.child(crate::peers::view(s, k, width, g.margin));
        }
    }
    if let Some(message) = s.pictures.status() {
        if s.pictures.recent {
            let mut blank = col().size(width, available).center().gap(16.);
            if s.pictures.results.is_some() && s.pictures.error.is_none() && s.peers.is_empty() && !s.network.iter().any(|b| b.following) {
                blank = blank
                    .child(label("Follow a creator to see their pictures here.", "heading", k.ink).key("following-empty").role("status"))
                    .child(button(k, "browse-community", "Browse community", true, |s, _| s.refresh_discover()));
            } else {
                blank = blank.child(label(message, "heading", k.soft).key("following-status").role("status"));
            }
            return page.child(blank);
        }
        return page
            .child(col().size(width, available).center().child(label(message, "heading", k.soft).key("discover-search-status").role("status")));
    }
    if s.pictures.results.is_some() {
        return page.child(gallery::explore(s, k, width, available, reduced));
    }
    if !s.following && !s.covers().is_empty() && s.offline {
        let mut status = row().h(40.).gap(16.).px(g.margin).center_y();
        if s.discovering {
            status = status.child(label("Refreshing community boards…", "body", k.soft).role("status"));
        } else {
            status = status.child(label("Discover is offline. Showing cached boards.", "body", k.soft).role("status")).child(link(
                k,
                "retry-discover",
                "Try again",
                true,
                |s, _| s.load_discover(),
            ));
        }
        page = page.child(status);
        available -= 40.;
    }
    let content = if s.covers().is_empty() {
        let blank = col().key("discover-stream").size(width, available).center().gap(16.);
        if s.feed_color.is_some() {
            blank
                .child(label("Nothing in that colour yet.", "heading", k.ink))
                .child(link(k, "clear-feed-color", "All colours", true, |s, tx| s.filter_feed(None, tx)))
        } else if s.following && !s.peers.is_empty() {
            blank.child(label("No cached boards yet.", "heading", k.ink).key("following-empty").role("status"))
        } else if s.following {
            blank.child(label("Follow a creator to see their boards here.", "heading", k.ink)).child(button(
                k,
                "browse-community",
                "Browse community",
                true,
                |s, _| s.refresh_discover(),
            ))
        } else if s.discovering {
            blank.child(label("Finding community boards…", "heading", k.soft).key("discover-loading").role("status"))
        } else {
            let message = if s.offline { "Discover is offline." } else { "No community boards yet." };
            blank
                .child(label(message, "heading", k.ink).key("discover-empty").role("status"))
                .child(button(k, "retry-discover", "Try again", true, |s, _| s.load_discover()))
                .child(link(k, "back-to-wall", "Back to your wall", false, |s, _| s.go(0)))
        }
    } else {
        gallery::explore(s, k, width, available, reduced)
    };
    page.child(content)
}
