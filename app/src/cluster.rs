use crate::{
    Board, MOODS, Pick, Pour,
    brand::*,
    library::{self, Item},
    palette::{Sample, samples},
    smart,
    studio::Studio as Panel,
    taste,
    view::{action, button, image, link},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

#[derive(Clone, Deserialize, PartialEq)]
struct Group {
    label: String,
    mood: String,
    hex: String,
    items: Vec<String>,
}

#[derive(Clone, Deserialize, PartialEq)]
struct Report {
    clusters: Vec<Group>,
    assigned: usize,
    dry_run: bool,
    changed: bool,
}

#[derive(Clone)]
struct Settings {
    slug: String,
    count: usize,
    mode: &'static str,
}

pub struct Studio {
    pub trigger: String,
    settings: Settings,
    report: Option<Report>,
}

impl Studio {
    fn pending(&self) -> Option<&Report> {
        self.report.as_ref().filter(|r| r.dry_run && r.assigned > 0)
    }

    pub fn cancel(&mut self) -> bool {
        if let Some(report) = &mut self.report
            && report.dry_run
        {
            report.dry_run = false;
            report.changed = false;
            report.assigned = 0;
            return true;
        }
        false
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Step {
    Preview,
    Plan,
    Apply,
}

impl Settings {
    fn request(&self, socket: &Path, step: Step) -> Result<Report, String> {
        let count = self.count.to_string();
        let mut args = vec!["cluster", &self.slug, "--groups", &count, "--by", self.mode];
        if step != Step::Preview {
            args.push("--apply-sections");
        }
        if step == Step::Plan {
            args.push("--dry-run");
        }
        let reply = library::call(socket, &args).map_err(|e| {
            if e == "Unsupported socket command" || e.starts_with("Unknown option") {
                "Update Pour and restart the daemon to apply sections.".into()
            } else {
                e
            }
        })?;
        let report: Report = serde_json::from_value(reply).map_err(|_| "Couldn’t read the proposed sections.")?;
        if report.dry_run != (step == Step::Plan) || report.changed != (report.assigned > 0) {
            return Err("Couldn’t verify the section changes.".into());
        }
        Ok(report)
    }
}

fn title(mood: &str) -> &str {
    MOODS.iter().find(|(id, _)| *id == mood).map_or(mood, |(_, name)| name)
}

fn local(board: &Board, settings: &Settings) -> Report {
    let saves: Vec<_> = board.items.iter().filter(|it| it.kind == "save").collect();
    let points: Vec<_> = saves
        .iter()
        .map(|it| {
            it.palette
                .iter()
                .filter_map(|c| Some((c.weight, Sample::from_hex(&c.hex)?)))
                .min_by(|a, b| b.0.total_cmp(&a.0))
                .map(|p| p.1)
                .unwrap_or_else(|| Sample::from_hex("#f7f6f3").unwrap())
        })
        .collect();
    let distance = |a: usize, b: usize| {
        let color = points[a].distance(&points[b]);
        if settings.mode == "visual" { (saves[a].phash ^ saves[b].phash).count_ones() as f64 + color } else { color }
    };
    let mut seeds = Vec::new();
    let mut nearest = vec![f64::INFINITY; saves.len()];
    for _ in 0..settings.count.min(saves.len()) {
        let index = (0..saves.len()).min_by(|&a, &b| nearest[b].total_cmp(&nearest[a])).unwrap();
        seeds.push(index);
        for (i, d) in nearest.iter_mut().enumerate() {
            *d = d.min(distance(index, i));
        }
        nearest[index] = -1.;
    }
    let mut groups = vec![Vec::new(); seeds.len()];
    for (i, item) in saves.iter().enumerate() {
        let n = seeds
            .iter()
            .position(|&j| j == i)
            .unwrap_or_else(|| (0..seeds.len()).min_by(|&a, &b| distance(i, seeds[a]).total_cmp(&distance(i, seeds[b]))).unwrap());
        groups[n].push(*item);
    }
    let mut used = HashSet::new();
    let mut clusters = vec![];
    for (members, seed) in groups.iter().zip(seeds) {
        let lead = samples::<5>(members.iter().copied()).first().copied().unwrap_or(points[seed]);
        let mood = lead.mood();
        let tags = taste::ranked(members.iter().flat_map(|it| it.tags.iter().cloned()), 3);
        let name = title(mood);
        let base = tags.iter().find(|t| !t.name.eq_ignore_ascii_case(mood)).map_or_else(
            || name.to_string(),
            |t| {
                let words = t
                    .name
                    .split(['-', '_', ' '])
                    .filter_map(|word| {
                        let mut chars = word.chars();
                        Some(format!("{}{}", chars.next()?.to_uppercase(), chars.as_str()))
                    })
                    .collect::<Vec<_>>();
                format!("{name} · {}", words.join(" "))
            },
        );
        let mut label = base.clone();
        let mut n = 2;
        while !used.insert(label.to_lowercase()) {
            label = format!("{base} {n}");
            n += 1;
        }
        clusters.push(Group { label, mood: mood.into(), hex: lead.hex(), items: members.iter().map(|it| it.id.clone()).collect() });
    }
    Report { clusters, assigned: 0, changed: false, dry_run: false }
}

fn unsectioned(it: &Item) -> bool {
    it.kind == "save" && it.section.is_empty()
}

impl Pour {
    pub fn open_cluster(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let Some(b) = self.active_board() else {
            self.message = "Choose a board with saved pictures.".into();
            return;
        };
        if self.read_only() || self.boards[b].smart() {
            self.message = "Smart boards are read-only. Choose an original board.".into();
            return;
        }
        let settings = Settings { slug: self.boards[b].slug.clone(), count: 4, mode: "color" };
        self.start_studio(Panel::Cluster(Box::new(Studio { trigger: trigger.into(), settings, report: None })));
        self.preview_clusters("color", 4);
    }

    fn preview_clusters(&mut self, mode: &'static str, count: usize) {
        let Some(Panel::Cluster(c)) = &mut self.studio else { return };
        if self.busy {
            return;
        }
        self.message.clear();
        c.settings.count = count;
        c.settings.mode = mode;
        c.report = None;
        let settings = c.settings.clone();
        let Some(board) = self.boards.iter().find(|b| b.slug == settings.slug && !b.smart()) else { return };
        if self.demo {
            c.report = Some(local(board, &settings));
            return;
        }
        self.studio_request(
            move |socket| Ok(settings.request(socket, Step::Preview).ok()),
            |s, reply| {
                if let Some(Panel::Cluster(c)) = &mut s.studio {
                    c.report = reply.or_else(|| s.boards.iter().find(|b| b.slug == c.settings.slug).map(|board| local(board, &c.settings)));
                }
            },
        );
    }

    fn plan_sections(&mut self, tx: &mut Tx) {
        let Some(Panel::Cluster(c)) = &mut self.studio else { return };
        if self.busy || c.pending().is_some() {
            return;
        }
        let settings = c.settings.clone();
        let Some(board) = self.boards.iter().find(|b| b.slug == settings.slug && !b.smart()) else { return };
        if self.demo {
            let mut report = local(board, &settings);
            report.dry_run = true;
            report.assigned = board.items.iter().filter(|it| unsectioned(it)).count();
            report.changed = report.assigned > 0;
            self.review_sections(report, tx);
        } else {
            self.studio_request_tx(move |socket| settings.request(socket, Step::Plan), |s, tx, report| s.review_sections(report, tx));
        }
    }

    fn review_sections(&mut self, report: Report, tx: &mut Tx) {
        let Some(Panel::Cluster(c)) = &mut self.studio else { return };
        if !report.changed {
            self.message = "No unsectioned saves to organize.".into();
            c.cancel();
            return;
        }
        self.message.clear();
        c.report = Some(report);
        tx.focus("cluster-cancel", true);
    }

    fn apply_sections(&mut self, tx: &mut Tx) {
        let Some(Panel::Cluster(c)) = &mut self.studio else { return };
        let Some(plan) = c.pending().cloned() else { return };
        if self.busy {
            return;
        }
        let settings = c.settings.clone();
        let Some(board) = self.boards.iter_mut().find(|b| b.slug == settings.slug && !b.smart()) else { return };
        c.cancel();
        let slug = settings.slug.clone();
        if self.demo {
            for group in &plan.clusters {
                for item in board.items.iter_mut().filter(|it| unsectioned(it) && group.items.contains(&it.id)) {
                    item.section.clone_from(&group.label);
                }
            }
            smart::resolve(&mut self.boards, true);
            self.sections_applied(&slug, plan.assigned, tx);
            return;
        }
        self.refresh_after(
            move |socket| {
                if settings.request(socket, Step::Plan)? != plan {
                    return Err("The board changed. Review the sections again.".into());
                }
                let applied = settings.request(socket, Step::Apply)?;
                if applied.assigned != plan.assigned || applied.clusters != plan.clusters {
                    return Err("The board changed during apply. Check its sections.".into());
                }
                Ok(applied.assigned)
            },
            move |s, tx, count, fresh| {
                if fresh {
                    s.sections_applied(&slug, count, tx);
                }
            },
        );
    }

    fn sections_applied(&mut self, slug: &str, count: usize, tx: &mut Tx) {
        self.go(0);
        self.select_board(self.boards.iter().position(|b| b.slug == slug));
        self.message = format!("Organized {count} {} into sections.", if count == 1 { "save" } else { "saves" });
        tx.scroll_to_instant("wall-scroll", 0., 0.);
        tx.focus("toggle-boards", false);
    }
}

pub fn controls(s: &Pour, c: &Studio, k: Theme) -> El {
    let Settings { mode, count, .. } = c.settings;
    let mut modes = row().gap(16.).key("cluster-modes").label("Cluster by");
    for (value, name) in [("color", "Color"), ("visual", "Visual")] {
        modes =
            modes.child(link(k, format!("cluster-mode-{value}"), name, mode == value, move |s, _| s.preview_clusters(value, count)).disabled(s.busy));
    }
    let mut groups = row().key("cluster-groups").label("Number of groups").center_y().child(label("Groups", "body", k.soft).mr(8.));
    for n in 3..=6 {
        let selected = n == count;
        let mut choice = action(format!("cluster-groups-{n}"), format!("{n} groups"), move |s, _| s.preview_clusters(mode, n))
            .size(36., 36.)
            .radius(6.)
            .a11y_selected(selected)
            .hover_fill(k.tint)
            .press_fill(k.pressed)
            .disabled(s.busy)
            .child(label(n.to_string(), "label", if selected { k.ink } else { k.soft }).a11y_hidden());
        if selected {
            choice = choice.fill(k.pressed);
        }
        groups = groups.child(choice);
    }
    row().gap(32.).center_y().child(modes).child(groups)
}

fn heading(s: &Pour, c: &Studio, board: &Board, k: Theme) -> El {
    let head = row().w_full().h(64.).center_y().gap(16.).child(label(&board.title, "heading", k.ink).min_w(0.).truncate()).child(el().grow(1.));
    if let Some(plan) = c.pending() {
        let count = plan.assigned;
        return head
            .child(label(format!("Organize {count} unsectioned {}?", if count == 1 { "save" } else { "saves" }), "body", k.ink).role("status"))
            .child(link(k, "cluster-cancel", "Cancel", false, |s, tx| {
                if let Some(Panel::Cluster(c)) = &mut s.studio {
                    c.cancel();
                }
                tx.focus("cluster-apply", true);
            }))
            .child(button(k, "cluster-confirm", "Confirm apply", true, Pour::apply_sections));
    }
    if c.report.as_ref().is_none_or(|r| r.clusters.is_empty()) {
        return head;
    }
    head.child(button(k, "cluster-apply", if s.busy { "Working…" } else { "Apply as sections" }, true, Pour::plan_sections).disabled(s.busy))
}

pub fn view(s: &Pour, c: &Studio, k: Theme, width: f32, height: f32) -> El {
    let mut page = col().size(width, height);
    let Some((b, board)) = s.boards.iter().enumerate().find(|(_, b)| b.slug == c.settings.slug && !b.smart()) else {
        return page.child(label("Choose an original board.", "body", k.soft));
    };
    page = page.child(heading(s, c, board, k));
    let Some(report) = &c.report else { return page.child(label("Grouping saves…", "body", k.soft)) };
    if report.clusters.is_empty() {
        return page.child(label("No saved pictures on this board.", "heading", k.soft));
    }
    let lookup: HashMap<_, _> = board.items.iter().enumerate().map(|(i, it)| (it.id.as_str(), i)).collect();
    let mut rows = col().key("cluster-list").w(width).h(height - 64.).pt(16.).pb(32.).gap(24.).scroll(ScrollSpec::default());
    let side = (width * 0.24).max(172.);
    let gap = if width > 900. { 48. } else { 24. };
    let h = ((height - 88.) / report.clusters.len() as f32 - 24.).floor().clamp(96., 176.);
    for (n, group) in report.clusters.iter().enumerate() {
        let count = group.items.len();
        let mood = title(&group.mood);
        let mut detail = format!("{count} {}", if count == 1 { "save" } else { "saves" });
        if !group.label.starts_with(mood) {
            detail = format!("{mood}  ·  {detail}");
        }
        let caption = col()
            .w(side)
            .child(el().size(side, 12.).fill(rgb(&group.hex)).border(1., k.edge).label(&group.hex))
            .child(label(&group.label, "heading", k.ink).mt(16.).max_w(side).truncate())
            .child(label(detail, "body", k.soft).mt(4.));
        let mut strip = row().key(format!("cluster-strip-{n}")).label(&group.label).w(width - side - gap).gap(12.).scroll_x().scroll_x_wheel(true);
        for id in &group.items {
            let Some(&i) = lookup.get(id.as_str()) else { continue };
            let item = &board.items[i];
            let w = (h / item.aspect()).clamp(h * 0.55, h * 1.8);
            let p = Pick { b, i, remote: false };
            strip = strip.child(
                action(format!("cluster-save-{}", s.key(p)), format!("Open {}", item.title), move |s, tx| s.inspect_reference(p, tx))
                    .size(w, h)
                    .disabled(s.busy)
                    .child(image(item, w, h, k).a11y_hidden()),
            );
        }
        rows = rows.child(row().w_full().center_y().gap(gap).child(caption).child(strip));
    }
    page.child(rows)
}
