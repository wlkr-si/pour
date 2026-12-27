use crate::{
    MOODS, Pour,
    brand::*,
    library,
    palette::{self, Grade, Sample},
    share,
    studio::Studio,
    view::{action, button, field_rule},
};
use rune::{El, ScrollSpec, TextEdit, col, el, row, text_input};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

#[derive(Deserialize)]
struct Hsl {
    h: f64,
    s: f64,
    l: f64,
}

#[derive(Deserialize)]
struct Lab {
    l: f64,
    a: f64,
    b: f64,
}

#[derive(Deserialize)]
struct Lch {
    l: f64,
    c: f64,
    h: f64,
}

#[derive(Deserialize)]
struct Vision {
    protanopia: String,
    deuteranopia: String,
    tritanopia: String,
}

#[derive(Deserialize)]
struct Harmonies {
    complementary: [String; 2],
    analogous: [String; 3],
    triadic: [String; 3],
    split_complementary: [String; 3],
    ramp: [String; 9],
}

impl Harmonies {
    fn rows(&self) -> [(&'static str, &'static str, &[String]); 5] {
        [
            ("complementary", "Complementary", &self.complementary),
            ("analogous", "Analogous", &self.analogous),
            ("triadic", "Triadic", &self.triadic),
            ("split", "Split-complementary", &self.split_complementary),
            ("ramp", "Ramp", &self.ramp),
        ]
    }
}

#[derive(Deserialize)]
struct Report {
    hex: String,
    rgb: Rgb,
    hsl: Hsl,
    oklab: Lab,
    oklch: Lch,
    mood: String,
    ink: String,
    contrast_ink: f64,
    contrast_paper: f64,
    contrast_obsidian: f64,
    grade_paper: Grade,
    grade_obsidian: Grade,
    cvd: Vision,
    harmonies: Harmonies,
}

impl Report {
    fn simulations(&self) -> [(&'static str, &str); 3] {
        [("Protanopia", &self.cvd.protanopia), ("Deuteranopia", &self.cvd.deuteranopia), ("Tritanopia", &self.cvd.tritanopia)]
    }

    fn read(socket: &Path, value: &str, demo: bool) -> Result<Self, String> {
        if value.is_empty() || value.starts_with('-') || value.len() > 256 || value.contains('\0') {
            return Err("Choose #rgb, #rrggbb, rgb(...) or hsl(...) without alpha.".into());
        }
        let args = ["color", value];
        let reply = if demo { share::cli_result(&library::root(socket), &args) } else { library::call(socket, &args) }
            .map_err(|e| library::feature_error(e, "inspect colors"))?;
        let invalid = "Couldn’t read the color report.";
        let report: Self = serde_json::from_value(reply).map_err(|_| invalid)?;
        if report.contrast_ink < 4.5
            || Sample::from_hex(&report.ink).is_none()
            || Sample::from_hex(&report.hex).is_none()
            || report.simulations().iter().any(|(_, hex)| Sample::from_hex(hex).is_none())
            || report.harmonies.rows().iter().flat_map(|(_, _, colors)| *colors).any(|hex| Sample::from_hex(hex).is_none())
        {
            return Err(invalid.into());
        }
        Ok(report)
    }
}

pub struct Inspector {
    pub back: Option<Box<palette::Studio>>,
    pub trigger: String,
    input: TextEdit,
    result: Option<Result<Report, String>>,
}

impl Pour {
    pub fn open_color(&mut self, trigger: &str, hex: &str) {
        if self.busy {
            return;
        }
        let back = match self.studio.take() {
            Some(Studio::Palette(p)) => Some(p),
            _ => None,
        };
        let mut input = TextEdit::new(hex);
        input.set_selection(0, hex.len());
        let opener = if back.is_some() { self.layer_trigger.clone() } else { trigger.into() };
        self.start_studio(&opener, Studio::Color(Box::new(Inspector { back, trigger: trigger.into(), input, result: None })));
        self.inspect_color();
    }

    fn inspect_color(&mut self) {
        let Some(Studio::Color(c)) = &mut self.studio else { return };
        if self.busy {
            return;
        }
        self.copied = None;
        c.result = None;
        let value = c.input.text.trim().to_owned();
        let demo = self.demo;
        self.studio_request(
            move |socket| Ok(Report::read(socket, &value, demo)),
            |s, result| {
                if let Some(Studio::Color(c)) = &mut s.studio {
                    c.result = Some(result);
                }
            },
        );
    }
}

pub fn controls(s: &Pour, c: &Inspector, k: Theme) -> El {
    let invalid = matches!(c.result, Some(Err(_)));
    let input = text_input(&c.input, font("code"))
        .key("color-input")
        .label("Color value")
        .single_line()
        .w(276.)
        .h(36.)
        .pt(10.)
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder("#rgb, #rrggbb, rgb(…) or hsl(…)", k.soft)
        .on_edit_opt(|s: &mut Pour| match &mut s.studio {
            Some(Studio::Color(c)) => Some(&mut c.input),
            _ => None,
        })
        .on_input_change(|s: &mut Pour, tx| {
            if let Some(Studio::Color(c)) = &mut s.studio
                && matches!(c.result, Some(Err(_)))
            {
                c.result = None;
            }
            tx.instant();
        })
        .on_submit(|s: &mut Pour, tx| {
            tx.instant();
            s.inspect_color();
        })
        .read_only(s.busy)
        .autofocus();
    row()
        .center_y()
        .gap(16.)
        .child(field_rule(input, s, k, "color-input", invalid))
        .child(button(k, "color-inspect", "Inspect", true, |s, _| s.inspect_color()).disabled(s.busy))
}

fn hero(s: &Pour, data: &Report, k: Theme, width: f32, height: f32, now: i64) -> El {
    let ink = rgb(&data.ink);
    let mood = MOODS.iter().find(|(id, _)| data.mood == *id).map_or(data.mood.as_str(), |(_, title)| *title);
    let hex = data.hex.clone();
    let key = "color-copy-hex";
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    let text = if copied { "Copied" } else { "Copy hex" };
    let header = row().w_full().center_y().justify_between().child(label(mood, "label", ink)).child(
        action(key, format!("{text} {}", data.hex), move |s, tx| s.copy(key, hex.clone(), tx)).h(32.).child(label(text, "label", ink).a11y_hidden()),
    );
    let mut code = font("code");
    code.size = if width < 300. { 36. } else { 44. };
    code.line_height = code.size + 8.;
    code.tracking = -1.5;
    col()
        .key("color-hero")
        .size(width, height)
        .px(20.)
        .py(16.)
        .justify_between()
        .fill(rgb(&data.hex))
        .border(1., k.edge)
        .child(header)
        .child(rune::text(&data.hex).font(code).color(ink))
        .child(label(format!("Ink {}  ·  {:.2}:1", data.ink.to_ascii_lowercase(), data.contrast_ink), "caption", ink))
}

fn values(data: &Report, k: Theme, width: f32, height: f32) -> El {
    let Rgb { r, g, b } = data.rgb;
    let Hsl { h, s, l } = data.hsl;
    let lab = &data.oklab;
    let lch = &data.oklch;
    let mut list = col().size(width, height).justify_between().child(label("Values", "heading", k.ink));
    for (name, value) in [
        ("RGB", format!("{r}, {g}, {b}")),
        ("HSL", format!("{h:.1}°, {s:.1}%, {l:.1}%")),
        ("OkLab", format!("{:.4}, {:.4}, {:.4}", lab.l, lab.a, lab.b)),
        ("OkLCh", format!("{:.4}, {:.4}, {:.1}°", lch.l, lch.c, lch.h)),
    ] {
        list = list.child(
            row()
                .key(format!("color-{}", name.to_ascii_lowercase()))
                .w_full()
                .justify_between()
                .center_y()
                .child(label(name, "body", k.soft))
                .child(label(value, "label", k.ink)),
        );
    }
    list
}

fn contrast(data: &Report, k: Theme, width: f32, height: f32) -> El {
    let base = Sample::from_hex(&data.hex).unwrap();
    let paper = base.contrast([245, 244, 241]);
    let obsidian = base.contrast([24, 24, 23]);
    let mut table = col()
        .size(width, height)
        .justify_between()
        .child(row().w_full().center_y().justify_between().child(label("Contrast", "heading", k.ink)).child(label("WCAG 2.1", "caption", k.soft)));
    for (name, hex, ratio, grade) in [
        ("Paper", "#f5f4f1", paper, Grade::from_ratio(paper).name()),
        ("Obsidian", "#181817", obsidian, Grade::from_ratio(obsidian).name()),
        ("Pour paper", "#f7f6f3", data.contrast_paper, data.grade_paper.name()),
        ("Pour obsidian", "#0b0b0c", data.contrast_obsidian, data.grade_obsidian.name()),
    ] {
        table = table.child(
            row()
                .w_full()
                .center_y()
                .gap(8.)
                .key(format!("color-contrast-{}", &hex[1..]))
                .child(el().size(16., 16.).fill(rgb(hex)).border(1., k.edge))
                .child(label(name, "body", k.ink).w(96.))
                .child(label(hex, "code", k.soft))
                .child(el().grow(1.))
                .child(label(format!("{ratio:.2}:1"), "body", k.ink))
                .child(row().w(68.).justify_end().child(label(grade, "label", k.ink))),
        );
    }
    table
}

fn vision(data: &Report, k: Theme, width: f32, height: f32) -> El {
    let mut list = col().w(width).child(label("Color vision", "heading", k.ink).mb(12.));
    for (name, hex) in data.simulations() {
        let caption = row().w_full().h(32.).center_y().justify_between().child(label(name, "body", k.ink)).child(label(
            hex.trim_start_matches('#'),
            "code",
            k.soft,
        ));
        list = list.child(
            col()
                .key(format!("color-{}", name.to_ascii_lowercase()))
                .label(format!("{name} {hex}"))
                .w_full()
                .h(height / 3.)
                .child(el().w_full().grow(1.).fill(rgb(hex)).border(1., k.edge))
                .child(caption),
        );
    }
    list
}

fn harmonies(s: &Pour, data: &Report, k: Theme, width: f32, height: f32, now: i64) -> El {
    let mut list = col().w(width).child(label("OkLCh harmonies", "heading", k.ink).mb(12.));
    let gutter = 156.;
    for (id, name, colors) in data.harmonies.rows() {
        let mut line = row().w_full().h(height / 5.).child(label(name, "body", k.ink).w(gutter).mt(6.));
        let cell = (width - gutter) / colors.len() as f32;
        for (i, hex) in colors.iter().enumerate() {
            let key = format!("color-{id}-{i}");
            let copied = s.copied.as_ref().is_some_and(|(id, until)| *id == key && *until > now);
            let code = if copied { "Copied" } else { hex.trim_start_matches('#') };
            let value = hex.clone();
            let tile = col()
                .w(cell)
                .h(height / 5.)
                .items_center()
                .child(el().w_full().grow(1.).fill(rgb(hex)).border(1., k.edge))
                .child(row().h(28.).center_y().child(label(code, "code", k.soft).group_color(k.ink).a11y_hidden()));
            line = line.child(
                action(key.clone(), format!("{name} · Copy {hex}"), move |s, tx| s.copy(&key, value.clone(), tx))
                    .hover_group()
                    .hover_fill(k.tint)
                    .press_fill(k.pressed)
                    .child(tile),
            );
        }
        list = list.child(line);
    }
    list
}

pub fn view(s: &Pour, c: &Inspector, k: Theme, width: f32, height: f32, now: i64) -> El {
    let mut page = col().key("color-report").w(width).h(height).pt(12.).pb(24.).scroll(ScrollSpec::default());
    let data = match &c.result {
        Some(Ok(data)) => data,
        Some(Err(message)) => return page.child(label(message, "body", k.danger).role("alert")),
        None if s.busy => return page.child(label("Inspecting color…", "body", k.soft).role("status")),
        None => return page,
    };
    let gap = if width < 1024. { 28. } else { 48. };
    let top = (height * 0.32).clamp(168., 240.);
    let left = width * 0.31;
    let right = width - left - gap;
    let table = (right - gap) * 0.54;
    let bottom = (height - top - 104.).max(250.);
    if width < 900. {
        page = page
            .gap(24.)
            .child(hero(s, data, k, width, top, now))
            .child(row().w_full().justify_between().child(values(data, k, width * 0.42, top)).child(contrast(data, k, width * 0.51, top)))
            .child(vision(data, k, width, bottom));
        return page.child(harmonies(s, data, k, width, bottom, now));
    }
    page.gap(32.)
        .child(
            row()
                .w_full()
                .gap(gap)
                .child(hero(s, data, k, left, top, now))
                .child(values(data, k, right - gap - table, top))
                .child(contrast(data, k, table, top)),
        )
        .child(row().w_full().gap(gap).child(vision(data, k, left, bottom)).child(harmonies(s, data, k, right, bottom, now)))
}
