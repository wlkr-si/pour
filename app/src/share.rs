use crate::{
    Pour,
    brand::*,
    library::{self, Board},
    palette::{Sample as ColorSample, library_colors},
    profile::Profile,
    view::{action, image, link, radio},
};
use rune::{El, ScrollSpec, Tx, col, el, row};
use std::{
    os::unix::fs::{DirBuilderExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

mod destination;
mod document;
mod publish;
use document::Kind;

pub fn theme_picker(k: Theme, prefix: &str, title: &str, dark: bool, busy: bool, set: impl Fn(&mut Pour, bool) + Copy + 'static) -> El {
    let mut themes = row().role("radiogroup").label(title).gap(4.).center_y();
    for (name, value) in [("Dark", true), ("Light", false)] {
        let active = dark == value;
        let key = format!("{prefix}-{}", name.to_lowercase());
        let option = radio(k, key, name, active, move |s, _| {
            if !active {
                set(s, value);
            }
        });
        themes = themes.child(option.disabled(busy));
    }
    themes
}

#[derive(Default)]
pub struct Drawer {
    pub board: Option<usize>,
    profile: Profile,
    publish: publish::State,
    related: Vec<Related>,
    working: Option<&'static str>,
    started: i64,
    bundle: Option<PathBuf>,
    sheet: Option<PathBuf>,
    poster: Option<PathBuf>,
    destination: Option<destination::Editor>,
    saved: std::collections::HashMap<PathBuf, PathBuf>,
    guide: Option<PathBuf>,
    html: document::State,
    slideshow: document::State,
    pdf: document::State,
    svg: document::State,
    deck: document::State,
    format: document::Format,
    vault: Option<(PathBuf, u64)>,
    error: Option<&'static str>,
}

#[derive(serde::Deserialize)]
struct Related {
    board: String,
    title: String,
    owner: String,
    score: f64,
}

fn local_related(s: &Pour, board: &Board) -> Vec<Related> {
    let palette = |b: &Board| {
        let mut colors = library_colors(b.items.iter());
        if colors.is_empty() {
            colors.extend(b.palette.iter().filter_map(|c| ColorSample::from_hex(&c.hex)));
        }
        colors
    };
    let source = palette(board);
    if source.is_empty() {
        return vec![];
    }
    let distance = |a: &[ColorSample], b: &[ColorSample]| {
        a.iter().map(|c| b.iter().map(|d| c.distance(d)).fold(f64::INFINITY, f64::min).sqrt()).sum::<f64>() / a.len() as f64
    };
    let local = s.boards.iter().filter(|b| !b.smart() && b.slug != board.slug).map(|b| (b, ""));
    let peers = s.network.iter().filter(|b| b.following && !b.smart()).map(|b| (b, b.owner.as_str()));
    let mut results: Vec<_> = local
        .chain(peers)
        .filter_map(|(b, owner)| {
            let colors = palette(b);
            if colors.is_empty() {
                return None;
            }
            let score = (1. - distance(&source, &colors) - distance(&colors, &source)).clamp(0., 1.);
            Some(Related { board: b.slug.clone(), title: b.title.clone(), owner: owner.into(), score })
        })
        .collect();
    results.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.owner.cmp(&b.owner)).then(a.board.cmp(&b.board)));
    results.truncate(4);
    results
}

pub fn cli(root: &Path, args: &[&str]) -> Option<serde_json::Value> {
    cli_result(root, args).ok()
}

fn helper_path() -> Result<PathBuf, String> {
    let unavailable = "Couldn’t find the Pour CLI.";
    let exe = std::env::current_exe().map_err(|_| unavailable)?;
    let dir = exe.parent().ok_or(unavailable)?;
    let path = if dir.ends_with("Contents/MacOS") {
        dir.join("../Helpers/pour").canonicalize().map_err(|_| "The Pour helper is missing. Reinstall the app and try again.")?
    } else {
        [dir.join("pour"), dir.join("../../../build/pour")]
            .into_iter()
            .filter_map(|p| p.canonicalize().ok())
            .find(|p| p.is_file() && p != &exe)
            .ok_or(unavailable)?
    };
    Ok(path)
}

fn capture_adapter(helper: &Path) -> Result<PathBuf, String> {
    let base = helper.parent().and_then(Path::parent).ok_or("Couldn’t locate Pour.")?;
    let path = if base.ends_with("Contents") {
        base.join("Resources/engine/capture.mjs")
    } else {
        std::env::var_os("POUR_CAPTURE_ADAPTER").map(PathBuf::from).unwrap_or_else(|| base.join("engine/capture.mjs"))
    };
    path.is_file().then_some(path).ok_or_else(|| "The page capture adapter is missing.".into())
}

fn helper_search_path() -> std::ffi::OsString {
    let mut path = std::env::var_os("PATH").filter(|p| !p.is_empty()).unwrap_or_else(|| "/usr/bin:/bin:/usr/sbin:/sbin".into());
    for extra in ["/opt/homebrew/bin", "/usr/local/bin"] {
        if !std::env::split_paths(&path).any(|dir| dir == Path::new(extra)) {
            path.push(":");
            path.push(extra);
        }
    }
    path
}

fn helper_command(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear().env("PATH", helper_search_path());
    for name in ["HOME", "TMPDIR", "LANG", "POUR_REGISTRY"] {
        if let Some(value) = std::env::var_os(name) {
            cmd.env(name, value);
        }
    }
    cmd
}

pub fn capture_ready() -> Result<(), String> {
    capture_adapter(&helper_path()?)?;
    let executable = |p: &Path| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    let browser = std::env::var_os("POUR_CHROMIUM").map_or_else(
        || {
            [
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                "/Applications/Chromium.app/Contents/MacOS/Chromium",
                "/usr/bin/chromium",
                "/usr/bin/google-chrome",
                "/usr/bin/chromium-browser",
            ]
            .iter()
            .any(|p| executable(Path::new(p)))
                || std::env::split_paths(&helper_search_path()).any(|dir| executable(&dir.join("chromium")))
        },
        |p| executable(Path::new(&p)),
    );
    let node = helper_command(Path::new("node"))
        .arg("--version")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|v| v.strip_prefix('v')?.split('.').next()?.parse::<usize>().ok())
        .is_some_and(|major| major >= 22);
    if browser && node { Ok(()) } else { Err("Page capture needs Node 22+ and Chrome or Chromium.".into()) }
}

pub fn cli_result(root: &Path, args: &[&str]) -> Result<serde_json::Value, String> {
    let path = helper_path()?;
    let mut cmd = helper_command(&path);
    cmd.args(args).arg("--json").env("POUR_HOME", root).env("RUNE_OPEN_INACTIVE", "1");
    if args.first() == Some(&"clip-url") {
        cmd.env("POUR_CAPTURE_ADAPTER", capture_adapter(&path)?);
        if let Some(executable) = std::env::var_os("POUR_CHROMIUM") {
            cmd.env("POUR_CHROMIUM", executable);
        }
    }
    let result = cmd.output().map_err(|_| "Couldn’t run the Pour CLI.")?;
    let reply: serde_json::Value = serde_json::from_slice(&result.stdout).map_err(|_| "Couldn’t read the Pour CLI response.")?;
    if !result.status.success() || reply.get("code").is_some() || reply.get("error").is_some() || reply["ok"] == false {
        return Err(reply["message"].as_str().unwrap_or("The Pour CLI couldn’t complete this action.").into());
    }
    Ok(reply)
}

fn site(socket: &Path, now: i64) -> Option<PathBuf> {
    let root = library::checked_root(socket)?;
    let path = root.join("exports").join(format!("site-{now}"));
    let reply = cli(&root, &["export", "--static", path.to_str()?])?;
    (reply["boards"].is_array() && path.join("index.html").is_file()).then_some(path)
}

struct Sample(PathBuf);

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sample_library(boards: &[Board]) -> Option<Sample> {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
    let root = std::env::temp_dir().join(format!("pour-sample-{}-{nonce}", std::process::id()));
    std::fs::DirBuilder::new().mode(0o700).create(&root).ok()?;
    let sample = Sample(root.clone());
    cli(&root, &["init"])?;
    for board in boards {
        add_sample(&root, board)?;
    }
    Some(sample)
}

fn add_sample(root: &Path, board: &Board) -> Option<()> {
    cli(root, &["board", "create", &board.slug, "--title", &board.title, "--description", &board.description, "--tags", &board.tags.join(",")])?;
    let path = root.join("picture.png");
    let mut ids = std::collections::HashMap::new();
    for item in &board.items {
        if item.kind == "styleguide" {
            let guide = root.join("guide.json");
            std::fs::write(&guide, serde_json::to_vec(&item.styleguide).ok()?).ok()?;
            cli(root, &["styleguide", guide.to_str()?, "--board", &board.slug, "--title", &item.title])?;
            continue;
        }
        let tags = item.tags.join(",");
        let mut args = if item.kind == "note" {
            vec!["note", &item.note, "--author", &item.author]
        } else {
            let png = item.pixels.as_ref()?.with_rgba(rune::encode_png_rgba8)?.ok()?;
            std::fs::write(&path, png).ok()?;
            vec!["save", path.to_str()?]
        };
        args.extend(["--board", &board.slug, "--title", &item.title, "--section", &item.section, "--source-url", &item.source_url, "--tags", &tags]);
        if !item.caption.is_empty() {
            args.extend(["--caption", &item.caption]);
        }
        let value = cli(root, &args)?;
        let id = value["item"]["id"].as_str()?.to_owned();
        if board.cover_item_id == item.id {
            cli(root, &["board", "cover", &board.slug, &id])?;
        }
        ids.insert(&item.id, id);
    }
    for flow in &board.flows {
        cli(root, &["flow", "create", &board.slug, &flow.slug, "--title", &flow.title, "--app", &flow.app_name])?;
        for step in &flow.steps {
            cli(
                root,
                &[
                    "flow",
                    "add-step",
                    &board.slug,
                    &flow.slug,
                    ids.get(&step.item_id)?,
                    "--screen-name",
                    &step.screen_name,
                    "--caption",
                    &step.caption,
                    "--interaction",
                    &step.interaction,
                ],
            )?;
        }
    }
    Some(())
}

pub fn with_sample<T>(boards: &[Board], work: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let sample = sample_library(boards).ok_or("Couldn’t create a sample library. Check the Pour CLI.")?;
    work(&sample.0)
}

pub fn sample_command(boards: &[Board], args: &[&str]) -> Option<serde_json::Value> {
    with_sample(boards, |root| cli_result(root, args)).ok()
}

pub fn export_path(socket: &Path, name: &str) -> Result<PathBuf, String> {
    let dir = library::root(socket).join("exports");
    if dir.symlink_metadata().is_ok_and(|m| !m.is_dir()) {
        return Err("The exports folder must be a directory inside your library.".into());
    }
    let path = dir.join(name);
    if path.parent() != Some(dir.as_path()) {
        return Err("Invalid board name.".into());
    }
    Ok(path)
}

pub fn copy_path(s: &Pour, k: Theme, now: i64, key: &'static str, title: &str, file: &str) -> El {
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    let path = file.to_owned();
    link(k, key, if copied { "Copied" } else { "Copy path" }, true, move |s, tx| s.copy(key, path.clone(), tx)).label(format!("Copy {title} path"))
}

pub fn png_size(path: &Path) -> Option<(u32, u32)> {
    use std::io::Read;
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let mut header = [0; 24];
    std::fs::File::open(path).ok()?.read_exact(&mut header).ok()?;
    if &header[..16] != b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR" {
        return None;
    }
    Some((u32::from_be_bytes(header[16..20].try_into().ok()?), u32::from_be_bytes(header[20..].try_into().ok()?)))
}

pub fn verified_png(path: &Path, reply: &serde_json::Value) -> bool {
    reply["file"].as_str().is_some_and(|file| Path::new(file) == path)
        && reply["changed"] == true
        && reply["dry_run"] == false
        && png_size(path).is_some()
}

fn pack_boards(boards: &[Board]) -> impl Iterator<Item = &Board> {
    boards.iter().filter(|board| !board.smart() && !board.items.is_empty())
}

#[derive(Clone, Copy, PartialEq)]
enum Export {
    Document { kind: Kind, dark: bool },
    Guide { dark: bool },
    Poster,
    Sheet,
    Bundle,
    Vault,
    Design,
    Library,
    Tokens(&'static str),
}

enum Output {
    Document(Kind, Result<document::Receipt, String>),
    Copy(String),
    Bundle(PathBuf),
    Vault(PathBuf, u64),
    Sheet(PathBuf),
}

fn export(socket: &Path, slug: &str, format: Export, now: i64, demo: Option<&[Board]>, flow: Option<&str>) -> Option<Output> {
    let root = library::root(socket);
    let execute = |args: &[&str]| {
        if let Some(boards) = demo {
            return sample_command(boards, args);
        }
        if args[0] == "pack" || format == Export::Vault {
            return cli(&root, args);
        }
        match library::call(socket, args) {
            Ok(reply) => Some(reply),
            Err(error) if error == "Unsupported socket command" => cli(&root, args),
            Err(_) => None,
        }
    };
    match format {
        Export::Document { kind, dark } => Some(Output::Document(kind, kind.export(socket, slug, dark, now, demo))),
        Export::Vault => {
            let dir = root.join("exports");
            let path = dir.join("vault-now");
            let path = if path.exists() { dir.join(format!("vault-{now}")) } else { path };
            let dest = path.to_str()?;
            let result = execute(&["export", "--markdown", dest, "--board", slug])?;
            let assets = result["assets"].as_u64()?;
            (result["dry_run"] == false
                && result["directory"] == dest
                && result["boards"] == serde_json::json!([slug])
                && path.join("index.md").is_file()
                && path.join("boards").join(format!("{slug}.md")).is_file()
                && path.join("assets").read_dir().ok()?.count() as u64 == assets)
                .then_some(Output::Vault(path, assets))
        }
        Export::Sheet | Export::Poster | Export::Guide { .. } => {
            let dir = root.join("exports");
            let poster = |name: &str| {
                let path = dir.join(format!("{name}-now.png"));
                if path.exists() { dir.join(format!("{name}-{now}.png")) } else { path }
            };
            let path = match format {
                Export::Poster => poster("flow"),
                Export::Guide { .. } => poster("styleguide"),
                _ => dir.join(format!("{slug}-{now}.png")),
            };
            let file = path.to_str()?;
            let result = match format {
                Export::Poster => execute(&["flow", "sheet", slug, flow?, "--out", file])?,
                Export::Guide { dark } => execute(&["styleguide", "sheet", slug, "--out", file, "--theme", if dark { "dark" } else { "light" }])?,
                _ => execute(&["sheet", slug, "--out", file])?,
            };
            verified_png(&path, &result).then_some(Output::Sheet(path))
        }
        Export::Bundle => {
            let path = root.join("exports").join(format!("{slug}-{now}.pourpack"));
            let result = execute(&["bundle", "create", slug, "--out", path.to_str()?])?;
            let bytes = std::fs::metadata(&path).ok()?.len();
            (bytes > 0 && result["bytes"].as_u64() == Some(bytes)).then_some(Output::Bundle(path))
        }
        Export::Design | Export::Library => {
            let result = execute(&["pack", if format == Export::Library { "--all" } else { slug }, "--dry-run"])?;
            let brief = result["pack"]["design_md"].as_str()?;
            (result["dry_run"] == true && !brief.trim().is_empty()).then(|| Output::Copy(brief.to_owned()))
        }
        Export::Tokens(format) => Some(Output::Copy(execute(&["export", "--tokens", format, slug])?["tokens"].as_str()?.to_owned())),
    }
}

impl Pour {
    pub fn active_board(&self) -> Option<usize> {
        (self.page == 2)
            .then(|| self.current_flow().map(|(b, _)| b))
            .flatten()
            .or_else(|| self.selection.filter(|p| !p.remote).map(|p| p.b))
            .or(self.board)
            .or_else(|| self.boards.iter().position(|b| !b.smart() && b.visibility == "public" && !b.items.is_empty()))
            .or_else(|| self.boards.iter().position(|b| !b.smart() && !b.items.is_empty()))
            .or_else(|| self.writable_board())
    }

    pub fn open_share(&mut self, trigger: &str) {
        trigger.clone_into(&mut self.layer_trigger);
        let selected_remote = self.selection.filter(|p| p.remote);
        let board = if selected_remote.is_none() { self.active_board() } else { None };
        let profile = if let Some(p) = selected_remote {
            let remote = self.group(p);
            Profile { handle: remote.owner.clone(), node_url: remote.node_url.clone(), ..Default::default() }
        } else if self.demo {
            self.sample_profile.clone()
        } else {
            Profile::read(&self.socket).unwrap_or_default()
        };
        self.message.clear();
        self.undo = None;
        self.share = Some(Drawer { board, profile, ..Default::default() });
        let Some(b) = board else { return };
        if self.demo {
            self.related_ready(b, None);
            return;
        }
        let (handle, socket, slug) = (self.handle.clone(), self.socket.clone(), self.boards[b].slug.clone());
        std::thread::spawn(move || {
            let results = library::request(&socket, &["related", &slug, "--include-following", "--limit", "4"])
                .and_then(|mut reply| serde_json::from_value(reply["related"].take()).ok());
            handle.update(move |s, tx| {
                if s.boards.get(b).is_some_and(|board| board.slug == slug) && s.share.as_ref().is_some_and(|d| d.board == Some(b)) {
                    s.related_ready(b, results);
                    tx.instant();
                }
            });
        });
    }

    fn related_ready(&mut self, b: usize, results: Option<Vec<Related>>) {
        let related = results.unwrap_or_else(|| local_related(self, &self.boards[b]));
        if let Some(drawer) = &mut self.share {
            drawer.related = related;
        }
    }

    fn open_related(&mut self, slug: &str, owner: &str, tx: &mut Tx) {
        if owner.is_empty() {
            if let Some(b) = self.boards.iter().position(|b| b.slug == slug) {
                self.go(0);
                self.select_board(Some(b));
                tx.scroll_to_instant("wall-scroll", 0., 0.);
                tx.focus("toggle-boards", false);
                return;
            }
        } else if let Some(b) = self.network.iter().position(|b| b.following && b.owner == owner && b.slug == slug) {
            self.select_followed(b, tx);
            return;
        }
        self.share = None;
        self.message = "Board unavailable. Refresh the library.".into();
    }

    pub fn export_poster(&mut self, tx: &mut Tx) {
        if self.busy || self.page != 2 || self.current_flow().is_none_or(|(b, f)| self.flow_source(b, f).smart() || f.steps.is_empty()) {
            return;
        }
        if self.share.is_none() {
            self.open_share("btn-export-poster");
        }
        if self.demo && !self.scene {
            self.message = "Connect to the library to export this poster.".into();
            return;
        }
        self.export_board("share-export-poster", Export::Poster, tx);
    }

    fn export_board(&mut self, key: &'static str, format: Export, tx: &mut Tx) {
        let Some(index) = self.share.as_ref().and_then(|d| d.board) else { return };
        if self.busy || self.share.as_ref().is_some_and(|d| d.working.is_some()) {
            return;
        }
        if let Export::Document { kind, .. } = format
            && self.demo
            && kind != Kind::Slideshow
        {
            return;
        }
        if format == Export::Library && self.demo && !self.scene {
            self.message = "Connect to your library to copy all boards.".into();
            tx.scroll_into_view("share-status");
            return;
        }
        if format == Export::Vault && self.demo && !self.scene {
            self.message = "Connect to your library to export a Markdown vault.".into();
            tx.scroll_into_view("share-status");
            return;
        }
        if matches!(format, Export::Guide { .. }) && self.demo && !self.scene {
            self.message = "Connect to your library to export a style guide.".into();
            tx.scroll_into_view("share-status");
            return;
        }
        let (board, flow) = if format == Export::Poster {
            let Some((b, f)) = self.current_flow() else { return };
            (self.flow_source(b, f), Some(f.slug.clone()))
        } else {
            (&self.boards[index], None)
        };
        let sample_board = |board: &Board| {
            let mut sample = board.clone();
            if matches!(format, Export::Guide { .. }) {
                sample.items.retain(|item| item.kind == "styleguide");
                sample.flows.clear();
                return sample;
            }
            for step in board.flows.iter().flat_map(|flow| &flow.steps) {
                if !sample.items.iter().any(|it| it.id == step.item_id)
                    && let Some(item) = self.boards.iter().flat_map(|b| &b.items).find(|it| it.id == step.item_id)
                {
                    sample.items.push(item.clone());
                }
            }
            sample
        };
        let demo = self
            .demo
            .then(|| if format == Export::Library { pack_boards(&self.boards).map(sample_board).collect() } else { vec![sample_board(board)] });
        let slug = board.slug.clone();
        let Some(drawer) = &mut self.share else { return };
        if let Export::Document { kind, .. } = format {
            kind.state_mut(drawer).result = None;
        } else if format == Export::Poster {
            drawer.poster = None;
        } else if format == Export::Vault {
            drawer.vault = None;
        } else if matches!(format, Export::Guide { .. }) {
            drawer.guide = None;
        }
        drawer.working = Some(key);
        drawer.error = None;
        self.copied = None;
        self.message.clear();
        let (handle, socket, now) = (self.handle.clone(), self.socket.clone(), tx.unix_ms());
        let focused = tx.focused() == Some(key);
        drawer.started = now;
        std::thread::spawn(move || {
            let result = export(&socket, &slug, format, now, demo.as_deref(), flow.as_deref());
            handle.update(move |s, tx| {
                let Some(drawer) = &mut s.share else { return };
                if drawer.working != Some(key) || drawer.board != Some(index) || drawer.started != now {
                    return;
                }
                drawer.working = None;
                tx.instant();
                match result {
                    Some(Output::Document(kind, result)) => {
                        if result.is_ok() && (tx.focused() == Some(key) || focused && matches!(tx.focused(), None | Some("btn-share-close"))) {
                            tx.focus(kind.copy_key(), true);
                        }
                        kind.state_mut(drawer).result = Some(result);
                        tx.scroll_into_view(kind.result_key());
                    }
                    Some(Output::Copy(text)) => s.copy(key, text, tx),
                    Some(Output::Vault(path, assets)) => {
                        drawer.vault = Some((path, assets));
                        tx.focus("btn-copy-vault-path", true);
                        tx.scroll_into_view("vault-result");
                    }
                    Some(Output::Bundle(path)) => {
                        drawer.bundle = Some(path);
                        tx.scroll_into_view("bundle-result");
                    }
                    Some(Output::Sheet(path)) if format == Export::Poster => {
                        drawer.poster = Some(path);
                        tx.scroll_into_view("poster-result");
                    }
                    Some(Output::Sheet(path)) if matches!(format, Export::Guide { .. }) => {
                        drawer.guide = Some(path);
                        tx.scroll_into_view("styleguide-result");
                        tx.focus("btn-copy-styleguide-path", true);
                    }
                    Some(Output::Sheet(path)) => {
                        drawer.sheet = Some(path);
                        tx.scroll_into_view("sheet-result");
                    }
                    None if format == Export::Vault => {
                        drawer.error = Some("Couldn’t export the vault. Check the originals and update the Pour CLI for Markdown support.");
                        tx.scroll_into_view("share-error");
                    }
                    None if format == Export::Poster => {
                        drawer.error = Some("Couldn’t export the poster. Check the previews and update Pour for flow sheet support.");
                        tx.scroll_into_view("share-error");
                    }
                    None if matches!(format, Export::Guide { .. }) => {
                        drawer.error = Some("Couldn’t export the style guide. Check the saved tokens and update Pour and its daemon.");
                        tx.scroll_into_view("share-error");
                    }
                    None if format == Export::Sheet => {
                        drawer.error = Some("Couldn’t export the PNG. Check that Pour supports sheet and the thumbnails are available.")
                    }
                    None if format == Export::Library => {
                        drawer.error = Some("Couldn’t compile the library. Update the Pour CLI to copy all boards.");
                        tx.scroll_into_view("share-error");
                    }
                    None => drawer.error = Some("Couldn’t export this board. Check the Pour CLI."),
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
        let (handle, socket, now) = (self.handle.clone(), self.socket.clone(), tx.unix_ms());
        std::thread::spawn(move || {
            let result = site(&socket, now);
            handle.update(move |s, tx| {
                s.busy = false;
                s.message = if result.is_some() { "Static site exported" } else { "Couldn’t export the site" }.into();
                s.export = result;
                tx.scroll_into_view(if s.export.is_some() { "site-result" } else { "share-status" });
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
        if already_open {
            self.load_discover();
        }
    }
}

pub fn guide_button(k: Theme, key: &'static str, busy: bool, working: bool) -> El {
    let name = if working { "Exporting…" } else { "Export style guide PNG" };
    link(k, key, name, true, move |s, tx| {
        if s.share.is_none() {
            s.open_share(key);
        }
        s.export_board("btn-export-styleguide", Export::Guide { dark: k.dark }, tx);
    })
    .justify_start()
    .disabled(busy)
}

pub fn copy_button(s: &Pour, k: Theme, now: i64, key: &'static str, title: &str, value: String, mono: bool) -> El {
    let line = if let Some(handle) = value.strip_prefix("https://pour.sh/@").filter(|_| !mono) {
        row().grow(1.).min_w(0.).child(label("pour.sh/@", "label", k.soft)).child(label(handle, "label", k.ink).min_w(0.).truncate())
    } else {
        label(&value, if mono { "code" } else { "body" }, k.ink).wrap().min_w(0.).grow(1.)
    };
    let name = if key == "btn-copy-link" { format!("Copy {value}") } else { format!("Copy {title} · {value}") };
    copy_row(s, k, now, key, &name, value, line)
}

pub fn copy_row(s: &Pour, k: Theme, now: i64, key: &'static str, name: &str, value: String, line: El) -> El {
    let copied = s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    action(key, if copied { format!("Copied · {name}") } else { name.into() }, move |s, tx| s.copy(key, value.clone(), tx))
        .w_full()
        .min_h(36.)
        .gap(12.)
        .justify_between()
        .hover_group()
        .child(line)
        .child(label(if copied { "Copied" } else { "Copy" }, "label", k.soft).group_color(k.ink).a11y_hidden())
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
        .focus_return(&s.layer_trigger)
        .fill(k.raised)
        .border_sides([1., 0., 0., 1.], k.line)
        .px(24.)
        .pb(24.)
        .scroll(ScrollSpec::default())
        .gap(16.)
        .child(head);
    if s.audit.is_none() {
        panel = panel.modal_tx(true, |s: &mut Pour, tx| {
            s.share = None;
            tx.instant()
        });
    }
    if let Some(board) = board {
        let local = !s.demo && remote.is_none() && !board.smart();
        if local && let Some(review) = publish::review(s, drawer, k, inside, h) {
            return panel.child(review);
        }
        let mut summary = col().w(inside).gap(12.);
        let pictures = board.cover_indices().take(3).collect::<Vec<_>>();
        if !pictures.is_empty() {
            let mut cover = row().w(inside).gap(8.);
            let cell = (inside + 8.) / pictures.len() as f32 - 8.;
            let max_height = (h - 504.).clamp(88., 144.);
            let height = pictures.iter().map(|&i| board.items[i].aspect() * cell).fold(max_height, f32::min).max(88.);
            for i in pictures {
                cover = cover.child(image(&board.items[i], cell, height, k));
            }
            summary = summary.child(cover);
        }
        let visibility = if s.demo {
            "Sample"
        } else if public.is_some() {
            "Public"
        } else if board.visibility == "unlisted" {
            "Unlisted"
        } else {
            "Private"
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
        if local {
            panel = panel.child(publish::controls(s, drawer, board, k, inside, now));
        }
    }
    let mut links = col().w(inside).gap(8.);
    let busy = drawer.working.is_some() || s.busy || s.portfolio.working;
    let copied = |key: &str| s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    if remote.is_none() && board.is_some_and(|b| !b.smart() && !b.items.is_empty()) {
        let name = if drawer.working == Some("btn-copy-design-brief") {
            "Compiling…"
        } else if copied("btn-copy-design-brief") {
            "Copied text brief"
        } else {
            "Copy text brief for an agent"
        };
        links = links.child(
            link(k, "btn-copy-design-brief", name, true, |s, tx| s.export_board("btn-copy-design-brief", Export::Design, tx))
                .justify_start()
                .disabled(busy),
        );
    }
    if remote.is_none() && board.is_some_and(|b| !b.smart()) {
        let vault = if drawer.working == Some("btn-export-markdown") { "Exporting…" } else { "Export Markdown with originals" };
        links = links.child(
            link(k, "btn-export-markdown", vault, true, |s, tx| s.export_board("btn-export-markdown", Export::Vault, tx))
                .justify_start()
                .disabled(busy),
        );
        if let Some((path, count)) = &drawer.vault {
            let unit = if *count == 1 { "asset" } else { "assets" };
            let actions = destination::actions(s, k, "vault", path, busy);
            let path = destination::shown(s, path).display().to_string();
            let line = label(&path, "code", k.ink).max_w(inside).wrap();
            let count = label(format!("Exported {count} {unit}"), "body", k.soft).key("vault-assets").role("status");
            let key = "btn-copy-vault-path";
            let copy = link(k, key, if copied(key) { "Copied" } else { "Copy path" }, false, move |s, tx| s.copy(key, path.clone(), tx))
                .label("Copy vault path");
            let result = col()
                .key("vault-result")
                .w(inside)
                .pb(12.)
                .gap(8.)
                .child(line)
                .child(row().w_full().center_y().justify_between().child(count).child(copy))
                .child(actions);
            links = links.child(result);
        }
    }
    if !follow.is_empty() && (board.is_none() || public.is_some()) {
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
            links = links.child(copy_button(s, k, now, "btn-copy-repour", "repour command", format!("pour repour {reference}"), true));
        }
    }
    panel = panel.child(links);
    if remote.is_none() && board.is_some() {
        panel = panel.child(label("Share a file", "heading", k.ink));
        for kind in [Kind::Html, Kind::Pdf, Kind::Deck(drawer.format), Kind::Slideshow, Kind::Svg] {
            panel = panel.child(kind.view(s, drawer, k, now, inside, busy));
        }
    }
    if remote.is_none() {
        panel = panel.child(crate::portfolio::view(s, k, now, inside, busy, false));
    }
    let mut tools = col().w(inside).gap(4.);
    if remote.is_none() && board.is_some() {
        tools = tools.child(
            row()
                .w_full()
                .center_y()
                .gap(24.)
                .child(link(k, "btn-edit-board", "Edit board", true, |s, _| s.open_board_editor("btn-share")).disabled(busy))
                .child(link(k, "btn-audit", "Audit board", true, |s, _| s.open_audit("btn-audit")).disabled(busy)),
        );
    }
    if remote.is_none() && !drawer.related.is_empty() {
        let mut related = col().key("share-related").w(inside).label("Related boards").child(label("Related boards", "heading", k.ink).mb(4.));
        for entry in drawer.related.iter().take(4) {
            let slug = entry.board.clone();
            let owner = entry.owner.trim_start_matches('@').to_owned();
            let key = if owner.is_empty() { format!("share-related-{slug}") } else { format!("share-related-{owner}:{slug}") };
            let handle = if owner.is_empty() { String::new() } else { format!("@{owner}") };
            let score = format!("{:.0}%", entry.score.clamp(0., 1.) * 100.);
            let title = if handle.is_empty() { entry.title.clone() } else { format!("{} {handle}", entry.title) };
            let name = format!("{title} · {score} similar");
            let mut line = action(key, name, move |s, tx| s.open_related(&slug, &owner, tx))
                .w_full()
                .h(36.)
                .gap(8.)
                .justify_start()
                .disabled(busy)
                .hover_group()
                .child(label(&entry.title, "body", k.ink).min_w(0.).truncate().a11y_hidden());
            if !handle.is_empty() {
                line = line.child(label(handle, "body", k.soft).max_w(124.).truncate().group_color(k.ink).a11y_hidden());
            }
            related = related.child(line.child(el().grow(1.)).child(label(score, "body", k.soft).group_color(k.ink).a11y_hidden()));
        }
        panel = panel.child(related);
    }
    tools = tools.child(link(k, "btn-library-taste", "Library taste", true, |s, _| s.open_taste("btn-share")).justify_start().disabled(busy));
    let receipt = |prefix, key, title, path: &Path| {
        let shown = destination::shown(s, path);
        col()
            .w(inside)
            .key(format!("{prefix}-result"))
            .child(copy_button(s, k, now, key, title, shown.display().to_string(), true))
            .child(destination::actions(s, k, prefix, path, busy))
    };
    if s.page == 2
        && let Some((b, flow)) = s.current_flow()
    {
        let name = if drawer.working == Some("share-export-poster") { "Exporting…" } else { "Export poster" };
        tools = tools.child(
            link(k, "share-export-poster", name, true, Pour::export_poster)
                .justify_start()
                .disabled(busy || flow.steps.is_empty() || s.flow_source(b, flow).smart()),
        );
        if let Some(path) = &drawer.poster {
            tools = tools.child(receipt("poster", "btn-copy-poster-path", "poster path", path));
        }
    }
    if remote.is_none()
        && let Some(board) = board
    {
        tools =
            tools.child(link(k, "btn-inspect-palette", "Inspect palette", true, |s, _| s.open_palette("btn-share")).justify_start().disabled(busy));
        let name = if board.smart() { "Snapshots · Smart boards are read-only" } else { "Snapshots" };
        tools = tools.child(
            link(k, "btn-snapshots", name, !board.smart(), |s, _| s.open_snapshots("btn-share")).justify_start().disabled(busy || board.smart()),
        );
    }
    tools = tools.child(link(k, "btn-edit-profile", "Edit profile", true, |s, _| s.open_profile("btn-share")).justify_start().disabled(busy));
    tools = tools.child(link(k, "btn-diff", "Diff two boards", true, |s, _| s.open_diff("btn-share")).justify_start().disabled(busy));
    if pack_boards(&s.boards).nth(1).is_some() {
        let key = "btn-copy-library-design";
        let name = if drawer.working == Some(key) {
            "Compiling library…"
        } else if copied(key) {
            "Copied full library DESIGN.md"
        } else {
            "Copy full library DESIGN.md"
        };
        tools = tools.child(link(k, key, name, true, move |s, tx| s.export_board(key, Export::Library, tx)).justify_start().disabled(busy));
    }
    if remote.is_none() && board.is_some_and(|b| b.items.iter().any(|it| matches!(it.kind.as_str(), "save" | "note"))) {
        let name = if drawer.working == Some("btn-export-sheet") { "Exporting…" } else { "Export moodboard PNG" };
        tools = tools.child(
            link(k, "btn-export-sheet", name, true, |s, tx| s.export_board("btn-export-sheet", Export::Sheet, tx)).justify_start().disabled(busy),
        );
        if let Some(path) = &drawer.sheet {
            tools = tools.child(receipt("sheet", "btn-copy-sheet-path", "PNG path", path));
        }
    }
    if remote.is_none() && board.is_some_and(|b| b.items.iter().any(|it| it.kind == "styleguide")) {
        tools = tools.child(guide_button(k, "btn-export-styleguide", busy, drawer.working == Some("btn-export-styleguide")));
        if let Some(path) = &drawer.guide {
            tools = tools.child(receipt("styleguide", "btn-copy-styleguide-path", "style guide path", path));
        }
    }
    if remote.is_none() && board.is_some_and(|b| !b.smart()) {
        let bundle = if drawer.working == Some("btn-export-bundle") { "Exporting…" } else { "Export .pourpack bundle" };
        tools = tools.child(
            link(k, "btn-export-bundle", bundle, true, |s, tx| s.export_board("btn-export-bundle", Export::Bundle, tx))
                .justify_start()
                .disabled(busy),
        );
        if let Some(path) = &drawer.bundle {
            tools = tools.child(receipt("bundle", "btn-copy-bundle-path", "bundle path", path));
        }
        if board.is_some_and(|b| !b.items.is_empty()) {
            let mut formats = row().key("token-formats").label("Copy tokens").w_full().justify_between().center_y();
            for (format, key, name) in [
                ("css", "btn-tokens-css", "CSS"),
                ("tailwind", "btn-tokens-tailwind", "Tailwind"),
                ("dtcg", "btn-tokens-dtcg", "DTCG"),
                ("swiftui", "btn-tokens-swiftui", "SwiftUI"),
                ("rune", "btn-tokens-rune", "Rune"),
            ] {
                formats = formats.child(
                    action(key, format!("Copy {name} tokens"), move |s, tx| s.export_board(key, Export::Tokens(format), tx))
                        .h(36.)
                        .px(8.)
                        .radius(6.)
                        .hover_fill(k.tint)
                        .press_fill(k.pressed)
                        .disabled(busy)
                        .child(
                            label(
                                if copied(key) {
                                    "Copied"
                                } else if drawer.working == Some(key) {
                                    "…"
                                } else {
                                    name
                                },
                                "label",
                                k.ink,
                            )
                            .a11y_hidden(),
                        ),
                );
            }
            tools = tools.child(label("Copy tokens", "body", k.soft).mt(12.)).child(formats);
        }
    }
    if remote.is_none() && !s.demo && s.boards.iter().any(|b| b.visibility == "public") {
        tools = tools
            .child(link(k, "btn-export-static", "Export all public boards as a static site", true, Pour::export_site).justify_start().disabled(busy));
        if let Some(path) = &s.export {
            tools = tools.child(receipt("site", "btn-copy-export-path", "export path", path));
        }
    }
    tools = tools.child(link(k, "btn-refresh-discover", "Refresh Discover", false, |s, _| s.refresh_discover()).justify_start().disabled(s.busy));
    if let Some(error) = drawer.error {
        tools = tools.child(label(error, "body", k.danger).key("share-error").max_w(inside).wrap().role("alert"));
    } else if s.busy || !s.message.is_empty() {
        tools = tools.child(label(if s.busy { "Working…" } else { &s.message }, "body", k.soft).key("share-status").role("status"));
    }
    panel.child(el().w(inside).h(1.).fill(k.line)).child(tools)
}
