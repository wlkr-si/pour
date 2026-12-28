use rune::{Color, Pixels};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    os::unix::{fs::OpenOptionsExt, net::UnixStream},
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Swatch {
    pub hex: String,
    pub weight: f64,
    l: Option<f64>,
    a: f64,
    b: f64,
}

#[derive(Default, Clone, Deserialize, PartialEq)]
#[serde(default)]
pub struct Source {
    pub handle: String,
    pub board_slug: String,
    pub node_url: String,
    pub item_id: String,
}

impl Source {
    pub fn url(&self) -> String {
        let mut url = format!("{}/b/{}/", self.node_url.trim_end_matches('/'), self.board_slug);
        if !self.item_id.is_empty() {
            url.push_str("?item=");
            url.push_str(&self.item_id);
        }
        url
    }
}

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct ImageRights {
    pub license: String,
    pub license_url: String,
    pub credit: String,
    pub provider: String,
    pub changes: String,
}

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Item {
    pub rights: Option<ImageRights>,
    pub rank: Option<usize>,
    pub id: String,
    pub title: String,
    pub kind: String,
    pub created_at: u64,
    pub note: String,
    #[serde(default)]
    pub caption: String,
    pub author: String,
    pub section: String,
    pub hash: String,
    pub mime: String,
    pub phash: u64,
    pub exif: Option<Exif>,
    pub width: u32,
    pub height: u32,
    pub source_url: String,
    pub source: Option<Source>,
    pub original_source: Option<Source>,
    pub tags: Vec<String>,
    pub palette: Vec<Swatch>,
    pub styleguide: Value,
    pub x: Option<f32>,
    pub y: Option<f32>,
    #[serde(skip)]
    pub pixels: Option<Pixels>,
    #[serde(skip)]
    pub poster: Option<usize>,
    #[serde(skip)]
    pub demo_order: usize,
    #[serde(skip)]
    pub original: Option<crate::Pick>,
}

#[derive(Default, Clone, Deserialize, PartialEq)]
#[serde(default)]
pub struct Smart {
    pub ranked: bool,
    pub query: String,
    pub color: String,
    pub mood: String,
    pub tag: String,
    pub section: String,
    pub kind: String,
    pub orientation: String,
    pub camera: String,
    pub min_width: u32,
}

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Exif {
    pub make: Option<String>,
    pub model: Option<String>,
    pub lens: Option<String>,
    pub focal_mm: Option<f64>,
    pub aperture: Option<f64>,
    pub iso: Option<u64>,
    pub taken_at: Option<String>,
}

impl Exif {
    pub fn search_text(&self) -> String {
        [&self.make, &self.model, &self.lens].map(|v| v.as_deref().unwrap_or_default()).join(" ").to_lowercase()
    }

    pub fn camera(&self) -> String {
        let make = self.make.as_deref().unwrap_or_default().trim();
        let model = self.model.as_deref().unwrap_or_default().trim();
        if model.to_lowercase().starts_with(&make.to_lowercase()) { model.into() } else { format!("{make} {model}").trim().to_owned() }
    }

    pub fn exposure(&self) -> String {
        let mut parts = Vec::new();
        if let Some(mm) = self.focal_mm.filter(|&n| n > 0.) {
            parts.push(format!("{mm}mm"));
        }
        if let Some(f) = self.aperture.filter(|&n| n > 0.) {
            parts.push(format!("f/{f:.1}"));
        }
        if let Some(iso) = self.iso.filter(|&n| n > 0) {
            parts.push(format!("ISO {iso}"));
        }
        parts.join(" · ")
    }

    pub fn caption(&self) -> String {
        let mut parts = vec![self.camera(), self.exposure()];
        parts.extend([self.lens.clone(), self.taken_at.clone()].into_iter().flatten());
        parts.retain(|s| !s.trim().is_empty());
        parts.join(" · ")
    }
}

#[derive(Default, Clone, Deserialize, PartialEq)]
#[serde(default)]
pub struct Step {
    pub item_id: String,
    pub screen_name: String,
    pub caption: String,
    pub interaction: String,
    #[serde(skip)]
    pub demo_screen: Option<(usize, usize)>,
}

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Flow {
    pub id: String,
    pub tags: Vec<String>,
    pub slug: String,
    pub title: String,
    pub app_name: String,
    pub steps: Vec<Step>,
}

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Board {
    pub verified: bool,
    pub visibility: String,
    pub smart: Option<Smart>,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[serde(alias = "handle")]
    pub owner: String,
    pub palette: Vec<Swatch>,
    pub thumbnails: Vec<String>,
    pub thumbnail_ids: Vec<String>,
    pub item_count: usize,
    pub item_count_partial: bool,
    pub flow_count: usize,
    pub tags: Vec<String>,
    pub node_url: String,
    pub cover_item_id: String,
    pub items: Vec<Item>,
    pub flows: Vec<Flow>,
    #[serde(skip)]
    pub following: bool,
    #[serde(skip)]
    pub listed: bool,
}

impl Board {
    pub fn has_public_flows(&self) -> bool {
        !self.node_url.is_empty() && (self.flow_count > 0 || !self.flows.is_empty())
    }

    pub fn listed_origin(&self) -> Option<&str> {
        (self.listed && !self.node_url.is_empty()).then_some(self.node_url.as_str())
    }

    pub fn private_destination(&self) -> bool {
        !self.smart() && matches!(self.visibility.as_str(), "private" | "local")
    }

    pub fn smart(&self) -> bool {
        self.smart.is_some()
    }

    pub fn cover_indices(&self) -> impl Iterator<Item = usize> + '_ {
        let cover = if self.cover_item_id.is_empty() {
            None
        } else {
            self.items.iter().position(|it| it.id == self.cover_item_id && it.kind != "styleguide")
        };
        cover.into_iter().chain(
            self.items.iter().enumerate().filter_map(move |(i, it)| (Some(i) != cover && (it.kind == "note" || it.pixels.is_some())).then_some(i)),
        )
    }
}

impl Swatch {
    pub fn from_hex(hex: String) -> Self {
        Self { hex, weight: 1., ..Default::default() }
    }

    fn oklab(&self) -> Option<[f64; 3]> {
        if let Some(l) = self.l {
            return Some([l, self.a, self.b]);
        }
        let [l, a, b, _] = rune::hex(&self.hex)?.to_oklab();
        Some([l, a, b].map(f64::from))
    }

    fn matches_mood(&self, mood: &str) -> bool {
        let Some([l, a, b]) = self.oklab() else { return false };
        let chroma = (a * a + b * b).sqrt();
        let hue = b.atan2(a).rem_euclid(std::f64::consts::TAU);
        let warm = !(1.92..5.76).contains(&hue);
        match mood {
            "warm" => chroma >= 0.025 && warm,
            "cool" => chroma >= 0.025 && !warm,
            "dark" => l < 0.45,
            "light" => l >= 0.75,
            "vivid" => chroma >= 0.12,
            "muted" => chroma < 0.08,
            _ => false,
        }
    }
}

impl Item {
    pub fn credits(&self) -> impl Iterator<Item = (&'static str, &'static str, &Source)> {
        let via = self.source.as_ref();
        let original = self.original_source.as_ref().filter(|origin| via.is_some_and(|v| v != *origin));
        [("Via", "copy-origin", via), ("Original", "copy-original", original)]
            .into_iter()
            .filter_map(|(label, key, credit)| credit.map(|value| (label, key, value)))
    }

    pub fn lightness(&self) -> f64 {
        self.palette.first().and_then(Swatch::oklab).map_or(f64::INFINITY, |lab| lab[0])
    }

    pub fn matches_mood(&self, mood: &str) -> bool {
        self.palette.first().is_some_and(|c| c.matches_mood(mood))
    }

    pub fn aspect(&self) -> f32 {
        if self.width == 0 || self.height == 0 { 1.0 } else { self.height as f32 / self.width as f32 }
    }

    pub fn distance(&self, target: &Item) -> f32 {
        let colors = self.palette.iter().filter_map(|sw| rune::hex(&sw.hex)).map(|c| c.to_oklab()).collect::<Vec<_>>();
        let mut distance = 0.;
        let mut count = 0;
        for sample in target.palette.iter().filter_map(|sw| rune::hex(&sw.hex)) {
            let lab = sample.to_oklab();
            distance += colors.iter().map(|c| (0..3).map(|i| (c[i] - lab[i]).powi(2)).sum::<f32>()).fold(f32::INFINITY, f32::min);
            count += 1;
        }
        if count == 0 { f32::INFINITY } else { distance / count as f32 }
    }

    pub fn matches(&self, query: &str, color: Option<Color>) -> bool {
        (query.is_empty()
            || [&self.title, &self.note, &self.caption, &self.author, &self.section].iter().any(|s| s.to_lowercase().contains(query))
            || self.tags.iter().any(|t| t.to_lowercase().contains(query))
            || self.source_url.to_lowercase().contains(query))
            && color.is_none_or(|color| matches_color(&self.palette, color))
    }
}

pub fn matches_color(palette: &[Swatch], color: Color) -> bool {
    let target = color.to_oklab();
    palette.iter().filter_map(|s| rune::hex(&s.hex)).any(|c| {
        let p = c.to_oklab();
        (0..3).map(|i| (p[i] - target[i]).powi(2)).sum::<f32>() <= 0.14_f32.powi(2)
    })
}

pub fn home() -> PathBuf {
    let home =
        std::env::var_os("POUR_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".pour"));
    crate::launch_path(home)
}

pub const RESTART_SERVICE: &str =
    "An earlier version of Pour is running. Restart the local service to finish upgrading. Current work will finish first.";

fn earlier_service(version: &str) -> bool {
    fn release(version: &str) -> Option<[u32; 3]> {
        let mut fields = version.split('.');
        let mut numbers = [0; 3];
        for number in &mut numbers {
            let field = fields.next()?;
            *number = field.parse().ok()?;
            if field != number.to_string() {
                return None;
            }
        }
        fields.next().is_none().then_some(numbers)
    }
    matches!((release(version), release(env!("CARGO_PKG_VERSION"))), (Some(old), Some(current)) if old >= [0, 1, 0] && old < current)
}

fn check_service(socket: &Path) -> Result<(), String> {
    let reply = exchange(socket, &["version"]).ok_or("Couldn’t reach the local library service. Try again when it’s ready.")?;
    match reply["version"].as_str() {
        Some(env!("CARGO_PKG_VERSION")) => Ok(()),
        Some(version) if earlier_service(version) => Err(RESTART_SERVICE.into()),
        None if reply["message"] == "Unsupported socket command" => Err(RESTART_SERVICE.into()),
        _ => Err("This library service needs a different version of Pour. Check for an app update.".into()),
    }
}

pub fn connect(socket: &mut PathBuf, managed: bool, restart: bool) -> Result<(Vec<Board>, Vec<Board>), String> {
    if !managed {
        *socket = socket.canonicalize().map_err(|_| "Couldn’t reach this library. Try again when it’s ready.")?;
    }
    let socket = socket.as_path();
    if managed && restart && UnixStream::connect(socket).is_ok() && check_service(socket).is_err_and(|e| e == RESTART_SERVICE) {
        let status = call(socket, &["status"])?;
        if !status["version"].as_str().is_some_and(earlier_service) {
            return Err("Couldn’t confirm the earlier version. Please try again.".into());
        }
        crate::share::cli_result(&root(socket), &["stop"])?;
    }
    if managed && UnixStream::connect(socket).is_err() {
        let root = root(socket);
        if !root.join("pour.json").try_exists().map_err(|_| "Check access to your library folder.")? {
            if root.join("index.sqlite").exists() || root.join("boards").exists() {
                return Err("Your library is missing pour.json. Restore it before opening Pour.".into());
            }
            crate::share::cli_result(&root, &["init"])?;
        }
        let reply = crate::share::cli_result(&root, &["start"])?;
        if reply["running"] != true {
            return Err("The local library service didn’t start.".into());
        }
    }
    read_library(socket, managed)
}

pub fn read_library(socket: &Path, managed: bool) -> Result<(Vec<Board>, Vec<Board>), String> {
    if managed {
        check_service(socket)?;
    }
    load(socket).ok_or_else(|| "Couldn’t read the local library. Try again to reconnect.".into())
}

pub fn byte_size(bytes: u64) -> String {
    let mut n = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if n < 1000. || unit == "TB" {
            return if unit == "B" { format!("{bytes} B") } else { format!("{n:.1} {unit}") };
        }
        n /= 1000.;
    }
    unreachable!()
}

pub fn board_slug(name: &str) -> String {
    name.to_ascii_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join("-")
}

pub fn valid_name(name: &str) -> bool {
    name.len() <= 64 && valid_slug(name)
}

pub fn valid_slug(name: &str) -> bool {
    (1..=80).contains(&name.len())
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-_".contains(&b))
}

pub fn unsupported(error: &str) -> bool {
    matches!(
        error,
        "Unsupported socket command"
            | "Unknown board command"
            | "Use palette BOARD_OR_IMAGE [--count 5..8] [--out FILE.png]"
            | "Use palette-diff BOARD_A BOARD_B [--dry-run]"
            | "Only token exports are available over the socket"
            | "Only token and single-file exports are available over the socket"
            | "Only token, PDF and single-file exports are available over the socket"
            | "Only token, PDF, SVG and single-file exports are available over the socket"
    ) || error.starts_with("Unknown option")
        || error.starts_with("Unknown command")
}

pub fn feature_error(error: String, action: &str) -> String {
    if unsupported(&error) { format!("Update Pour and restart the daemon to {action}.") } else { error }
}

pub fn request(socket: &Path, args: &[&str]) -> Option<Value> {
    call(socket, args).ok()
}

pub fn command(socket: &Path, args: &[String]) -> Result<Value, String> {
    call(socket, &args.iter().map(String::as_str).collect::<Vec<_>>())
}

pub fn pin(socket: &Path, slug: &str, id: &str, [x, y]: [f32; 2]) -> Result<(), String> {
    let reply = call(socket, &["pin", slug, id, "--x", &x.to_string(), "--y", &y.to_string()])?;
    if reply["dry_run"] != false
        || reply["board"]["slug"] != slug
        || !reply["board"]["items"].as_array().is_some_and(|items| {
            items.iter().any(|it| it["id"] == id && it["x"].as_f64().map(|v| v as f32) == Some(x) && it["y"].as_f64().map(|v| v as f32) == Some(y))
        })
    {
        return Err("Pin position not confirmed".into());
    }
    Ok(())
}

pub const UNAVAILABLE: &str = "Library unavailable";

pub fn call(socket: &Path, args: &[&str]) -> Result<Value, String> {
    let v = exchange(socket, args).ok_or(UNAVAILABLE)?;
    if v.get("error").is_some() || (v.get("ok") == Some(&Value::Bool(false)) && args.first() != Some(&"doctor")) || v.get("code").is_some() {
        return Err(v["message"].as_str().unwrap_or("The library couldn’t complete that change").to_string());
    }
    Ok(v)
}

fn exchange(socket: &Path, args: &[&str]) -> Option<Value> {
    let mut stream = UnixStream::connect(socket).ok()?;
    let timeout = Some(Duration::from_secs(match args.first().copied().unwrap_or_default() {
        "report" => 25,
        "discover" if args.contains(&"--items") => 25,
        "starter-pack" | "public-flows" | "follow" | "repour" | "sync" | "discover" => 300,
        "save" if args.get(1) == Some(&"--from-list") => 300,
        "import" if args.windows(2).any(|pair| pair == ["--from", "pour"]) => 300,
        "save" | "pack" => 60,
        "audit" | "color" | "font" | "sample" | "theme" | "import" | "contrast" | "palette-diff" | "export" | "deck" | "digest" | "facets" => 60,
        "portfolio" | "trash" | "item" => 20,
        "board" if args.get(1) == Some(&"restore") => 20,
        "search" if args.contains(&"--save-smart") => 60,
        "board" if args.get(1) == Some(&"edit") => 60,
        "stats" | "cluster" | "related" | "tag" | "section" | "palette" | "diff" | "following" | "doctor" | "snapshot" | "flow" | "dedupe"
        | "sheet" | "styleguide" | "bundle" | "copy" => 20,
        _ => 4,
    }));
    stream.set_write_timeout(timeout).ok()?;
    stream.set_read_timeout(timeout).ok()?;
    writeln!(stream, "{}", json!({"args":args})).ok()?;
    let mut response = String::new();
    BufReader::new(stream.take(64 * 1024 * 1024)).read_line(&mut response).ok()?;
    serde_json::from_str(&response).ok()
}

pub struct Staged(pub PathBuf);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn read_json(path: &Path, limit: u64, error: &str) -> Result<Vec<u8>, String> {
    if !fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() <= limit) {
        return Err(error.into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path).map_err(|_| error)?.take(limit + 1).read_to_end(&mut bytes).map_err(|_| error)?;
    if bytes.len() as u64 > limit {
        return Err(error.into());
    }
    Ok(bytes)
}

impl Staged {
    pub fn reserve(socket: &Path, now: i64) -> Result<(Self, fs::File), String> {
        let path = root(socket).join("run").join(format!("pack-{}-{now}.json", std::process::id()));
        let path = std::path::absolute(path).map_err(|_| "Invalid library path.")?;
        let file = OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path).map_err(|_| "Couldn’t prepare the confirmed file.")?;
        Ok((Self(path), file))
    }
}

pub fn checked_root(socket: &Path) -> Option<PathBuf> {
    let mut path = match socket.canonicalize() {
        Ok(path) => path,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !socket.is_symlink() => std::path::absolute(socket).ok()?,
        Err(_) => return None,
    };
    if !path.ends_with("run/pour.sock") {
        return None;
    }
    path.pop();
    path.pop();
    Some(path)
}

pub fn root(socket: &Path) -> PathBuf {
    checked_root(socket).unwrap_or_else(|| socket.to_owned())
}

pub fn blob(socket: &Path, hash: &str, mime: &str) -> Option<PathBuf> {
    if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let root = root(socket);
    let ext = match mime {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/svg+xml" => "svg",
        "image/webp" => "webp",
        "text/html" => "html",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "font/ttf" => "ttf",
        "font/otf" => "otf",
        _ => return None,
    };
    Some(root.join("blobs").join(&hash[..2]).join(format!("{hash}.{ext}")))
}

pub fn original(socket: &Path, hash: &str, mime: &str) -> Option<Pixels> {
    let paths = [blob(socket, hash, mime)?, root(socket).join("thumbs").join(format!("{hash}_960.png"))];
    paths.into_iter().find_map(|path| {
        let bytes = std::fs::read(path).ok()?;
        let (w, h, rgba) = if mime == "image/svg+xml" && bytes.starts_with(b"<") {
            rune::image::svg_rgba(&bytes, 4096)
        } else {
            rune::image::raster_rgba_contain(&bytes, 4096, 4096, rune::image::ImageLimits::new())
        }
        .ok()?;
        Some(Pixels::from_rgba(w, h, rgba))
    })
}

pub fn thumbnail(root: &Path, owner: &str, hash: &str) -> Option<Pixels> {
    sized_thumbnail(root, owner, hash, false)
}

fn sized_thumbnail(root: &Path, owner: &str, hash: &str, large: bool) -> Option<Pixels> {
    if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let name = owner.trim_start_matches('@');
    if name.starts_with('.') || name.ends_with('.') || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
        return None;
    }
    let mut paths = [
        root.join("following").join(name).join("thumbs").join(format!("{hash}.png")),
        root.join("discover").join(name).join("thumbs").join(format!("{hash}.png")),
        root.join("thumbs").join(format!("{hash}_400.png")),
        root.join("thumbs").join(format!("{hash}_960.png")),
    ];
    if large {
        paths.swap(2, 3);
    }
    paths.into_iter().find_map(|p| {
        let data = std::fs::read(p).ok()?;
        let (w, h, bytes) = rune::image::png_rgba_bytes_srgb(&data)?;
        Some(Pixels::from_rgba(w, h, bytes))
    })
}

pub fn discovery_thumbnail(root: &Path, owner: &str, hash: &str) -> Option<Pixels> {
    let path = root.join("discover").join(owner).join("thumbs").join(format!("{hash}.png"));
    let data = read_json(&path, 8_000_000, "").ok()?;
    let (w, h, bytes) = rune::image::png_rgba_bytes_srgb(&data)?;
    Some(Pixels::from_rgba(w, h, bytes))
}

fn read_boards(root: &Path, mut v: Value, local: bool) -> Option<Vec<Board>> {
    let mut boards: Vec<Board> = serde_json::from_value(v["boards"].take()).ok()?;

    let large = local && boards.iter().flat_map(|b| &b.items).filter(|item| item.kind == "save").take(3).count() <= 2;
    for b in &mut boards {
        b.owner = b.owner.trim_start_matches('@').to_owned();
        if local && b.smart() {
            continue;
        }
        if b.items.is_empty() && !b.thumbnails.is_empty() && valid_slug(&b.owner) {
            for (index, url) in b.thumbnails.iter().take(3).enumerate() {
                let hash = url.rsplit('/').next().unwrap_or_default().trim_end_matches(".png");
                if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                    continue;
                }
                let id = if b.thumbnail_ids.is_empty() {
                    &hash[..16]
                } else if b.thumbnail_ids.len() == b.thumbnails.len() {
                    b.thumbnail_ids[index].as_str()
                } else {
                    continue;
                };
                if id.len() != 16 || !id.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) || b.items.iter().any(|it| it.id == id) {
                    continue;
                }
                let pixels = discovery_thumbnail(root, &b.owner, hash);
                let (width, height) = pixels.as_ref().map(Pixels::size).unwrap_or_default();
                b.items.push(Item {
                    pixels,
                    width,
                    height,
                    id: id.into(),
                    hash: hash.into(),
                    title: b.title.clone(),
                    tags: b.tags.clone(),
                    palette: b.palette.iter().take(5).cloned().collect(),
                    source_url: format!("{}/b/{}/", b.node_url, b.slug),
                    ..Default::default()
                });
            }
            continue;
        }
        for item in &mut b.items {
            if item.kind == "note" {
                continue;
            }
            item.pixels = sized_thumbnail(root, &b.owner, &item.hash, large && item.kind == "save");
            if (item.width == 0 || item.height == 0)
                && let Some(pixels) = &item.pixels
            {
                (item.width, item.height) = pixels.size();
            }
        }
    }
    Some(boards)
}

pub fn load(socket: &Path) -> Option<(Vec<Board>, Vec<Board>)> {
    let root = root(socket);
    let mut local = read_boards(&root, request(socket, &["board", "list"])?, true)?;
    crate::smart::resolve(&mut local, false);
    let mut network = request(socket, &["following"]).and_then(|v| read_boards(&root, v, false)).unwrap_or_default();
    for b in &mut network {
        b.following = true;
    }
    Some((local, network))
}

pub fn discover(socket: &Path, cached: bool, mut show: impl FnMut(Vec<Board>, bool)) -> Option<Vec<Board>> {
    let root = root(socket);
    let fetch = |args: &[&str]| {
        let mut boards = read_boards(&root, remote_command(socket, args).ok()?, false)?;
        for board in &mut boards {
            board.listed = true;
        }
        Some(boards)
    };
    if cached && let Some(boards) = fetch(&["discover", "--status"]) {
        show(boards, true);
    }
    let mut boards = fetch(&["discover"])?;
    show(boards.clone(), false);
    std::thread::scope(|scope| {
        let cache = scope.spawn(|| fetch(&["discover", "--cache"]));
        while !cache.is_finished() {
            std::thread::sleep(Duration::from_millis(120));
            let mut changed = false;
            for board in &mut boards {
                for item in board.items.iter_mut().take(3).filter(|it| it.pixels.is_none()) {
                    if let Some(pixels) = discovery_thumbnail(&root, &board.owner, &item.hash) {
                        (item.width, item.height) = pixels.size();
                        item.pixels = Some(pixels);
                        changed = true;
                    }
                }
            }
            if changed {
                show(boards.clone(), false);
            }
        }
        cache.join().ok().flatten()
    })
}

pub fn remote_command(socket: &Path, args: &[&str]) -> Result<Value, String> {
    if socket == home().join("run/pour.sock") { crate::share::cli_result(&root(socket), args) } else { call(socket, args) }
}
