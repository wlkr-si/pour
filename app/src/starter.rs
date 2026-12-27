use crate::{
    Pour,
    brand::*,
    library,
    studio::Studio as Layer,
    view::{action, button, field_rule, link},
};
use rune::{El, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Node {
    handle: String,
    node_url: String,
}

#[derive(Deserialize)]
struct Pack {
    format: String,
    version: u64,
    title: String,
    description: String,
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Failure {
    handle: String,
    message: String,
}

#[derive(Default, Deserialize)]
struct Report {
    dry_run: bool,
    changed: bool,
    followed: usize,
    already_following: usize,
    failed: usize,
    errors: Vec<Failure>,
}

impl Report {
    fn failure(&self, node: &Node) -> Option<&str> {
        self.errors.iter().find(|e| e.handle == node.handle).map(|e| e.message.as_str())
    }

    fn summary(&self) -> String {
        format!("Followed {} · Already followed {} · Failed {}", self.followed, self.already_following, self.failed)
    }
}

struct Preview {
    pack: Pack,
    prior: HashSet<String>,
    report: Report,
    file: Option<Snapshot>,
}

struct Snapshot {
    original: PathBuf,
    bytes: Vec<u8>,
}

struct Staged(PathBuf);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn read_pack(path: &Path) -> Result<Vec<u8>, String> {
    let error = "Choose a local JSON file of up to 1 MB.";
    if !fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() <= 1_000_000) {
        return Err(error.into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path).map_err(|_| error)?.take(1_000_001).read_to_end(&mut bytes).map_err(|_| error)?;
    if bytes.len() > 1_000_000 {
        return Err(error.into());
    }
    Ok(bytes)
}

fn peers(socket: &Path) -> Result<Vec<Node>, String> {
    let mut reply = library::call(socket, &["following", "--status"]).map_err(|e| library::feature_error(e, "list followed peers"))?;
    serde_json::from_value(reply["peers"].take()).map_err(|_| "Couldn’t read followed peers.".into())
}

fn send(socket: &Path, args: &[&str]) -> Result<serde_json::Value, String> {
    library::call(socket, args).map_err(|e| library::feature_error(e, "use starter packs"))
}

impl Staged {
    fn reserve(socket: &Path, now: i64) -> Result<(Self, fs::File), String> {
        let path = library::root(socket).join("run").join(format!("pack-{}-{now}.json", std::process::id()));
        let path = std::path::absolute(path).map_err(|_| "Invalid library path.")?;
        let file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).map_err(|_| "Couldn’t prepare the confirmed pack.")?;
        Ok((Self(path), file))
    }
}

impl Pack {
    fn follow(&self, socket: &Path, path: &Path, dry: bool) -> Result<Report, String> {
        let mut args = vec!["starter-pack", "follow", path.to_str().ok_or("Invalid file path.")?];
        if dry {
            args.push("--dry-run");
        }
        let error = "Couldn’t verify the peer counts. Check Following before retrying.";
        let result: Report = serde_json::from_value(send(socket, &args)?).map_err(|_| error)?;
        let n = self.nodes.len();
        if result.dry_run != dry
            || result.followed > n
            || result.already_following > n
            || result.failed > n
            || result.followed + result.already_following + result.failed != n
            || result.failed != result.errors.len()
            || self.nodes.iter().filter(|node| result.failure(node).is_some()).count() != result.failed
            || (result.followed > 0 && !result.changed)
        {
            return Err(error.into());
        }
        Ok(result)
    }
}

impl Preview {
    fn load(socket: &Path, original: PathBuf) -> Result<Self, String> {
        let original = std::path::absolute(original).map_err(|_| "Invalid file path.")?;
        let bytes = read_pack(&original)?;
        let pack: Pack = serde_json::from_slice(&bytes).map_err(|_| "Choose a valid Pour starter pack.")?;
        let report = pack.follow(socket, &original, true)?;
        if read_pack(&original)? != bytes {
            return Err("The file changed. Preview the pack again.".into());
        }
        let prior: HashSet<_> = peers(socket)?.into_iter().map(|node| node.handle).collect();
        if pack.nodes.iter().filter(|node| prior.contains(&node.handle) && report.failure(node).is_none()).count() != report.already_following {
            return Err("Following changed. Preview the pack again.".into());
        }
        Ok(Self { pack, prior, report, file: Some(Snapshot { original, bytes }) })
    }

    fn confirm(mut self, socket: &Path, path: &Path, mut writer: fs::File) -> Result<(Self, Result<Vec<Node>, String>), String> {
        let file = self.file.take().ok_or("Preview the pack first.")?;
        let current: HashSet<_> = peers(socket)?.into_iter().map(|node| node.handle).collect();
        if self.pack.nodes.iter().any(|node| current.contains(&node.handle) != self.prior.contains(&node.handle)) {
            return Err("Following changed. Preview the pack again.".into());
        }
        if read_pack(&file.original)? != file.bytes {
            return Err("The file changed. Preview the pack again.".into());
        }
        writer.write_all(&file.bytes).map_err(|_| "Couldn’t prepare the confirmed pack.")?;
        drop(writer);
        self.report = self.pack.follow(socket, path, false)?;
        Ok((self, peers(socket)))
    }

    fn sample(following: &[Node]) -> Self {
        let nodes = Vec::from(["mira", "sol", "ellis"].map(sample_peer));
        let prior: HashSet<_> = following.iter().map(|node| node.handle.clone()).collect();
        let already_following = nodes.iter().filter(|node| prior.contains(&node.handle)).count();
        let report = Report { dry_run: true, followed: nodes.len() - already_following, already_following, ..Default::default() };
        let pack = Pack {
            format: "pour-starter-pack".into(),
            version: 1,
            title: "Light and form".into(),
            description: "Three perspectives on colour, shape and the everyday.".into(),
            nodes,
        };
        Self { pack, prior, report, file: None }
    }
}

fn sample_peer(handle: &str) -> Node {
    Node { handle: handle.into(), node_url: format!("https://{handle}.example") }
}

fn export(socket: &Path, title: &str, description: &str, handles: &[String], now: i64) -> Result<String, String> {
    let path = library::root(socket).join("exports").join(format!("starter-pack-{now}.json"));
    let path = std::path::absolute(path).map_err(|_| "Invalid library path.")?;
    let out = path.to_str().ok_or("Invalid library path.")?;
    let names = handles.join(",");
    let mut args = vec!["starter-pack", "create", "--title", title, "--out", out, "--handles", &names];
    if !description.is_empty() {
        args.extend(["--description", description]);
    }
    let reply = send(socket, &args)?;
    let error = "Couldn’t confirm the exported starter pack.";
    let bytes = read_pack(&path).map_err(|_| error)?;
    let pack: Pack = serde_json::from_slice(&bytes).map_err(|_| error)?;
    if reply["changed"] != true
        || reply["dry_run"] != false
        || reply["file"] != out
        || reply["nodes"] != handles.len()
        || reply["bytes"] != bytes.len()
        || pack.format != "pour-starter-pack"
        || pack.version != 1
        || pack.title != title
        || pack.description != description
        || !pack.nodes.iter().map(|node| &node.handle).eq(handles)
    {
        return Err(error.into());
    }
    Ok(out.into())
}

#[derive(Default)]
pub struct Studio {
    trigger: String,
    importing: bool,
    title: TextEdit,
    description: TextEdit,
    path: TextEdit,
    following: Vec<Node>,
    selected: HashSet<String>,
    exported: Option<String>,
    preview: Option<Preview>,
    staged: Option<Staged>,
}

impl Studio {
    fn populate(&mut self, nodes: Vec<Node>) {
        self.selected = nodes.iter().map(|node| node.handle.clone()).collect();
        self.following = nodes;
    }

    fn error(&self) -> Option<&'static str> {
        if self.importing {
            let path = self.path.text.trim();
            if path.starts_with("--") {
                return Some("A path can’t start with a command flag.");
            }
            if !path.is_empty() && !path.to_lowercase().ends_with(".json") {
                return Some("Choose a .json starter pack.");
            }
        } else {
            if self.title.text.trim().starts_with("--") || self.description.text.trim().starts_with("--") {
                return Some("Text can’t start with a command flag.");
            }
            if self.selected.len() > 50 {
                return Some("Choose up to 50 peers.");
            }
        }
        None
    }
}

impl Pour {
    fn starter(&mut self) -> &mut Studio {
        let Some(Layer::Starter(state)) = &mut self.studio else { unreachable!() };
        state
    }

    pub fn open_starter(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        self.field_focus = None;
        let mut state = Studio { trigger: trigger.into(), ..Default::default() };
        if self.demo {
            let mut seen = HashSet::new();
            state.populate(self.network.iter().filter(|b| b.following && seen.insert(&b.owner)).map(|b| sample_peer(&b.owner)).collect());
            state.path = TextEdit::new("light-and-form.json");
        }
        self.start_studio(Layer::Starter(Box::new(state)));
        if !self.demo {
            self.studio_request_tx(peers, |s, tx, nodes| {
                s.starter().populate(nodes);
                tx.focus(if s.starter().following.is_empty() { "starter-follow-tab" } else { "starter-title" }, false);
            });
        }
    }

    fn export_pack(&mut self, tx: &mut Tx) {
        let Some(Layer::Starter(state)) = &mut self.studio else { return };
        if self.busy || state.importing || state.error().is_some() || state.title.text.trim().is_empty() || state.selected.is_empty() {
            return;
        }
        if self.demo {
            self.message = "Connect to your library to export a starter pack.".into();
            return;
        }
        let title = state.title.text.trim().to_owned();
        let description = state.description.text.trim().to_owned();
        let handles = state.following.iter().filter(|node| state.selected.contains(&node.handle)).map(|node| node.handle.clone()).collect::<Vec<_>>();
        let now = tx.unix_ms();
        state.exported = None;
        self.studio_request_tx(
            move |socket| export(socket, &title, &description, &handles, now),
            |s, tx, file| {
                s.starter().exported = Some(file);
                tx.scroll_into_view("starter-copy-path");
                tx.focus("starter-copy-path", true);
            },
        );
    }

    fn preview_pack(&mut self, _: &mut Tx) {
        let Some(Layer::Starter(state)) = &mut self.studio else { return };
        if self.busy || !state.importing || state.error().is_some() || state.path.text.trim().is_empty() {
            return;
        }
        state.preview = None;
        self.message.clear();
        if self.demo {
            state.preview = Some(Preview::sample(&state.following));
            return;
        }
        let raw = state.path.text.trim();
        let path = if let Some(tail) = raw.strip_prefix("~/") {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(tail)
        } else {
            PathBuf::from(raw)
        };
        self.studio_request_tx(
            move |socket| Preview::load(socket, path),
            |s, tx, preview| {
                s.starter().preview = Some(preview);
                tx.focus("starter-preview", true);
            },
        );
    }

    fn follow_pack(&mut self, tx: &mut Tx) {
        let Some(Layer::Starter(state)) = &mut self.studio else { return };
        if self.demo || self.busy || !state.importing || !state.preview.as_ref().is_some_and(|p| p.report.dry_run && p.report.followed > 0) {
            return;
        }
        let Some(preview) = state.preview.take() else { return };
        let (staged, writer) = match Staged::reserve(&self.socket, tx.unix_ms()) {
            Ok(pair) => pair,
            Err(error) => {
                self.message = error;
                return;
            }
        };
        let path = staged.0.clone();
        state.staged = Some(staged);
        self.refresh_after(
            move |socket| Ok(preview.confirm(socket, &path, writer)),
            |s, tx, result, fresh| {
                s.starter().staged = None;
                let (preview, following) = match result {
                    Ok(pair) => pair,
                    Err(error) => {
                        s.message = error;
                        tx.focus("starter-preview", true);
                        return;
                    }
                };
                let refreshed = fresh && following.is_ok();
                let state = s.starter();
                state.preview = Some(preview);
                state.exported = None;
                state.populate(following.unwrap_or_default());
                s.message = if refreshed { String::new() } else { "Refresh Following to see the latest peers.".into() };
                if fresh && s.page == 3 && !s.following {
                    s.following = true;
                    s.covers.take();
                    s.refresh_peers();
                }
                tx.focus("starter-close", true);
                tx.scroll_into_view("starter-result");
            },
        );
    }
}

fn field(s: &Pour, k: Theme, key: &'static str, title: &'static str, bind: fn(&mut Studio) -> &mut TextEdit, value: &TextEdit) -> El {
    let mut input = text_input(value, font(if key == "starter-path" { "code" } else { "body" }))
        .key(key)
        .label(title)
        .color(k.ink)
        .selection_color(k.selected)
        .single_line()
        .w_full()
        .h(36.)
        .disabled(s.busy || (s.demo && key == "starter-path"))
        .on_edit(move |s: &mut Pour| bind(s.starter()))
        .on_input_change(|s: &mut Pour, tx| {
            s.message.clear();
            let state = s.starter();
            state.exported = None;
            state.preview = None;
            tx.instant();
        });
    if key == "starter-path" {
        input = input.placeholder("/path/to/starter-pack.json", k.soft).on_submit(Pour::preview_pack);
    }
    let invalid = value.text.trim().starts_with("--");
    col().w_full().gap(4.).child(label(title, "caption", k.soft)).child(field_rule(input, s, k, key, invalid))
}

fn export_view(s: &Pour, state: &Studio, k: Theme, height: f32, now: i64) -> El {
    let mut body = col().w_full().gap(16.).child(field(s, k, "starter-title", "Title", |e| &mut e.title, &state.title)).child(field(
        s,
        k,
        "starter-description",
        "Description (optional)",
        |e| &mut e.description,
        &state.description,
    ));
    let count = state.selected.len();
    let total = state.following.len();
    let mut list = col().key("starter-peers").label("Followed peers").w_full().max_h((height - 420.).clamp(90., 240.)).scroll(ScrollSpec::default());
    for node in &state.following {
        let handle = node.handle.clone();
        let chosen = state.selected.contains(&handle);
        let mut check = el().size(16., 16.).radius(4.).center().border(1., if chosen { k.ink } else { k.soft });
        if chosen {
            check = check.child(el().size(8., 8.).radius(2.).fill(k.ink));
        }
        let who = format!("@{handle}");
        list = list.child(
            action(format!("starter-peer-{handle}"), format!("{who} · {}", node.node_url), move |s, _| {
                let state = s.starter();
                if !state.selected.remove(&handle) {
                    state.selected.insert(handle.clone());
                }
                state.exported = None;
                s.message.clear();
            })
            .role("checkbox")
            .checked(chosen)
            .disabled(s.busy)
            .w_full()
            .min_h(44.)
            .gap(12.)
            .hover_fill(k.tint)
            .child(check)
            .child(label(who, "label", k.ink).max_w(176.).truncate())
            .child(el().grow(1.))
            .child(label(&node.node_url, "body", k.soft).min_w(0.).shrink().truncate()),
        );
    }
    if total == 0 {
        list = list.child(label(if s.busy { "Loading peers…" } else { "Follow a creator to start a pack." }, "body", k.soft).py(8.));
    }
    body = body.child(
        col()
            .w_full()
            .gap(4.)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .child(label("Following", "caption", k.soft))
                    .child(label(format!("{count} of {total} selected"), "caption", k.soft).role("status")),
            )
            .child(list),
    );
    let disabled = s.busy || state.title.text.trim().is_empty() || count == 0 || state.error().is_some();
    let mut footer = row().w_full().center_y().justify_end().gap(12.).pt(16.).border_sides([1., 0., 0., 0.], k.line);
    if let Some(path) = &state.exported {
        let path = path.clone();
        let copied = s.copied.as_ref().is_some_and(|(key, until)| key == "starter-copy-path" && *until > now);
        footer = footer
            .child(
                col()
                    .gap(4.)
                    .min_w(0.)
                    .grow(1.)
                    .child(label("Starter pack exported", "label", k.ink).role("status"))
                    .child(label(&path, "code", k.soft).wrap().max_w(332.)),
            )
            .child(link(k, "starter-copy-path", if copied { "Copied" } else { "Copy path" }, true, move |s, tx| {
                s.copy("starter-copy-path", path.clone(), tx)
            }));
    } else {
        let name = if s.busy && total > 0 { "Exporting…" } else { "Export starter pack" };
        let export = button(k, "starter-export", name, !disabled, Pour::export_pack).disabled(disabled);
        footer = footer.child(if disabled { export.border(1., k.line) } else { export });
    }
    body.child(footer)
}

fn follow_view(s: &Pour, state: &Studio, k: Theme, height: f32) -> El {
    let can_preview = !s.busy && !state.path.text.trim().is_empty() && state.error().is_none();
    let compact = height < 600.;
    let mut body = col().w_full().gap(if compact { 10. } else { 16. }).child(
        row()
            .w_full()
            .items_end()
            .gap(16.)
            .child(col().min_w(0.).grow(1.).child(field(s, k, "starter-path", "Starter pack file", |e| &mut e.path, &state.path)))
            .child(
                button(
                    k,
                    "starter-preview",
                    if s.busy { "Working…" } else { "Preview pack" },
                    state.preview.is_none() && can_preview,
                    Pour::preview_pack,
                )
                .border(1., if state.preview.is_none() && can_preview { k.ink } else { k.strong })
                .disabled(!can_preview),
            ),
    );
    if s.demo {
        body = body.child(label("Demo preview · No peers will be followed.", "caption", k.soft));
    }
    let Some(preview) = &state.preview else { return body };
    let report = &preview.report;
    let mut header = col().w_full().gap(4.).child(label(&preview.pack.title, "heading", k.ink).max_w(460.).wrap());
    if !preview.pack.description.is_empty() {
        header = header.child(label(&preview.pack.description, "body", k.soft).max_w(460.).wrap());
    }
    body = body.child(header);
    let mut list = col()
        .key("starter-nodes")
        .label("Peers in this pack")
        .w_full()
        .max_h((height - if compact { 346. } else { 390. }).clamp(110., 280.))
        .scroll(ScrollSpec::default());
    for node in &preview.pack.nodes {
        let failure = report.failure(node);
        let (status, ink) = if failure.is_some() {
            ("Error", k.danger)
        } else if preview.prior.contains(&node.handle) {
            ("Already followed", k.soft)
        } else if report.dry_run {
            ("New", k.ink)
        } else {
            ("Followed", k.ink)
        };
        let mut details = col()
            .min_w(0.)
            .grow(1.)
            .gap(2.)
            .child(label(format!("@{}", node.handle), "label", k.ink).max_w(310.).wrap())
            .child(label(&node.node_url, "body", k.soft).max_w(310.).wrap());
        if let Some(error) = failure {
            details = details.child(label(error, "caption", k.danger).max_w(310.).wrap());
        }
        list = list.child(
            row()
                .key(format!("starter-node-{}", node.handle))
                .focusable(true)
                .label(format!("@{} · {} · {status}", node.handle, node.node_url))
                .w_full()
                .center_y()
                .gap(16.)
                .py(if compact { 5. } else { 10. })
                .border_sides([1., 0., 0., 0.], k.line)
                .child(details)
                .child(label(status, "label", ink).role("status")),
        );
    }
    body = body.child(list);
    let mut footer = row().w_full().center_y().justify_end().pt(16.).border_sides([1., 0., 0., 0.], k.line);
    if !report.dry_run {
        footer = footer.child(label(report.summary(), "label", k.ink).key("starter-result").role("status"));
    } else if report.followed == 0 {
        footer =
            footer.child(label(format!("Already followed {} · Failed {}", report.already_following, report.failed), "label", k.soft).role("status"));
    } else {
        let count = preview.pack.nodes.iter().filter(|node| !preview.prior.contains(&node.handle)).count();
        if report.failed > 0 {
            let retry = if report.failed == 1 { "Will retry 1 failed peer".into() } else { format!("Will retry {} failed peers", report.failed) };
            footer = footer.justify_between().child(label(retry, "caption", k.soft));
        }
        let name = if count == 1 { "Follow 1 peer".into() } else { format!("Follow {count} peers") };
        footer = footer.child(button(k, "starter-follow", &name, !s.demo, Pour::follow_pack).disabled(s.demo || s.busy));
    }
    body.child(footer)
}

pub fn view(s: &Pour, state: &Studio, k: Theme, height: f32, now: i64) -> El {
    let mut tabs = row().role("tablist").label("Starter pack actions").w_full().gap(24.).border_sides([0., 0., 1., 0.], k.line);
    for (importing, key, name) in [(false, "starter-export-tab", "Export pack"), (true, "starter-follow-tab", "Follow pack")] {
        let active = state.importing == importing;
        let mut tab = link(k, key, name, active, move |s, tx| {
            if s.busy || s.starter().importing == importing {
                return;
            }
            s.message.clear();
            s.starter().importing = importing;
            s.starter().preview = None;
            tx.focus(if importing { if s.demo { "starter-preview" } else { "starter-path" } } else { "starter-title" }, false);
        })
        .role("tab")
        .disabled(s.busy);
        if active {
            tab = tab.border_sides([0., 0., 2., 0.], k.ink);
        }
        tabs = tabs.child(tab);
    }
    let mut panel = col()
        .key("starter-packs")
        .role("dialog")
        .label("Starter packs")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.close_studio();
            tx.instant();
        })
        .focus_return(&state.trigger)
        .w(512.)
        .max_h(height - 32.)
        .scroll(ScrollSpec::default())
        .px(24.)
        .py(if height < 600. { 12. } else { 20. })
        .gap(if height < 600. { 10. } else { 16. })
        .fill(k.raised)
        .border(1., k.strong)
        .radius(shared("radius", "panel"))
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(label("Starter packs", "title", k.ink))
                .child(link(k, "starter-close", "Close", false, |s, _| s.close_studio()).disabled(s.busy).autofocus()),
        )
        .child(tabs)
        .child(if state.importing { follow_view(s, state, k, height) } else { export_view(s, state, k, height, now) });
    if let Some(message) = state.error().or_else(|| (!s.message.is_empty()).then_some(s.message.as_str())) {
        panel = panel.child(label(message, "body", k.danger).role("alert").max_w(460.).wrap());
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel)
}
