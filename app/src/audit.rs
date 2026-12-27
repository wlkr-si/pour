use crate::{
    Pick, Pour,
    brand::*,
    library,
    view::{button, link, quiet_link, radio},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use std::{collections::HashMap, path::Path, sync::Arc};

mod demo;

pub struct Studio {
    trigger: String,
    board: Option<usize>,
    filter: Option<Severity>,
    palette_x: f32,
    result: Option<Result<Report, String>>,
    pending: Option<Arc<()>>,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Severity {
    Error,
    Warn,
    Info,
}

#[derive(Deserialize)]
struct Finding {
    severity: Severity,
    code: String,
    target: String,
    message: String,
}

#[derive(Deserialize)]
struct Check {
    hex: String,
    ink: String,
    contrast_ink: f64,
    passes: bool,
}

#[derive(Default, Deserialize, PartialEq)]
struct Counts {
    error: usize,
    warn: usize,
    info: usize,
}

impl Counts {
    fn from_findings(findings: &[Finding]) -> Self {
        let mut counts = Self::default();
        for finding in findings {
            match finding.severity {
                Severity::Error => counts.error += 1,
                Severity::Warn => counts.warn += 1,
                Severity::Info => counts.info += 1,
            }
        }
        counts
    }

    fn summary(&self) -> String {
        let errors = if self.error == 1 { "error" } else { "errors" };
        let warnings = if self.warn == 1 { "warning" } else { "warnings" };
        format!("{} {errors}  ·  {} {warnings}  ·  {} info", self.error, self.warn, self.info)
    }
}

#[derive(Deserialize)]
struct Report {
    board: String,
    changed: bool,
    score: usize,
    counts: Counts,
    palette_checks: Vec<Check>,
    findings: Vec<Finding>,
}

fn read(socket: &Path, slug: &str) -> Result<Report, String> {
    let reply = library::call(socket, &["audit", slug]).map_err(|e| library::feature_error(e, "audit boards"))?;
    serde_json::from_value::<Report>(reply)
        .ok()
        .filter(|r| !r.changed && r.board == slug && r.score <= 100 && r.counts == Counts::from_findings(&r.findings))
        .ok_or_else(|| "Couldn’t verify this board’s audit. Refresh to try again.".into())
}

impl Pour {
    pub fn open_audit(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.audit = Some(Studio { trigger: trigger.into(), board: self.active_board(), filter: None, palette_x: 0., result: None, pending: None });
        self.refresh_audit();
    }

    fn refresh_audit(&mut self) {
        let Some(audit) = &mut self.audit else { return };
        let Some(board) = audit.board.and_then(|i| self.boards.get(i)) else { return };
        if self.demo {
            audit.result = Some(Ok(demo::report(board)));
            return;
        }
        if audit.pending.is_some() {
            return;
        }
        let request = Arc::new(());
        audit.pending = Some(request.clone());
        let (handle, socket, slug) = (self.handle.clone(), self.socket.clone(), board.slug.clone());
        std::thread::spawn(move || {
            let result = read(&socket, &slug);
            handle.update(move |s, tx| {
                if let Some(audit) = &mut s.audit
                    && audit.pending.as_ref().is_some_and(|pending| Arc::ptr_eq(pending, &request))
                {
                    audit.pending = None;
                    audit.result = Some(result);
                    tx.instant();
                }
            });
        });
    }

    fn filter_audit(&mut self, filter: Option<Severity>, tx: &mut Tx) {
        if let Some(audit) = &mut self.audit {
            audit.filter = filter;
            tx.scroll_to_instant("audit-findings", 0., 0.);
        }
    }
}

fn palette(checks: &[Check], offset: f32, k: Theme, width: f32) -> El {
    if checks.is_empty() {
        return label("No palette colors to check.", "body", k.soft).py(8.);
    }
    let total = checks.len();
    let visible = ((width / 160.).floor() as usize).clamp(1, total);
    let cell = width / visible as f32;
    let mut head = row().w_full().center_y().gap(20.).child(label("Palette contrast", "heading", k.ink));
    if total > visible {
        let first = ((offset / cell).round() as usize).min(total - visible);
        let range = format!("{}–{} of {total}", first + 1, first + visible);
        let jump = move |start: usize| move |_: &mut Pour, tx: &mut Tx| tx.scroll_to_instant("audit-palette", cell * start as f32, 0.);
        head = head
            .child(el().grow(1.))
            .child(label(range, "caption", k.soft).key("audit-range"))
            .child(quiet_link(k, "audit-previous", "Previous", first == 0, jump(first.saturating_sub(visible))).label("Previous colors"))
            .child(quiet_link(k, "audit-next", "Next", first + visible == total, jump((first + visible).min(total - visible))).label("Next colors"));
    }
    let mut strip = row().key("audit-palette").label("Palette contrast").w(width).scroll_x().scroll_x_wheel(true).on_scroll_offset_state(
        |s: &mut Pour, pos, _| {
            if let Some(audit) = &mut s.audit {
                audit.palette_x = pos.offset[0];
            }
        },
    );
    for (index, check) in checks.iter().enumerate() {
        let rating = if !check.passes {
            "Low contrast"
        } else if check.contrast_ink >= 7. {
            "AAA"
        } else {
            "AA"
        };
        let ratio = format!("{:.2}:1", check.contrast_ink);
        let ink = check.ink.to_lowercase();
        let hex = check.hex.to_lowercase();
        let sample = row().size(cell, 56.).center().fill(rgb(&hex)).border(1., k.edge).child(label("Aa", "title", rgb(&ink)).a11y_hidden());
        let metadata = col()
            .w(cell)
            .px(8.)
            .pt(8.)
            .gap(4.)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .child(label(rating, "label", if check.passes { k.ink } else { k.danger }))
                    .child(label(ratio, "caption", k.soft)),
            )
            .child(row().w_full().justify_between().child(label(hex, "code", k.ink)).child(label(format!("Ink {ink}"), "code", k.soft)));
        strip = strip.child(col().key(format!("audit-swatch-{index}")).w(cell).child(sample).child(metadata));
    }
    col().w_full().gap(8.).child(head).child(strip)
}

fn filters(audit: &Studio, k: Theme) -> El {
    let mut bar = row().key("audit-filters").role("radiogroup").label("Filter findings").gap(4.).center_y();
    for (key, name, filter) in [
        ("audit-all", "All", None),
        ("audit-errors", "Errors", Some(Severity::Error)),
        ("audit-warnings", "Warnings", Some(Severity::Warn)),
        ("audit-info", "Info", Some(Severity::Info)),
    ] {
        let active = audit.filter == filter;
        bar = bar.child(radio(k, key, name, active, move |s, tx| s.filter_audit(filter, tx)));
    }
    bar
}

fn entry(finding: &Finding, index: usize, pick: Option<Pick>, k: Theme) -> El {
    let (name, color) = match finding.severity {
        Severity::Error => ("Error", k.danger),
        Severity::Warn => ("Warning", k.ink),
        Severity::Info => ("Info", k.soft),
    };
    let badge = row().h(24.).px(10.).center_y().radius(12.).fill(k.tint).child(label(name, "caption", color));
    let detail = col()
        .min_w(0.)
        .grow(1.)
        .gap(4.)
        .child(
            row()
                .w_full()
                .center_y()
                .gap(12.)
                .child(label(&finding.code, "label", k.ink))
                .child(label(&finding.target, "caption", k.soft).min_w(0.).truncate()),
        )
        .child(label(&finding.message, "body", k.soft).w_full().wrap());
    let mut line = row()
        .key(format!("audit-finding-{index}"))
        .w_full()
        .py(12.)
        .center_y()
        .gap(12.)
        .border_sides([1., 0., 0., 0.], k.line)
        .child(row().w(80.).child(badge))
        .child(detail);
    if let Some(pick) = pick {
        line = line.child(
            button(k, format!("audit-inspect-{index}"), "Inspect", false, move |s, tx| {
                s.audit = None;
                s.inspect_reference(pick, tx);
            })
            .label(format!("Inspect {} · {}", finding.target, finding.code))
            .border(1., k.strong),
        );
    }
    line
}

pub fn view(s: &Pour, audit: &Studio, k: Theme, w: f32, h: f32) -> El {
    let width = (w - 48.).min(1048.);
    let inside = width - 64.;
    let board = audit.board.and_then(|i| s.boards.get(i));
    let mut header = row().w_full().center_y().gap(24.).child(label("Board audit", "heading", k.ink)).child(el().grow(1.));
    if s.demo {
        header = header.child(label("Sample library", "caption", k.soft));
    }
    if board.is_some() {
        let busy = audit.pending.is_some();
        header = header.child(link(k, "audit-refresh", if busy { "Checking…" } else { "Refresh" }, false, |s, _| s.refresh_audit()).disabled(busy));
    }
    header = header.child(link(k, "audit-close", "Close", true, |s, _| s.audit = None).autofocus());
    let mut panel = col()
        .key("audit-studio")
        .role("dialog")
        .label("Board audit")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.audit = None;
            tx.instant();
        })
        .focus_return(&audit.trigger)
        .w(width)
        .max_h(h - 48.)
        .px(32.)
        .py(24.)
        .gap(16.)
        .radius(shared("radius", "panel"))
        .fill(k.raised)
        .border(1., k.strong)
        .child(header);
    if let (Some(board), Some(b)) = (board, audit.board) {
        let title = label(&board.title, "title", k.ink).min_w(0.).truncate();
        panel = match &audit.result {
            None => panel.child(title).child(label("Checking board…", "body", k.soft).role("status")),
            Some(Err(message)) => panel.child(title).child(label(message, "body", k.danger).key("audit-error").role("alert").max_w(inside).wrap()),
            Some(Ok(report)) => {
                let summary = row()
                    .w_full()
                    .gap(24.)
                    .center_y()
                    .justify_between()
                    .child(col().min_w(0.).grow(1.).gap(4.).child(title).child(label(report.counts.summary(), "body", k.soft).key("audit-counts")))
                    .child(label(format!("{} / 100", report.score), "title", k.ink).key("audit-score").role("status"));
                let items: HashMap<_, _> = board.items.iter().enumerate().map(|(i, it)| (it.id.as_str(), Pick { b, i, remote: false })).collect();
                let rows = ((h - 436.) / 68.).floor().max(1.).min(report.findings.len().max(1) as f32);
                let mut list = col().key("audit-findings").w(inside).h(rows * 68.).scroll(ScrollSpec::default());
                let mut count = 0;
                for (i, finding) in report.findings.iter().enumerate() {
                    if audit.filter.is_some_and(|v| v != finding.severity) {
                        continue;
                    }
                    count += 1;
                    list = list.child(entry(finding, i, items.get(finding.target.as_str()).copied(), k));
                }
                if count == 0 {
                    let empty = if report.findings.is_empty() { "No findings on this board." } else { "No findings at this severity." };
                    list = list.child(label(empty, "body", k.soft).role("status").py(16.));
                }
                let heading = row()
                    .w_full()
                    .center_y()
                    .gap(8.)
                    .child(label("Findings", "heading", k.ink))
                    .child(label(count.to_string(), "body", k.soft).key("audit-total"))
                    .child(el().grow(1.))
                    .child(filters(audit, k));
                panel.child(summary).child(palette(&report.palette_checks, audit.palette_x, k, inside)).child(heading).child(list)
            }
        };
    } else {
        panel = panel.child(label("Create a board to run an audit.", "body", k.soft).role("status"));
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel)
}
