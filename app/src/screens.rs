use crate::{Dialog, Pick, Pour, brand::*, gallery, view::*};
use rune::{Drag, El, Phase, col, el, row};

pub fn zoom(s: &mut Pour, f: f32, cx: f32, cy: f32) {
    let z = (s.zoom * f).clamp(0.2, 4.);
    for (offset, center) in s.pan.iter_mut().zip([cx, cy]) {
        *offset = center + (*offset - center) * z / s.zoom;
    }
    s.zoom = z;
}

fn move_pin(s: &mut Pour, p: Pick, d: &mut Drag, origin: [f32; 2], scale: f32) {
    if s.busy {
        return;
    }
    if d.phase == Phase::Down {
        d.data_xy = origin;
        return;
    }
    if d.dx.hypot(d.dy) < 3. && d.phase == Phase::Up && !d.cancelled() {
        s.selection = Some(p);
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
pub fn pinboard(s: &Pour, k: Theme, w: f32, h: f32) -> El {
    let margin = Grid::new(w).margin;
    let height = h - 64.;
    let fit = (w / 1280.).min(height / 672.);
    let scale = fit * s.zoom;
    let mut tracks = [32., 96., 48., 80., 32.];
    let widths = [224., 192., 256., 192., 192.];
    let mut bounds = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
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
    for (n, p) in s.visible().into_iter().enumerate() {
        let item = s.item(p);
        let col = n % widths.len();
        let size = widths[col];
        let high = size * item.aspect();
        let x = 48. + widths[..col].iter().sum::<f32>() + 32. * col as f32;
        let anchor = [item.x.unwrap_or(x), item.y.unwrap_or(tracks[col])];
        tracks[col] += high + 32.;
        bounds[0] = bounds[0].min(anchor[0]);
        bounds[1] = bounds[1].min(anchor[1]);
        bounds[2] = bounds[2].max(anchor[0] + size);
        bounds[3] = bounds[3].max(anchor[1] + high);
        let (width, height) = (size * scale, high * scale);
        let mut card = action(format!("pin-{}", s.key(p)), &item.title, move |s, _| s.selection = Some(p))
            .absolute(s.pan[0] + anchor[0] * scale, s.pan[1] + anchor[1] * scale)
            .size(width, height)
            .on_drag(move |s: &mut Pour, d, tx| {
                tx.instant();
                move_pin(s, p, d, anchor, scale)
            })
            .child(image(item, width, height, k));
        if s.selection == Some(p) {
            card = card.outline(2., 3., k.focus);
        }
        canvas = canvas.child(card);
    }
    let mut controls = row()
        .gap(16.)
        .center_y()
        .child(link(k, "btn-snap-grid", if s.snap { "Snap grid on" } else { "Snap grid" }, s.snap, |s, _| s.snap = !s.snap))
        .child(link(k, "btn-fit-board", "Fit all", false, move |s, _| {
            let [x, y, right, bottom] = bounds;
            if !x.is_finite() {
                return;
            }
            s.selection = None;
            let z = ((w - margin * 2.) / (right - x)).min((height - 64.) / (bottom - y)).min(fit * 4.);
            s.zoom = z / fit;
            s.pan = [(w - (right + x) * z) / 2., (height - (bottom + y) * z) / 2.];
        }));
    for (key, name, caption, f) in [
        ("zoom-out", "Zoom out", "−".to_owned(), 0.8),
        ("zoom-reset", "Reset zoom", format!("{:.0}%", s.zoom * 100.), 1.),
        ("zoom-in", "Zoom in", "+".to_owned(), 1.25),
    ] {
        let reset = f == 1.;
        controls = controls.child(
            action(key, name, move |s, _| {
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
    let mut tabs = row().gap(24.).px(g.margin).h(64.).center_y().w_full();
    for (on, title) in [(false, "Community"), (true, "Following")] {
        tabs = tabs.child(link(k, format!("feed-{}", title.to_lowercase()), title, on == s.following, move |s, tx| {
            s.following = on;
            s.refresh_peers();
            s.filter_feed(s.feed_color, tx);
        }));
    }
    if !s.demo {
        tabs = tabs.child(link(k, "follow-node", "Follow node", false, |s, _| s.open_dialog(Dialog::Follow)));
    }
    tabs = tabs.child(colors(s, k));
    if let Some(dest) = s.writable_board()
        && width >= 900.
    {
        tabs = tabs.child(el().grow(1.)).child(label(format!("Repour to {}", s.boards[dest].title), "body", k.soft).max_w(width * 0.32).truncate());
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
