use super::{Sample, linear};
use crate::{Pour, brand::*, view::action};
use rune::{El, col, el, row};
use serde::Deserialize;

#[derive(Deserialize)]
struct Swatch {
    hex: String,
    ink: String,
}

#[derive(Deserialize)]
struct Collision {
    mode: String,
    a_hex: String,
    b_hex: String,
}

#[derive(Deserialize)]
pub(super) struct Report {
    normal: Vec<Swatch>,
    protanopia: Vec<Swatch>,
    deuteranopia: Vec<Swatch>,
    tritanopia: Vec<Swatch>,
    collisions: Vec<Collision>,
    collision_count: usize,
}

fn swatch(c: Sample) -> Swatch {
    let dark = c.contrast([11, 11, 12]);
    let light = c.contrast([247, 246, 243]);
    let ink = if dark.max(light) < 4.5 {
        if c.contrast([0; 3]) >= c.contrast([255; 3]) { "#000000" } else { "#FFFFFF" }
    } else if dark >= light {
        "#0B0B0C"
    } else {
        "#F7F6F3"
    };
    Swatch { hex: c.hex(), ink: ink.into() }
}

fn srgb(channel: f64) -> u8 {
    let x = channel.clamp(0., 1.);
    let v = if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1. / 2.4) - 0.055 };
    (v * 255.).round() as u8
}

fn simulate(colors: &[Sample], mode: &str, matrix: [[f64; 3]; 3], collisions: &mut Vec<Collision>) -> Vec<Swatch> {
    let simulated: Vec<_> = colors
        .iter()
        .map(|c| {
            let [r, g, b] = linear(c.rgb);
            Sample::new(matrix.map(|[x, y, z]| srgb(x * r + y * g + z * b)), 1)
        })
        .collect();
    for (i, a) in colors.iter().enumerate() {
        for (j, b) in colors.iter().enumerate().skip(i + 1) {
            if a.distance(b).sqrt() >= 0.08 && simulated[i].distance(&simulated[j]).sqrt() < 0.05 {
                collisions.push(Collision { mode: mode.into(), a_hex: a.hex(), b_hex: b.hex() });
            }
        }
    }
    simulated.into_iter().map(swatch).collect()
}

impl Report {
    fn rows(&self) -> [(&'static str, &[Swatch]); 4] {
        [("Normal", &self.normal), ("Protanopia", &self.protanopia), ("Deuteranopia", &self.deuteranopia), ("Tritanopia", &self.tritanopia)]
    }

    pub(super) fn read(value: serde_json::Value) -> Result<Self, String> {
        let invalid = "Couldn’t read the color vision palette.";
        let data: Self = serde_json::from_value(value).map_err(|_| invalid)?;
        let n = data.normal.len();
        if !(1..=8).contains(&n)
            || data.collision_count != data.collisions.len()
            || data
                .rows()
                .iter()
                .any(|(_, row)| row.len() != n || row.iter().any(|sw| Sample::from_hex(&sw.hex).is_none() || Sample::from_hex(&sw.ink).is_none()))
        {
            return Err(invalid.into());
        }
        Ok(data)
    }

    pub(super) fn demo(colors: &[Sample]) -> Result<Self, String> {
        if colors.is_empty() {
            return Err("No visible colors in this board.".into());
        }
        let mut collisions = vec![];
        let protanopia = simulate(
            colors,
            "protanopia",
            [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
            &mut collisions,
        );
        let deuteranopia = simulate(
            colors,
            "deuteranopia",
            [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]],
            &mut collisions,
        );
        let tritanopia = simulate(
            colors,
            "tritanopia",
            [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]],
            &mut collisions,
        );
        Ok(Self {
            normal: colors.iter().copied().map(swatch).collect(),
            protanopia,
            deuteranopia,
            tritanopia,
            collision_count: collisions.len(),
            collisions,
        })
    }

    pub(super) fn view(&self, s: &Pour, k: Theme, width: f32, height: f32, now: i64) -> El {
        let gutter = if width < 900. { 128. } else { 160. };
        let cell = (width - gutter) / self.normal.len() as f32;
        let block = ((height - 96.) / 4.).clamp(64., 176.);
        let mut grid = col().key("cvd-rows").w(width).gap(12.).pt(8.);
        for (name, swatches) in self.rows() {
            let mode = name.to_ascii_lowercase();
            let mut line = row().key(format!("cvd-{mode}")).w_full().center_y().child(label(name, "label", k.ink).w(gutter));
            for (i, sw) in swatches.iter().enumerate() {
                let original = &self.normal[i].hex;
                let marked = self.collisions.iter().any(|c| c.mode == mode && (&c.a_hex == original || &c.b_hex == original));
                let key = format!("cvd-{mode}-{i}");
                let copied = s.copied.as_ref().is_some_and(|(id, until)| id == &key && *until > now);
                let hex = sw.hex.to_ascii_lowercase();
                let code = if copied { "Copied" } else { hex.trim_start_matches('#') };
                let value = hex.clone();
                let status = if marked { " · collision" } else { "" };
                let title = format!("{name} · Copy {hex}{status}");
                let ink = rgb(&sw.ink);
                let pad = if cell < 100. { 8. } else { 16. };
                let mut tile = col().size(cell, block).px(pad).py(10.).fill(rgb(&hex));
                if marked {
                    tile = tile.child(label("•", "heading", ink));
                }
                tile = tile.child(el().grow(1.)).child(label(code, "code", ink));
                line = line.child(action(key.clone(), title, move |s, tx| s.copy(&key, value.clone(), tx)).child(tile));
            }
            grid = grid.child(line);
        }
        let summary = match self.collision_count {
            0 => "No collisions detected in these simulations.".into(),
            1 => "1 collision  ·  The two marked colors can look alike.".into(),
            n => format!("{n} collisions  ·  Marked colors in the same row can look alike."),
        };
        grid.child(label(summary, "body", k.ink).key("cvd-summary").role("status").mt(12.))
    }
}
