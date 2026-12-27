pub mod flows;

use crate::{
    Pick, Pour,
    brand::*,
    gallery::Explorer,
    library::{self, Board},
    view::{field_rule, link},
};
use rune::{El, Key, Latest, TextEdit, Tx, row, text_input};
use std::{collections::HashSet, path::Path};

const UPDATE: &str = "Update Pour and its registry to search pictures.";
const OFFLINE: &str = "Can’t reach picture search. Check your connection.";
const INVALID: &str = "Couldn’t read these results. Try again.";
const CACHE_BATCH: usize = 24;
const CACHE_PASSES: usize = 5;

#[derive(Default)]
pub struct Search {
    field: TextEdit,
    pub recent: bool,
    pub request: Latest<Result<Matches, &'static str>>,
    pub results: Option<Matches>,
    pub explorer: Explorer,
    pub flows: flows::Browser,
    pub error: Option<&'static str>,
    pub revision: u64,
    open_first: bool,
    cache_passes: usize,
}

pub struct Matches {
    pub boards: Vec<Board>,
    pub picks: Vec<Pick>,
    truncated: bool,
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
    Ok(Matches { boards, picks, truncated: reply["truncated"] == true })
}

impl Matches {
    fn missing(&self) -> usize {
        self.boards.iter().flat_map(|b| &b.items).filter(|it| it.pixels.is_none()).count()
    }

    fn add_previews(&mut self, updated: &Self) -> usize {
        let mut loaded = HashSet::new();
        for board in &mut self.boards {
            let Some(fresh) = updated.boards.iter().find(|b| b.owner == board.owner && b.slug == board.slug && b.node_url == board.node_url) else {
                continue;
            };
            for item in board.items.iter_mut().filter(|it| it.pixels.is_none()) {
                if let Some(hit) = fresh.items.iter().find(|it| it.id == item.id && it.hash == item.hash && it.pixels.is_some()) {
                    item.pixels = hit.pixels.clone();
                    loaded.insert((&fresh.owner, &hit.hash));
                }
            }
        }
        loaded.len()
    }
}

fn fetch(socket: &Path, query: &str, cache: bool) -> Result<Matches, &'static str> {
    let mut args = vec!["discover", "--items", query];
    if cache {
        args.push("--cache");
    }
    let mut reply = library::remote_command(socket, &args)
        .map_err(|e| if library::unsupported(&e) || e.contains("does not support") { UPDATE } else { OFFLINE })?;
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
            item.source_url = format!("{}/b/{}/?item={}", board.node_url, board.slug, item.id);
            picks.push(Pick { remote: true, b, i });
        }
    }
    Ok(Matches { boards, picks, truncated: reply["truncated"] == true })
}

impl Search {
    pub fn has_query(&self) -> bool {
        !self.field.text.is_empty()
    }

    pub fn active(&self) -> bool {
        self.recent || self.results.is_some() || self.error.is_some() || self.request.is_busy()
    }

    fn reset(&mut self) {
        self.request.cancel();
        self.recent = false;
        self.flows.close();
        self.open_first = false;
        self.cache_passes = 0;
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
            (Some(shown), Ok(updated)) => shown.add_previews(&updated) >= CACHE_BATCH,
            (None, Ok(found)) => {
                self.results = Some(found);
                true
            }
            (None, Err(message)) => {
                self.error = Some(message);
                false
            }
            (Some(_), Err(_)) => false,
        };
        if more && self.cache_passes < CACHE_PASSES && self.results.as_ref().is_some_and(|m| m.missing() > 0) {
            self.cache_passes += 1;
            let socket = socket.to_owned();
            self.request.request(self.field.text.trim().to_owned(), move |q| fetch(&socket, &q, true));
        }
        tx.instant();
        true
    }
}

impl Pour {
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
            self.pictures.reset();
            self.restore_feed(tx);
        }
        tx.instant();
    }

    pub fn clear_pictures(&mut self, tx: &mut Tx) {
        self.edit_pictures(tx);
        self.pictures.field = TextEdit::new("");
        tx.focus("discover-search", tx.by_keys());
    }

    fn search_pictures(&mut self, tx: &mut Tx) {
        if self.pictures.request.is_busy() || self.pictures.field.text.trim().is_empty() {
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
            let socket = self.socket.clone();
            self.pictures.request.request(query.to_owned(), move |q| fetch(&socket, &q, false));
        }
        tx.instant();
    }
}

pub fn field(s: &Pour, k: Theme) -> El {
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
    let mut controls = row().center_y().gap(12.).grow(1.).min_w(0.).child(field_rule(input, s, k, "discover-search", false));
    if !search.field.text.is_empty() {
        controls = controls.child(link(k, "clear-discover-search", "Clear", false, Pour::clear_pictures));
    }
    controls = controls.child(
        link(k, "discover-submit", "Search", !search.field.text.trim().is_empty(), Pour::search_pictures)
            .disabled(search.field.text.trim().is_empty() || search.request.is_busy()),
    );
    if let Some(found) = &search.results
        && !found.picks.is_empty()
    {
        let count = found.picks.len();
        let missing = found.missing();
        let mut status = if found.truncated {
            format!("First {count} pictures")
        } else if count == 1 {
            "1 picture".into()
        } else {
            format!("{count} pictures")
        };
        if search.request.is_busy() {
            status = format!("Loading previews · {}/{count}", count - missing);
        } else if missing > 0 {
            let noun = if missing == 1 { "preview" } else { "previews" };
            status.push_str(&format!(" · {missing} {noun} unavailable"));
        }
        controls = controls.child(label(status, "caption", k.soft).key("discover-count").role("status"));
    }
    controls
}
