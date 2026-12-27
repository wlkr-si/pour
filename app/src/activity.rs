use crate::{
    Pour,
    brand::*,
    library::{self, Board},
    snapshots,
    studio::Studio,
    view::{action, link},
};
use rune::{El, ScrollSpec, col, row};
use serde::Deserialize;

#[derive(Deserialize)]
struct Event {
    ts: u64,
    action: String,
    board: String,
    target: String,
    detail: String,
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Filter {
    #[default]
    All,
    Saves,
    Curation,
    Sync,
}

#[derive(Default)]
pub struct Timeline {
    events: Vec<Event>,
    filter: Filter,
}

impl Event {
    fn category(&self) -> Filter {
        match self.action.as_str() {
            "save" | "note" | "styleguide" | "import" => Filter::Saves,
            "follow" | "sync" | "repour" => Filter::Sync,
            _ => Filter::Curation,
        }
    }

    fn description(&self, board: Option<&Board>) -> (&str, String) {
        let target = board
            .and_then(|b| b.items.iter().find(|it| it.id == self.target))
            .map(|it| it.title.as_str())
            .filter(|title| !title.is_empty())
            .unwrap_or(&self.target);
        let (label, detail) = match (self.action.as_str(), self.detail.as_str()) {
            ("save", source) => ("Saved", source),
            ("note", source) => ("Added note", source),
            ("styleguide", source) => ("Saved style guide", source),
            ("board", "create") => return ("Created board", String::new()),
            ("board", "smart") => return ("Created smart board", String::new()),
            ("board", "publish") => ("Changed visibility", ""),
            ("board", "cover") => ("Set cover", ""),
            ("board", "pin") => ("Pinned", ""),
            ("snapshot", "restore") => ("Restored snapshot", ""),
            ("snapshot", _) => ("Saved snapshot", ""),
            ("tag", "add") => ("Added tags", ""),
            ("tag", "remove") => ("Removed tags", ""),
            ("tag", "rename") => ("Renamed tag", ""),
            ("section", "rename") => ("Renamed section", ""),
            ("profile", _) => ("Updated profile", ""),
            ("flow", "create") => ("Created flow", ""),
            ("flow", op) => ("Updated flow", op),
            ("delete", _) => ("Moved to trash", ""),
            ("restore", _) => ("Restored", ""),
            ("purge", _) => ("Deleted permanently", ""),
            ("import", source) => ("Imported", source),
            ("merge", count) => ("Merged", count),
            ("move", to) => return ("Moved", format!("{target} → {to}")),
            ("repour", source) => ("Repoured", source),
            ("follow", "sync") | ("sync", _) => return ("Synced", format!("@{}", target.trim_start_matches('@'))),
            ("follow", _) => return ("Followed", format!("@{}", target.trim_start_matches('@'))),
            other => other,
        };
        let text = [target, detail].into_iter().filter(|v| !v.is_empty() && *v != self.board).collect::<Vec<_>>().join("  ·  ");
        (label, text)
    }
}

fn sample() -> Vec<Event> {
    [
        (0, "save", "nature", "last-light-seto", ""),
        (18, "board", "architecture", "atrium", "cover"),
        (49, "tag", "graphic-design", "3 items", "add"),
        (104, "follow", "", "mira", "sync"),
        (186, "snapshot", "objects", "Soft forms", "create"),
        (1330, "note", "nature", "possibility", ""),
        (1465, "save", "graphic-design", "forma-08", ""),
        (1640, "follow", "", "jun", "follow"),
        (2900, "board", "warm-studies", "warm-studies", "smart"),
    ]
    .into_iter()
    .map(|(minutes, action, board, target, detail)| Event {
        ts: 1_798_303_320_000 - minutes * 60_000,
        action: action.into(),
        board: board.into(),
        target: target.into(),
        detail: detail.into(),
    })
    .collect()
}

impl Pour {
    pub fn open_activity(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let events = if self.scene { sample() } else { Vec::new() };
        self.start_studio(trigger, Studio::Activity(Timeline { events, ..Default::default() }));
        if self.scene {
            return;
        }
        self.studio_request(
            |socket| {
                let mut reply = library::call(socket, &["history", "--limit", "60"]).map_err(|message| {
                    if message == "Unsupported socket command" || message.starts_with("Unknown option") {
                        "Update Pour and restart the daemon to view activity.".into()
                    } else {
                        message
                    }
                })?;
                serde_json::from_value(reply["events"].take()).map_err(|_| "Couldn’t read activity history.".into())
            },
            |s, events| {
                if let Some(Studio::Activity(t)) = &mut s.studio {
                    t.events = events;
                }
            },
        );
    }
}

fn entry(s: &Pour, event: &Event, index: usize, time: String, k: Theme, width: f32) -> El {
    let board = s.boards.iter().position(|b| b.slug == event.board);
    let (title, detail) = event.description(board.map(|i| &s.boards[i]));
    let mut head = row().w_full().center_y().gap(8.).child(label(title, "label", k.ink));
    if let Some(i) = board {
        let name = &s.boards[i].title;
        let jump = action(format!("activity-board-{}-{index}", event.board), format!("Open {name}"), move |s, tx| {
            s.go(0);
            s.select_board(Some(i));
            tx.scroll_to_instant("wall-scroll", 0., 0.);
        })
        .min_w(0.)
        .shrink()
        .h(28.)
        .hover_group()
        .child(label(name, "body", k.soft).min_w(0.).truncate().group_color(k.ink).a11y_hidden());
        head = head.child(label("·", "body", k.soft).a11y_hidden()).child(jump);
    } else if !event.board.is_empty() {
        head = head.child(label(&event.board, "body", k.soft).min_w(0.).truncate());
    }
    let mut content = col().w(width - 56.).gap(2.).child(head.min_h(28.));
    if !detail.is_empty() {
        content = content.child(label(detail, "body", k.soft).max_w(width - 56.).truncate());
    }
    row().w_full().gap(16.).child(label(time, "caption", k.soft).w(40.).mt(6.)).child(content)
}

pub fn view(s: &Pour, timeline: &Timeline, k: Theme, width: f32, height: f32) -> El {
    let mut body = col().w(width).h(height).gap(16.);
    if s.busy {
        return body.child(label("Loading activity…", "body", k.soft).role("status"));
    }
    if !s.message.is_empty() {
        return body.child(label(&s.message, "body", k.soft).max_w(width).wrap().role("alert")).child(link(
            k,
            "activity-retry",
            "Try again",
            true,
            |s, _| s.open_activity(&s.layer_trigger.clone()),
        ));
    }
    let mut filters = row().w_full().center_y().gap(12.);
    for (name, filter) in [("All", Filter::All), ("Saves", Filter::Saves), ("Curation", Filter::Curation), ("Sync", Filter::Sync)] {
        if filter != Filter::All {
            filters = filters.child(label("·", "body", k.soft).a11y_hidden());
        }
        filters = filters.child(link(k, format!("activity-filter-{}", name.to_ascii_lowercase()), name, timeline.filter == filter, move |s, tx| {
            if let Some(Studio::Activity(t)) = &mut s.studio {
                t.filter = filter;
                tx.scroll_to_instant("activity-list", 0., 0.);
            }
        }));
    }
    body = body.child(filters);
    let mut list = col().key("activity-list").label("Library events").w(width).h(height - 52.).scroll(ScrollSpec::default()).gap(16.).pb(16.);
    let mut last_day = String::new();
    for (index, event) in timeline.events.iter().enumerate() {
        if timeline.filter != Filter::All && timeline.filter != event.category() {
            continue;
        }
        let (day, time) = snapshots::date_time(event.ts);
        if last_day != day {
            list = list.child(label(format!("{day}  ·  UTC"), "caption", k.soft).mt(if last_day.is_empty() { 4. } else { 16. }));
            last_day = day;
        }
        list = list.child(entry(s, event, index, time, k, width));
    }
    if last_day.is_empty() {
        list = list.child(label(if timeline.events.is_empty() { "No activity yet." } else { "No recent activity in this group." }, "body", k.soft));
    }
    body.child(list)
}
