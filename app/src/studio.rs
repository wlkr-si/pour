use crate::{
    Pour, activity, board,
    brand::*,
    cluster, color, diff, digest, duplicates, font, health, palette, profile, sample, snapshots, starter, taste, taxonomy, trash, update,
    view::{link, notice},
};
use rune::{El, Tx, col, row};
use std::path::Path;

pub enum Studio {
    Duplicates(duplicates::Review),
    Diff(diff::Comparison),
    Health(Option<health::Report>),
    Activity(activity::Timeline),
    Updates,
    Trash(trash::Bin),
    Profile(Box<profile::Editor>),
    Board(Box<board::Editor>),
    Starter(Box<starter::Studio>),
    Snapshots(Box<snapshots::Timeline>),
    Taxonomy(Box<taxonomy::Manager>),
    Palette(Box<palette::Studio>),
    Color(Box<color::Inspector>),
    Font(Box<font::Inspector>),
    Sample(Box<sample::Inspector>),
    Taste(Box<taste::Taste>),
    Digest(Box<digest::Digest>),
    Cluster(Box<cluster::Studio>),
}

impl Pour {
    pub fn start_studio(&mut self, trigger: &str, studio: Studio) {
        if self.share.is_none() {
            trigger.clone_into(&mut self.layer_trigger);
        }
        self.commands = None;
        self.share = None;
        self.show_boards = false;
        self.bulk = None;
        self.undo = None;
        self.message.clear();
        self.studio = Some(studio);
    }

    pub fn dismiss_studio(&mut self, tx: &mut Tx) {
        let trigger = match &mut self.studio {
            Some(Studio::Diff(d)) => d.cancel_choice(),
            Some(Studio::Cluster(c)) => c.cancel().then(|| "cluster-apply".to_owned()),
            Some(Studio::Taxonomy(t)) if !self.busy => t.cancel_rename(),
            Some(Studio::Snapshots(t)) if !self.busy => t.cancel_restore(),
            _ => None,
        };
        if let Some(key) = trigger {
            self.message.clear();
            tx.focus(key, true);
        } else {
            self.close_studio();
        }
    }

    pub fn close_studio(&mut self) {
        if self.busy
            && matches!(
                self.studio,
                Some(
                    Studio::Profile(_)
                        | Studio::Starter(_)
                        | Studio::Trash(_)
                        | Studio::Board(_)
                        | Studio::Snapshots(_)
                        | Studio::Taxonomy(_)
                        | Studio::Palette(_)
                        | Studio::Color(_)
                        | Studio::Font(_)
                        | Studio::Sample(_)
                        | Studio::Taste(_)
                        | Studio::Digest(_)
                        | Studio::Cluster(_)
                )
            )
        {
            return;
        }
        self.studio = match self.studio.take() {
            Some(Studio::Digest(d)) => d.back.map(Studio::Taste),
            Some(Studio::Color(c)) => c.back,
            _ => None,
        };
        if self.undo.is_none() {
            self.message.clear();
        }
    }

    pub fn studio_request<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, T) + Send + 'static,
    ) {
        self.studio_request_tx(work, move |s, _, value| done(s, value));
    }

    pub fn studio_request_tx<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(&Path) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Tx, T) + Send + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        if self.undo.is_none() {
            self.message.clear();
        }
        let (socket, handle) = (self.socket.clone(), self.handle.clone());
        std::thread::spawn(move || {
            let result = work(&socket);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                if s.undo.is_some() {
                    s.undo_until = tx.unix_ms() + shared("motion", "noticeStay") as i64;
                    tx.wake_at_unix(s.undo_until);
                    if tx.focus_visible() {
                        tx.focus("bulk-undo", true);
                    }
                }
                if s.studio.is_none() {
                    return;
                }
                match result {
                    Ok(value) => done(s, tx, value),
                    Err(message) if s.undo.is_some() => s.message.push_str(&format!(". {message}")),
                    Err(message) => s.message = message,
                }
            });
        });
    }
}

pub fn page(width: f32, height: f32) -> El {
    let inset = shared("stroke", "focus") + shared("stroke", "focusOffset");
    col().w(width + 2. * inset).h(height).px(inset).scroll(rune::ScrollSpec::default())
}

pub fn view(s: &Pour, studio: &Studio, k: Theme, cx: &rune::Cx<Pour>) -> El {
    let (w, h, now) = (cx.window_width(), cx.window_height(), cx.unix_ms());
    let (key, title) = match studio {
        Studio::Duplicates(_) => ("dedupe", "Find duplicates"),
        Studio::Diff(_) => ("diff", "Diff two boards"),
        Studio::Health(_) => ("doctor", "Library health"),
        Studio::Activity(_) => ("activity", "Activity history"),
        Studio::Updates => ("updates", "Updates"),
        Studio::Snapshots(_) => ("snapshots", "Snapshots"),
        Studio::Taxonomy(_) => ("taxonomy", "Manage tags & sections"),
        Studio::Palette(_) => ("palette", "Palette studio"),
        Studio::Color(_) => ("color", "Color inspector"),
        Studio::Sample(_) => ("sample", "Image sampler"),
        Studio::Font(_) => ("font", "Font inspector"),
        Studio::Taste(_) => ("taste", "Library taste"),
        Studio::Digest(_) => ("digest", "Weekly digest"),
        Studio::Cluster(_) => ("cluster", "Cluster board"),
        Studio::Profile(editor) => return profile::view(s, editor, k, h, now),
        Studio::Board(editor) => return board::view(s, editor, k, h),
        Studio::Starter(editor) => return starter::view(s, editor, k, h, now),
        Studio::Trash(bin) => return trash::view(s, bin, k, w, h),
    };
    let trigger = match studio {
        Studio::Digest(d) if d.back.is_some() => "taste-digest",
        Studio::Color(c) if c.back.is_some() => &c.trigger,
        _ => &s.layer_trigger,
    };
    let mut panel = col().key(format!("{key}-studio")).role("dialog").label(title).focus_return(trigger);
    if s.audit.is_none() {
        panel = panel.modal_tx(true, |s: &mut Pour, tx: &mut Tx| {
            s.dismiss_studio(tx);
            tx.instant();
        });
    }
    let close = link(k, format!("{key}-close"), "Close", false, |s, _| s.close_studio());
    let close = if matches!(studio, Studio::Color(_) | Studio::Font(_) | Studio::Sample(_))
        || matches!(studio, Studio::Palette(p) if p.theme_focus.is_some())
    {
        close
    } else {
        close.autofocus()
    };
    if matches!(studio, Studio::Health(_) | Studio::Activity(_) | Studio::Updates) {
        let width = w.min(408.);
        panel = panel
            .absolute(w - width, 64.)
            .size(width, h - 64.)
            .fill(k.raised)
            .border_sides([1., 0., 0., 1.], k.line)
            .px(24.)
            .pb(24.)
            .child(row().w_full().h(56.).justify_between().center_y().child(label(title, "heading", k.ink)).child(close));
        return match studio {
            Studio::Health(report) => panel
                .gap(if h < 752. { 12. } else { 24. })
                .scroll(rune::ScrollSpec::default())
                .child(health::view(s, report.as_ref(), k, now, h < 752.))
                .child(link(k, "doctor-activity", "View activity", true, |s, _| s.open_activity(&s.layer_trigger.clone())).disabled(s.busy)),
            Studio::Activity(t) => panel.child(activity::view(s, t, k, width - 48., h - 144.)),
            Studio::Updates => panel.scroll(rune::ScrollSpec::default()).child(update::view(s, k, now)),
            _ => unreachable!(),
        };
    }
    let pad = Grid::new(w).margin;
    let width = (w - pad * 2.).min(1104.);
    let mut heading = row().w(width).h(64.).center_y().justify_between().child(label(title, "title", k.ink));
    if let Studio::Taste(t) = studio {
        heading = heading.child(taste::controls(s, t, k, width));
    }
    if let Studio::Digest(d) = studio {
        heading = heading.child(digest::periods(s, d, k));
    }
    if let Studio::Cluster(c) = studio {
        heading = heading.child(cluster::controls(s, c, k));
    }
    if let Studio::Color(c) = studio {
        heading = heading.child(color::controls(s, c, k));
    }
    if let Studio::Sample(i) = studio {
        heading = heading.child(sample::controls(s, i, k, width));
    }
    if let Studio::Font(f) = studio {
        heading = heading.child(font::controls(s, f, k, width));
    }
    if let Studio::Palette(p) = studio {
        heading = heading.child(palette::modes(p, k, s.busy, width));
    }
    if let Studio::Diff(d) = studio
        && let Some(export) = diff::export_button(s, d, k)
    {
        heading = heading.child(export);
    }
    panel = panel
        .absolute(0., 0.)
        .size(w, h)
        .fill(k.bg)
        .items_center()
        .child(
            row()
                .w_full()
                .h(64.)
                .pl((cx.chrome_insets().leading + 12.).max(pad))
                .pr(pad)
                .center_y()
                .justify_between()
                .window_drag()
                .child(logo(k))
                .child(close),
        )
        .child(heading);
    let body = match studio {
        Studio::Duplicates(review) => duplicates::view(s, review, k, width, h - 128.),
        Studio::Diff(diff) => diff::view(s, diff, k, width, h - 128., now),
        Studio::Taxonomy(t) => taxonomy::view(s, t, k, width, h - 128.),
        Studio::Taste(t) => taste::view(s, t, k, width, h - 128., now),
        Studio::Digest(d) => digest::view(s, d, k, width, h - 128., now),
        Studio::Cluster(c) => cluster::view(s, c, k, width, h - 128.),
        Studio::Sample(i) => sample::view(s, i, k, width, h - 128., now),
        Studio::Font(f) => font::view(s, f, k, width, h - 128., now),
        Studio::Color(c) => color::view(s, c, k, width, h - 128., now),
        Studio::Palette(p) => palette::view(s, p, k, width, h - 128., now),
        Studio::Snapshots(t) => snapshots::view(s, t, k, width, h - 128.),
        Studio::Activity(_) | Studio::Health(_) | Studio::Updates | Studio::Profile(_) | Studio::Board(_) | Studio::Starter(_) | Studio::Trash(_) => {
            unreachable!()
        }
    };
    panel = panel.child(body);
    if !s.busy && !s.message.is_empty() {
        panel = panel.child(notice(s, k, w, h));
    }
    panel
}
