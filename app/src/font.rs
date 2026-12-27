use crate::{
    Pour,
    brand::*,
    library, share,
    studio::{self, Studio},
    view::{button, field_rule},
};
use rune::{El, TextEdit, col, el, row, text_input};
use serde::Deserialize;
use std::{fs::File, os::unix::fs::FileExt, path::Path};

#[derive(Deserialize)]
struct Face {
    format: String,
    family: String,
    subfamily: String,
    weight_class: u16,
    italic: bool,
    monospace: Option<bool>,
    glyphs: u64,
    version: String,
    designer: String,
    license: String,
    tables: Vec<String>,
}

fn fixed_pitch(path: &str, tables: &[String]) -> Option<bool> {
    let index = tables.iter().position(|tag| tag == "post")?;
    let file = File::open(path).ok()?;
    let mut record = [0; 16];
    file.read_exact_at(&mut record, 12 + index as u64 * 16).ok()?;
    if &record[..4] != b"post" || u32::from_be_bytes(record[12..].try_into().ok()?) < 16 {
        return None;
    }
    let offset = u32::from_be_bytes(record[8..12].try_into().ok()?);
    let mut flag = [0; 4];
    file.read_exact_at(&mut flag, u64::from(offset) + 12).ok()?;
    Some(u32::from_be_bytes(flag) != 0)
}

fn read(socket: &Path, source: &str, demo: bool, card: Option<(bool, i64)>) -> Result<(Face, Option<String>), String> {
    let run = |path: &str, sample: Option<&Path>| {
        if path.is_empty() || path.starts_with('-') || path.contains('\0') {
            return Err("Enter a local .ttf or .otf file path.".into());
        }
        let request = |args: &[&str]| {
            let result = if let Some(root) = sample { share::cli_result(root, args) } else { library::call(socket, args) };
            result.map_err(|e| library::feature_error(e, "inspect fonts and export font cards"))
        };
        let (reply, file) = if let Some((dark, now)) = card {
            let theme = if dark { "dark" } else { "light" };
            let output = share::export_path(socket, &format!("font-{theme}-{now}.png"))?;
            let file = output.to_str().ok_or("Couldn’t read the exports folder path.")?;
            let reply = request(&["font", path, "--out", file, "--theme", theme])?;
            if reply["file"] != file || reply["changed"] != true || reply["dry_run"] != false || share::png_size(&output) != Some((1600, 900)) {
                return Err("Couldn’t verify the font card. Check the exports folder.".into());
            }
            (reply, Some(file.to_owned()))
        } else {
            (request(&["font", path])?, None)
        };
        let mut face: Face = serde_json::from_value(reply).map_err(|_| "Couldn’t read the font report.")?;
        face.monospace = face.monospace.or_else(|| fixed_pitch(path, &face.tables));
        Ok((face, file))
    };
    if demo && source.is_empty() {
        return share::with_sample(&[], |root| {
            let sample = root.join("Geist.ttf");
            std::fs::write(&sample, crate::FONTS[0]).map_err(|_| "Couldn’t prepare the sample font.")?;
            run(sample.to_str().ok_or("Couldn’t read the sample folder path.")?, Some(root))
        });
    }
    run(source, demo.then(|| library::root(socket)).as_deref())
}

pub struct Inspector {
    input: TextEdit,
    face: Option<Face>,
    dark: Option<bool>,
    file: Option<String>,
    error: Option<String>,
}

impl Pour {
    pub fn open_font(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let inspector = Inspector { input: TextEdit::new(""), face: None, dark: None, file: None, error: None };
        self.start_studio(trigger, Studio::Font(Box::new(inspector)));
        if self.demo {
            self.inspect_font(None);
        }
    }

    fn inspect_font(&mut self, card: Option<(bool, i64)>) {
        let Some(Studio::Font(f)) = &mut self.studio else { return };
        if self.busy || (card.is_some() && f.face.is_none()) {
            return;
        }
        self.copied = None;
        f.error = None;
        f.file = None;
        if card.is_none() {
            f.face = None;
        }
        let source = f.input.text.trim();
        let path = match (source.strip_prefix("~/"), std::env::var_os("HOME")) {
            (Some(rest), Some(home)) => Path::new(&home).join(rest).display().to_string(),
            _ => source.to_owned(),
        };
        let demo = self.demo;
        self.studio_request_tx(
            move |socket| Ok(read(socket, &path, demo, card)),
            |s, tx, result| {
                let Some(Studio::Font(f)) = &mut s.studio else { return };
                match result {
                    Ok((face, file)) => {
                        f.face = Some(face);
                        f.file = file;
                        if f.file.is_some() {
                            tx.focus("btn-copy-font-path", true);
                        }
                    }
                    Err(error) => f.error = Some(error),
                }
                tx.scroll_to_instant("font-page", 0., 0.);
            },
        );
    }
}

pub fn controls(s: &Pour, f: &Inspector, k: Theme, width: f32) -> El {
    let invalid = f.error.is_some() && f.face.is_none();
    let input = text_input(&f.input, font("code"))
        .key("font-input")
        .label("Font file path")
        .single_line()
        .w((width - 336.).min(620.))
        .h(36.)
        .pt(10.)
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder(if s.demo { "Geist Regular · Demo" } else { "Path to a .ttf or .otf file" }, k.soft)
        .on_edit_opt(|s: &mut Pour| match &mut s.studio {
            Some(Studio::Font(f)) => Some(&mut f.input),
            _ => None,
        })
        .on_input_change(|s: &mut Pour, tx| {
            if let Some(Studio::Font(f)) = &mut s.studio {
                f.face = None;
                f.file = None;
                f.error = None;
            }
            tx.instant();
        })
        .on_submit(|s: &mut Pour, tx| {
            tx.instant();
            s.inspect_font(None);
        })
        .read_only(s.busy)
        .autofocus();
    let inspect = button(k, "font-inspect", "Inspect", f.face.is_none(), |s, _| s.inspect_font(None)).aria_disabled(s.busy);
    row().center_y().gap(16.).child(field_rule(input, s, k, "font-input", invalid)).child(inspect)
}

fn weight(k: Theme, width: f32, value: u16) -> El {
    let mut ruler = row().w_full().justify_between();
    let nearest = ((u32::from(value) + 50) / 100).clamp(1, 9);
    for n in 1..=9 {
        let active = n == nearest && value > 0;
        let ink = if active { k.ink } else { k.soft };
        ruler = ruler.child(
            col().w((width - 32.) / 9.).items_center().gap(8.).child(el().w_full().h(6.).fill(if active { k.ink } else { k.strong })).child(label(
                (n * 100).to_string(),
                "caption",
                ink,
            )),
        );
    }
    let text = if value == 0 { "Unknown".into() } else { value.to_string() };
    col()
        .key("font-weight")
        .w(width)
        .gap(12.)
        .child(row().w_full().justify_between().child(label("Weight", "body", k.soft)).child(label(text, "label", k.ink)))
        .child(ruler.a11y_hidden())
}

fn details(face: &Face, k: Theme, width: f32, compact: bool) -> El {
    let gap = if compact { 16. } else { 28. };
    let split = gap * 2.;
    let left = ((width - split) * 0.47).floor();
    let right = width - split - left;
    let value = |text: &str| if text.trim().is_empty() { "Unspecified".to_owned() } else { text.to_owned() };
    let mut stats = row().w_full().justify_between();
    for (title, text) in [
        ("Subfamily", value(&face.subfamily)),
        ("Glyphs", face.glyphs.to_string()),
        ("Italic", if face.italic { "Yes" } else { "No" }.into()),
        (
            "Mono",
            match face.monospace {
                Some(true) => "Yes",
                Some(false) => "No",
                None => "Unknown",
            }
            .into(),
        ),
    ] {
        stats = stats.child(col().gap(4.).child(label(title, "caption", k.soft)).child(label(text, "heading", k.ink).max_w(left * 0.4).wrap()));
    }
    let specimen = col()
        .w(left)
        .gap(gap)
        .child(
            col()
                .w_full()
                .gap(4.)
                .child(label("Family", "caption", k.soft))
                .child(label(value(&face.family), if compact { "displaySmall" } else { "display" }, k.ink).key("font-family").max_w(left).wrap()),
        )
        .child(stats)
        .child(weight(k, left, face.weight_class))
        .child(
            col()
                .key("font-tables")
                .w_full()
                .gap(8.)
                .child(label(format!("OpenType tables  ·  {}", face.tables.len()), "label", k.soft))
                .child(label(face.tables.join("   "), "body", k.ink).max_w(left).wrap()),
        );
    let mut info = col().w(right).gap(gap);
    for (title, text) in [("Version", &face.version), ("Designer", &face.designer), ("License", &face.license)] {
        info = info.child(col().w_full().gap(4.).child(label(title, "caption", k.soft)).child(label(value(text), "body", k.ink).max_w(right).wrap()));
    }
    row().w(width).gap(split).child(specimen).child(info)
}

pub fn view(s: &Pour, f: &Inspector, k: Theme, width: f32, height: f32, now: i64) -> El {
    let compact = height < 600.;
    let mut page = studio::page(width, height).key("font-page").gap(if compact { 12. } else { 24. }).pt(8.).pb(24.);
    if let Some(error) = &f.error {
        page = page.child(label(error, "body", k.danger).key("font-error").role("alert").max_w(width).wrap());
    }
    let Some(face) = &f.face else {
        return if s.busy { page.child(label("Inspecting font…", "body", k.soft).role("status")) } else { page };
    };
    let dark = f.dark.unwrap_or(k.dark);
    let themes = share::theme_picker(k, "font", "Font card theme", dark, s.busy, |s, value| {
        if let Some(Studio::Font(f)) = &mut s.studio {
            f.dark = Some(value);
            f.file = None;
            f.error = None;
        }
    });
    let export = button(k, "btn-export-font", if s.busy { "Exporting…" } else { "Export font card" }, true, move |s, tx| {
        s.inspect_font(Some((dark, tx.unix_ms())));
    })
    .disabled(s.busy);
    let kind = if face.format == "otf" { "OpenType" } else { "TrueType" };
    let format = format!("{kind}  ·  1600 × 900 PNG");
    page = page.child(
        row()
            .w(width)
            .center_y()
            .justify_between()
            .child(label(format, "label", k.soft))
            .child(row().center_y().gap(16.).child(themes).child(export)),
    );
    if let Some(file) = &f.file {
        page = page.child(
            row()
                .key("font-result")
                .w(width)
                .center_y()
                .gap(16.)
                .child(label("Saved", "label", k.ink).role("status"))
                .child(label(file, "code", k.soft).max_w(width - 180.).wrap())
                .child(share::copy_path(s, k, now, "btn-copy-font-path", "font card", file)),
        );
    }
    page.child(el().w(width).h(1.).fill(k.line)).child(details(face, k, width, compact))
}
