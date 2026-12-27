use crate::{Dialog, Pick, Pour, brand::*, gallery, view::*};
use rune::{Drag, El, Phase, col, el, row};

pub fn zoom(s: &mut Pour, f: f32, cx: f32, cy: f32) {
    let z = (s.zoom * f).clamp(0.2, 4.);
    for (offset, center) in s.pan.iter_mut().zip([cx, cy]) {
        *offset = center + (*offset - center) * z / s.zoom;
    }
    s.zoom = z;
}

fn move_pin(s: &mut Pour, p: Pick, d: &mut Drag, tx: &mut rune::Tx, origin: [f32; 2], scale: f32) {
    if s.busy {
        return;
    }
    if d.phase == Phase::Down {
        d.data_xy = origin;
        return;
    }
    if d.dx.hypot(d.dy) < 3. && d.phase == Phase::Up && !d.cancelled() {
        s.inspect(p, format!("pin-{}", s.key(p)), tx);
        return;
    }
    if s.group(p).smart() {
        s.message = "Smart boards are read-only. Move pins on the original board.".into();
        return;
    }
    let position = if d.cancelled() { d.data_xy } else { [d.data_xy[0] + d.dx / scale, d.data_xy[1] + d.dy / scale] };
    let position = if s.snap && !d.cancelled() { position.map(|v| (v / 16.).round() * 16.) } else { position };
    let b = &mut s.boards[p.b];
    let item = &mut b.items[p.i];
    item.x = Some(position[0]);
    item.y = Some(position[1]);
    if !s.demo && d.phase == Phase::Up && !d.cancelled() {
        s.save_position(p, d.data_xy, position);
    }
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

    fn fit_pins(&mut self, w: f32, h: f32) {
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
        self.caption = None;
        self.selection = None;
        let fit = (w / 1280.).min(h / 672.);
        let z = ((w - Grid::new(w).margin * 2.) / (right - x)).min((h - 64.) / (bottom - y)).min(fit * 4.);
        self.zoom = z / fit;
        self.pan = [(w - (right + x) * z) / 2., (h - (bottom + y) * z) / 2.];
    }

    fn arrange(&mut self, order: Arrangement, w: f32, h: f32) {
        if self.busy || self.read_only() || self.saves().is_empty() {
            return;
        }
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
        if self.demo {
            for pin in pins {
                let item = &mut self.boards[pin.pick.b].items[pin.pick.i];
                item.x = Some(pin.origin[0]);
                item.y = Some(pin.origin[1]);
            }
            self.fit_pins(w, h);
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
                    s.fit_pins(w, h);
                }
            },
        );
    }
}

pub fn pinboard(s: &Pour, k: Theme, w: f32, h: f32) -> El {
    let margin = Grid::new(w).margin;
    let height = h - 64.;
    let fit = (w / 1280.).min(height / 672.);
    let scale = fit * s.zoom;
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
    for Pin { pick: p, origin: anchor, width, height } in s.pins() {
        let item = s.item(p);
        let (width, height) = (width * scale, height * scale);
        let mut card = action(format!("pin-{}", s.key(p)), picture_name(item), move |s, tx| s.inspect(p, format!("pin-{}", s.key(p)), tx))
            .absolute(s.pan[0] + anchor[0] * scale, s.pan[1] + anchor[1] * scale)
            .size(width, height)
            .on_drag(move |s: &mut Pour, d, tx| {
                tx.instant();
                move_pin(s, p, d, tx, anchor, scale)
            })
            .child(image(item, width, height, k));
        if s.selection == Some(p) {
            card = card.outline(2., 3., k.focus);
        }
        canvas = canvas.child(card);
    }
    let disabled = s.busy || s.read_only() || s.saves().is_empty();
    let mut controls = row()
        .gap(if w < 900. { 8. } else { 16. })
        .center_y()
        .child(link(k, "btn-snap-grid", if s.snap { "Snap grid on" } else { "Snap grid" }, s.snap, |s, _| s.snap = !s.snap))
        .child(link(k, "btn-fit-board", "Fit all", false, move |s, _| s.fit_pins(w, height)));
    for (key, name, order) in [("btn-tidy-grid", "Tidy grid", Arrangement::Tidy), ("btn-sort-lightness", "Sort by lightness", Arrangement::Lightness)]
    {
        controls = controls.child(quiet_link(k, key, name, disabled, move |s, _| s.arrange(order, w, height)));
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
        .child(row().w_full().h(64.).px(margin).gap(24.).justify_between().center_y().child(boards(s, k)).child(controls))
        .child(canvas)
}

pub fn discover(s: &Pour, k: Theme, width: f32, height: f32, reduced: bool) -> El {
    let g = Grid::new(width);
    let mut tabs = row().gap(if width < 980. { 12. } else { 24. }).px(g.margin).h(64.).center_y().w_full();
    for (on, title) in [(false, "Community"), (true, "Following")] {
        tabs = tabs.child(link(k, format!("feed-{}", title.to_lowercase()), title, on == s.following, move |s, tx| {
            s.following = on;
            s.refresh_peers();
            s.filter_feed(s.feed_color, tx);
        }));
    }
    if !s.demo {
        tabs = tabs.child(link(k, "follow-node", "Follow node", false, |s, _| s.open_dialog(Dialog::Follow, "follow-node")));
    }
    tabs = tabs
        .child(link(k, "btn-starter-packs", "Starter packs", false, |s, _| s.open_starter("btn-starter-packs")).disabled(s.busy))
        .child(colors(s, k));
    if let Some(dest) = s.writable_board()
        && width >= 900.
    {
        tabs = tabs
            .child(el().grow(1.))
            .child(label(format!("Repour to {}", s.boards[dest].title), "body", k.soft).min_w(0.).shrink().max_w(width * 0.32).truncate());
    }
    let mut page = col().w_full().h_full().child(tabs);
    let mut available = height - 64.;
    if s.following && !s.peers.is_empty() {
        page = page.child(crate::peers::view(s, k, width, g.margin));
        available -= crate::peers::HEIGHT;
    }
    let content = if s.covers().is_empty() {
        col().key("discover-stream").px(g.margin).pt(16.).child(label(
            if s.feed_color.is_some() {
                "Nothing in that colour yet."
            } else if s.following {
                "Nobody yet."
            } else {
                "No community boards yet."
            },
            "heading",
            k.ink,
        ))
    } else {
        gallery::explore(s, k, width, available, reduced)
    };
    page.child(content)
}
