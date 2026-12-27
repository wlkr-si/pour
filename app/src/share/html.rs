use super::{Drawer, Export, theme_picker};
use crate::{
    Pour,
    brand::*,
    library,
    view::{button, link},
};
use rune::{El, col, row};
use std::path::Path;

#[derive(Default)]
pub(super) struct State {
    dark: Option<bool>,
    pub result: Option<Result<Receipt, String>>,
}

pub(super) struct Receipt {
    file: String,
    items: u64,
    bytes: u64,
}

pub(super) fn export(socket: &Path, slug: &str, dark: bool, now: i64) -> Result<Receipt, String> {
    let dir = library::root(socket).join("exports");
    if dir.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
        return Err("The exports folder must be a directory inside your library.".into());
    }
    let theme = if dark { "dark" } else { "light" };
    let path = dir.join(format!("{slug}-{theme}-{now}.html"));
    if path.parent() != Some(dir.as_path()) {
        return Err("Invalid board name.".into());
    }
    let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
    let reply = library::call(socket, &["export", "--single-file", slug, "--out", file, "--theme", theme])
        .map_err(|e| library::feature_error(e, "export offline HTML"))?;
    let invalid = "Couldn’t verify the HTML file. Check the exports folder.";
    let bytes = reply["bytes"].as_u64().ok_or(invalid)?;
    let items = reply["items"].as_u64().ok_or(invalid)?;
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
    Ok(Receipt { file: file.into(), items, bytes })
}

pub(super) fn view(s: &Pour, drawer: &Drawer, k: Theme, now: i64, width: f32, busy: bool) -> El {
    let key = "btn-export-html";
    let dark = drawer.html.dark.unwrap_or(k.dark);
    let disabled = busy || s.demo;
    let name = if drawer.working == Some(key) { "Exporting…" } else { "Export offline HTML" };
    let export = button(k, key, name, false, move |s, tx| s.export_board(key, Export::Html { dark }, tx))
        .border(1., if disabled { k.line } else { k.strong })
        .disabled(disabled);
    let themes = theme_picker(k, "html", "Offline HTML theme", dark, busy, |s, value| {
        if let Some(drawer) = &mut s.share {
            drawer.html.dark = Some(value);
            drawer.html.result = None;
        }
    });
    let panel = col().key("html-export").w(width).gap(8.).child(row().w_full().center_y().justify_between().child(export).child(themes));
    let result = if s.demo {
        label("Connect to your library to export offline HTML.", "body", k.soft).role("status")
    } else {
        match &drawer.html.result {
            None => return panel,
            Some(Err(error)) => label(error, "body", k.danger).role("alert"),
            Some(Ok(receipt)) => {
                let key = "btn-copy-html-path";
                let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
                let path = receipt.file.clone();
                let copy = link(k, key, if copied { "Copied" } else { "Copy path" }, true, move |s, tx| s.copy(key, path.clone(), tx))
                    .label("Copy HTML path");
                let unit = if receipt.items == 1 { "item" } else { "items" };
                let summary = format!("Saved  ·  {}  ·  {} {unit}", library::byte_size(receipt.bytes), receipt.items);
                return panel.child(
                    col()
                        .key("html-result")
                        .w_full()
                        .child(row().w_full().center_y().justify_between().child(label(summary, "label", k.ink).role("status")).child(copy))
                        .child(label(&receipt.file, "code", k.soft).wrap().max_w(width)),
                );
            }
        }
    };
    panel.child(result.key("html-result").max_w(width).wrap())
}
