use crate::{
    Pour,
    brand::*,
    library, share,
    studio::Studio,
    view::{action, button, link},
};
use rune::{El, Tx, col, row};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Poster {
    dark: Option<bool>,
    pub working: bool,
    result: Option<Result<PathBuf, String>>,
}

fn export(socket: &Path, dark: bool, now: i64) -> Result<PathBuf, String> {
    let dir = library::root(socket).join("exports");
    if dir.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
        return Err("The exports folder must be a directory inside your library.".into());
    }
    let theme = if dark { "dark" } else { "light" };
    let path = dir.join(format!("portfolio-{theme}-{now}.png"));
    let file = path.to_str().ok_or("Couldn’t read the exports folder path.")?;
    let reply =
        library::call(socket, &["portfolio", "--out", file, "--theme", theme]).map_err(|e| library::feature_error(e, "export portfolio posters"))?;
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) || !share::verified_png(&path, &reply) {
        return Err("Couldn’t verify the portfolio PNG. Check the exports folder.".into());
    }
    Ok(path)
}

impl Pour {
    fn export_portfolio(&mut self, dark: bool, tx: &mut Tx) {
        if self.busy || self.demo || self.portfolio.working {
            return;
        }
        self.portfolio = Poster { dark: Some(dark), working: true, result: None };
        self.copied = None;
        let (handle, socket, now) = (self.handle.clone(), self.socket.clone(), tx.unix_ms());
        std::thread::spawn(move || {
            let result = export(&socket, dark, now);
            handle.update(move |s, tx| {
                tx.instant();
                s.portfolio.working = false;
                s.portfolio.result = Some(result);
                if s.share.is_some() || matches!(s.studio, Some(Studio::Profile(_))) {
                    tx.scroll_into_view("portfolio-result");
                    if tx.focused() == Some("btn-export-portfolio") && s.portfolio.result.as_ref().is_some_and(Result::is_ok) {
                        tx.focus("btn-copy-portfolio-path", true);
                    }
                }
            });
        });
    }
}

pub fn view(s: &Pour, k: Theme, now: i64, width: f32, busy: bool, edited: bool) -> El {
    let state = &s.portfolio;
    let dark = state.dark.unwrap_or(k.dark);
    let disabled = busy || state.working || s.demo || edited;
    let name = if state.working { "Exporting…" } else { "Export portfolio poster" };
    let export = button(k, "btn-export-portfolio", name, false, move |s, tx| s.export_portfolio(dark, tx))
        .border(1., if disabled { k.line } else { k.strong })
        .disabled(disabled);
    let mut themes = row().role("radiogroup").label("Portfolio theme").gap(4.).center_y();
    for (key, name, value) in [("portfolio-dark", "Dark", true), ("portfolio-light", "Light", false)] {
        let active = dark == value;
        let mut option = action(key, name, move |s, _| {
            if dark != value {
                s.portfolio.dark = Some(value);
                s.portfolio.result = None;
            }
        })
        .role("radio")
        .checked(active)
        .disabled(busy || state.working)
        .px(10.)
        .h(32.)
        .radius(shared("radius", "control"))
        .hover_fill(k.tint)
        .press_fill(k.pressed)
        .child(label(name, "label", if active { k.ink } else { k.soft }).a11y_hidden());
        if active {
            option = option.fill(k.selected);
        }
        themes = themes.child(option);
    }
    let panel = col().key("portfolio-export").w(width).gap(8.).child(row().w_full().center_y().justify_between().child(export).child(themes));
    let result = if s.demo {
        label("Connect to your library to export a portfolio poster.", "body", k.soft).role("status")
    } else if edited {
        label("Save your profile changes before exporting.", "body", k.soft).role("status")
    } else {
        match &state.result {
            None => return panel,
            Some(Err(error)) => label(error, "body", k.danger).role("alert"),
            Some(Ok(path)) => {
                let path = path.display().to_string();
                let key = "btn-copy-portfolio-path";
                let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
                let line = label(&path, "code", k.soft).wrap().max_w(width);
                let copy = link(k, key, if copied { "Copied" } else { "Copy path" }, true, move |s, tx| s.copy(key, path.clone(), tx))
                    .label("Copy portfolio path");
                return panel.child(
                    col()
                        .key("portfolio-result")
                        .w_full()
                        .child(
                            row()
                                .w_full()
                                .center_y()
                                .justify_between()
                                .child(label("Portfolio poster saved", "label", k.ink).role("status"))
                                .child(copy),
                        )
                        .child(line),
                );
            }
        }
    };
    panel.child(result.key("portfolio-result").max_w(width).wrap())
}
