use crate::{
    Pour,
    brand::*,
    view::{button, field_rule, link},
};
use rune::{El, TextEdit, Tx, col, row, text_input};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub(super) struct Editor {
    prefix: &'static str,
    source: PathBuf,
    path: TextEdit,
    error: Option<String>,
}

impl Editor {
    fn submit(s: &mut Pour, tx: &mut Tx) {
        let Some(drawer) = s.share.as_mut().filter(|d| d.working.is_none() && !s.busy && !s.portfolio.working) else { return };
        let Some(editor) = &mut drawer.destination else { return };
        editor.error = None;
        drawer.working = Some("save-export");
        drawer.started = tx.unix_ms();
        let (handle, start, source, input) = (s.handle.clone(), drawer.started, editor.source.clone(), editor.path.text.clone());
        std::thread::spawn(move || {
            let result = save(&source, &input);
            handle.update(move |s, tx| {
                let Some(drawer) = s.share.as_mut().filter(|d| d.working == Some("save-export") && d.started == start) else { return };
                drawer.working = None;
                let Some(editor) = &mut drawer.destination else { return };
                match result {
                    Ok(path) => {
                        drawer.saved.insert(editor.source.clone(), path);
                        s.copied = None;
                        tx.focus(format!("reveal-{}", editor.prefix), true);
                        tx.scroll_into_view(format!("{}-result", editor.prefix));
                        drawer.destination = None;
                    }
                    Err(error) => {
                        editor.error = Some(error);
                        tx.focus("export-path", true);
                        tx.scroll_into_view("export-destination");
                    }
                }
                tx.instant();
            });
        });
    }

    fn choose(&self, tx: &mut Tx) {
        let prefix = self.prefix;
        tx.open_folder(rune::FileDialogOptions { title: "Save in folder".into(), ..Default::default() }, move |s: &mut Pour, result, tx| {
            let Some(editor) = s.share.as_mut().and_then(|d| d.destination.as_mut()).filter(|e| e.prefix == prefix) else { return };
            match result {
                Ok(Some(dir)) => {
                    let name = Path::new(&editor.path.text).file_name().or_else(|| editor.source.file_name()).unwrap_or_default();
                    if let Some(path) = dir.join(name).to_str() {
                        editor.path = TextEdit::new(path);
                        editor.error = None;
                    } else {
                        editor.error = Some("Choose a folder with a readable path.".into());
                    }
                }
                Ok(None) => return,
                Err(_) => editor.error = Some("Couldn’t open the folder picker. Enter a path instead.".into()),
            }
            tx.focus("export-path", true);
            tx.instant();
        });
    }

    fn view(&self, s: &Pour, k: Theme, busy: bool) -> El {
        let saving = s.share.as_ref().is_some_and(|d| d.working == Some("save-export"));
        let field = text_input(&self.path, font("code"))
            .key("export-path")
            .label("Save as")
            .color(k.ink)
            .selection_color(k.selected)
            .single_line()
            .w_full()
            .h(36.)
            .disabled(busy)
            .on_edit(|s: &mut Pour| &mut s.share.as_mut().unwrap().destination.as_mut().unwrap().path)
            .on_input_change(|s: &mut Pour, tx| {
                if let Some(editor) = s.share.as_mut().and_then(|d| d.destination.as_mut()) {
                    editor.error = None;
                }
                tx.instant();
            })
            .on_submit(Self::submit);
        let mut panel = col().key("export-destination").w_full().gap(8.).child(field_rule(field, s, k, "export-path", self.error.is_some()));
        if let Some(error) = &self.error {
            panel = panel.child(label(error, "body", k.danger).key("export-path-error").role("alert").w_full().wrap());
        }
        let prefix = self.prefix;
        panel.child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(
                    link(k, "choose-export-folder", "Choose folder…", true, move |s, tx| {
                        if let Some(editor) = s.share.as_ref().and_then(|d| d.destination.as_ref()) {
                            editor.choose(tx);
                        }
                    })
                    .disabled(busy),
                )
                .child(
                    row()
                        .gap(16.)
                        .center_y()
                        .child(
                            link(k, "cancel-export", "Cancel", false, move |s, tx| {
                                if let Some(drawer) = &mut s.share {
                                    drawer.destination = None;
                                    tx.focus(format!("save-as-{prefix}"), true);
                                }
                            })
                            .disabled(saving),
                        )
                        .child(button(k, "save-export", if saving { "Saving…" } else { "Save" }, true, Self::submit).disabled(busy)),
                ),
        )
    }
}

fn copy_new(source: &Path, path: &Path, created: &mut Vec<(PathBuf, fs::Metadata)>) -> io::Result<()> {
    let meta = source.symlink_metadata()?;
    if meta.is_dir() {
        fs::DirBuilder::new().mode(0o700).create(path)?;
        created.push((path.to_owned(), path.symlink_metadata()?));
        for entry in source.read_dir()? {
            let entry = entry?;
            copy_new(&entry.path(), &path.join(entry.file_name()), created)?;
        }
    } else if meta.is_file() {
        let mut from = fs::File::open(source)?;
        let mut to = fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(path)?;
        created.push((path.to_owned(), to.metadata()?));
        if io::copy(&mut from, &mut to)? != meta.len() {
            return Err(io::Error::other("Export changed"));
        }
        to.sync_all()?;
    } else {
        return Err(io::Error::other("Unexpected export entry"));
    }
    Ok(())
}

fn rollback(created: Vec<(PathBuf, fs::Metadata)>) -> bool {
    let mut clean = true;
    for (path, original) in created.into_iter().rev() {
        match path.symlink_metadata() {
            Ok(current) if current.dev() == original.dev() && current.ino() == original.ino() => {
                let result = if original.is_dir() { fs::remove_dir(path) } else { fs::remove_file(path) };
                clean &= result.is_ok();
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            _ => clean = false,
        }
    }
    clean
}

fn save(source: &Path, input: &str) -> Result<PathBuf, String> {
    let path = match input.strip_prefix("~/") {
        Some(rest) => PathBuf::from(std::env::var_os("HOME").ok_or("Choose a folder.")?).join(rest.trim_start_matches('/')),
        None => PathBuf::from(input),
    };
    if !path.is_absolute() || path.file_name().is_none() || input.ends_with('/') || input.ends_with("/.") || input.contains('\0') {
        return Err("Enter a full path including the new name.".into());
    }
    if let Some(ext) = source.extension()
        && !path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
    {
        return Err(format!("Use a .{} filename.", ext.to_string_lossy()));
    }
    let parent = path.parent().unwrap().canonicalize().map_err(|_| "Choose an existing folder.")?;
    if parent.starts_with(source.canonicalize().map_err(|_| "The original export is missing. Export again.")?) {
        return Err("Choose a location outside the original export.".into());
    }
    let mut created = Vec::new();
    if let Err(error) = copy_new(source, &path, &mut created) {
        if !rollback(created) {
            return Err("Couldn’t finish saving. Check the destination for an incomplete copy.".into());
        }
        if error.kind() == io::ErrorKind::AlreadyExists {
            return Err("That name is taken. Choose another name or folder.".into());
        }
        return Err("Couldn’t finish saving. Check the destination and try again.".into());
    }
    Ok(path)
}

pub(super) fn shown<'a>(s: &'a Pour, path: &'a Path) -> &'a Path {
    s.share.as_ref().and_then(|drawer| drawer.saved.get(path)).map_or(path, PathBuf::as_path)
}

pub(super) fn actions(s: &Pour, k: Theme, prefix: &'static str, path: &Path, busy: bool) -> El {
    let editor = s.share.as_ref().and_then(|d| d.destination.as_ref()).filter(|e| e.prefix == prefix && e.source == path);
    if let Some(editor) = editor {
        return editor.view(s, k, busy);
    }
    let file = shown(s, path).to_owned();
    let source = path.to_owned();
    let save = link(k, format!("save-as-{prefix}"), "Save As…", true, move |s, tx| {
        if let Some(drawer) = &mut s.share {
            let name = source.file_name().unwrap_or_default().to_string_lossy();
            let mut path = TextEdit::new(format!("~/Downloads/{name}"));
            path.set_selection(0, path.text.len());
            drawer.destination = Some(Editor { prefix, source: source.clone(), path, error: None });
            drawer.error = None;
            tx.focus("export-path", true);
            tx.scroll_into_view("export-destination");
        }
    })
    .disabled(busy);
    let title = if cfg!(target_os = "macos") { "Show in Finder" } else { "Show in folder" };
    let reveal = link(k, format!("reveal-{prefix}"), title, true, move |s, tx| {
        if tx.reveal_path(&file).is_err()
            && let Some(drawer) = &mut s.share
        {
            drawer.error = Some("Couldn’t show the export. Check its location.");
            tx.scroll_into_view("share-error");
        }
    });
    let buttons = row().w_full().gap(24.).child(save).child(reveal);
    if shown(s, path) != path {
        col().w_full().gap(4.).child(label("Saved a copy", "label", k.ink).key(format!("saved-{prefix}")).role("status")).child(buttons)
    } else {
        buttons
    }
}
