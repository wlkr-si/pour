use super::{Panel, Studio, contrast, theme, visible, vision};
use crate::{Pour, brand::*, library, share, view::button};
use rune::{El, ScrollSpec, Tx, col, el, row};
use std::path::Path;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Cvd,
    Contrast,
    Theme,
}

enum Report {
    Cvd(vision::Report),
    Contrast(contrast::Report),
    Theme(Box<theme::Report>),
}

#[derive(Default)]
pub(super) struct State {
    report: Option<Result<Report, String>>,
    dark: Option<bool>,
    file: Option<String>,
}

impl Kind {
    fn state_mut(self, p: &mut Studio) -> &mut State {
        match self {
            Self::Cvd => &mut p.cvd,
            Self::Contrast => &mut p.contrast,
            Self::Theme => &mut p.theme,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Cvd => "cvd",
            Self::Contrast => "contrast",
            Self::Theme => "theme",
        }
    }

    fn copy_key(self) -> &'static str {
        match self {
            Self::Cvd => "btn-copy-cvd-path",
            Self::Contrast => "btn-copy-contrast-path",
            Self::Theme => "btn-copy-theme-path",
        }
    }

    fn request(self, socket: &Path, slug: &str, options: &[&str]) -> Result<serde_json::Value, String> {
        let (mut args, action) = match self {
            Self::Cvd => (vec!["palette", slug, "--cvd"], "simulate color vision"),
            Self::Contrast => (vec!["contrast", slug], "view the contrast matrix"),
            Self::Theme => (vec!["theme", slug], "derive UI themes"),
        };
        args.extend_from_slice(options);
        let reply = library::call(socket, &args).map_err(|e| library::feature_error(e, action))?;
        if reply["board"] != slug || reply["dry_run"] != false || reply["changed"] != !options.is_empty() {
            return Err("Couldn’t verify the palette response.".into());
        }
        Ok(reply)
    }

    fn export(self, socket: &Path, slug: &str, dark: bool, now: i64) -> Result<String, String> {
        let theme = if dark { "dark" } else { "light" };
        let path = share::export_path(socket, &format!("{slug}-{}-{theme}-{now}.png", self.id()))?;
        let file = path.to_str().ok_or("Invalid export path")?;
        let reply = self.request(socket, slug, &["--out", file, "--theme", theme])?;
        if !share::verified_png(&path, &reply) || (self == Self::Theme && share::png_size(&path) != Some((1600, 900))) {
            return Err("Couldn’t verify the exported PNG.".into());
        }
        Ok(file.to_owned())
    }

    pub(super) fn view(self, s: &Pour, p: &Studio, k: Theme, width: f32, height: f32, now: i64) -> El {
        let (state, title) = match self {
            Self::Cvd => (&p.cvd, "CVD card"),
            Self::Contrast => (&p.contrast, "contrast card"),
            Self::Theme => (&p.theme, "theme card"),
        };
        let compact = self == Self::Theme && height < 600.;
        let header = if compact { if state.file.is_some() { 40. } else { 52. } } else { 64. };
        let bottom = if compact { 4. } else { 24. };
        let mut body = col().key(format!("palette-{}", self.id())).w(width).h(height).pb(bottom).scroll(ScrollSpec::default());
        let Some(board) = p.board.map(|i| &s.boards[i]) else {
            return body.child(label("No boards yet.", "body", k.soft));
        };
        let mut head = row()
            .w_full()
            .h(header)
            .pr(6.)
            .gap(16.)
            .center_y()
            .child(label(&board.title, "heading", k.ink).min_w(0.).truncate())
            .child(el().grow(1.));
        let report = match &state.report {
            Some(Ok(report)) => report,
            Some(Err(message)) => return body.child(head).child(label(message, "body", k.soft).role("status").max_w(width).wrap()),
            None => return body.child(head).child(label("Loading palette…", "body", k.soft).role("status")),
        };
        let dark = state.dark.unwrap_or(k.dark);
        if s.demo && self != Self::Theme {
            head = head.child(label("Connect to your library to export this card.", "body", k.soft).role("status"));
        } else {
            if self == Self::Theme {
                head = head.child(label("Card canvas", "body", k.soft));
            }
            let picker = if self == Self::Theme { "Theme card canvas".into() } else { format!("{title} theme") };
            let themes = share::theme_picker(k, self.id(), &picker, dark, s.busy, move |s, value| {
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    let state = self.state_mut(p);
                    state.dark = Some(value);
                    state.file = None;
                }
            });
            let caption = if s.busy { "Exporting…".into() } else { format!("Export {title}") };
            let export = button(k, format!("btn-export-{}", self.id()), &caption, true, move |s, tx| s.export_card(self, dark, tx));
            head = head.child(themes).child(export.aria_disabled(s.busy));
        }
        body = body.child(head);
        if let Some(file) = &state.file {
            let copy = share::copy_path(s, k, now, self.copy_key(), title, file);
            body = body.child(
                row()
                    .w_full()
                    .center_y()
                    .gap(12.)
                    .pr(6.)
                    .mb(if compact { 0. } else { 8. })
                    .child(label("Saved", "label", k.ink).role("status"))
                    .child(label(file, "code", k.soft).grow(1.).min_w(0.).wrap())
                    .child(if compact { copy.h(32.) } else { copy }),
            );
        }
        let receipt = if compact { 32. } else { 44. };
        let space = height - header - bottom - 4. - if state.file.is_some() { receipt } else { 0. };
        body.child(match report {
            Report::Cvd(data) => data.view(s, k, width, space, now),
            Report::Contrast(data) => data.view(k, width, space),
            Report::Theme(data) => data.view(p, width, space, s.busy),
        })
    }
}

impl Pour {
    pub(super) fn load_card(&mut self, kind: Kind) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        let Some(board) = p.board.map(|i| &self.boards[i]) else { return };
        let state = kind.state_mut(p);
        if matches!(state.report, Some(Ok(_))) {
            return;
        }
        if self.demo && kind != Kind::Theme {
            state.report = Some(match kind {
                Kind::Theme => unreachable!(),
                Kind::Cvd => vision::Report::demo(&visible::<5>(board.items.iter())).map(Report::Cvd),
                Kind::Contrast => Ok(Report::Contrast(contrast::Report::demo(visible::<6>(board.items.iter())))),
            });
            return;
        }
        state.report = None;
        let slug = board.slug.clone();
        let sample = self.demo.then(|| theme::sample(board));
        self.studio_request(
            move |socket| {
                let result = if let Some(board) = sample {
                    share::with_sample(&[board], |root| share::cli_result(root, &["theme", &slug]))
                } else {
                    kind.request(socket, &slug, &[])
                };
                Ok(result.and_then(|value| match kind {
                    Kind::Theme => theme::Report::read(value).map(Report::Theme),
                    Kind::Cvd => vision::Report::read(value).map(Report::Cvd),
                    Kind::Contrast => contrast::Report::read(value).map(Report::Contrast),
                }))
            },
            move |s, report| {
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    kind.state_mut(p).report = Some(report);
                }
            },
        );
    }

    fn export_card(&mut self, kind: Kind, dark: bool, tx: &mut Tx) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        if self.busy {
            return;
        }
        if self.demo {
            self.message = "Connect to your library to export a theme card.".into();
            return;
        }
        let Some(board) = p.board else { return };
        let slug = self.boards[board].slug.clone();
        let now = tx.unix_ms();
        self.copied = None;
        kind.state_mut(p).file = None;
        self.studio_request_tx(
            move |socket| kind.export(socket, &slug, dark, now),
            move |s, tx, file| {
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    kind.state_mut(p).file = Some(file);
                    tx.scroll_into_view(kind.copy_key());
                    if tx.focused() == Some(&format!("btn-export-{}", kind.id())) {
                        tx.focus(kind.copy_key(), true);
                    }
                }
            },
        );
    }
}
