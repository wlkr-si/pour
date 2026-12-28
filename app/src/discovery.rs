pub mod flows;
pub mod report;

use crate::{
    Pick, Pour,
    brand::*,
    gallery::Explorer,
    library::{self, Board},
    view::{field_rule, link, radio},
};
use rune::{El, Key, Latest, TextEdit, Tx, row, text_input};
use std::path::Path;

const UPDATE: &str = "Update Pour and its registry to search pictures.";
const OFFLINE: &str = "Can’t reach picture search. Check your connection.";
const INVALID: &str = "Couldn’t read these results. Try again.";
const CACHE_PASSES: usize = 6;

#[derive(Default)]
pub struct Search {
    field: TextEdit,
    page: Option<Browse>,
    previous: Option<Browse>,
    pub report: Option<report::Form>,
    general: bool,
    pub recent: bool,
    pub request: Latest<Result<Matches, &'static str>>,
    pub results: Option<Matches>,
    pub explorer: Explorer,
    pub flows: flows::Browser,
    pub error: Option<&'static str>,
    pub revision: u64,
    open_first: bool,
    cache_passes: usize,
    cache_stalled: bool,
}

pub struct Matches {
    pub boards: Vec<Board>,
    pub picks: Vec<Pick>,
    truncated: bool,
    offline: bool,
    total: usize,
}

#[derive(serde::Deserialize)]
struct RecentPicture {
    handle: String,
    node_url: String,
    board_slug: String,
    board_title: String,
    item: library::Item,
}

fn recent(socket: &Path) -> Result<Matches, &'static str> {
    let mut reply = library::call(socket, &["following", "--recent"])
        .map_err(|e| if library::unsupported(&e) { "Update Pour to see recent pictures." } else { "Couldn’t read cached pictures." })?;
    let rows: Vec<RecentPicture> = serde_json::from_value(reply["items"].take()).map_err(|_| INVALID)?;
    let root = library::root(socket);
    let mut boards = Vec::with_capacity(rows.len());
    let mut picks = Vec::with_capacity(rows.len());
    for RecentPicture { handle, node_url, board_slug, board_title, mut item } in rows {
        item.pixels = library::thumbnail(&root, &handle, &item.hash);
        if item.title.trim().is_empty() {
            item.title = if item.caption.trim().is_empty() { board_title.clone() } else { item.caption.clone() };
        }
        if item.source_url.is_empty() {
            item.source_url = format!("{node_url}/b/{board_slug}/?item={}", item.id);
        }
        picks.push(Pick { remote: true, b: boards.len(), i: 0 });
        boards.push(Board {
            owner: handle,
            node_url,
            slug: board_slug,
            title: board_title,
            items: vec![item],
            following: true,
            ..Default::default()
        });
    }
    Ok(Matches { total: picks.len(), boards, picks, offline: false, truncated: reply["truncated"] == true })
}

impl Matches {
    fn missing(&self) -> usize {
        self.boards.iter().flat_map(|b| &b.items).filter(|it| it.pixels.is_none()).count()
    }

    fn add_previews(&mut self, updated: &Self) -> bool {
        let mut loaded = false;
        for board in &mut self.boards {
            let Some(fresh) = updated.boards.iter().find(|b| b.owner == board.owner && b.slug == board.slug && b.node_url == board.node_url) else {
                continue;
            };
            for item in board.items.iter_mut().filter(|it| it.pixels.is_none()) {
                if let Some(hit) = fresh.items.iter().find(|it| it.id == item.id && it.hash == item.hash && it.pixels.is_some()) {
                    item.pixels = hit.pixels.clone();
                    loaded = true;
                }
            }
        }
        loaded
    }
}

#[derive(Clone)]
struct Browse {
    query: String,
    like: String,
    title: String,
    seed: String,
    page: usize,
    personal: bool,
}

impl Browse {
    fn fresh(personal: bool) -> Self {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
        Self { query: String::new(), like: String::new(), title: String::new(), seed: format!("{:x}", now.as_nanos()), page: 1, personal }
    }
}

fn fetch(socket: &Path, page: &Browse, cache: bool) -> Result<Matches, &'static str> {
    let number = page.page.to_string();
    let mut args = vec!["discover", "--items", "--page", &number];
    if !page.query.is_empty() {
        args.push(&page.query);
    } else if !page.like.is_empty() {
        args.extend(["--like", page.like.as_str()]);
    } else {
        args.extend(["--seed", page.seed.as_str()]);
        if page.personal && !cache {
            args.push("--personal");
        }
    }
    if cache {
        args.push("--cache");
    }
    let mut reply = match library::remote_command(socket, &args) {
        Ok(data) => data,
        Err(e) if library::unsupported(&e) || e.contains("does not support") => return Err(UPDATE),
        Err(_) if !cache && page.page == 1 && page.query.is_empty() && page.like.is_empty() => {
            library::remote_command(socket, &["discover", "--items", "--status"]).map_err(|_| OFFLINE)?
        }
        Err(_) => return Err(OFFLINE),
    };
    if reply["item_search"] != true {
        return Err(UPDATE);
    }
    let root = library::root(socket);
    let mut boards: Vec<Board> = serde_json::from_value(reply["boards"].take()).map_err(|_| INVALID)?;
    let mut picks = Vec::new();
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    for (b, board) in boards.iter_mut().enumerate() {
        board.owner = board.owner.trim_start_matches('@').to_owned();
        board.listed = true;
        if !library::valid_slug(&board.owner) || !library::valid_slug(&board.slug) || board.node_url.is_empty() || board.items.is_empty() {
            return Err(INVALID);
        }
        for (i, item) in board.items.iter_mut().enumerate() {
            if item.kind != "save" || !hex(&item.id, 16) || !hex(&item.hash, 64) || picks.len() == 100 {
                return Err(INVALID);
            }
            item.pixels = library::discovery_thumbnail(&root, &board.owner, &item.hash);
            if item.title.trim().is_empty() {
                item.title = if item.caption.trim().is_empty() { board.title.clone() } else { item.caption.clone() };
            }
            if item.source_url.is_empty() {
                item.source_url = format!("{}/b/{}/?item={}", board.node_url, board.slug, item.id);
            }
            picks.push(Pick { remote: true, b, i });
        }
    }
    let total = reply["total"].as_u64().ok_or(INVALID)? as usize;
    picks.sort_by_key(|p| boards[p.b].items[p.i].rank.unwrap_or(usize::MAX));
    Ok(Matches { boards, picks, total, offline: reply["offline"] == true, truncated: reply["truncated"] == true })
}

impl Search {
    pub fn has_query(&self) -> bool {
        !self.field.text.is_empty() || self.page.as_ref().is_some_and(|p| !p.like.is_empty())
    }

    pub fn active(&self) -> bool {
        self.recent || self.results.is_some() || self.error.is_some() || self.request.is_busy()
    }

    fn reset(&mut self) {
        self.request.cancel();
        self.recent = false;
        self.page = None;
        self.previous = None;
        self.report = None;
        self.flows.close();
        self.open_first = false;
        self.cache_passes = 0;
        self.cache_stalled = false;
        self.revision += 1;
        self.results = None;
        self.error = None;
        self.explorer = Explorer::default();
    }

    pub fn clear(&mut self) {
        self.reset();
        self.field = TextEdit::new("");
    }

    pub fn cache_summary(&self) -> String {
        let Some(found) = &self.results else { return String::new() };
        let n = found.picks.len();
        if n == 0 {
            return String::new();
        }
        let missing = found.missing();
        let noun = if n == 1 { "picture" } else { "pictures" };
        let prefix = if found.truncated { "Latest " } else { "" };
        if missing == 0 {
            format!("{prefix}{n} {noun} · Previews available offline")
        } else {
            format!("{prefix}{n} {noun} · {} of {n} previews available offline", n - missing)
        }
    }

    pub fn status(&self) -> Option<&'static str> {
        if let Some(message) = self.error
            && (!self.recent || self.results.as_ref().is_none_or(|m| m.picks.is_empty()))
        {
            return Some(message);
        }
        if self.request.is_busy() && self.results.is_none() {
            return Some(if self.recent { "Reading cached pictures…" } else { "Searching public pictures…" });
        }
        self.results.as_ref().filter(|m| m.picks.is_empty()).map(|m| {
            if self.recent {
                "No cached pictures yet."
            } else if m.truncated {
                "No matches in the pictures searched."
            } else {
                "No matching pictures."
            }
        })
    }

    fn poll(&mut self, socket: &Path, tx: &mut Tx) -> bool {
        let Some(result) = self.request.take() else { return false };
        let more = match (&mut self.results, result) {
            (Some(shown), update) => {
                let progress = update.is_ok_and(|updated| shown.add_previews(&updated));
                let retry = progress || !self.cache_stalled;
                self.cache_stalled = !progress;
                retry
            }
            (None, Ok(found)) => {
                self.results = Some(found);
                true
            }
            (None, Err(message)) => {
                self.error = Some(message);
                false
            }
        };
        if more && self.cache_passes < CACHE_PASSES && self.results.as_ref().is_some_and(|m| !m.offline && m.missing() > 0) {
            self.cache_passes += 1;
            let socket = socket.to_owned();
            if let Some(page) = self.page.clone() {
                self.request.request(page, move |q| fetch(&socket, &q, true));
            }
        }
        tx.instant();
        true
    }
}

impl Pour {
    pub fn start_mix(&mut self) {
        if self.demo || self.following || self.startup_error.is_some() {
            return;
        }
        self.pictures.clear();
        self.request_pictures(Browse::fresh(!self.pictures.general));
    }

    fn request_pictures(&mut self, page: Browse) {
        let socket = self.socket.clone();
        self.pictures.page = Some(page.clone());
        self.pictures.request.request(page, move |p| fetch(&socket, &p, false));
    }

    fn navigate_pictures(&mut self, page: Browse, previous: Option<Browse>, tx: &mut Tx) {
        self.selection = None;
        self.close_preview();
        self.scrolled = false;
        self.message.clear();
        let list = self.pictures.explorer.list;
        self.pictures.clear();
        self.pictures.explorer.list = list;
        self.pictures.field = TextEdit::new(&page.query);
        self.pictures.previous = previous;
        self.request_pictures(page);
        tx.scroll_to_instant("discover-results", 0., 0.);
        tx.instant();
    }

    pub fn related_pictures(&mut self, pick: Pick, tx: &mut Tx) {
        let item = self.item(pick);
        let page = Browse { like: item.hash.clone(), title: item.title.clone(), ..Browse::fresh(false) };
        let previous = self.pictures.previous.clone().or_else(|| self.pictures.page.clone());
        self.following = false;
        self.navigate_pictures(page, previous, tx);
        tx.focus("discover-back", tx.by_keys());
    }

    fn turn_pictures(&mut self, forward: bool, tx: &mut Tx) {
        if let Some(mut page) = self.pictures.page.clone() {
            page.page = if forward { page.page + 1 } else { page.page.saturating_sub(1).max(1) };
            self.navigate_pictures(page, self.pictures.previous.clone(), tx);
        }
    }

    pub fn load_recent(&mut self) {
        self.pictures.error = None;
        self.pictures.request.request(self.socket.clone(), |socket| recent(&socket));
    }

    fn poll_recent(&mut self, tx: &mut Tx) -> bool {
        let Some(result) = self.pictures.request.take() else { return false };
        match result {
            Ok(found) => {
                let selected = self.selection.filter(|p| p.remote).and_then(|p| {
                    let board = self.group(p);
                    let key = self.item(p).published_key(board);
                    found.picks.iter().copied().find(|q| {
                        let next = &found.boards[q.b];
                        next.owner == board.owner && next.items[q.i].published_key(next) == key
                    })
                });
                if self.selection.is_some() && selected.is_none() {
                    self.close_preview();
                    tx.focus("following-latest", false);
                }
                self.selection = selected;
                self.pictures.results = Some(found);
                self.pictures.explorer.invalidate();
                self.restore_picture_focus(tx);
            }
            Err(message) => self.pictures.error = Some(message),
        }
        tx.instant();
        true
    }

    pub fn poll_pictures(&mut self, tx: &mut Tx) -> bool {
        if self.pictures.flows.poll(&self.socket, tx) {
            return true;
        }
        if self.pictures.recent {
            return self.poll_recent(tx);
        }
        if !self.pictures.poll(&self.socket, tx) {
            return false;
        }
        if let Some(found) = &self.pictures.results {
            self.offline = found.offline;
        }
        if self.pictures.error == Some(OFFLINE) && self.pictures.page.as_ref().is_some_and(|p| p.query.is_empty() && p.like.is_empty()) {
            self.pictures.clear();
            self.offline = true;
            self.restore_feed(tx);
            self.load_discover();
        }
        if std::mem::take(&mut self.pictures.open_first) && tx.focused() == Some("discover-search") {
            self.inspect_first_match(tx);
        }
        true
    }

    pub fn find(&mut self, tx: &mut Tx) {
        if self.page == 3 && !self.following && !self.demo {
            tx.focus("discover-search", true);
        } else {
            self.open_search(tx, true);
        }
    }

    pub fn remote_boards(&self) -> &[Board] {
        self.pictures.results.as_ref().map_or(&self.network, |m| &m.boards)
    }

    fn edit_pictures(&mut self, tx: &mut Tx) {
        if self.pictures.active() {
            self.selection = None;
            self.close_preview();
            self.pictures.report = None;
            self.pictures.open_first = false;
            if self.pictures.error.is_some() {
                self.pictures.reset();
            }
        }
        tx.instant();
    }

    pub fn clear_pictures(&mut self, tx: &mut Tx) {
        let previous = self.pictures.previous.clone().unwrap_or_else(|| Browse::fresh(!self.pictures.general));
        self.navigate_pictures(previous, None, tx);
        tx.focus("discover-search", tx.by_keys());
    }

    fn search_pictures(&mut self, tx: &mut Tx) {
        if self.pictures.field.text.trim().is_empty() {
            return;
        }
        self.selection = None;
        self.close_preview();
        self.pictures.reset();
        self.message.clear();
        self.scrolled = false;
        let query = self.pictures.field.text.trim();
        if query.len() > 256 || query.split_whitespace().count() > 16 {
            self.pictures.error = Some("Use up to 16 words and 256 bytes.");
        } else if query.contains('\0') || query.starts_with("--") || matches!(query, "-h" | "-V") {
            self.pictures.error = Some("Start your search with a word.");
        } else {
            let page = Browse { query: query.to_owned(), ..Browse::fresh(false) };
            self.request_pictures(page);
        }
        tx.instant();
    }
}

pub fn field(s: &Pour, k: Theme, width: f32) -> El {
    let search = &s.pictures;
    let input = text_input(&search.field, font("body"))
        .key("discover-search")
        .label("Search public pictures")
        .single_line()
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder("Search public pictures", k.soft)
        .on_edit(|s: &mut Pour| &mut s.pictures.field)
        .on_input_change(Pour::edit_pictures)
        .on_submit(Pour::search_pictures)
        .on_key_preview(|s: &mut Pour, event, tx| {
            if event.key == Key::Down {
                if s.pictures.request.is_busy() && s.pictures.results.is_none() {
                    s.pictures.open_first = true;
                    return true;
                }
                return s.inspect_first_match(tx);
            }
            if event.key == Key::Escape {
                if s.selection.is_some() {
                    s.close_inspector(tx);
                } else {
                    s.clear_pictures(tx);
                    tx.focus("feed-community", true);
                }
                return true;
            }
            false
        })
        .min_w(0.)
        .grow(1.)
        .h(32.)
        .pt(6.);
    let compact = width < 1050.;
    let images = search.active();
    let mut controls = row().center_y().gap(if compact { 9. } else { 16. }).grow(1.).min_w(0.);
    let nearby = search.page.as_ref().filter(|p| !p.like.is_empty());
    if let Some(page) = nearby {
        controls = controls.child(link(k, "discover-back", "‹ Back", true, Pour::clear_pictures)).child(
            label(format!("More like {}", page.title), "label", k.ink).key("discover-anchor").min_w(0.).truncate().max_w(if compact {
                150.
            } else {
                280.
            }),
        );
    } else {
        let modes = row()
            .center_y()
            .gap(4.)
            .child(radio(k, "discover-images", "Images", images, |s, tx| {
                if !s.pictures.active() {
                    s.filter_feed(None, tx);
                    s.start_mix();
                }
            }))
            .child(radio(k, "discover-boards", "Boards", !images, |s, tx| {
                s.filter_feed(None, tx);
                s.close_preview();
                s.load_discover();
            }));
        controls = controls.child(modes);
    }
    if images && !search.has_query() {
        controls = controls.child(link(
            k,
            "discover-new-mix",
            if search.results.as_ref().is_some_and(|f| f.offline) { "Retry" } else { "New mix" },
            false,
            |s, tx| {
                s.navigate_pictures(Browse::fresh(!s.pictures.general), None, tx);
            },
        ));
        if !s.boards.iter().all(|b| b.items.is_empty()) || !s.peers.is_empty() {
            controls = controls.child(
                link(k, "discover-personal", if search.general { "All" } else { "For you" }, !search.general, |s, tx| {
                    s.pictures.general = !s.pictures.general;
                    let mut page = s.pictures.page.clone().unwrap_or_else(|| Browse::fresh(false));
                    page.personal = !s.pictures.general;
                    s.navigate_pictures(page, None, tx);
                })
                .a11y_selected(!search.general)
                .label("Use saves and follows on this Mac to order images"),
            );
        }
    }
    controls = controls.child(field_rule(input, s, k, "discover-search", false));
    if !search.field.text.is_empty() {
        controls = controls.child(link(k, "clear-discover-search", "Clear", false, Pour::clear_pictures));
    }
    {
        controls = controls.child(
            link(k, "discover-submit", "Search", !search.field.text.trim().is_empty(), Pour::search_pictures)
                .disabled(search.field.text.trim().is_empty()),
        );
    }
    if let (Some(found), Some(page)) = (&search.results, &search.page) {
        let count = found.picks.len();
        let missing = found.missing();
        let first = 100 * (page.page - 1);
        let last = first + count;
        let status = if found.offline {
            format!("Offline · {} of {count}", count - missing)
        } else if count == 0 {
            String::new()
        } else if search.request.is_busy() && missing > 0 {
            format!("{} / {count} loaded", count - missing)
        } else if missing > 0 {
            format!("{missing} unavailable")
        } else if found.total <= 100 {
            format!("{count} picture{}", if count == 1 { "" } else { "s" })
        } else {
            format!("{}–{last} of {}", first + 1, found.total)
        };
        controls = controls.child(label(status, "caption", k.soft).key("discover-count").role("status"));
        if found.total > 100 || page.page > 1 {
            controls = controls.child(
                row()
                    .center_y()
                    .gap(6.)
                    .child(
                        link(k, "discover-previous", "←", page.page > 1, |s, tx| s.turn_pictures(false, tx))
                            .label("Previous pictures")
                            .disabled(page.page <= 1),
                    )
                    .child(
                        link(k, "discover-next", "→", last < found.total, |s, tx| s.turn_pictures(true, tx))
                            .label("Next pictures")
                            .disabled(last >= found.total),
                    ),
            );
        }
    }
    controls
}
