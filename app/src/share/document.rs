use super::{Drawer, Export, copy_path, export_path, theme_picker};
use crate::{Pour, brand::*, library, view::button};
use rune::{El, col, row};
use std::{io::Read, path::Path};

#[derive(Default)]
pub(super) struct State {
    dark: Option<bool>,
    pub result: Option<Result<Receipt, String>>,
}

pub(super) struct Receipt {
    file: String,
    count: u64,
    bytes: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Html,
    Pdf,
}

impl Kind {
    pub fn state_mut(self, drawer: &mut Drawer) -> &mut State {
        match self {
            Self::Html => &mut drawer.html,
            Self::Pdf => &mut drawer.pdf,
        }
    }

    pub fn copy_key(self) -> &'static str {
        match self {
            Self::Html => "btn-copy-html-path",
            Self::Pdf => "btn-copy-pdf-path",
        }
    }

    pub fn result_key(self) -> &'static str {
        match self {
            Self::Html => "html-result",
            Self::Pdf => "pdf-result",
        }
    }

    pub fn export(self, socket: &Path, slug: &str, dark: bool, now: i64) -> Result<Receipt, String> {
        let (ext, flag, count_key, action) = match self {
            Self::Html => ("html", "--single-file", "items", "export offline HTML"),
            Self::Pdf => ("pdf", "--pdf", "pages", "export PDF lookbooks"),
        };
        let theme = if dark { "dark" } else { "light" };
        let path = export_path(socket, &format!("{slug}-{theme}-{now}.{ext}"))?;
        let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
        let reply = library::call(socket, &["export", flag, slug, "--out", file, "--theme", theme]).map_err(|e| library::feature_error(e, action))?;
        let invalid = match self {
            Self::Html => "Couldn’t verify the HTML file. Check the exports folder.",
            Self::Pdf => "Couldn’t verify the PDF file. Check the exports folder.",
        };
        let bytes = reply["bytes"].as_u64().ok_or(invalid)?;
        let count = reply[count_key].as_u64().ok_or(invalid)?;
        if reply["changed"] != true
            || reply["dry_run"] != false
            || reply["board"] != slug
            || reply["theme"] != theme
            || reply["file"] != file
            || bytes == 0
            || !path.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() == bytes)
        {
            return Err(invalid.into());
        }
        if self == Self::Pdf {
            let mut header = [0; 8];
            if count == 0 || std::fs::File::open(&path).and_then(|mut f| f.read_exact(&mut header)).is_err() || &header != b"%PDF-1.4" {
                return Err(invalid.into());
            }
        }
        Ok(Receipt { file: file.into(), count, bytes })
    }

    pub fn view(self, s: &Pour, drawer: &Drawer, k: Theme, now: i64, width: f32, busy: bool) -> El {
        let (state, key, prefix, title, name, unit, default_dark) = match self {
            Self::Html => (&drawer.html, "btn-export-html", "html", "HTML", "offline HTML", "item", k.dark),
            Self::Pdf => (&drawer.pdf, "btn-export-pdf", "pdf", "PDF", "PDF lookbook", "page", false),
        };
        let dark = state.dark.unwrap_or(default_dark);
        let disabled = busy || s.demo;
        let caption = if drawer.working == Some(key) { "Exporting…".into() } else { format!("Export {name}") };
        let export = button(k, key, &caption, false, move |s, tx| s.export_board(key, Export::Document { kind: self, dark }, tx))
            .border(1., if disabled { k.line } else { k.strong })
            .disabled(disabled);
        let theme_title = match self {
            Self::Html => "Offline HTML theme",
            Self::Pdf => "PDF lookbook theme",
        };
        let themes = theme_picker(k, prefix, theme_title, dark, busy, move |s, value| {
            if let Some(drawer) = &mut s.share {
                let state = self.state_mut(drawer);
                state.dark = Some(value);
                state.result = None;
            }
        });
        let panel =
            col().key(format!("{prefix}-export")).w(width).gap(8.).child(row().w_full().center_y().justify_between().child(export).child(themes));
        let result = if s.demo {
            let message = match self {
                Self::Html => "Connect to your library to export offline HTML.",
                Self::Pdf => "Connect to your library to export a PDF lookbook.",
            };
            label(message, "body", k.soft).role("status")
        } else {
            match &state.result {
                None => return panel,
                Some(Err(error)) => label(error, "body", k.danger).role("alert"),
                Some(Ok(receipt)) => {
                    let copy = copy_path(s, k, now, self.copy_key(), title, &receipt.file);
                    let plural = if receipt.count == 1 { "" } else { "s" };
                    let summary = format!("Saved  ·  {}  ·  {} {unit}{plural}", library::byte_size(receipt.bytes), receipt.count);
                    return panel.child(
                        col()
                            .key(self.result_key())
                            .w_full()
                            .child(row().w_full().center_y().justify_between().child(label(summary, "label", k.ink).role("status")).child(copy))
                            .child(label(&receipt.file, "code", k.soft).wrap().max_w(width)),
                    );
                }
            }
        };
        panel.child(result.key(self.result_key()).max_w(width).wrap())
    }
}
