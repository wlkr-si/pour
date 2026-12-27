use crate::{
    Pour,
    brand::*,
    library::{self, Exif},
    palette::Sample,
    share,
    studio::{self, Studio},
    view::{action, button, field_rule},
};
use rune::{El, Pixels, SurfaceFit, TextEdit, col, el, row, text_input};
use serde::Deserialize;
use std::{fs, io::Read, path::Path};

#[derive(Deserialize)]
struct Swatch {
    hex: String,
    weight: f64,
    mood: String,
}

#[derive(Deserialize)]
struct Report {
    format: String,
    bytes: u64,
    width: u32,
    height: u32,
    aspect_ratio: f64,
    dhash: u64,
    swatches: Vec<Swatch>,
    exif: Option<Exif>,
}

struct Image {
    report: Report,
    prefix: String,
    preview: Option<Pixels>,
}

fn inspect(socket: &Path, source: &str, demo: bool) -> Result<Image, String> {
    if demo && source.is_empty() {
        return share::with_sample(&[], |root| {
            let path = root.join("Blue Hour.png");
            fs::write(&path, include_bytes!("../../examples/demo/assets/editorial-objects/blue-hour.png"))
                .map_err(|_| "Couldn’t prepare Blue Hour.")?;
            read(socket, &path, true)
        });
    }
    if source.len() > 4096 {
        return Err("The image path is too long. Choose a shorter path.".into());
    }
    if source.is_empty() || source.contains('\0') {
        return Err("Enter a local PNG, JPEG, WebP or GIF file path.".into());
    }
    let path = match (source.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Path::new(&home).join(rest),
        _ => std::path::absolute(source).map_err(|_| "Couldn’t resolve this image path.")?,
    };
    read(socket, &path, demo)
}

fn read(socket: &Path, path: &Path, demo: bool) -> Result<Image, String> {
    let args = ["sample", path.to_str().ok_or("Couldn’t read the image path.")?];
    let before = path.symlink_metadata();
    let reply = if demo { share::cli_result(&library::root(socket), &args) } else { library::call(socket, &args) }
        .map_err(|e| library::feature_error(e, "sample images"))?;
    let invalid = "Couldn’t read the image report.";
    let mut report: Report = serde_json::from_value(reply).map_err(|_| invalid)?;
    if report.bytes > 32_000_000
        || report.width == 0
        || report.height == 0
        || report.swatches.len() > 8
        || report.swatches.iter().any(|c| Sample::from_hex(&c.hex).is_none() || !(0.0..=1.0).contains(&c.weight))
    {
        return Err(invalid.into());
    }
    report.swatches.retain(|c| c.weight > 0.);
    let changed = "The image changed. Sample it again.";
    let before = before.map_err(|_| changed)?;
    if !before.is_file() || before.len() != report.bytes {
        return Err(changed.into());
    }
    let file = fs::File::open(path).map_err(|_| "Couldn’t open the image.")?;
    let mut data = Vec::with_capacity(report.bytes as usize + 1);
    (&file).take(report.bytes + 1).read_to_end(&mut data).map_err(|_| "Couldn’t read the image.")?;
    if data.len() as u64 != report.bytes || file.metadata().and_then(|m| m.modified()).ok() != before.modified().ok() {
        return Err(changed.into());
    }
    let prefix = rune_sha::hex_lower(&rune_sha::sha256(&data)[..8]);
    let preview = rune::image::raster_rgba_contain(&data, 1200, 960, rune::image::ImageLimits::new())
        .ok()
        .map(|(w, h, pixels)| Pixels::from_rgba(w, h, pixels));
    Ok(Image { report, prefix, preview })
}

pub struct Inspector {
    input: TextEdit,
    result: Option<Result<Image, String>>,
    return_to: Option<usize>,
}

impl Pour {
    pub fn open_sample(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.start_studio(trigger, Studio::Sample(Box::new(Inspector { input: TextEdit::new(""), result: None, return_to: None })));
        if self.demo {
            self.sample_image();
        }
    }

    fn sample_image(&mut self) {
        let Some(Studio::Sample(i)) = &mut self.studio else { return };
        if self.busy {
            return;
        }
        self.copied = None;
        i.result = None;
        i.return_to = None;
        let source = i.input.text.trim().to_owned();
        let demo = self.demo;
        self.studio_request_tx(
            move |socket| Ok(inspect(socket, &source, demo)),
            |s, tx, result| {
                if let Some(Studio::Sample(i)) = &mut s.studio {
                    i.result = Some(result);
                    tx.scroll_to_instant("sample-page", 0., 0.);
                }
            },
        );
    }
}

pub fn controls(s: &Pour, i: &Inspector, k: Theme, width: f32) -> El {
    let input = text_input(&i.input, font("code"))
        .key("sample-input")
        .label("Image file path")
        .single_line()
        .w((width - 336.).min(620.))
        .h(36.)
        .pt(10.)
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder(if s.demo { "Blue Hour.png · Demo" } else { "Path to a PNG, JPEG, WebP or GIF" }, k.soft)
        .on_edit_opt(|s: &mut Pour| match &mut s.studio {
            Some(Studio::Sample(i)) => Some(&mut i.input),
            _ => None,
        })
        .on_input_change(|s: &mut Pour, tx| {
            if let Some(Studio::Sample(i)) = &mut s.studio {
                i.result = None;
                i.return_to = None;
            }
            tx.instant();
        })
        .on_submit(|s: &mut Pour, tx| {
            tx.instant();
            s.sample_image();
        })
        .read_only(s.busy);
    let input = if i.return_to.is_none() { input.autofocus() } else { input };
    row()
        .center_y()
        .gap(16.)
        .child(field_rule(input, s, k, "sample-input", matches!(i.result, Some(Err(_)))))
        .child(button(k, "sample-submit", "Sample", true, |s, _| s.sample_image()).press_on_return().aria_disabled(s.busy))
}

fn details(image: &Image, k: Theme, width: f32, compact: bool) -> El {
    let r = &image.report;
    let gap = if compact { 12. } else { 24. };
    let cell = (width - 16.) / 2.;
    let field = |name: &str, value: String, style: &str| {
        col().w(cell).gap(4.).child(label(name, "caption", k.soft)).child(label(value, style, k.ink).max_w(cell).wrap())
    };
    let mood = r.swatches.iter().max_by(|a, b| a.weight.total_cmp(&b.weight)).map_or("None", |c| c.mood.as_str());
    let dimensions = format!("{} × {} px", r.width, r.height);
    let mut info = col()
        .w(width)
        .gap(gap)
        .child(row().gap(16.).child(field("Format", r.format.clone(), "heading")).child(field("Dimensions", dimensions, "heading")))
        .child(row().gap(16.).child(field("Aspect ratio", r.aspect_ratio.to_string(), "body")).child(field("Mood", mood.into(), "body")))
        .child(row().gap(16.).child(field("SHA-256 prefix", image.prefix.clone(), "code")).child(field("64-bit dHash", r.dhash.to_string(), "code")));
    if let Some(exif) = &r.exif {
        let mut data = row().w(width).gap(16.).flex_wrap();
        for (name, value) in [
            ("Camera", exif.camera()),
            ("Lens", exif.lens.clone().unwrap_or_default()),
            ("Exposure", exif.exposure()),
            ("Taken", exif.taken_at.clone().unwrap_or_default()),
        ] {
            if !value.trim().is_empty() {
                data = data.child(field(name, value, "body"));
            }
        }
        info = info.child(el().w_full().h(1.).fill(k.line)).child(data.key("sample-exif").label("EXIF"));
    }
    info
}

fn palette(s: &Pour, colors: &[Swatch], return_to: Option<usize>, k: Theme, width: f32, height: f32, now: i64) -> El {
    let key = "sample-copy-palette";
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    let value = colors.iter().map(|c| c.hex.as_str()).collect::<Vec<_>>().join(", ");
    let copy = button(k, key, if copied { "Copied" } else { "Copy palette" }, false, move |s, tx| s.copy(key, value.clone(), tx)).press_on_return();
    let header = row().w(width).center_y().justify_between().child(label("OkLab palette", "heading", k.ink)).child(copy);
    let mut strip = row().key("sample-palette").label("Dominant OkLab colors").w(width);
    let w = width / colors.len() as f32;
    for (index, color) in colors.iter().enumerate() {
        let key = format!("sample-swatch-{index}");
        let hex = color.hex.clone();
        let weight = format!("{:.1}%", color.weight * 100.);
        let caption = row()
            .w(w)
            .pl(10.)
            .pb(10.)
            .gap(12.)
            .center_y()
            .child(label(&hex[1..], "code", k.ink))
            .child(label(&weight, "caption", k.soft).group_color(k.ink));
        let swatch = action(key.clone(), format!("Inspect {hex} · {weight}"), move |s, _| {
            if let Some(Studio::Sample(i)) = &mut s.studio {
                i.input.focused = false;
                i.return_to = Some(index);
            }
            s.open_color(&key, &hex);
        })
        .press_on_return()
        .focus_on_press()
        .w(w)
        .hover_group()
        .focus_ring(2., -4., k.focus)
        .child(col().gap(8.).child(el().size(w, height).fill(rgb(&color.hex))).child(caption).a11y_hidden());
        strip = strip.child(if return_to == Some(index) { swatch.autofocus() } else { swatch });
    }
    col().w(width).gap(12.).child(header).child(strip)
}

pub fn view(s: &Pour, i: &Inspector, k: Theme, width: f32, height: f32, now: i64) -> El {
    let compact = height < 600.;
    let gap = if compact { 16. } else { 32. };
    let page = studio::page(width, height).key("sample-page").gap(gap).pt(12.).pb(20.);
    let image = match &i.result {
        Some(Ok(image)) => image,
        Some(Err(e)) => return page.child(label(e, "body", k.danger).key("sample-error").role("alert").max_w(width).wrap()),
        None if s.busy => return page.child(label("Sampling image…", "body", k.soft).role("status")),
        None => return page,
    };
    let left = (width * 0.46).floor();
    let swatch_h = (height * 0.22).clamp(80., 180.);
    let preview_h = (height - swatch_h - gap - 116.).max(260.);
    let preview = if let Some(pixels) = &image.preview {
        el().key("sample-preview").role("image").label("Sampled image").size(left, preview_h).fill(k.sunken).pixels_fit(pixels, SurfaceFit::Fit)
    } else {
        col().size(left, preview_h).center().fill(k.sunken).child(label("Preview unavailable", "body", k.soft))
    };
    let page = page.child(row().w(width).gap(gap).center_y().child(preview).child(details(image, k, width - left - gap, compact)));
    if image.report.swatches.is_empty() {
        return page.child(label("No visible colors", "body", k.soft));
    }
    page.child(palette(s, &image.report.swatches, i.return_to, k, width, swatch_h, now))
}
