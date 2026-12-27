use super::{Panel, Sample, Specimen, Studio};
use crate::{
    Pick, Pour,
    brand::*,
    library::{self, Board},
    view::{action, field_rule, image, link},
};
use rune::{Color, El, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;

const SCHEMES: [(&str, &str, &[f64]); 5] = [
    ("complementary", "Complementary", &[0., 180.]),
    ("analogous", "Analogous", &[-30., 0., 30.]),
    ("triadic", "Triadic", &[0., 120., 240.]),
    ("split", "Split", &[0., 150., 210.]),
    ("ramp", "Tonal ramp", &[]),
];

#[derive(Default)]
pub(super) struct State {
    seed: TextEdit,
    scheme: usize,
    slots: Vec<Slot<Pick>>,
}

#[derive(Deserialize)]
struct Slot<T> {
    hex: String,
    l: f64,
    c: f64,
    h: f64,
    matches: Vec<T>,
}

#[derive(Deserialize)]
struct Reference {
    board: String,
    id: String,
}

impl State {
    pub(super) fn new(colors: &[Specimen]) -> Self {
        let seed = colors.iter().max_by(|a, b| a.c.total_cmp(&b.c)).map_or("", |c| &c.hex);
        Self { seed: TextEdit::new(seed), ..Default::default() }
    }
}

fn gamut(l: f64, chroma: f64, hue: f64) -> Sample {
    let (y, x) = hue.to_radians().sin_cos();
    let color = |c: f64| Color::from_oklab_unclamped([l as f32, (c * x) as f32, (c * y) as f32, 1.]);
    let fits = |rgb: Color| [rgb.r, rgb.g, rgb.b].iter().all(|v| (-1e-7..=1.0000001).contains(v));
    let mut rgb = color(chroma);
    if !fits(rgb) {
        let (mut low, mut high) = (0., chroma);
        for _ in 0..20 {
            let c = (low + high) * 0.5;
            if fits(color(c)) {
                low = c;
            } else {
                high = c;
            }
        }
        rgb = color(low);
    }
    Sample::from_hex(&rgb.hex()[..7]).unwrap()
}

fn local(boards: &[Board], seed: Sample, scheme: usize) -> Vec<Slot<Pick>> {
    let base = seed.specimen();
    let (name, _, offsets) = SCHEMES[scheme];
    let targets: Vec<_> = if name == "ramp" {
        (0..9).map(|i| gamut(0.95 - 0.77 * f64::from(i) / 8., base.c, base.h)).collect()
    } else {
        offsets.iter().map(|&offset| if offset == 0. { seed } else { gamut(base.l, base.c, base.h + offset) }).collect()
    };
    let mut best = vec![Vec::<(f64, &str, Pick)>::new(); targets.len()];
    for (b, board) in boards.iter().enumerate().filter(|(_, board)| !board.smart()) {
        for (i, item) in board.items.iter().enumerate().filter(|(_, it)| it.kind == "save") {
            let samples: Vec<_> = item.palette.iter().filter(|sw| sw.weight > 0.).filter_map(|sw| Sample::from_hex(&sw.hex)).collect();
            for (target, hits) in targets.iter().zip(&mut best) {
                let Some(d) = samples.iter().map(|sw| target.distance(sw)).min_by(f64::total_cmp) else { continue };
                if hits.iter().any(|&(_, id, _)| id == item.id) {
                    continue;
                }
                let at = hits.partition_point(|&(distance, id, _)| (distance, id) < (d, item.id.as_str()));
                if at < 3 {
                    hits.insert(at, (d, &item.id, Pick { b, i, remote: false }));
                    hits.truncate(3);
                }
            }
        }
    }
    targets
        .into_iter()
        .zip(best)
        .map(|(target, hits)| {
            let Specimen { hex, l, c, h, .. } = target.specimen();
            let matches = hits.into_iter().map(|(_, _, pick)| pick).collect();
            Slot { hex, l, c, h, matches }
        })
        .collect()
}

impl Pour {
    fn resolve_slot(&self, slot: Slot<Reference>) -> Slot<Pick> {
        let Slot { hex, l, c, h, matches } = slot;
        let matches = matches
            .into_iter()
            .filter_map(|hit| self.pick(&hit.board, &hit.id))
            .filter(|&pick| self.item(pick).kind == "save" && !self.group(pick).smart())
            .take(3)
            .collect();
        Slot { hex, l, c, h, matches }
    }

    pub(super) fn match_harmony(&mut self) {
        let Some(Panel::Palette(p)) = &mut self.studio else { return };
        let state = &mut p.harmony;
        state.slots.clear();
        self.copied = None;
        self.message.clear();
        let hex = state.seed.text.trim().to_ascii_lowercase();
        let Some(seed) = Sample::from_hex(&hex) else { return };
        let scheme = state.scheme;
        if self.demo {
            state.slots = local(&self.boards, seed, scheme);
            return;
        }
        self.studio_request(
            move |socket| {
                let (name, _, offsets) = SCHEMES[scheme];
                let mut reply = match library::call(socket, &["harmony", &hex, "--scheme", name]) {
                    Ok(v) => v,
                    Err(error)
                        if error == "Unsupported socket command"
                            || error.starts_with("Unknown option --scheme")
                            || error.starts_with("Unknown command") =>
                    {
                        return Ok(None);
                    }
                    Err(error) => return Err(error),
                };
                let slots: Vec<Slot<Reference>> = serde_json::from_value(reply["swatches"].take()).map_err(|_| "Couldn’t read harmony swatches.")?;
                let count = if name == "ramp" { 9 } else { offsets.len() };
                if slots.len() != count || slots.iter().any(|sw| Sample::from_hex(&sw.hex).is_none()) {
                    return Err("Incomplete harmony palette.".into());
                }
                Ok(Some(slots))
            },
            move |s, result| {
                let slots = match result {
                    Some(slots) => slots.into_iter().map(|slot| s.resolve_slot(slot)).collect(),
                    None => local(&s.boards, seed, scheme),
                };
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    p.harmony.slots = slots;
                }
            },
        );
    }

    pub fn inspect_reference(&mut self, pick: Pick, tx: &mut Tx) {
        self.go(0);
        self.select_board(Some(pick.b));
        self.inspect(pick, format!("save-{}", self.key(pick)), tx);
        tx.scroll_into_view(format!("save-{}", self.key(pick)));
        tx.focus("close-inspector", false);
    }
}

fn seeds(s: &Pour, p: &Studio, k: Theme, width: f32) -> El {
    let state = &p.harmony;
    let mut chips = row().center_y().gap(8.);
    for (n, color) in p.colors.iter().enumerate() {
        let hex = color.hex.to_lowercase();
        let selected = hex.eq_ignore_ascii_case(state.seed.text.trim());
        let fill = rgb(&hex);
        let mut tile = action(format!("harmony-seed-{n}"), format!("Use {hex} as seed"), move |s, _| {
            if let Some(Panel::Palette(p)) = &mut s.studio {
                p.harmony.seed = TextEdit::new(&hex);
                s.match_harmony();
            }
        })
        .size(32., 32.)
        .fill(fill)
        .border(1., k.edge)
        .a11y_selected(selected)
        .aria_disabled(s.busy);
        if selected {
            tile = tile.outline(2., 2., k.focus);
        }
        chips = chips.child(tile);
    }
    let field = text_input(&state.seed, font("code"))
        .key("harmony-hex")
        .label("Seed hex color")
        .single_line()
        .w(80.)
        .h(36.)
        .pt(10.)
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder("#rrggbb", k.soft)
        .on_edit_opt(|s: &mut Pour| match &mut s.studio {
            Some(Panel::Palette(p)) => Some(&mut p.harmony.seed),
            _ => None,
        })
        .on_input_change(|s: &mut Pour, tx| {
            s.match_harmony();
            tx.instant();
        })
        .read_only(s.busy);
    let invalid = !state.seed.text.is_empty() && Sample::from_hex(state.seed.text.trim()).is_none();
    let mut controls = row().w(width).h(64.).gap(24.).center_y();
    if let Some(board) = p.board {
        controls = controls.child(label(&s.boards[board].title, "heading", k.ink).min_w(0.).truncate());
    }
    if !p.colors.is_empty() {
        controls = controls.child(chips);
    }
    controls.child(row().center_y().gap(12.).child(label("Seed", "body", k.soft)).child(field_rule(field, s, k, "harmony-hex", invalid)))
}

fn schemes(s: &Pour, state: &State, k: Theme) -> El {
    let mut options = row().gap(24.).center_y().child(label("OkLCh", "caption", k.soft));
    for (n, (id, name, _)) in SCHEMES.iter().enumerate() {
        options = options.child(
            link(k, format!("harmony-scheme-{id}"), name, n == state.scheme, move |s, _| {
                if let Some(Panel::Palette(p)) = &mut s.studio {
                    p.harmony.scheme = n;
                    s.match_harmony();
                }
            })
            .aria_disabled(s.busy),
        );
    }
    options
}

fn swatch(s: &Pour, slot: &Slot<Pick>, k: Theme, n: usize, width: f32, block: f32, now: i64) -> El {
    let key = format!("harmony-swatch-{n}");
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == &key && *until > now);
    let hex = slot.hex.to_lowercase();
    let code = if copied { "Copied" } else { hex.trim_start_matches('#') };
    let value = hex.clone();
    let narrow = width < 280.;
    let mut title = format!("Copy {hex}");
    let mut details = if narrow { col().gap(4.) } else { row().center_y().gap(16.) };
    for (name, value) in [("L", format!("{:.3}", slot.l)), ("C", format!("{:.3}", slot.c)), ("H", format!("{:.1}°", slot.h))] {
        title.push_str(&format!(" {name} {value}"));
        let pair = row().center_y().gap(8.).child(label(name, "caption", k.soft)).child(label(value, "body", k.ink));
        details = details.child(if narrow { pair.w_full().justify_between() } else { pair });
    }
    let line = if narrow { col().w_full().px(8.).py(16.).gap(12.) } else { row().w_full().px(12.).h(64.).center_y().justify_between() };
    action(key.clone(), title, move |s, tx| s.copy(&key, value.clone(), tx)).w(width).hover_fill(k.tint).press_fill(k.pressed).child(
        col().w(width).child(el().w(width).h(block).fill(rgb(&hex)).border(1., k.edge)).child(line.child(label(code, "code", k.ink)).child(details)),
    )
}

fn references(s: &Pour, slot: &Slot<Pick>, k: Theme, n: usize, width: f32) -> El {
    let pad = if width < 184. { 6. } else { 12. };
    let gap = if width < 184. { 4. } else { 8. };
    let mut strip = row().w(width).px(pad).gap(gap);
    let side = (width - 2. * pad - 2. * gap) / 3.;
    for &pick in &slot.matches {
        let item = s.item(pick);
        let key = format!("harmony-match-{n}-{}", s.key(pick));
        let title = format!("Open {} on {}", item.title, s.group(pick).title);
        strip = strip.child(
            action(key, title, move |s, tx| s.inspect_reference(pick, tx)).child(image(item, side, side.min(144.), k).role("img").label(&item.title)),
        );
    }
    if slot.matches.is_empty() {
        strip = strip.child(label("No matches", "caption", k.soft));
    }
    strip
}

pub(super) fn view(s: &Pour, p: &Studio, k: Theme, width: f32, height: f32, now: i64) -> El {
    let state = &p.harmony;
    let compact = width < 1024. || p.colors.len() > 5;
    let controls = if compact {
        col().w_full().gap(4.).child(seeds(s, p, k, width)).child(schemes(s, state, k))
    } else {
        row().w_full().center_y().justify_between().child(seeds(s, p, k, width - 508.)).child(schemes(s, state, k))
    };
    let body = col().key("palette-harmonies").w(width).h(height).pb(32.).scroll(ScrollSpec::default()).child(controls);
    if state.slots.is_empty() {
        if !s.message.is_empty() {
            return body;
        }
        let hint = if s.busy { "Matching colors…" } else { "Enter a six-digit hex color." };
        return body.child(label(hint, "body", k.soft).mt(24.).role("status"));
    }
    let cell = (width / state.slots.len() as f32).max(120.);
    let content = cell * state.slots.len() as f32;
    let photos = ((cell - 40.) / 3.).clamp(36., 144.);
    let fixed = if compact { 104. } else { 64. } + if cell < 280. { 128. } else { 64. };
    let block = (height - fixed - photos - 112.).clamp(112., 420.);
    let mut colors = row().w(content);
    let mut matches = row().w(content);
    for (n, slot) in state.slots.iter().enumerate() {
        colors = colors.child(swatch(s, slot, k, n, cell, block, now));
        matches = matches.child(references(s, slot, k, n, cell));
    }
    let strip = col().w(content).child(colors).child(label("Closest library saves", "heading", k.ink).mt(12.).mb(16.).ml(12.)).child(matches);
    body.child(row().key("harmony-colors").w_full().scroll_x().scroll_x_wheel(true).py(8.).child(strip))
}
