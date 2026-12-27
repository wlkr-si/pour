use crate::{
    Pour,
    brand::*,
    library::{self, Board},
    view::{action, image, link},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Profile {
    handle: String,
    node_url: String,
}

pub struct Drawer {
    board: Option<usize>,
    profile: Profile,
    working: bool,
    error: Option<&'static str>,
}

fn cli(root: &Path, args: &[&str]) -> Option<serde_json::Value> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let path = [dir.join("../Helpers/pour"), dir.join("pour"), dir.join("../../../build/pour")]
        .into_iter()
        .find(|p| p.is_file() && p.canonicalize().ok().as_ref() != Some(&exe))?;
    let result = Command::new(path).args(args).arg("--json").env("POUR_HOME", root).output().ok()?;
    result.status.success().then(|| serde_json::from_slice(&result.stdout).ok()).flatten()
}

fn site(root: &Path, now: i64) -> Option<PathBuf> {
    let path = root.join("exports").join(format!("site-{now}"));
    let reply = cli(root, &["export", "--static", path.to_str()?])?;
    (reply["boards"].is_array() && path.join("index.html").is_file()).then_some(path)
}

fn sample_brief(board: &Board) -> String {
    let mut text = format!("---\nversion: alpha\nname: {}\ncolors:\n", serde_json::json!(board.title));
    for (i, swatch) in board.items.iter().flat_map(|item| &item.palette).take(5).enumerate() {
        text.push_str(&format!("  swatch-{}: \"{}\"\n", i + 1, swatch.hex.to_lowercase()));
    }
    text.push_str("---\n\n## References\n\n");
    for item in &board.items {
        text.push_str(&format!("- {}\n", item.title));
    }
    text
}

impl Pour {
    pub fn open_share(&mut self) {
        let board = self
            .selection
            .filter(|p| !p.remote)
            .map(|p| p.b)
            .or_else(|| {
                (self.page == 2)
                    .then(|| self.boards.iter().enumerate().flat_map(|(b, board)| board.flows.iter().map(move |_| b)).nth(self.flow))
                    .flatten()
            })
            .or(self.board)
            .or_else(|| self.boards.iter().position(|b| b.visibility == "public" && !b.items.is_empty()))
            .or_else(|| self.boards.iter().position(|b| !b.items.is_empty()))
            .or_else(|| self.destination());
        let profile = if let Some(p) = self.selection.filter(|p| p.remote) {
            let remote = self.group(p);
            Profile { handle: remote.owner.clone(), node_url: remote.node_url.clone() }
        } else if self.demo {
            Profile { handle: "ines".into(), node_url: String::new() }
        } else {
            std::fs::File::open(library::root(&self.socket).join("pour.json")).ok().and_then(|f| serde_json::from_reader(f).ok()).unwrap_or_default()
        };
        self.message.clear();
        self.share = Some(Drawer { board, profile, working: false, error: None });
    }

    fn copy_design(&mut self, tx: &mut Tx) {
        let Some(drawer) = &mut self.share else { return };
        let Some(index) = drawer.board else { return };
        let board = &self.boards[index];
        if self.demo {
            self.copy("btn-copy-design-brief", sample_brief(board), tx);
            return;
        }
        drawer.working = true;
        drawer.error = None;
        let (handle, root, slug) = (self.handle.clone(), library::root(&self.socket), board.slug.clone());
        std::thread::spawn(move || {
            let brief = cli(&root, &["pack", &slug, "--dry-run"]).and_then(|reply| reply["pack"]["design_md"].as_str().map(str::to_owned));
            handle.update(move |s, tx| {
                let Some(drawer) = &mut s.share else { return };
                if !drawer.working || drawer.board != Some(index) {
                    return;
                }
                drawer.working = false;
                tx.instant();
                if let Some(text) = brief {
                    s.copy("btn-copy-design-brief", text, tx);
                } else {
                    drawer.error = Some("Couldn’t compile this board");
                }
            });
        });
    }

    fn export_site(&mut self, tx: &mut Tx) {
        if self.demo || self.busy {
            return;
        }
        self.busy = true;
        self.export = None;
        self.message.clear();
        let (handle, root, now) = (self.handle.clone(), library::root(&self.socket), tx.unix_ms());
        std::thread::spawn(move || {
            let result = site(&root, now);
            handle.update(move |s, tx| {
                s.busy = false;
                s.message = if result.is_some() { "Static site exported" } else { "Couldn’t export the site" }.into();
                s.export = result;
                tx.instant();
            });
        });
    }

    pub fn refresh_discover(&mut self) {
        if self.busy {
            return;
        }
        self.following = false;
        self.feed_color = None;
        self.covers.take();
        self.discover.center();
        let already_open = self.page == 3;
        self.go(3);
        if already_open && !self.demo {
            self.change(vec![], |_| {});
        }
    }
}

fn copy_button(s: &Pour, k: Theme, now: i64, key: &'static str, title: &str, value: String, mono: bool) -> El {
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    let line = if let Some(handle) = value.strip_prefix("https://pour.sh/@").filter(|_| !mono) {
        row().grow(1.).min_w(0.).child(label("pour.sh/@", "label", k.soft)).child(label(handle, "label", k.ink).min_w(0.).truncate())
    } else {
        label(&value, if mono { "code" } else { "body" }, k.ink).wrap().min_w(0.).grow(1.)
    };
    let name = if key == "btn-copy-link" { format!("Copy {value}") } else { format!("Copy {title}") };
    action(key, name, move |s, tx| s.copy(key, value.clone(), tx))
        .w_full()
        .min_h(36.)
        .gap(12.)
        .justify_between()
        .hover_group()
        .child(line)
        .child(label(if copied { "Copied" } else { "Copy" }, "label", k.soft).group_color(k.ink))
}

fn address(profile: &Profile, board: Option<&Board>) -> (String, String, Option<String>) {
    let handle = profile.handle.trim_start_matches('@');
    let node = profile.node_url.trim_end_matches('/');
    let node = node
        .strip_prefix("https://")
        .or_else(|| node.strip_prefix("http://"))
        .filter(|host| !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b)))
        .map(|_| node);
    let user = (!handle.is_empty() && handle.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))).then(|| format!("@{handle}"));
    let follow = user.clone().or_else(|| node.map(str::to_owned)).unwrap_or_default();
    let board_url = board.and_then(|b| node.map(|url| format!("{url}/b/{}", b.slug)));
    let link =
        board_url.clone().or_else(|| user.as_ref().map(|u| format!("https://pour.sh/{u}"))).or_else(|| node.map(str::to_owned)).unwrap_or_default();
    let repour = board.and_then(|b| user.map(|u| format!("{u}/{}", b.slug)).or(board_url));
    (link, follow, repour)
}

pub fn view(s: &Pour, drawer: &Drawer, k: Theme, w: f32, h: f32, now: i64) -> El {
    let width = w.min(408.);
    let inside = width - 48.;
    let remote = s.selection.filter(|p| p.remote);
    let board = remote.map(|p| s.group(p)).or_else(|| drawer.board.and_then(|b| s.boards.get(b)));
    let public = board.filter(|b| s.demo || remote.is_some() || b.visibility == "public");
    let (url, follow, repour) = address(&drawer.profile, public);
    let head = row()
        .w_full()
        .h(48.)
        .center_y()
        .justify_between()
        .child(label("Share / Export", "heading", k.ink))
        .child(link(k, "btn-share-close", "Close", false, |s, _| s.share = None).autofocus());
    let mut panel = col()
        .absolute(w - width, shared("header", "height"))
        .size(width, h)
        .key("share-drawer")
        .label("Share and export")
        .role("dialog")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.share = None;
            tx.instant()
        })
        .focus_return("btn-share")
        .fill(k.raised)
        .border_sides([1., 0., 0., 1.], k.line)
        .px(24.)
        .pb(24.)
        .scroll(ScrollSpec::default())
        .gap(24.)
        .child(head);
    if let Some(board) = board {
        let mut summary = col().w(inside).gap(12.);
        let pictures = board.cover_indices().take(3).collect::<Vec<_>>();
        if !pictures.is_empty() {
            let mut cover = row().w(inside).gap(8.);
            let cell = (inside + 8.) / pictures.len() as f32 - 8.;
            let height = pictures.iter().map(|&i| board.items[i].aspect() * cell).fold(144., f32::min).max(88.);
            for i in pictures {
                cover = cover.child(image(&board.items[i], cell, height, k));
            }
            summary = summary.child(cover);
        }
        let visibility = if s.demo {
            "Sample"
        } else if public.is_some() {
            "Public"
        } else {
            "Local"
        };
        panel = panel.child(
            summary.child(
                row()
                    .w_full()
                    .gap(16.)
                    .justify_between()
                    .center_y()
                    .child(label(&board.title, "title", k.ink).min_w(0.).truncate())
                    .child(label(visibility, "caption", k.soft)),
            ),
        );
    }
    let mut links = col().w(inside).gap(8.);
    if follow.is_empty() {
        links = links.child(label("No public address", "body", k.soft));
    } else {
        links = links.child(copy_button(s, k, now, "btn-copy-link", "link", url, false)).child(copy_button(
            s,
            k,
            now,
            "btn-copy-follow",
            "follow command",
            format!("pour follow {follow}"),
            true,
        ));
        if let Some(reference) = repour {
            links = links.child(copy_button(s, k, now, "btn-copy-repour", "repour command", format!("pour repour {reference} --into inbox"), true));
        }
    }
    panel = panel.child(links);
    let mut tools = col().w(inside).gap(4.);
    if remote.is_none() && board.is_some_and(|b| !b.items.is_empty()) {
        let copied = s.copied.as_ref().is_some_and(|(id, until)| id == "btn-copy-design-brief" && *until > now);
        let name = if drawer.working {
            "Compiling…"
        } else if copied {
            "Copied DESIGN.md"
        } else {
            "Copy DESIGN.md brief"
        };
        tools = tools.child(link(k, "btn-copy-design-brief", name, true, Pour::copy_design).justify_start().disabled(drawer.working));
    }
    if !s.demo && s.boards.iter().any(|b| b.visibility == "public") {
        tools = tools.child(
            link(k, "btn-export-static", "Export all public boards as a static site", true, Pour::export_site).justify_start().disabled(s.busy),
        );
        if let Some(path) = &s.export {
            tools = tools.child(copy_button(s, k, now, "btn-copy-export-path", "export path", path.display().to_string(), true));
        }
    }
    tools = tools.child(link(k, "btn-refresh-discover", "Refresh Discover", false, |s, _| s.refresh_discover()).justify_start().disabled(s.busy));
    if let Some(error) = drawer.error {
        tools = tools.child(label(error, "body", k.danger).role("alert"));
    } else if s.busy || !s.message.is_empty() {
        tools = tools.child(label(if s.busy { "Working…" } else { &s.message }, "body", k.soft).role("status"));
    }
    panel.child(el().w(inside).h(1.).fill(k.line)).child(tools)
}
