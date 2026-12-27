use super::Sample;
use crate::brand::*;
use rune::{El, col, el, row};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) enum Grade {
    #[serde(rename = "AAA")]
    Aaa,
    #[serde(rename = "AA")]
    Aa,
    #[serde(rename = "AA Large")]
    Large,
    Fail,
}

impl Grade {
    pub(crate) fn from_ratio(ratio: f64) -> Self {
        if ratio >= 7. {
            Self::Aaa
        } else if ratio >= 4.5 {
            Self::Aa
        } else if ratio >= 3. {
            Self::Large
        } else {
            Self::Fail
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Aaa => "AAA",
            Self::Aa => "AA",
            Self::Large => "AA Large",
            Self::Fail => "Fail",
        }
    }
}

#[derive(Deserialize)]
struct Pair {
    bg: String,
    fg: String,
    ratio: f64,
    grade: Grade,
}

#[derive(Deserialize)]
pub(super) struct Report {
    swatches: Vec<String>,
    pairs: Vec<Pair>,
    aa_count: usize,
    aaa_count: usize,
}

impl Report {
    pub(super) fn read(value: serde_json::Value) -> Result<Self, String> {
        let invalid = "Couldn’t read the contrast matrix.";
        let data: Self = serde_json::from_value(value).map_err(|_| invalid)?;
        let n = data.swatches.len();
        if !(2..=8).contains(&n) || data.pairs.len() != n * (n - 1) || data.swatches.iter().any(|hex| Sample::from_hex(hex).is_none()) {
            return Err(invalid.into());
        }
        let expected = data.swatches.iter().flat_map(|bg| data.swatches.iter().filter(move |fg| bg != *fg).map(move |fg| (bg, fg)));
        if !expected.eq(data.pairs.iter().map(|p| (&p.bg, &p.fg))) {
            return Err(invalid.into());
        }
        Ok(data)
    }

    pub(super) fn demo(mut colors: Vec<Sample>) -> Self {
        let paper = [245, 244, 241];
        let ink = [24, 24, 23];
        colors.retain(|c| c.rgb != paper && c.rgb != ink);
        colors.dedup_by_key(|c| c.rgb);
        colors.extend([Sample::new(paper, 1), Sample::new(ink, 1)]);
        let swatches = colors.iter().map(|c| c.hex()).collect();
        let mut data = Self { swatches, pairs: vec![], aa_count: 0, aaa_count: 0 };
        for bg in &colors {
            for fg in &colors {
                if bg.rgb == fg.rgb {
                    continue;
                }
                let ratio = bg.contrast(fg.rgb);
                let grade = Grade::from_ratio(ratio);
                data.aa_count += usize::from(ratio >= 4.5);
                data.aaa_count += usize::from(ratio >= 7.);
                data.pairs.push(Pair { bg: bg.hex(), fg: fg.hex(), ratio, grade });
            }
        }
        data
    }

    pub(super) fn view(&self, k: Theme, width: f32, height: f32) -> El {
        let gutter = if width < 900. { 94. } else { 128. };
        let n = self.swatches.len() as f32;
        let cell = (width - gutter) / n;
        let compact = cell < 100. || height < 400.;
        let header_height = if compact { 36. } else { 44. };
        let footer_height = if compact { 40. } else { 52. };
        let block = ((height - header_height - footer_height) / n).clamp(30., 88.);
        let chip = |hex: &str| {
            row().center_y().gap(if cell < 88. { 4. } else { 8. }).child(el().size(16., 16.).fill(rgb(hex)).border(1., k.edge)).child(label(
                hex.trim_start_matches('#').to_ascii_lowercase(),
                "code",
                k.ink,
            ))
        };
        let mut header = row().h(header_height).w_full().center_y().child(label("Bg ↓   Fg →", "caption", k.soft).w(gutter));
        for hex in &self.swatches {
            header = header.child(chip(hex).w(cell).center());
        }
        let mut grid = col().w(width).key("contrast-grid").label("WCAG 2.1 contrast matrix").child(header);
        let mut pairs = self.pairs.iter();
        for (i, bg) in self.swatches.iter().enumerate() {
            let mut line = row().w_full().center_y().child(chip(bg).w(gutter));
            for j in 0..self.swatches.len() {
                let tile = el().size(cell - 4., block - 4.).mr(4.).mb(4.).center();
                if i == j {
                    line = line.child(tile);
                    continue;
                }
                let Some(pair) = pairs.next() else { continue };
                let grade = match pair.grade {
                    Grade::Aaa => "AAA",
                    Grade::Aa => "AA",
                    Grade::Large => "AA+",
                    Grade::Fail => "—",
                };
                let ratio = format!("{:.2}", pair.ratio);
                let title = format!("{} on {bg} · {ratio}:1 · {grade}", pair.fg);
                let mut score = row().center_y().gap(if compact { 4. } else { 8. });
                let ink = if matches!(pair.grade, Grade::Fail | Grade::Large) {
                    score = score.fill(k.bg).px(if compact { 4. } else { 6. }).py(2.).radius(4.);
                    k.ink
                } else {
                    rgb(&pair.fg)
                };
                let content = score.child(label(ratio, if compact { "caption" } else { "label" }, ink)).child(label(grade, "caption", ink));
                line = line.child(tile.key(format!("contrast-{i}-{j}")).label(title).fill(rgb(bg)).child(content));
            }
            grid = grid.child(line);
        }
        let counts = format!("{} AA pairs  ·  {} AAA pairs", self.aa_count, self.aaa_count);
        grid.child(
            row()
                .w_full()
                .h(footer_height)
                .center_y()
                .justify_between()
                .child(label("WCAG 2.1    ·    AA+  Large text only    ·    —  Fail", "body", k.soft))
                .child(label(counts, "label", k.ink).key("contrast-counts").role("status")),
        )
    }
}
