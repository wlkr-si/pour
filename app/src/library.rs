use rune::{Color, Pixels};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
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

#[derive(Default, Clone, Deserialize)]
#[serde(default)]
pub struct Item {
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
    pub visibility: String,
    pub smart: Option<Smart>,
    pub slug: String,
    pub title: String,
    pub description: String,
    #[serde(alias = "handle")]
    pub owner: String,
    pub palette: Vec<Swatch>,
    pub thumbnails: Vec<String>,
    pub item_count: usize,
    pub tags: Vec<String>,
    pub node_url: String,
    pub cover_item_id: String,
    pub items: Vec<Item>,
    pub flows: Vec<Flow>,
    #[serde(skip)]
    pub following: bool,
}

impl Board {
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
    std::env::var_os("POUR_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".pour"))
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

pub fn call(socket: &Path, args: &[&str]) -> Result<Value, String> {
    let v = exchange(socket, args).ok_or("Library unavailable")?;
    if v.get("error").is_some() || (v.get("ok") == Some(&Value::Bool(false)) && args.first() != Some(&"doctor")) || v.get("code").is_some() {
        return Err(v["message"].as_str().unwrap_or("The library couldn’t complete that change").to_string());
    }
    Ok(v)
}

fn exchange(socket: &Path, args: &[&str]) -> Option<Value> {
    let mut stream = UnixStream::connect(socket).ok()?;
    let timeout = Some(Duration::from_secs(match args.first().copied().unwrap_or_default() {
        "starter-pack" => 300,
        "audit" | "color" | "font" | "sample" | "theme" | "import" | "contrast" | "palette-diff" | "export" | "deck" | "digest" | "facets" => 60,
        "portfolio" | "trash" | "item" => 20,
        "board" if args.get(1) == Some(&"restore") => 20,
        "save" if args.get(1) == Some(&"--from-list") => 300,
        "search" if args.contains(&"--save-smart") => 60,
        "board" if args.get(1) == Some(&"edit") => 60,
        "stats" | "cluster" | "related" | "tag" | "section" | "palette" | "diff" | "sync" | "following" | "doctor" | "snapshot" | "flow"
        | "dedupe" | "sheet" | "styleguide" | "follow" | "repour" | "discover" | "save" | "bundle" | "copy" => 20,
        _ => 4,
    }));
    stream.set_write_timeout(timeout).ok()?;
    stream.set_read_timeout(timeout).ok()?;
    writeln!(stream, "{}", json!({"args":args})).ok()?;
    let mut response = String::new();
    BufReader::new(stream.take(64 * 1024 * 1024)).read_line(&mut response).ok()?;
    serde_json::from_str(&response).ok()
}

pub fn root(socket: &Path) -> PathBuf {
    socket.parent().filter(|dir| dir.ends_with("run")).and_then(Path::parent).map(Path::to_owned).unwrap_or_else(home)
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
    if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let name = owner.trim_start_matches('@');
    if name.starts_with('.') || name.ends_with('.') || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) {
        return None;
    }
    let paths = [
        root.join("following").join(name).join("thumbs").join(format!("{hash}.png")),
        root.join("discover").join(name).join("thumbs").join(format!("{hash}.png")),
        root.join("thumbs").join(format!("{hash}_400.png")),
        root.join("thumbs").join(format!("{hash}_960.png")),
    ];
    paths.into_iter().find_map(|p| {
        let data = std::fs::read(p).ok()?;
        let (w, h, bytes) = rune::image::png_rgba_bytes_srgb(&data)?;
        Some(Pixels::from_rgba(w, h, bytes))
    })
}

pub fn load(socket: &Path, discover: bool) -> Option<(Vec<Board>, Vec<Board>, bool)> {
    let root = root(socket);
    let read = |args: &[&str]| -> Option<Vec<Board>> {
        let mut v = request(socket, args)?;
        let mut boards: Vec<Board> = serde_json::from_value(v["boards"].take()).ok()?;

        for b in &mut boards {
            b.owner = b.owner.trim_start_matches('@').to_owned();
            if args[0] == "board" && b.smart() {
                continue;
            }
            if b.items.is_empty() {
                for url in b.thumbnails.iter().take(6) {
                    let hash = url.rsplit('/').next().unwrap_or_default().trim_end_matches(".png");
                    if hash.len() != 64 || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
                        continue;
                    }
                    b.items.push(Item {
                        id: hash[..16].into(),
                        hash: hash.into(),
                        title: b.title.clone(),
                        tags: b.tags.clone(),
                        palette: b.palette.iter().take(5).cloned().collect(),
                        source_url: format!("{}/b/{}/", b.node_url, b.slug),
                        ..Default::default()
                    });
                }
            }
            for item in &mut b.items {
                if item.kind == "note" {
                    continue;
                }
                item.pixels = thumbnail(&root, &b.owner, &item.hash);
                if (item.width == 0 || item.height == 0)
                    && let Some(pixels) = &item.pixels
                {
                    (item.width, item.height) = pixels.size();
                }
            }
            if !b.thumbnails.is_empty() && b.items.iter().any(|i| i.pixels.is_some()) {
                b.items.retain(|it| it.kind == "note" || it.pixels.is_some());
            }
        }
        Some(boards)
    };
    let mut local = read(&["board", "list"])?;
    crate::smart::resolve(&mut local, false);
    let listings = discover.then(|| read(&["discover", "--cache"])).flatten();
    let mut network = read(&["following"]).unwrap_or_default();
    for b in &mut network {
        b.following = true;
    }
    let offline = discover && listings.is_none();
    if let Some(discover) = listings {
        for b in discover {
            if !network.iter().any(|a| a.owner == b.owner && a.slug == b.slug) {
                network.push(b);
            }
        }
    }
    Some((local, network, offline))
}
