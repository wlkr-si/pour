use super::{Drawer, Export, copy_path, export_path, theme_picker};
use crate::{
    Pour,
    brand::*,
    library,
    view::{button, link, radio},
};
use rune::{El, col, row};
use std::{io::Read, path::Path};

#[derive(Default)]
pub(super) struct State {
    dark: Option<bool>,
    pub result: Option<Result<Receipt, String>>,
}

pub(super) struct Receipt {
    file: String,
    summary: String,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Format {
    #[default]
    Portrait,
    Square,
    Landscape,
}

impl Format {
    fn spec(self) -> (&'static str, &'static str, u32, u32) {
        match self {
            Self::Portrait => ("portrait", "Portrait 4:5", 1080, 1350),
            Self::Square => ("square", "Square 1:1", 1080, 1080),
            Self::Landscape => ("landscape", "Landscape 16:9", 1600, 900),
        }
    }

    fn picker(self, k: Theme, busy: bool) -> El {
        let mut choices = row().role("radiogroup").label("Carousel format").w_full().justify_between();
        for format in [Self::Portrait, Self::Square, Self::Landscape] {
            let (id, name, ..) = format.spec();
            let option = radio(k, format!("deck-{id}"), name, self == format, move |s, _| {
                if let Some(drawer) = &mut s.share
                    && drawer.format != format
                {
                    drawer.format = format;
                    drawer.deck.result = None;
                }
            });
            choices = choices.child(option.disabled(busy));
        }
        choices
    }

    fn export(self, socket: &Path, slug: &str, theme: &str, now: i64) -> Result<Receipt, String> {
        let (format, _, width, height) = self.spec();
        let path = export_path(socket, &format!("{slug}-deck-{format}-{theme}-{now}"))?;
        let dir = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
        let reply = library::call(socket, &["deck", slug, "--out", dir, "--format", format, "--theme", theme])
            .map_err(|e| library::feature_error(e, "export carousel decks"))?;
        let invalid = "Couldn’t verify the slides. Check the exports folder.";
        let slides = reply["slides"].as_array().ok_or(invalid)?;
        if reply["changed"] != true
            || reply["dry_run"] != false
            || reply["board"] != slug
            || reply["dir"] != dir
            || reply["format"] != format
            || reply["theme"] != theme
            || reply["width"] != width
            || reply["height"] != height
            || !path.symlink_metadata().is_ok_and(|m| m.is_dir())
            || slides.is_empty()
        {
            return Err(invalid.into());
        }
        for (i, slide) in slides.iter().enumerate() {
            let name = slide.as_str().ok_or(invalid)?;
            if !name.starts_with(&format!("{:02}-", i + 1))
                || name.contains('/')
                || !name.ends_with(".png")
                || super::png_size(&path.join(name)) != Some((width, height))
            {
                return Err(invalid.into());
            }
        }
        Ok(Receipt { file: dir.into(), summary: format!("Saved  ·  {} slides  ·  {width} × {height}", slides.len()) })
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Html,
    Slideshow,
    Pdf,
    Svg,
    Deck(Format),
}

impl Kind {
    pub fn state_mut(self, drawer: &mut Drawer) -> &mut State {
        match self {
            Self::Html => &mut drawer.html,
            Self::Slideshow => &mut drawer.slideshow,
            Self::Pdf => &mut drawer.pdf,
            Self::Svg => &mut drawer.svg,
            Self::Deck(_) => &mut drawer.deck,
        }
    }

    pub fn copy_key(self) -> &'static str {
        match self {
            Self::Html => "btn-copy-html-path",
            Self::Slideshow => "btn-copy-slideshow-path",
            Self::Pdf => "btn-copy-pdf-path",
            Self::Svg => "btn-copy-svg-path",
            Self::Deck(_) => "btn-copy-deck-path",
        }
    }

    pub fn result_key(self) -> &'static str {
        match self {
            Self::Html => "html-result",
            Self::Slideshow => "slideshow-result",
            Self::Pdf => "pdf-result",
            Self::Svg => "svg-result",
            Self::Deck(_) => "deck-result",
        }
    }

    pub fn export(self, socket: &Path, slug: &str, dark: bool, now: i64, demo: Option<&[library::Board]>) -> Result<Receipt, String> {
        let theme = if dark { "dark" } else { "light" };
        let (ext, flag, count_key, action, unit) = match self {
            Self::Html => ("html", "--single-file", "items", "export offline HTML", "item"),
            Self::Slideshow => ("html", "--slideshow", "slides", "export slideshow HTML", "slide"),
            Self::Pdf => ("pdf", "--pdf", "pages", "export PDF lookbooks", "page"),
            Self::Svg => ("svg", "--svg", "items", "export vector SVG sheets", "item"),
            Self::Deck(format) => return format.export(socket, slug, theme, now),
        };
        let suffix = if self == Self::Slideshow { "-slideshow" } else { "" };
        let path = export_path(socket, &format!("{slug}{suffix}-{theme}-{now}.{ext}"))?;
        let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
        let args: &[&str] = if self == Self::Slideshow {
            &["export", slug, flag, file, "--theme", theme]
        } else {
            &["export", flag, slug, "--out", file, "--theme", theme]
        };
        let reply =
            if let Some(boards) = demo { super::with_sample(boards, |root| super::cli_result(root, args)) } else { library::call(socket, args) }
                .map_err(|e| {
                    if e == "Use --force to overwrite a slideshow." {
                        "This slideshow already exists. Export again to save a new copy.".into()
                    } else {
                        library::feature_error(e, action)
                    }
                })?;
        let error = format!("Couldn’t verify the {} file. Check the exports folder.", ext.to_ascii_uppercase());
        let invalid = error.as_str();
        let bytes = reply["bytes"].as_u64().ok_or(invalid)?;
        let count = reply[count_key].as_u64().ok_or(invalid)?;
        if reply["changed"] != true
            || reply["dry_run"] != false
            || reply["board"] != slug
            || reply["theme"] != theme
            || reply["file"] != file
            || (self == Self::Slideshow && count < 2)
            || bytes == 0
            || !path.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() == bytes)
        {
            return Err(invalid.into());
        }
        if matches!(self, Self::Pdf | Self::Svg) {
            let signature: &[u8] = if self == Self::Pdf { b"%PDF-1.4" } else { b"<svg " };
            let mut header = [0; 8];
            if (self == Self::Pdf && count == 0)
                || std::fs::File::open(&path).and_then(|mut f| f.read_exact(&mut header)).is_err()
                || !header.starts_with(signature)
            {
                return Err(invalid.into());
            }
        }
        let plural = if count == 1 { "" } else { "s" };
        let size = if self == Self::Svg { format!("{bytes} bytes") } else { library::byte_size(bytes) };
        let summary = format!("Saved  ·  {size}  ·  {count} {unit}{plural}");
        Ok(Receipt { file: file.into(), summary })
    }

    pub fn view(self, s: &Pour, drawer: &Drawer, k: Theme, now: i64, width: f32, busy: bool) -> El {
        let (state, key, prefix, title, name, default_dark) = match self {
            Self::Html => (&drawer.html, "btn-export-html", "html", "HTML", "offline HTML", k.dark),
            Self::Slideshow => (&drawer.slideshow, "btn-export-slideshow", "slideshow", "slideshow", "Slideshow HTML", k.dark),
            Self::Pdf => (&drawer.pdf, "btn-export-pdf", "pdf", "PDF", "PDF lookbook", false),
            Self::Svg => (&drawer.svg, "btn-export-svg", "svg", "SVG", "vector SVG", k.dark),
            Self::Deck(_) => (&drawer.deck, "btn-export-deck", "deck", "carousel deck", "carousel deck", k.dark),
        };
        let dark = state.dark.unwrap_or(default_dark);
        let unavailable = s.demo && self != Self::Slideshow;
        let disabled = busy || unavailable;
        let caption = if drawer.working == Some(key) { "Exporting…".into() } else { format!("Export {name}") };
        let export = button(k, key, &caption, false, move |s, tx| s.export_board(key, Export::Document { kind: self, dark }, tx))
            .border(1., if disabled { k.line } else { k.strong })
            .disabled(disabled);
        let theme_title = match self {
            Self::Html => "Offline HTML theme",
            Self::Slideshow => "Slideshow theme",
            Self::Pdf => "PDF lookbook theme",
            Self::Svg => "Vector SVG theme",
            Self::Deck(_) => "Carousel deck theme",
        };
        let themes = theme_picker(k, prefix, theme_title, dark, busy, move |s, value| {
            if let Some(drawer) = &mut s.share {
                let state = self.state_mut(drawer);
                state.dark = Some(value);
                state.result = None;
            }
        });
        let mut panel = col().key(format!("{prefix}-export")).w(width).gap(8.);
        if let Self::Deck(format) = self {
            panel = panel.child(format.picker(k, busy));
        }
        panel = panel.child(row().w_full().center_y().justify_between().child(export).child(themes));
        let result = if unavailable {
            let message = match self {
                Self::Html | Self::Slideshow => "Connect to your library to export offline HTML.",
                Self::Pdf => "Connect to your library to export a PDF lookbook.",
                Self::Svg => "Connect to your library to export vector SVG.",
                Self::Deck(_) => "Connect to your library to export a carousel deck.",
            };
            label(message, "body", k.soft).role("status")
        } else {
            match &state.result {
                None => return panel,
                Some(Err(error)) => label(error, "body", k.danger).role("alert"),
                Some(Ok(receipt)) => {
                    let copy = copy_path(s, k, now, self.copy_key(), title, &receipt.file);
                    let file = receipt.file.clone();
                    let reveal = link(
                        k,
                        format!("reveal-{prefix}"),
                        if cfg!(target_os = "macos") { "Show in Finder" } else { "Show in folder" },
                        true,
                        move |s, tx| {
                            if tx.reveal_path(Path::new(&file)).is_err()
                                && let Some(drawer) = s.share.as_mut()
                            {
                                drawer.error = Some("Couldn’t show the file. Copy its path to open it.");
                                tx.scroll_into_view("share-error");
                            }
                        },
                    );
                    return panel.child(
                        col()
                            .key(self.result_key())
                            .w_full()
                            .gap(8.)
                            .child(
                                row().w_full().center_y().justify_between().child(label(&receipt.summary, "label", k.ink).role("status")).child(copy),
                            )
                            .child(reveal.justify_start())
                            .child(label(&receipt.file, "code", k.soft).wrap().max_w(width)),
                    );
                }
            }
        };
        panel.child(result.key(self.result_key()).max_w(width).wrap())
    }
}
