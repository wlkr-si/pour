#![forbid(unsafe_code)]
mod activity;
mod art;
mod audit;
mod board;
mod brand;
mod cluster;
mod color;
mod commands;
mod compare;
mod curate;
mod demo;
mod diff;
mod digest;
mod duplicates;
mod flows;
mod font;
mod gallery;
mod health;
mod library;
mod palette;
mod peers;
mod phone;
mod portfolio;
mod profile;
mod sample;
mod screens;
mod search;
mod share;
mod smart;
mod snapshots;
mod spatial;
mod starter;
mod studio;
mod taste;
mod taxonomy;
mod trash;
mod view;
use library::Board;
use rune::{App, AppHandle, AppSpec, Key, KeyEvent, TextEdit, Titlebar, Tx};
use std::{
    cell::OnceCell,
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::PathBuf,
};

const TABS: [&str; 4] = ["Wall", "Pinboard", "Flows", "Discover"];
const MOODS: [(&str, &str); 6] = [("warm", "Warm"), ("cool", "Cool"), ("dark", "Dark"), ("light", "Light"), ("vivid", "Vivid"), ("muted", "Muted")];
const FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/geist-400.ttf"),
    include_bytes!("../assets/fonts/geist-500.ttf"),
    include_bytes!("../assets/fonts/geist-mono-400.ttf"),
];

#[derive(Clone, Copy, PartialEq)]
struct Pick {
    remote: bool,
    b: usize,
    i: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Board,
    Smart,
    SaveSearch,
    Note,
    Follow,
    Save,
    Batch,
    Tokens,
    Tag,
    Move,
    Copy,
    AddStep,
}

struct Pour {
    page: usize,
    socket: PathBuf,
    demo: bool,
    scene: bool,
    handle: AppHandle<Pour>,
    boards: Vec<Board>,
    network: Vec<Board>,
    board: Option<usize>,
    query: TextEdit,
    camera: TextEdit,
    min_width: TextEdit,
    promotion: search::Promotion,
    draft: TextEdit,
    author: TextEdit,
    title: TextEdit,
    tags: TextEdit,
    bulk: Option<Vec<Pick>>,
    undo: Option<curate::Undo>,
    undo_until: i64,
    undo_hover: bool,
    step: usize,
    editor: Option<flows::Editor>,
    caption: Option<curate::Caption>,
    note_section: TextEdit,
    dialog: Option<Dialog>,
    layer_trigger: String,
    inspector_trigger: String,
    search_trigger: String,
    field_focus: Option<&'static str>,
    dark: Option<bool>,
    commands: Option<commands::Palette>,
    audit: Option<audit::Studio>,
    shortcuts: Option<String>,
    comparison: Option<compare::Pair>,
    share: Option<share::Drawer>,
    portfolio: portfolio::Poster,
    studio: Option<studio::Studio>,
    criteria: smart::Criteria,
    sample_profile: profile::Profile,
    sample_trash: trash::Samples,
    sample_snapshots: snapshots::Samples,
    export: Option<PathBuf>,
    minimap: bool,
    searching: bool,
    kind: Option<&'static str>,
    orientation: Option<&'static str>,
    show_boards: bool,
    scrolled: bool,
    lightbox: bool,
    original: Option<rune::Pixels>,
    copied: Option<(String, i64)>,
    similar: Option<String>,
    request_id: u64,
    snap: bool,
    pin_viewport: std::cell::Cell<[f32; 2]>,
    saving_pin: Option<Pick>,
    matches: Option<Vec<(String, String)>>,
    filter: Option<String>,
    mood: Option<&'static str>,
    tag: Option<String>,
    section: Option<String>,
    selection: Option<Pick>,
    wall: gallery::Explorer,
    discover: gallery::Explorer,
    saves: OnceCell<Vec<Pick>>,
    sections: OnceCell<std::collections::BTreeSet<String>>,
    covers: OnceCell<Vec<gallery::Cover>>,
    zoom: f32,
    pan: [f32; 2],
    flow: usize,
    following: bool,
    peers: Vec<peers::Peer>,
    feed_color: Option<&'static str>,
    busy: bool,
    message: String,
}

impl Pour {
    fn new(handle: AppHandle<Self>, socket: PathBuf, page: usize, scene: bool) -> Self {
        let data = if scene { None } else { library::load(&socket, page == 3) };
        let demo = data.is_none();
        let (boards, network, offline) = data.unwrap_or_else(|| {
            let (boards, network) = demo::library();
            (boards, network, false)
        });
        Self {
            page,
            socket,
            handle,
            demo,
            scene,
            boards,
            network,
            board: None,
            query: TextEdit::new(""),
            camera: TextEdit::new(""),
            min_width: TextEdit::new(""),
            promotion: Default::default(),
            draft: TextEdit::new(""),
            author: TextEdit::new(""),
            title: TextEdit::new(""),
            tags: TextEdit::new(""),
            bulk: None,
            undo: None,
            undo_until: 0,
            undo_hover: false,
            step: 0,
            editor: None,
            caption: None,
            note_section: TextEdit::new(""),
            dialog: None,
            layer_trigger: String::new(),
            inspector_trigger: String::new(),
            search_trigger: "search-input".into(),
            field_focus: None,
            dark: None,
            commands: None,
            audit: None,
            shortcuts: None,
            comparison: None,
            share: None,
            portfolio: Default::default(),
            studio: None,
            criteria: Default::default(),
            sample_profile: profile::sample(),
            sample_trash: Default::default(),
            sample_snapshots: Default::default(),
            export: None,
            minimap: true,
            searching: false,
            kind: None,
            orientation: None,
            show_boards: false,
            scrolled: false,
            lightbox: false,
            original: None,
            copied: None,
            similar: None,
            request_id: 0,
            snap: false,
            pin_viewport: Default::default(),
            saving_pin: None,
            matches: None,
            filter: None,
            mood: None,
            tag: None,
            section: None,
            selection: None,
            wall: Default::default(),
            discover: Default::default(),
            saves: OnceCell::new(),
            sections: OnceCell::new(),
            covers: OnceCell::new(),
            zoom: 1.,
            pan: [0., 0.],
            flow: 0,
            following: false,
            peers: vec![],
            feed_color: None,
            busy: false,
            message: if offline { "Discover unavailable".into() } else { String::new() },
        }
    }
    fn go(&mut self, page: usize) {
        let entering_feed = page == 3 && self.page != 3 && !self.demo;
        self.go_cached(page);
        if entering_feed {
            self.change(vec![], |_| {});
        }
    }

    fn go_cached(&mut self, page: usize) {
        self.undo = None;
        self.bulk = None;
        self.editor = None;
        self.step = 0;
        self.commands = None;
        self.shortcuts = None;
        self.studio = None;
        self.share = None;
        self.dialog = None;
        self.show_boards = false;
        self.scrolled = false;
        self.searching = false;
        self.clear_search();
        self.close_preview();
        self.page = page;
        self.message.clear();
    }
    fn select_board(&mut self, b: Option<usize>) {
        self.undo = None;
        self.bulk = None;
        self.wall.center();
        self.saves.take();
        self.covers.take();
        let switching_smart = self.read_only() || b.is_some_and(|i| self.boards[i].smart());
        self.board = b;
        self.sections.take();
        let tagged = self.tag.take().is_some();
        if self.section.take().is_some() || tagged || self.searching || self.mood.is_some() || self.matches.is_some() || switching_smart {
            self.apply_filters();
        }
        self.selection = None;
        self.caption = None;
        self.pan = [0., 0.];
        self.zoom = 1.;
    }
    fn open_dialog(&mut self, dialog: Dialog, trigger: &str) {
        if self.busy {
            return;
        }
        if matches!(dialog, Dialog::Note | Dialog::Save | Dialog::Batch | Dialog::Tokens | Dialog::Move | Dialog::Tag) && self.read_only() {
            self.message = "Smart boards are read-only. Choose an original board.".into();
            return;
        }
        if dialog == Dialog::Smart {
            self.criteria = Default::default();
            self.show_boards = false;
        }
        if dialog == Dialog::Note && self.writable_board().is_none() {
            self.open_dialog(Dialog::Board, trigger);
            self.message = "Create a board for your note first".into();
            return;
        }
        self.undo = None;
        self.field_focus = None;
        self.draft = TextEdit::new("");
        self.title = TextEdit::new("");
        self.tags = TextEdit::new("");
        self.author = TextEdit::new("");
        self.note_section = TextEdit::new(self.section.as_deref().unwrap_or_default());
        self.message.clear();
        trigger.clone_into(&mut self.layer_trigger);
        self.dialog = Some(dialog);
        if dialog == Dialog::SaveSearch {
            self.start_promotion();
        }
    }
    fn close_dialog(&mut self) {
        if !self.busy {
            self.dialog = None;
            self.message.clear();
        }
    }
    fn board_created(&mut self, index: usize) {
        self.go(0);
        self.select_board(Some(index));
        self.show_boards = true;
    }
    fn submit(&mut self) {
        if self.dialog == Some(Dialog::SaveSearch) {
            self.save_search();
            return;
        }
        let name = self.draft.text.trim().to_string();
        if self.busy || name.is_empty() {
            return;
        }
        if matches!(self.dialog, Some(Dialog::Save | Dialog::Batch | Dialog::Tokens)) {
            self.submit_save(name);
            return;
        }
        if self.dialog == Some(Dialog::Tag) {
            self.tag_selection(&name);
            return;
        }
        if self.dialog == Some(Dialog::Note) {
            self.save_note(name);
            return;
        }
        if self.dialog == Some(Dialog::Follow) {
            self.change(vec!["follow".into(), name], |s| {
                s.dialog = None;
                s.following = true;
                s.message = "Following".into()
            });
            return;
        }
        let slug = library::board_slug(&name);
        if !library::valid_slug(&slug) {
            self.message = "Use a shorter name with letters or numbers".into();
            return;
        }
        if self.dialog == Some(Dialog::Smart) {
            self.create_smart(slug, name);
        } else if let Some(i) = self.boards.iter().position(|b| b.slug == slug) {
            self.board_created(i);
        } else if self.demo {
            self.boards.push(Board { slug, title: name, ..Default::default() });
            self.board_created(self.boards.len() - 1);
        } else {
            self.change(vec!["board".into(), "create".into(), slug.clone(), "--title".into(), name], move |s| {
                if let Some(i) = s.boards.iter().position(|b| b.slug == slug) {
                    s.board_created(i)
                } else {
                    s.message = "Couldn’t confirm board".into()
                }
            });
        }
    }
    fn save_note(&mut self, body: String) {
        let Some(b) = self.writable_board() else { return };
        let author = self.author.text.trim().to_owned();
        let section = self.note_section.text.trim().to_owned();
        if body.len() > 16384 || author.len() > 512 {
            self.message = "Use up to 16,384 bytes for the note and 512 for the author".into();
            return;
        }
        if [&body, &author, &section].iter().any(|v| v.starts_with("--")) || matches!(body.as_str(), "-V" | "-h") {
            self.message = "Choose text that doesn’t start with a command flag".into();
            return;
        }
        let slug = self.boards[b].slug.clone();
        if self.demo {
            let id = self.demo_id("note");
            self.boards[b].items.insert(0, demo::note(id, body, author, section));
            smart::resolve(&mut self.boards, true);
            self.go(0);
            self.select_board(Some(b));
        } else {
            self.change(
                vec!["note".into(), body, "--board".into(), slug.clone(), "--author".into(), author, "--section".into(), section],
                move |s| {
                    s.go(0);
                    s.select_board(s.boards.iter().position(|board| board.slug == slug));
                    s.message = "Note saved".into();
                },
            );
        }
    }
    fn set_cover(&mut self, p: Pick) {
        if self.busy || p.remote || self.group(p).smart() || self.viewing_smart_flow() {
            return;
        }
        let slug = self.group(p).slug.clone();
        let id = self.item(p).id.clone();
        if self.demo {
            self.boards[p.b].cover_item_id = id;
            return;
        }
        self.busy = true;
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        std::thread::spawn(move || {
            let reply = library::request(&socket, &["board", "cover", &slug, &id]);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                if reply.is_some_and(|v| v["board"]["cover_item_id"] == id) {
                    s.boards[p.b].cover_item_id = id;
                    s.message.clear();
                } else {
                    s.message = "Couldn’t confirm board cover".into();
                }
            });
        });
    }
    fn close_preview(&mut self) {
        self.comparison = None;
        self.lightbox = false;
        self.original = None;
    }
    fn preview(&mut self, p: Pick, trigger: &str) {
        trigger.clone_into(&mut self.layer_trigger);
        self.lightbox = true;
        self.original = None;
        self.load_original(p);
    }
    fn load_original(&self, p: Pick) {
        if self.demo || p.remote || self.item(p).kind == "note" {
            return;
        }
        let item = self.item(p);
        let (hash, mime, socket, handle) = (item.hash.clone(), item.mime.clone(), self.socket.clone(), self.handle.clone());
        std::thread::spawn(move || {
            if let Some(pixels) = library::original(&socket, &hash, &mime) {
                handle.update(move |s, tx| {
                    if s.boards.get(p.b).and_then(|board| board.items.get(p.i)).is_none_or(|it| it.hash != hash) {
                        return;
                    }
                    if let Some(pair) = &mut s.comparison
                        && let Some(i) = pair.picks.iter().position(|&q| q == p)
                    {
                        pair.originals[i] = Some(pixels);
                        tx.instant();
                    } else if s.lightbox && s.selection == Some(p) {
                        s.original = Some(pixels);
                        tx.instant();
                    }
                });
            }
        });
    }
    fn copy(&mut self, key: &str, value: String, tx: &mut Tx) {
        let until = tx.unix_ms() + brand::shared("motion", "copiedStay") as i64;
        tx.copy(value);
        self.copied = Some((key.into(), until));
        tx.wake_at_unix(until);
    }
    fn clear_search(&mut self) {
        self.query = TextEdit::new("");
        self.camera = TextEdit::new("");
        self.min_width = TextEdit::new("");
        self.tag = None;
        self.section = None;
        self.mood = None;
        self.kind = None;
        self.orientation = None;
        self.set_filter(None);
    }
    fn set_filter(&mut self, color: Option<String>) {
        self.filter = color;
        self.apply_filters();
    }
    fn apply_filters(&mut self) {
        if let Some(picks) = &mut self.bulk {
            picks.clear();
        }
        self.wall.center();
        self.saves.take();
        self.selection = None;
        self.caption = None;
        self.matches = None;
        self.similar = None;
        self.request_id += 1;
        let Ok(spec) = self.search_spec() else {
            self.matches = Some(vec![]);
            return;
        };
        if !self.demo && self.has_search() {
            let mut args = vec!["search".to_owned()];
            spec.add_rules(&mut args);
            if let Some(b) = self.board {
                args.extend(["--board".into(), self.boards[b].slug.clone()]);
            }
            self.request_results(args);
        }
    }
    fn find_similar(&mut self, p: Pick) {
        self.go(0);
        self.select_board(None);
        let target = self.item(p);
        let visual = target.kind == "save";
        let mut ranking = self
            .visible()
            .into_iter()
            .filter(|q| self.item(*q).id != target.id)
            .map(|q| (self.item(q).distance(target), q))
            .filter(|(d, _)| d.is_finite())
            .collect::<Vec<_>>();
        ranking.sort_by(|a, b| a.0.total_cmp(&b.0));
        let id = target.id.clone();
        self.similar = Some(target.title.clone());
        self.matches = Some(ranking.into_iter().map(|(_, q)| (self.group(q).slug.clone(), self.item(q).id.clone())).collect());
        if !self.demo && !p.remote && visual {
            self.request_results(vec!["similar".into(), id]);
        }
    }
    fn request_results(&self, args: Vec<String>) {
        let (handle, socket, request_id) = (self.handle.clone(), self.socket.clone(), self.request_id);
        std::thread::spawn(move || {
            let Some(v) = library::request(&socket, &args.iter().map(String::as_str).collect::<Vec<_>>()) else { return };
            let Some(results) = v["results"].as_array() else { return };
            let ids = results.iter().filter_map(|hit| Some((hit["board"].as_str()?.to_owned(), hit["item"]["id"].as_str()?.to_owned()))).collect();
            handle.update(move |s, tx| {
                if s.request_id == request_id {
                    tx.instant();
                    s.saves.take();
                    s.matches = Some(ids);
                }
            });
        });
    }
    fn saves(&self) -> &[Pick] {
        self.saves.get_or_init(|| self.visible())
    }
    fn visible(&self) -> Vec<Pick> {
        let Ok(spec) = self.search_spec() else { return vec![] };
        let q = spec.query.to_lowercase();
        let mut out = vec![];
        if let (0, Some(ids)) = (self.page, &self.matches) {
            let mut by_id = std::collections::HashMap::new();
            for (b, board) in self.boards.iter().enumerate() {
                if self.board.map_or(board.smart(), |v| v != b) {
                    continue;
                }
                for (i, item) in board.items.iter().enumerate() {
                    let slug = item.original.map_or(&board.slug, |p| &self.group(p).slug);
                    by_id.insert((slug, &item.id), Pick { b, i, remote: false });
                }
            }
            return ids.iter().filter_map(|(slug, id)| by_id.get(&(slug, id)).copied()).collect();
        }
        for (b, board) in self.boards.iter().enumerate() {
            if self.board.map_or(board.smart(), |n| n != b) {
                continue;
            }
            for (i, item) in board.items.iter().enumerate() {
                if self.page == 1 || (spec.matches(item) && (self.demo || item.matches(&q, None))) {
                    out.push(Pick { remote: false, b, i })
                }
            }
        }
        if self.demo && self.board.is_none() {
            out.sort_by_key(|p| self.item(*p).demo_order);
        }
        if self.demo && !q.is_empty() {
            let mut hits =
                out.into_iter().filter_map(|p| search::rank(self.item(p), &self.group(p).slug, &q).map(|rank| (rank, p))).collect::<Vec<_>>();
            hits.sort_by_key(|(rank, _)| std::cmp::Reverse(*rank));
            return hits.into_iter().map(|(_, p)| p).collect();
        }
        out
    }
    fn group(&self, p: Pick) -> &Board {
        if p.remote { &self.network[p.b] } else { &self.boards[p.b] }
    }
    fn item(&self, p: Pick) -> &library::Item {
        &self.group(p).items[p.i]
    }
    fn key(&self, p: Pick) -> String {
        let mut key = format!("{}-{}", self.group(p).slug, self.item(p).id);
        if self.group(p).smart()
            && let Some(source) = self.item(p).original
        {
            key.push('-');
            key.push_str(&self.group(source).slug);
        }
        key
    }
    fn open_search(&mut self, tx: &mut Tx, shortcut: bool) {
        if !self.searching {
            let trigger = tx.focused().filter(|_| shortcut && self.page == 0).unwrap_or("search-input");
            trigger.clone_into(&mut self.search_trigger);
        }
        if self.page != 0 || shortcut {
            self.go(0);
        }
        self.searching = true;
        tx.focus("search-input", tx.by_keys());
    }
    fn close_search(&mut self, tx: &mut Tx) {
        self.reset();
        tx.focus(&self.search_trigger, tx.by_keys());
    }
    fn reset(&mut self) {
        self.clear_search();
        self.searching = false;
        self.select_board(None);
    }
    fn change(&mut self, args: Vec<String>, done: impl FnOnce(&mut Self) + Send + 'static) {
        self.update_library(
            move |socket| {
                if args.is_empty() {
                    return Ok(());
                }
                library::command(socket, &args).map(|_| ())
            },
            move |s, _, ()| done(s),
        );
    }

    fn update_library<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(&std::path::Path) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Tx, T) + Send + 'static,
    ) {
        self.refresh_after(work, move |s, tx, value, fresh| {
            if fresh {
                done(s, tx, value);
            }
        });
    }

    fn refresh_after<T: Send + 'static>(
        &mut self,
        work: impl FnOnce(&std::path::Path) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Tx, T, bool) + Send + 'static,
    ) {
        if self.busy {
            return;
        }
        let discover = self.page == 3;
        self.busy = true;
        self.message.clear();
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        std::thread::spawn(move || {
            let result = work(&socket);
            let data = library::load(&socket, discover);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                if s.dialog == Some(Dialog::SaveSearch)
                    && let Err(error) = result
                {
                    s.message = error;
                    return;
                }
                let Some((boards, mut network, offline)) = data else {
                    s.message = "Couldn’t refresh the library. Check the daemon before retrying.".into();
                    if let Ok(value) = result {
                        done(s, tx, value, false);
                    }
                    return;
                };
                let slug = s.board.map(|i| s.boards[i].slug.clone());
                let flow = s.current_flow().map(|(b, f)| (s.boards[b].slug.clone(), f.slug.clone()));
                let selected = s.bulk.as_ref().map(|ps| ps.iter().map(|&p| (s.group(p).slug.clone(), s.item(p).id.clone())).collect::<Vec<_>>());
                s.commands = None;
                s.share = None;
                s.boards = boards;
                if offline {
                    for board in s.network.drain(..).filter(|b| !b.following) {
                        if !network.iter().any(|b| b.slug == board.slug && b.owner == board.owner) {
                            network.push(board);
                        }
                    }
                    s.message = "Discover unavailable".into();
                }
                s.network = network;
                s.discover.center();
                s.demo = false;
                s.clear_search();
                s.select_board(slug.and_then(|slug| s.boards.iter().position(|b| b.slug == slug)));
                s.close_preview();
                if let Some(i) = flow.and_then(|(board, slug)| s.flow_index(&board, &slug)) {
                    s.flow = i;
                    s.step = s.step.min(s.current_flow().unwrap().1.steps.len().saturating_sub(1));
                } else {
                    s.flow = 0;
                    s.step = 0;
                    s.editor = None;
                }
                s.bulk = selected.map(|ids| ids.into_iter().filter_map(|(slug, id)| s.pick(&slug, &id)).collect());
                s.refresh_peers();
                match result {
                    Ok(value) => done(s, tx, value, true),
                    Err(error) => s.message = error,
                }
            });
        });
    }
    fn save_position(&mut self, p: Pick, origin: [f32; 2], position: [f32; 2]) {
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        let slug = self.group(p).slug.clone();
        let id = self.item(p).id.clone();
        self.busy = true;
        self.saving_pin = Some(p);
        std::thread::spawn(move || {
            let response = library::pin(&socket, &slug, &id, position);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                s.saving_pin = None;
                let item = &mut s.boards[p.b].items[p.i];
                if let Err(error) = response {
                    item.x = Some(origin[0]);
                    item.y = Some(origin[1]);
                    s.message = error;
                } else if let (Some(x), Some(y)) = (item.x, item.y)
                    && [x, y] != position
                {
                    s.save_position(p, position, [x, y]);
                } else {
                    s.message.clear();
                }
            });
        });
    }
    fn follow(&mut self, b: usize) {
        let who = self.network[b].owner.clone();
        if self.demo {
            self.covers.take();
            for board in &mut self.network {
                if board.owner == who {
                    board.following = true;
                }
            }
        } else {
            let node = &self.network[b].node_url;
            self.change(vec!["follow".into(), if node.is_empty() { format!("@{who}") } else { node.clone() }], |s| s.message = "Following".into());
        }
    }
    fn writable_board(&self) -> Option<usize> {
        if self.read_only() {
            return None;
        }
        self.board
            .or_else(|| self.boards.iter().position(|b| b.slug == "inbox" && !b.smart()))
            .or_else(|| self.boards.iter().position(|b| !b.smart()))
    }
    fn already_saved(&self, b: usize, i: usize) -> bool {
        self.writable_board().is_some_and(|dest| {
            self.boards[dest].items.iter().any(|it| {
                if self.demo { it.id == format!("repour-{b}-{i}") } else { it.hash == self.network[b].items[i].hash && !it.hash.is_empty() }
            })
        })
    }
    fn repour(&mut self, b: usize, index: Option<usize>) {
        if self.read_only() {
            self.message = "Smart boards are read-only. Choose a board for this save.".into();
            return;
        }
        let Some(target) = self.writable_board() else {
            self.go(0);
            self.open_dialog(Dialog::Board, "btn-new-board");
            self.message = "Create a local board first".into();
            return;
        };
        let dest = self.boards[target].slug.clone();
        let board = &self.network[b];
        if self.demo {
            for (i, source) in board.items.iter().enumerate() {
                if index.is_some_and(|n| n != i) || self.already_saved(b, i) {
                    continue;
                }
                let mut item = source.clone();
                item.id = format!("repour-{b}-{i}");
                item.x = None;
                item.y = None;
                self.boards[target].items.push(item)
            }
            smart::resolve(&mut self.boards, true);
            self.saves.take();
            self.sections.take();
            self.covers.take();
            self.message = format!("Saved to {}", self.boards[target].title);
        } else {
            let mut reference = format!("@{}/{}", board.owner.trim_start_matches('@'), board.slug);
            if let Some(i) = index {
                reference.push('/');
                reference.push_str(&board.items[i].id);
            }
            self.change(vec!["repour".into(), reference, "--into".into(), dest], |s| s.message = "Saved to library".into());
        }
    }
}

fn shortcuts(s: &mut Pour, e: &KeyEvent, tx: &mut Tx) -> bool {
    if tx.text_focused()
        || s.audit.is_some()
        || s.studio.is_some()
        || s.commands.is_some()
        || s.dialog.is_some()
        || s.comparison.is_some()
        || s.share.is_some()
        || s.show_boards
    {
        return false;
    }
    match &e.key {
        Key::Text(ch) if (ch == "?" || (ch == "/" && e.mods.shift)) && !s.lightbox && !tx.key_repeat() => {
            if s.shortcuts.take().is_none() {
                s.shortcuts = Some(tx.focused().unwrap_or("btn-command").to_owned());
            }
        }
        _ if s.shortcuts.is_some() => return false,
        _ if s.page == 1 && !s.lightbox && s.caption.is_none() && !s.searching && s.pin_key(e, tx) => {}
        Key::Left | Key::Right if s.lightbox => return gallery::key(s, &e.key, tx),
        Key::Text(ch)
            if ch == " "
                && e.mods == rune::Mods::NONE
                && s.selection.is_some()
                && (s.lightbox || tx.focused().is_none_or(|key| key == s.inspector_trigger)) =>
        {
            if !tx.key_repeat() {
                if s.lightbox {
                    s.close_preview();
                } else if let Some(p) = s.selection {
                    s.preview(p, tx.focused().unwrap_or("btn-lightbox"));
                }
            }
        }
        Key::Command('s') if e.mods.shift && !e.mods.alt && !s.lightbox && s.active_board().is_some_and(|i| !s.boards[i].smart()) => {
            s.open_snapshots(tx.focused().unwrap_or(if s.searching { "search-input" } else { "btn-command" }));
        }
        _ => return false,
    }
    tx.instant();
    true
}

fn keys(s: &mut Pour, e: &KeyEvent, tx: &mut Tx) -> bool {
    match e.key {
        Key::Command('w') => tx.close_window(),
        Key::Escape if s.audit.is_some() => s.audit = None,
        _ if s.audit.is_some() => return false,
        Key::Escape if s.shortcuts.is_some() => s.shortcuts = None,
        _ if s.shortcuts.is_some() => return false,
        Key::Escape if s.studio.is_some() => s.dismiss_studio(tx),
        _ if s.studio.is_some() => return false,
        Key::Escape if s.commands.is_some() => s.commands = None,
        Key::Escape if s.comparison.is_some() => s.comparison = None,
        Key::Escape if s.share.is_some() => s.share = None,
        Key::Escape if s.dialog.is_some() => s.close_dialog(),
        Key::Escape if s.lightbox => s.close_preview(),
        _ if s.dialog.is_some() || s.commands.is_some() || s.comparison.is_some() || s.share.is_some() => return false,
        Key::Command('k') if !s.lightbox => s.open_commands(tx),
        Key::Escape if s.show_boards => s.show_boards = false,
        Key::Escape if s.bulk.is_some() => s.clear_bulk(),
        Key::Escape if s.caption.is_some() => s.cancel_caption(tx),
        Key::Escape if s.editor.is_some() => {
            s.editor = None;
            tx.focus("btn-edit-step", true);
        }
        Key::Escape if s.selection.is_some() => s.close_inspector(tx),
        Key::Escape if s.searching => s.close_search(tx),
        Key::Escape if s.page == 3 && s.feed_color.is_some() => s.filter_feed(None, tx),
        Key::Text(ref ch) if ch == "/" && !tx.text_focused() && !s.lightbox => s.open_search(tx, true),
        Key::Command(n @ '1'..='4') if !tx.text_focused() => s.go(n as usize - '1' as usize),
        Key::Command('f') if !tx.text_focused() && !s.lightbox => s.open_search(tx, true),
        Key::Escape if s.page == 0 => s.reset(),
        _ if matches!(s.page, 0 | 3) && !tx.text_focused() => return gallery::key(s, &e.key, tx),
        _ => return false,
    }
    tx.instant();
    true
}

fn main() {
    rune::set_app_id("si.wlkr.pour");
    let run = library::home().join("run");
    let mut socket = run.join("pour.sock");
    let mut page = 0;
    let usage = || -> ! {
        eprintln!("Expected --page wall|pinboard|flows|discover or --socket PATH");
        std::process::exit(2)
    };
    let mut given = std::env::args().skip(1);
    let mut args = vec![];
    while let Some(arg) = given.next() {
        match arg.as_str() {
            "--socket" => socket = given.next().unwrap_or_else(|| usage()).into(),
            "--page" => {
                let name = given.next().unwrap_or_default();
                page = TABS.iter().position(|t| t.eq_ignore_ascii_case(&name)).unwrap_or_else(|| usage());
            }
            _ => args.push(arg),
        }
    }
    let scene = args.iter().any(|a| a == "--scene" || a.starts_with("--scene="));
    if !args.iter().any(|a| a.starts_with("--inspect-socket")) && !rune::tooling::Args::parse_from(args.clone()).headless() {
        let door = run.join("window.sock");
        if std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&run).is_ok() && UnixStream::connect(&door).is_err() {
            args.extend(["--inspect-socket".to_string(), door.display().to_string()]);
        }
    }
    let spec = AppSpec::<Pour> {
        min_size: Some((760., 540.)),
        fonts: FONTS,
        families: ("Geist", "Geist Mono"),
        on_key: Some(keys),
        poll: Some(|s, now, tx| s.poll_promotion(tx) || gallery::poll(s, now, tx)),
        scenes: &[("wall", |s| s.go(0)), ("pinboard", |s| s.go(1)), ("flows", |s| s.go(2)), ("discover", |s| s.go(3))],
        ..AppSpec::without_init("Pour", (1280., 800.), view::view)
    };
    let app = App::new(spec).on_key_capture(shortcuts).args(args).titlebar(Titlebar::new(brand::shared("header", "height"))).open_inactive();
    let handle = app.handle();
    app.init(move || Pour::new(handle, socket, page, scene)).run();
}
