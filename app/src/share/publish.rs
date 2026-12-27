use super::{Drawer, cli_result, copy_button, destination, export_path};
use crate::{
    Pour,
    brand::*,
    library::{self, Board},
    view::{button, image, link},
};
use rune::{El, Pixels, ScrollSpec, Tx, col, el, row};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub(super) struct State {
    review: Option<Box<Review>>,
    site: Option<PathBuf>,
    notice: Option<String>,
    error: Option<String>,
    retry: Option<&'static str>,
}

struct Review {
    board: Board,
    current: String,
    target: &'static str,
    revision: String,
    design: Option<String>,
}

enum Request {
    Preview(&'static str),
    Confirm(Box<Review>),
    Site,
}

fn preview(socket: &Path, slug: &str, target: &'static str, pictures: HashMap<String, Pixels>) -> Result<State, String> {
    let mut r = library::remote_command(socket, &["board", "publish", slug, "--visibility", target, "--dry-run"])?;
    let invalid = "Pour couldn’t verify the preview. Update Pour to review this board.";
    let current = r["current_visibility"].as_str().ok_or(invalid)?.to_owned();
    let revision = r["revision"].as_str().filter(|v| !v.trim().is_empty() && !v.starts_with('-') && !v.contains('\0')).ok_or(invalid)?.to_owned();
    let design = match r.get("design_md") {
        Some(Value::String(text)) => Some(text.clone()),
        Some(Value::Null) => None,
        _ => return Err(invalid.into()),
    };
    let b = &r["board"];
    if r["dry_run"] != true
        || r["changed"] != (current != target)
        || !matches!(current.as_str(), "local" | "private" | "unlisted" | "public")
        || b["slug"] != slug
        || b["visibility"] != target
        || !b["title"].is_string()
        || !b["items"].is_array()
        || !b["flows"].is_array()
    {
        return Err(invalid.into());
    }
    let mut board: Board = serde_json::from_value(r["board"].take()).map_err(|_| invalid)?;
    if board.smart() {
        return Err(invalid.into());
    }
    if target == "public" {
        let root = library::root(socket);
        for item in &mut board.items {
            if item.kind == "save" {
                item.pixels = pictures.get(&item.hash).cloned().or_else(|| library::thumbnail(&root, "", &item.hash));
            }
        }
    }
    Ok(State { review: Some(Box::new(Review { board, current, target, revision, design })), ..Default::default() })
}

fn confirm(socket: &Path, slug: &str, review: Review) -> Result<State, String> {
    let target = review.target;
    let r = library::remote_command(socket, &["board", "publish", slug, "--visibility", target, "--if-revision", &review.revision])?;
    if r["dry_run"] != false || r["changed"] != true || r["board"]["slug"] != slug || r["board"]["visibility"] != target {
        return Err("Couldn’t verify visibility. Review the board again to check its current state.".into());
    }
    let notice = if target == "public" {
        "Public in this library. A running Pour server can share this board."
    } else {
        "Private in this library. Existing exports and downloaded copies remain."
    };
    Ok(State { notice: Some(r["warning"].as_str().unwrap_or(notice).into()), ..Default::default() })
}

fn site(socket: &Path, slug: &str, now: i64) -> Result<State, String> {
    let root = library::checked_root(socket).ok_or("Couldn’t identify the library for this site.")?;
    let path = export_path(&root.join("run/pour.sock"), &format!("site-{slug}-{now}"))?;
    let name = path.to_str().ok_or("Couldn’t read the export path.")?;
    let mut args = vec!["export", "--static", name, "--board", slug, "--dry-run"];
    let selected = json!([slug]);
    let verified = |r: &Value, dry: bool| r["changed"] == true && r["dry_run"] == dry && r["board"] == slug && r["boards"] == selected;
    if !verified(&cli_result(&root, &args)?, true) {
        return Err("Update Pour to export just this board.".into());
    }
    args.pop();
    let r = cli_result(&root, &args)?;
    let invalid = "Couldn’t verify the exported site for this board.";
    let read = |file| -> Result<Value, String> { serde_json::from_slice(&fs::read(file).map_err(|_| invalid)?).map_err(|_| invalid.into()) };
    let manifest = read(path.join(".well-known/pour.json"))?;
    let board = read(path.join("boards").join(slug).join("board.json"))?;
    if !verified(&r, false)
        || manifest["boards"] != selected
        || board["slug"] != slug
        || board["visibility"] != "public"
        || !path.join("index.html").is_file()
        || !path.join("b").join(slug).join("index.html").is_file()
        || !["boards", "b"].iter().all(|dir| fs::read_dir(path.join(dir)).is_ok_and(|entries| entries.count() == 1))
    {
        return Err(invalid.into());
    }
    Ok(State { site: Some(path), ..Default::default() })
}

fn start(s: &mut Pour, tx: &mut Tx, request: Request) {
    if s.demo || s.busy || s.portfolio.working || s.selection.is_some_and(|p| p.remote) {
        return;
    }
    let Some(drawer) = s.share.as_mut().filter(|d| d.working.is_none()) else { return };
    let Some(board) = drawer.board.and_then(|i| s.boards.get(i)).filter(|b| !b.smart()) else { return };
    let slug = board.slug.clone();
    let (key, target) = match &request {
        Request::Preview(target) => ("publish-preview", Some(*target)),
        Request::Confirm(review) if review.board.slug == slug && review.current != review.target => ("publish-write", Some(review.target)),
        Request::Site if board.visibility == "public" => ("board-site", None),
        _ => return,
    };
    let pictures = if matches!(request, Request::Preview("public")) {
        board.items.iter().filter_map(|i| i.pixels.as_ref().map(|p| (i.hash.clone(), p.clone()))).collect()
    } else {
        HashMap::new()
    };
    let (handle, socket, start) = (s.handle.clone(), s.socket.clone(), tx.unix_ms());
    drawer.publish = State::default();
    drawer.working = Some(key);
    drawer.started = start;
    drawer.error = None;
    s.message.clear();
    tx.scroll_to_instant("share-drawer", 0., 0.);
    std::thread::spawn(move || {
        let result = match request {
            Request::Preview(target) => preview(&socket, &slug, target, pictures),
            Request::Confirm(review) => confirm(&socket, &slug, *review),
            Request::Site => site(&socket, &slug, start),
        };
        handle.update(move |s, tx| {
            let Some(index) = s.boards.iter().position(|b| b.slug == slug) else { return };
            let mut next = match result {
                Ok(state) => state,
                Err(error) => {
                    let message = if error.contains("Review it again with --dry-run") {
                        "This board changed. Review the latest version before continuing.".into()
                    } else {
                        error
                    };
                    State { error: Some(message), retry: target, ..Default::default() }
                }
            };
            if next.error.is_none()
                && let Some(target) = target
            {
                let actual = next.review.as_ref().map_or(target, |r| &r.current);
                if s.boards[index].visibility != actual {
                    s.export = None;
                    actual.clone_into(&mut s.boards[index].visibility);
                }
                if next.review.is_some() && actual == target {
                    next.review = None;
                    next.notice = Some(format!("This board is already {target}."));
                }
            }
            let Some(drawer) = s.share.as_mut().filter(|d| d.board == Some(index) && d.working == Some(key) && d.started == start) else { return };
            drawer.working = None;
            drawer.publish = next;
            if drawer.publish.review.is_some() {
                tx.focus("publish-cancel", false);
                tx.scroll_to_instant("publish-contents", 0., 0.);
            } else if drawer.publish.site.is_some() {
                tx.scroll_into_view("board-site-result");
            } else if drawer.publish.retry.is_some() {
                tx.focus("publish-retry", false);
            }
            tx.instant();
        });
    });
}

pub(super) fn controls(s: &Pour, drawer: &Drawer, board: &Board, k: Theme, width: f32, now: i64) -> El {
    let busy = drawer.working.is_some() || s.busy || s.portfolio.working;
    let state = &drawer.publish;
    let mut panel = col().w(width).gap(8.);
    let mut actions = row().w_full().gap(20.).center_y();
    if let Some(error) = &state.error {
        panel = panel.child(label(error, "body", k.danger).key("publish-error").role("alert").w(width).wrap());
    } else if let Some(notice) = &state.notice {
        panel = panel.child(label(notice, "body", k.soft).key("publish-status").role("status").w(width).wrap());
    }
    let add = |key, title, target| link(k, key, title, true, move |s, tx| start(s, tx, Request::Preview(target))).disabled(busy);
    if let Some(target) = state.retry {
        actions = actions.child(add("publish-retry", "Review again", target));
    } else {
        if board.visibility != "public" {
            actions = actions.child(add("publish-review", "Review for publishing", "public"));
        }
        if matches!(board.visibility.as_str(), "public" | "unlisted") {
            actions = actions.child(add("withdraw-review", "Make private…", "private"));
        }
    }
    panel = panel.child(actions);
    if board.visibility == "public" {
        panel = panel.child(
            link(k, "export-board-site", "Export this board as a static site", true, |s, tx| start(s, tx, Request::Site))
                .justify_start()
                .disabled(busy),
        );
        if let Some(path) = &state.site {
            let shown = destination::shown(s, path);
            panel = panel.child(
                col()
                    .w(width)
                    .key("board-site-result")
                    .gap(4.)
                    .child(label("Site folder ready · This board only", "label", k.ink).role("status"))
                    .child(copy_button(s, k, now, "copy-board-site", "site path", shown.display().to_string(), true))
                    .child(destination::actions(s, k, "board-site", path, busy)),
            );
        }
    }
    panel
}

fn contents(review: &Review, k: Theme, width: f32, height: f32) -> El {
    let board = &review.board;
    let mut list =
        col().key("publish-contents").label("Board contents").w(width).max_h((height - 422.).clamp(96., 372.)).scroll(ScrollSpec::default()).gap(12.);
    let detail = |text: &str| label(text, "body", k.soft).w(width).wrap();
    let heading = |text: &str| label(text, "label", k.ink).w(width).wrap();
    if !board.description.is_empty() {
        list = list.child(detail(&board.description));
    }
    if !board.tags.is_empty() {
        list = list.child(detail(&board.tags.join(" · ")));
    }
    for item in &board.items {
        let mut entry = col().w(width).gap(4.);
        let mut title = row().w(width).center_y().gap(12.);
        let mut text_width = width;
        if item.pixels.is_some() {
            title = title.child(image(item, 48., 48., k).key(format!("publish-image-{}", item.id)).label(&item.title));
            text_width -= 60.;
        }
        let name = if item.title.is_empty() { &item.id } else { &item.title };
        title = title.child(label(name, "label", k.ink).w(text_width).wrap());
        entry = entry.child(title);
        if item.kind == "save" && item.pixels.is_none() {
            entry = entry.child(label("Preview unavailable · Original file included", "body", k.danger).w(width).wrap());
        }
        if !item.note.is_empty() && item.note != item.title {
            entry = entry.child(detail(&item.note));
        }
        let tags = item.tags.join(" · ");
        for text in [&item.caption, &item.author, &item.section, &tags, &item.source_url] {
            if !text.is_empty() {
                entry = entry.child(detail(text));
            }
        }
        for source in [&item.source, &item.original_source].into_iter().flatten() {
            entry = entry.child(detail(&format!("{}  {}", source.handle, source.url())));
        }
        if let Some(exif) = &item.exif {
            entry = entry.child(detail(&exif.caption()));
        }
        if !item.styleguide.is_null() {
            entry = entry.child(detail(&item.styleguide.to_string()));
        }
        list = list.child(entry);
    }
    for flow in &board.flows {
        let mut entry = col().key(format!("publish-flow-{}", flow.slug)).w(width).gap(4.).child(heading(&format!("Flow · {}", flow.title)));
        for text in [&flow.app_name, &flow.tags.join(" · ")] {
            if !text.is_empty() {
                entry = entry.child(detail(text));
            }
        }
        for (i, step) in flow.steps.iter().enumerate() {
            let name = if step.screen_name.is_empty() { &step.item_id } else { &step.screen_name };
            let line =
                [name, &step.interaction, &step.caption].into_iter().filter(|s| !s.is_empty()).map(String::as_str).collect::<Vec<_>>().join(" · ");
            entry = entry.child(detail(&format!("{}. {line}", i + 1)));
        }
        list = list.child(entry);
    }
    if let Some(design) = &review.design {
        list = list.child(col().key("publish-brief").w(width).gap(4.).child(heading("DESIGN.md")).child(detail(design)));
    }
    list
}

pub(super) fn review(s: &Pour, drawer: &Drawer, k: Theme, width: f32, height: f32) -> Option<El> {
    let working = match drawer.working {
        Some("publish-preview") => Some("Reading the board…"),
        Some("publish-write") => Some("Changing visibility…"),
        Some("board-site") => Some("Exporting this board…"),
        _ => None,
    };
    if let Some(message) = working {
        return Some(label(message, "body", k.soft).key("publish-progress").role("status"));
    }
    let review = drawer.publish.review.as_ref()?;
    let board = &review.board;
    let publishing = review.target == "public";
    let mut panel = col()
        .w(width)
        .gap(12.)
        .child(label(&board.title, "title", k.ink).w(width).wrap())
        .child(label(format!("/b/{}   ·   {} → {}", board.slug, review.current, review.target), "body", k.soft).w(width).wrap());
    let (key, name) = if publishing {
        let n = board.items.len();
        let f = board.flows.len();
        let saves = format!("{n} {}", if n == 1 { "save" } else { "saves" });
        let mut summary = row().w(width).center_y().gap(20.).child(link(k, "publish-saves", &saves, true, |_, tx| {
            tx.scroll_to_instant("publish-contents", 0., 0.);
        }));
        if let Some(first) = board.flows.first() {
            let flows = format!("{f} {}", if f == 1 { "flow" } else { "flows" });
            let key = format!("publish-flow-{}", first.slug);
            summary = summary.child(link(k, "publish-flows", &flows, true, move |_, tx| tx.scroll_into_view(&key)));
        }
        if review.design.is_some() {
            summary = summary.child(link(k, "publish-design", "DESIGN.md", true, |_, tx| tx.scroll_into_view("publish-brief")));
        }
        panel = panel
            .child(label("A running Pour server can show this board and future edits immediately. Public site exports can include it. Pour won’t upload a site.", "body", k.ink).w(width).wrap())
            .child(label("This includes captions, notes, sources, flows and original files. Files may contain location and camera metadata.", "body", k.soft).w(width).wrap())
            .child(el().w(width).h(1.).fill(k.line))
            .child(summary)
            .child(contents(review, k, width, height));
        ("publish-confirm", "Publish this board")
    } else {
        panel = panel.child(label("Pour will stop serving this board and leave it out of future public site exports. Earlier exports and other people’s copies will remain.", "body", k.ink).w(width).wrap());
        ("withdraw-confirm", "Make private")
    };
    let revision = review.revision.clone();
    let confirm = button(k, key, name, true, move |s, tx| {
        if let Some(review) = s.share.as_mut().and_then(|d| d.publish.review.take_if(|r| r.revision == revision)) {
            start(s, tx, Request::Confirm(review));
        }
    })
    .disabled(drawer.working.is_some() || s.busy || s.portfolio.working);
    let cancel = link(k, "publish-cancel", "Cancel", false, |s, tx| {
        if let Some(drawer) = &mut s.share {
            drawer.publish = State::default();
            tx.scroll_to_instant("share-drawer", 0., 0.);
        }
    });
    Some(panel.child(el().w(width).h(1.).fill(k.line)).child(row().w(width).center_y().justify_between().child(cancel).child(confirm)))
}
