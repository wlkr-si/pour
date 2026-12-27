use super::{Check, Counts, Finding, Report, Severity::*};
use crate::{library::Board, palette::Sample};
use std::collections::{HashMap, HashSet};

pub(super) fn report(board: &Board) -> Report {
    let mut findings = vec![];
    let mut add = |severity, code: &str, target: &str, message: &str| {
        findings.push(Finding { severity, code: code.into(), target: target.into(), message: message.into() });
    };
    let photos = board.items.iter().any(|it| it.kind == "save" && !it.palette.is_empty());
    let mut seen = HashMap::new();
    let mut colors = vec![];
    for (index, item) in board.items.iter().enumerate() {
        if photos && item.kind == "note" {
            continue;
        }
        for swatch in item.palette.iter().filter(|sw| sw.weight > 0.) {
            let Some(sample) = Sample::from_hex(&swatch.hex) else { continue };
            match seen.insert(sample.hex(), index) {
                Some(last) if last == index => add(Warn, "near-duplicate", &sample.hex(), &format!("Repeated swatch in {}.", item.id)),
                None => colors.push(sample),
                _ => {}
            }
        }
    }
    colors.sort_by(|a, b| a.lightness().total_cmp(&b.lightness()).then_with(|| a.hex().cmp(&b.hex())));
    let mut palette_checks = vec![];
    for (i, sample) in colors.iter().enumerate() {
        let paper = sample.contrast([245, 244, 241]);
        let obsidian = sample.contrast([24, 24, 23]);
        let ink = if paper > obsidian { "#F5F4F1" } else { "#181817" };
        let contrast_ink = paper.max(obsidian);
        let passes = contrast_ink >= 4.5;
        let hex = sample.hex();
        if !passes {
            add(Warn, "low-contrast", &hex, "Neither Paper nor Obsidian reaches 4.5:1 contrast.");
        }
        for other in &colors[i + 1..] {
            if other.lightness() - sample.lightness() >= 0.04 {
                break;
            }
            if sample.distance(other) < 0.04 * 0.04 {
                add(Info, "near-duplicate", &hex, &format!("Within 0.04 OkLab distance of {}.", other.hex()));
            }
        }
        palette_checks.push(Check { hex, ink: ink.into(), contrast_ink, passes });
    }
    let mut ids = HashSet::new();
    for it in &board.items {
        ids.insert(it.id.as_str());
        if matches!(
            it.title.trim().to_ascii_lowercase().as_str(),
            "" | "untitled" | "untitled save" | "image" | "screenshot" | "new save" | "no title" | "unknown" | "save"
        ) {
            add(Warn, "generic-title", &it.id, "Give this save a descriptive title.");
        }
        if it.source_url.trim().is_empty()
            && (matches!(it.kind.as_str(), "web" | "image") || it.kind == "save" && (it.mime.starts_with("image/") || it.mime == "text/html"))
        {
            add(Warn, "missing-source", &it.id, "Add the original source URL.");
        }
        if it.caption.trim().is_empty() {
            add(Info, "missing-caption", &it.id, "Describe why you saved this reference.");
        }
        if it.kind == "styleguide" {
            for (field, code) in [("fonts", "missing-fonts"), ("colors", "missing-colors")] {
                if !it.styleguide[field].as_array().is_some_and(|a| a.iter().any(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))) {
                    add(Warn, code, &it.id, &format!("The style guide has no {field}."));
                }
            }
        }
    }
    for flow in &board.flows {
        if flow.steps.is_empty() {
            add(Warn, "empty-flow", &flow.slug, "Add at least one screen to this flow.");
        }
        for (i, step) in flow.steps.iter().enumerate() {
            let target = format!("{}/{}", flow.slug, i + 1);
            if step.screen_name.trim().is_empty() {
                add(Warn, "missing-screen-name", &target, "Name this screen.");
            }
            if !ids.contains(step.item_id.as_str()) {
                add(Error, "missing-flow-item", &target, &format!("Item {} is absent from this board.", step.item_id));
            }
        }
    }
    let counts = Counts::from_findings(&findings);
    let score = 100usize.saturating_sub(15 * counts.error + 5 * counts.warn + counts.info);
    Report { board: board.slug.clone(), changed: false, score, counts, palette_checks, findings }
}
