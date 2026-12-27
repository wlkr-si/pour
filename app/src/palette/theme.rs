use super::{Grade, Panel, Sample, Studio, library_colors};
use crate::{
    brand::*,
    library::{Board, Item},
    view::action,
};
use rune::{El, col, el, row};
use serde::Deserialize;
use std::collections::BTreeMap;

const ROLES: [&str; 11] = [
    "background",
    "surface",
    "foreground",
    "muted",
    "muted_foreground",
    "primary",
    "primary_foreground",
    "accent",
    "accent_foreground",
    "border",
    "ring",
];

const PAIRS: [(&str, &str); 6] = [
    ("foreground", "background"),
    ("foreground", "surface"),
    ("muted_foreground", "background"),
    ("muted_foreground", "surface"),
    ("primary_foreground", "primary"),
    ("accent_foreground", "accent"),
];

type Tokens = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Check {
    foreground: String,
    background: String,
    fg: String,
    bg: String,
    ratio: f64,
    grade: Grade,
}

#[derive(Deserialize)]
struct Checks {
    light: Vec<Check>,
    dark: Vec<Check>,
}

#[derive(Deserialize)]
pub(super) struct Report {
    light: Tokens,
    dark: Tokens,
    checks: Checks,
}

pub(super) fn sample(board: &Board) -> Board {
    let colors: Vec<_> = library_colors(board.items.iter()).into_iter().map(Sample::hex).collect();
    let mut sample = Board { slug: board.slug.clone(), title: board.title.clone(), ..Default::default() };
    if !colors.is_empty() {
        sample.items.push(Item {
            kind: "styleguide".into(),
            title: board.title.clone(),
            styleguide: serde_json::json!({ "colors": colors }),
            ..Default::default()
        });
    }
    sample
}

impl Report {
    pub(super) fn read(value: serde_json::Value) -> Result<Box<Self>, String> {
        let invalid = "Couldn’t verify the UI theme. Update Pour and restart the daemon.";
        let report: Box<Self> = serde_json::from_value(value).map_err(|_| invalid)?;
        for (_, tokens, checks) in report.modes() {
            if ROLES.iter().any(|role| tokens.get(*role).and_then(|hex| Sample::from_hex(hex)).is_none()) || checks.len() != PAIRS.len() {
                return Err(invalid.into());
            }
            for (check, (fg, bg)) in checks.iter().zip(PAIRS) {
                let text = Sample::from_hex(&tokens[fg]).ok_or(invalid)?;
                let fill = Sample::from_hex(&tokens[bg]).ok_or(invalid)?;
                if (text.contrast(fill.rgb) - check.ratio).abs() > 0.000001
                    || check.foreground != fg
                    || check.background != bg
                    || check.fg != tokens[fg]
                    || check.bg != tokens[bg]
                    || check.ratio < 4.5
                    || Grade::from_ratio(check.ratio).name() != check.grade.name()
                {
                    return Err(invalid.into());
                }
            }
        }
        Ok(report)
    }

    fn modes(&self) -> [(&'static str, &Tokens, &[Check]); 2] {
        [("Light", &self.light, &self.checks.light), ("Dark", &self.dark, &self.checks.dark)]
    }

    pub(super) fn view(&self, p: &Studio, width: f32, space: f32, busy: bool) -> El {
        let gap = if width < 960. { 16. } else { 24. };
        let w = (width - gap) / 2.;
        let pad = if w < 440. { 12. } else { 20. };
        let compact = space < 520.;
        let header = if compact { 32. } else { 52. };
        let subhead = if compact { 24. } else { 40. };
        let pair_height = if compact { 18. } else { 24. };
        let swatch = ((space - header - subhead - pair_height * 6. - 12.) / 11.).clamp(24., 44.);
        let mut panels = row().w(width).gap(gap);
        for (mode, tokens, checks) in self.modes() {
            let id = mode.to_lowercase();
            let ink = rgb(&tokens["foreground"]);
            let border = rgb(&tokens["border"]);
            let mut heading = row()
                .w_full()
                .h(header)
                .px(pad)
                .gap(8.)
                .center_y()
                .fill(rgb(&tokens["background"]))
                .child(label(format!("{mode} UI"), "heading", ink))
                .child(el().grow(1.));
            for (role, name) in [("primary", "Primary"), ("accent", "Accent")] {
                heading = heading.child(
                    row()
                        .center()
                        .h(if compact { 22. } else { 28. })
                        .px(12.)
                        .radius(shared("radius", "control"))
                        .fill(rgb(&tokens[role]))
                        .child(label(name, "label", rgb(&tokens[&format!("{role}_foreground")]))),
                );
            }
            let mut panel = col().w(w).pb(if compact { 4. } else { 8. }).fill(rgb(&tokens["surface"])).border(1., border).child(heading);
            for role in ROLES {
                let hex = tokens[role].clone();
                let key = format!("theme-{id}-{}", role.replace('_', "-"));
                let focus = p.theme_focus.as_ref() == Some(&key);
                let content = row()
                    .w_full()
                    .h(swatch)
                    .px(pad)
                    .gap(12.)
                    .center_y()
                    .child(el().size(if compact { 56. } else { 80. }, swatch - 4.).fill(rgb(&hex)).border(1., border))
                    .child(label(role.replace('_', " "), "body", ink))
                    .child(el().grow(1.))
                    .child(label(&hex, "code", ink))
                    .a11y_hidden();
                let button = action(key.clone(), format!("Inspect {mode} UI {role} {hex}"), move |s, _| {
                    if let Some(Panel::Palette(p)) = &mut s.studio {
                        p.theme_focus = Some(key.clone());
                    }
                    s.open_color(&key, &hex);
                })
                .press_on_return()
                .focus_on_press()
                .focus_ring(2., -2., ink)
                .hover_fill(rgb(&tokens["background"]))
                .press_fill(rgb(&tokens["muted"]))
                .w_full()
                .h(swatch)
                .aria_disabled(busy)
                .child(content);
                panel = panel.child(if focus { button.autofocus() } else { button });
            }
            panel = panel.child(row().w_full().px(pad).h(subhead).center_y().border_sides([1., 0., 0., 0.], border).child(label(
                "WCAG 2.1 contrast",
                "label",
                ink,
            )));
            for check in checks {
                let pair = format!("{} on {}", check.foreground.replace('_', " "), check.background);
                let ratio = format!("{:.2}:1", check.ratio);
                let grade = check.grade.name();
                panel = panel.child(
                    row()
                        .w_full()
                        .px(pad)
                        .h(pair_height)
                        .center_y()
                        .label(format!("{pair} · {}:1 · {grade}", check.ratio))
                        .child(label(pair, "caption", ink))
                        .child(el().grow(1.))
                        .child(label(ratio, "caption", ink))
                        .child(row().w(46.).justify_end().child(label(grade, if compact { "caption" } else { "label" }, ink))),
                );
            }
            panels = panels.child(panel);
        }
        panels
    }
}
