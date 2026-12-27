use rune::{Color, El, Family, OpticalSize, TextStyle, el, text};
use serde_json::Value;
use std::sync::LazyLock;

const OLIVE: &str = "#8B8543";

static TOKENS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../../brand/tokens.json")).expect("Pour brand tokens"));

pub fn shared(group: &str, key: &str) -> f32 {
    number(&TOKENS["shared"][group][key])
}

fn number(value: &Value) -> f32 {
    value.as_f64().expect("Numeric brand token") as f32
}

pub fn tier(group: &str, width: f32) -> &'static Value {
    TOKENS["shared"][group]["tiers"].as_array().unwrap().iter().rev().find(|v| number(&v["from"]) <= width).unwrap()
}

#[derive(Clone, Copy)]
pub struct Grid {
    pub margin: f32,
    pub column: f32,
}

impl Grid {
    pub fn new(width: f32) -> Self {
        let t = tier("wall", width);
        let count = number(&t["columns"]) as usize;
        let margin = number(&t["margin"]);
        let gap = number(&t["gutter"]);
        let column = (width - margin * 2. - gap * (count - 1) as f32) / count as f32;
        Self { margin, column }
    }
}

pub fn rgb(code: &str) -> Color {
    rune::hex(code).unwrap_or(Color::BLACK)
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color,
    pub raised: Color,
    pub sunken: Color,
    pub ink: Color,
    pub soft: Color,
    pub disabled: Color,
    pub line: Color,
    pub strong: Color,
    pub tint: Color,
    pub pressed: Color,
    pub edge: Color,
    pub scrim: Color,
    pub selected: Color,
    pub danger: Color,
    pub focus: Color,
    pub olive: Color,
    pub action: [Color; 4],
}

impl Theme {
    pub fn new(dark: bool) -> Self {
        let t = &TOKENS[if dark { "dark" } else { "light" }];
        let color = |v: &Value| rune::hex(v.as_str().unwrap()).expect("Brand color");
        Self {
            dark,
            bg: color(&t["surface"]["page"]),
            raised: color(&t["surface"]["raised"]),
            sunken: color(&t["surface"]["sunken"]),
            ink: color(&t["text"]["primary"]),
            soft: color(&t["text"]["secondary"]),
            disabled: color(&t["text"]["tertiary"]),
            line: color(&t["line"]["hairline"]),
            strong: color(&t["line"]["strong"]),
            tint: color(&t["control"]["hover"]),
            pressed: color(&t["control"]["pressed"]),
            edge: color(&t["overPicture"]["edge"]),
            scrim: color(&t["overPicture"]["scrim"]),
            selected: color(&t["selection"]["fill"]),
            danger: color(&t["danger"]),
            focus: color(&t["focus"]),
            olive: rgb(OLIVE),
            action: ["rest", "hover", "pressed", "text"].map(|key| color(&t["action"][key])),
        }
    }
}

pub fn font(name: &str) -> TextStyle {
    let v = &TOKENS["shared"]["type"][name];
    TextStyle {
        size: number(&v["size"]),
        weight: number(&v["weight"]),
        family: if name == "code" { Family::Mono } else { Family::Sans },
        line_height: number(&v["line"]),
        tracking: number(&v["tracking"]),
        variations: "",
        features: "",
        optical_size: OpticalSize::Auto,
        italic: false,
    }
}

pub fn label(words: impl Into<String>, style: &str, color: Color) -> El {
    text(words.into()).font(font(style)).color(color)
}

pub fn logo(k: Theme) -> El {
    static MARKS: LazyLock<[rune::Pixels; 2]> = LazyLock::new(|| {
        [include_str!("../../brand/icon/pour-mark-light.svg"), include_str!("../../brand/icon/pour-mark-dark.svg")].map(|svg| {
            let svg = svg.replace(TOKENS["brand"]["olive"].as_str().expect("Olive brand token"), OLIVE);
            let (w, h, data) = rune::image::svg_rgba(svg.as_bytes(), 112).expect("Monolith P");
            rune::Pixels::from_rgba(w, h, data)
        })
    });
    let mut face = font("heading");
    face.tracking = face.size * number(&TOKENS["brand"]["addressTrackingEm"]);
    rune::row().center_y().gap(6.).child(el().size(10., 14.).pixels(&MARKS[k.dark as usize]).mb(2.)).child(text("Pour").font(face).color(k.ink))
}
