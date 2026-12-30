#![forbid(unsafe_code)]
mod activity;
mod art;
mod audit;
mod board;
mod brand;
mod brief;
mod cluster;
mod color;
mod commands;
mod compare;
mod curate;
mod demo;
mod diff;
mod digest;
mod discovery;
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
mod references;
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
mod update;
mod view;
use library::Board;
use rune::{App, AppHandle, AppSpec, Key, KeyEvent, TextEdit, Titlebar, Tx};
use std::{
    cell::OnceCell,
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::{Path, PathBuf},
    sync::LazyLock,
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
    Link,
    Batch,
    Tokens,
    WebImport,
    Tag,
    Move,
    Copy,
    AddStep,
}

struct DraftTargets {
    regular: (String, bool),
    link: String,
    tokens: (String, bool),
    choosing: bool,
}

type FinishedTransfer = Box<dyn FnOnce(&mut Pour) + Send>;

struct Pour {
    page: usize,
    socket: PathBuf,
    demo: bool,
    managed: bool,
    startup_error: Option<String>,
    discovering: bool,
    pictures: discovery::Search,
    transfer: Option<&'static str>,
    completed: Option<FinishedTransfer>,
    offline: bool,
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
    link: curate::LinkDraft,
    author: TextEdit,
    title: TextEdit,
    tags: TextEdit,
    bulk: Option<Vec<Pick>>,
    brief: Option<brief::Drawer>,
    undo: Option<curate::Undo>,
    undo_until: i64,
    undo_hover: bool,
    step: usize,
    editor: Option<flows::Editor>,
    caption: Option<curate::Caption>,
    note_section: TextEdit,
    dialog: Option<Dialog>,
    web_import: Option<references::Review>,
    intake: Option<curate::intake::Review>,
    draft_targets: Option<DraftTargets>,
    capture: Option<Result<(), String>>,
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
    minimap: Option<bool>,
    searching: bool,
    kind: Option<&'static str>,
    orientation: Option<&'static str>,
    show_boards: bool,
    scrolled: bool,
    lightbox: bool,
    original: Option<rune::Pixels>,
    copied: Option<(String, i64)>,
    expanded_credit: Option<String>,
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
    updates: update::Updates,
}

impl Pour {
    fn new(handle: AppHandle<Self>, mut socket: PathBuf, page: usize, scene: bool, managed: bool) -> Self {
        let mut startup_error = None;
        let (boards, network) = if scene {
            demo::library()
        } else {
            library::connect(&mut socket, managed, false).unwrap_or_else(|error| {
                startup_error = Some(error);
                Default::default()
            })
        };
        let mut app = Self {
            page,
            socket,
            handle,
            demo: scene,
            managed,
            startup_error,
            discovering: false,
            pictures: Default::default(),
            transfer: None,
            completed: None,
            offline: false,
            scene,
            boards,
            network,
            board: None,
            query: TextEdit::new(""),
            camera: TextEdit::new(""),
            min_width: TextEdit::new(""),
            promotion: Default::default(),
            draft: TextEdit::new(""),
            link: Default::default(),
            author: TextEdit::new(""),
            title: TextEdit::new(""),
            tags: TextEdit::new(""),
            bulk: None,
            brief: None,
            undo: None,
            undo_until: 0,
            undo_hover: false,
            step: 0,
            editor: None,
            caption: None,
            note_section: TextEdit::new(""),
            dialog: None,
            web_import: None,
            intake: None,
            draft_targets: None,
            capture: None,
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
            minimap: None,
            searching: false,
            kind: None,
            orientation: None,
            show_boards: false,
            scrolled: false,
            lightbox: false,
            original: None,
            copied: None,
            expanded_credit: None,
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
            message: String::new(),
            updates: Default::default(),
        };
        if page == 3 {
            app.start_mix();
        }
        app
    }

    fn replace_library(&mut self, boards: Vec<Board>, network: Vec<Board>) {
        let slug = self.board.map(|i| self.boards[i].slug.clone());
        let flow = self.current_flow().map(|(b, f)| (self.boards[b].slug.clone(), f.slug.clone()));
        let selected = self.bulk.as_ref().map(|ps| ps.iter().map(|&p| (self.group(p).slug.clone(), self.item(p).id.clone())).collect::<Vec<_>>());
        self.commands = None;
        self.share = None;
        self.brief = None;
        self.export = None;
        self.boards = boards;
        self.refresh_network(network, true);
        let inspected_match = self.selection.filter(|p| p.remote && (self.following || self.pictures.results.is_some()));
        self.board = slug.as_ref().and_then(|slug| self.boards.iter().position(|b| &b.slug == slug));
        if slug.is_some() && self.board.is_none() {
            self.wall.center();
        }
        self.wall.invalidate();
        if self.searching {
            self.sections.take();
            self.refresh_results();
        } else {
            self.clear_search();
            self.select_board(self.board);
        }
        self.close_preview();
        self.selection = inspected_match;
        if let Some(i) = flow.and_then(|(board, slug)| self.flow_index(&board, &slug)) {
            self.flow = i;
            self.step = self.step.min(self.current_flow().unwrap().1.steps.len().saturating_sub(1));
        } else {
            self.flow = 0;
            self.step = 0;
            self.editor = None;
        }
        self.bulk = selected.map(|ids| ids.into_iter().filter_map(|(slug, id)| self.pick(&slug, &id)).collect());
        self.refresh_peers();
    }

    fn retry_library(&mut self, tx: &mut Tx) {
        if self.busy {
            return;
        }
        self.busy = true;
        let (handle, mut socket, managed) = (self.handle.clone(), self.socket.clone(), self.managed);
        let restart = self.startup_error.as_deref() == Some(library::RESTART_SERVICE);
        std::thread::spawn(move || {
            let result = library::connect(&mut socket, managed, restart);
            handle.update(move |s, tx| {
                s.busy = false;
                match result {
                    Err(error) => s.startup_error = Some(error),
                    Ok((boards, network)) => {
                        s.socket = socket;
                        let recovered = s.startup_error.take().is_some();
                        s.replace_library(boards, network);
                        if s.choosing_draft_board() {
                            tx.focus("draft-refresh-boards", false);
                        } else if s.dialog == Some(Dialog::WebImport) {
                            if s.web_import.is_some() {
                                s.message.clear();
                            }
                            tx.focus(if s.web_import.is_some() { "import-cancel" } else { "import-path" }, false);
                        } else if let Some(dialog) = s.dialog {
                            if s.message.is_empty() {
                                s.message = "Reconnected. Check your draft before submitting.".into();
                            }
                            if s.intake.is_some() {
                                tx.focus("cancel-draft", false);
                            } else if matches!(dialog, Dialog::Save | Dialog::Link) {
                                tx.focus(if dialog == Dialog::Link { "link-url" } else { "save-source" }, false);
                            }
                        } else if recovered {
                            s.message.clear();
                            tx.focus(if s.searching { "search-input".into() } else { format!("tab-{}", TABS[s.page].to_lowercase()) }, false);
                        } else if s.page == 3 && !s.following {
                            s.start_mix();
                        } else {
                            s.message.clear();
                        }
                    }
                }
                tx.instant();
            });
        });
        tx.instant();
    }

    fn refresh_network(&mut self, boards: Vec<Board>, following: bool) {
        let inspecting = self.selection.filter(|p| p.remote && (!following || self.following) && !self.pictures.active()).map(|p| {
            let board = self.group(p);
            (board.owner.clone(), board.slug.clone(), board.node_url.clone(), self.item(p).id.clone(), self.item(p).hash.clone())
        });
        let mut positions = std::collections::HashMap::new();
        let mut slots = Vec::with_capacity(self.network.len());
        for board in self.network.drain(..) {
            positions.insert((board.owner.clone(), board.slug.clone()), slots.len());
            slots.push((board.following != following).then_some(board));
        }
        for board in boards {
            let i = *positions.entry((board.owner.clone(), board.slug.clone())).or_insert_with(|| {
                slots.push(None);
                slots.len() - 1
            });
            if following || slots[i].is_none() {
                slots[i] = Some(board);
            }
        }
        self.network.extend(slots.into_iter().flatten());
        if let Some((owner, slug, origin, id, hash)) = inspecting {
            self.selection = self.network.iter().enumerate().find_map(|(b, board)| {
                if board.owner != owner || board.slug != slug || board.node_url != origin {
                    return None;
                }
                board.items.iter().position(|item| item.id == id && item.hash == hash).map(|i| Pick { b, i, remote: true })
            });
            if self.selection.is_none() {
                self.share = None;
                self.close_preview();
            }
        }
        self.covers.take();
        self.discover.invalidate();
    }

    fn load_discover(&mut self) {
        if self.demo || self.discovering || self.startup_error.is_some() {
            return;
        }
        self.discovering = true;
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        let cached = !self.network.iter().any(|board| board.listed);
        std::thread::spawn(move || {
            let listings = library::discover(&socket, cached, |boards, stale| {
                handle.update(move |s, tx| {
                    s.offline = stale;
                    s.refresh_network(boards, false);
                    tx.instant();
                });
            });
            handle.update(move |s, tx| {
                s.discovering = false;
                s.offline = listings.is_none();
                if let Some(boards) = listings {
                    s.refresh_network(boards, false);
                }
                tx.instant();
            });
        });
    }

    fn go(&mut self, page: usize) {
        self.go_cached(page);
        if page == 3 && self.following {
            self.feed_color = None;
            self.covers.take();
            self.pictures.recent = !self.demo;
            self.refresh_peers();
        } else if page == 3 {
            self.start_mix();
        }
    }

    fn go_cached(&mut self, page: usize) {
        self.pictures.clear();
        self.undo = None;
        self.bulk = None;
        self.brief = None;
        self.editor = None;
        self.step = 0;
        self.commands = None;
        self.shortcuts = None;
        self.studio = None;
        self.share = None;
        self.dialog = None;
        self.intake = None;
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
        self.brief = None;
        if self.board != b {
            self.wall.center();
        }
        self.saves.take();
        self.covers.take();
        let switching_smart = self.board != b && (self.read_only() || b.is_some_and(|i| self.boards[i].smart()));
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
    fn check_capture(&mut self) {
        if !self.demo && self.capture.is_none() {
            let handle = self.handle.clone();
            std::thread::spawn(move || {
                let result = share::capture_ready();
                handle.update(move |s, tx| {
                    s.capture = Some(result);
                    tx.instant();
                });
            });
        }
    }
    fn open_dialog(&mut self, dialog: Dialog, trigger: &str) {
        if self.busy {
            return;
        }
        if matches!(dialog, Dialog::Note | Dialog::Save | Dialog::Batch | Dialog::Tokens | Dialog::Move | Dialog::Tag) && self.read_only() {
            self.message = "Smart boards are read-only. Choose an original board.".into();
            return;
        }
        self.intake = None;
        self.draft_targets = if matches!(dialog, Dialog::Note | Dialog::Save | Dialog::Link | Dialog::Batch | Dialog::Tokens) && !self.demo {
            let target = |board: Option<usize>| {
                board.map_or_else(|| ("inbox".into(), true), |i| (self.boards[i].slug.clone(), self.boards[i].private_destination()))
            };
            let regular = target(self.writable_board());
            let link = if regular.1 { regular.0.clone() } else { "inbox".into() };
            Some(DraftTargets { regular, link, tokens: target(self.token_board()), choosing: false })
        } else {
            None
        };
        if dialog == Dialog::Save {
            self.check_capture();
        }
        if dialog == Dialog::WebImport {
            if let Some(message) = self.transfer {
                self.message = message.into();
                return;
            }
            self.show_boards = false;
            self.web_import = None;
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
        self.link = Default::default();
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
            if let Some(targets) = &mut self.draft_targets
                && targets.choosing
            {
                targets.choosing = false;
                return;
            }
            self.web_import = None;
            self.intake = None;
            self.dialog = None;
            self.message.clear();
        }
    }
    fn board_created(&mut self, index: usize) {
        if self.page == 3 && self.layer_trigger == "repour-destination" {
            self.close_dialog();
        } else {
            self.go(0);
        }
        self.select_board(Some(index));
    }
    fn submit(&mut self) {
        if self.dialog == Some(Dialog::WebImport) {
            self.preview_import();
            return;
        }
        if self.dialog == Some(Dialog::SaveSearch) {
            self.save_search();
            return;
        }
        if self.dialog == Some(Dialog::Link) {
            self.save_link();
            return;
        }
        let name = self.draft.text.trim().to_string();
        if self.busy || name.is_empty() {
            return;
        }
        if matches!(self.dialog, Some(Dialog::Save | Dialog::Batch | Dialog::Tokens)) {
            self.submit_save(name, false);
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
            self.follow_creator(name, None, true);
            return;
        }
        let slug = library::board_slug(&name);
        if !library::valid_slug(&slug) {
            self.message = "Use a shorter name with letters or numbers".into();
            return;
        }
        if self.dialog == Some(Dialog::Smart) {
            self.create_smart(slug, name);
        } else if self.boards.iter().any(|b| b.slug == slug) {
            self.message = "That board name is taken. Choose another name.".into();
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
        let b = match self.destination() {
            Ok(Some(b)) => b,
            Ok(None) => {
                self.message = "Choose a board for your note.".into();
                return;
            }
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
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
            let mut args = vec!["note".into(), body, "--board".into(), slug.clone(), "--author".into(), author, "--section".into(), section];
            if self.boards[b].private_destination() {
                args.push("--require-private".into());
            }
            self.change(args, move |s| {
                s.go(0);
                s.select_board(s.boards.iter().position(|board| board.slug == slug));
                s.message = "Note saved".into();
            });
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
        if self.has_search() || self.similar.is_some() {
            self.wall.center();
        }
        self.query = TextEdit::new("");
        self.camera = TextEdit::new("");
        self.min_width = TextEdit::new("");
        self.tag = None;
        self.section = None;
        self.mood = None;
        self.kind = None;
        self.orientation = None;
        self.filter = None;
        self.refresh_results();
    }
    fn set_filter(&mut self, color: Option<String>) {
        self.filter = color;
        self.apply_filters();
    }
    fn apply_filters(&mut self) {
        self.wall.center();
        self.refresh_results();
    }
    fn refresh_results(&mut self) {
        if let Some(picks) = &mut self.bulk {
            picks.clear();
        }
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
        let target = self.item(p).clone();
        self.go(0);
        self.select_board(None);
        self.wall.center();
        let visual = target.kind == "save";
        let mut ranking = self
            .visible()
            .into_iter()
            .filter(|q| self.item(*q).id != target.id)
            .map(|q| (self.item(q).distance(&target), q))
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
        if p.remote { &self.remote_boards()[p.b] } else { &self.boards[p.b] }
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

    fn background<T: Send + 'static>(
        &mut self,
        label: &'static str,
        work: impl FnOnce(&std::path::Path) -> Result<T, String> + Send + 'static,
        done: impl FnOnce(&mut Self, &mut Tx, T, bool) + Send + 'static,
    ) {
        if self.transfer.is_some() || self.busy {
            return;
        }
        self.message.clear();
        self.transfer = Some(label);
        let (handle, socket) = (self.handle.clone(), self.socket.clone());
        std::thread::spawn(move || {
            let result = work(&socket);
            handle.update(move |s, tx| {
                s.completed = Some(Box::new(move |s| {
                    s.transfer = None;
                    s.refresh_after(move |_| result, done);
                }));
                s.finish_transfer(tx);
                tx.instant();
            });
        });
    }

    fn finish_transfer(&mut self, tx: &mut Tx) -> bool {
        if self.completed.is_none() {
            return false;
        }
        if self.busy
            || self.dialog.is_some()
            || self.studio.is_some()
            || self.commands.is_some()
            || self.share.is_some()
            || self.caption.is_some()
            || self.editor.is_some()
            || self.audit.is_some()
            || self.bulk.is_some()
            || self.shortcuts.is_some()
            || self.undo.is_some()
            || self.comparison.is_some()
            || self.show_boards
            || self.lightbox
            || self.startup_error.is_some()
        {
            tx.wake_at_unix(tx.unix_ms() + 250);
            return false;
        }
        if let Some(done) = self.completed.take() {
            done(self);
        }
        true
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
        self.busy = true;
        self.message.clear();
        let (handle, socket, managed) = (self.handle.clone(), self.socket.clone(), self.managed);
        std::thread::spawn(move || {
            let result = work(&socket);
            let data = library::read_library(&socket, managed);
            handle.update(move |s, tx| {
                tx.instant();
                s.busy = false;
                if s.dialog == Some(Dialog::SaveSearch)
                    && let Err(error) = result
                {
                    s.message = error;
                    return;
                }
                let (boards, network) = match data {
                    Ok(data) => data,
                    Err(error) => {
                        if let Ok(value) = result {
                            done(s, tx, value, false);
                        }
                        if managed {
                            s.startup_error = Some(error);
                        } else {
                            s.message = error;
                        }
                        return;
                    }
                };
                s.replace_library(boards, network);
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
        let who = self.remote_boards()[b].owner.clone();
        if self.demo {
            self.covers.take();
            for board in &mut self.network {
                if board.owner == who {
                    board.following = true;
                }
            }
        } else {
            let origin = self.remote_boards()[b].listed_origin().map(str::to_owned);
            self.follow_creator(format!("@{who}"), origin, false);
        }
    }

    fn follow_creator(&mut self, who: String, origin: Option<String>, open_feed: bool) {
        if self.busy || self.transfer.is_some() {
            return;
        }
        if open_feed {
            self.close_dialog();
        }
        let typed = open_feed.then(|| who.clone());
        self.background(
            "Following creator…",
            move |socket| {
                let args = match &origin {
                    Some(url) => vec!["follow", url, "--handle", who.trim_start_matches('@')],
                    None => vec!["follow", &who],
                };
                Ok(library::remote_command(socket, &args).and_then(|reply| {
                    reply["handle"].as_str().filter(|v| !v.is_empty()).map(str::to_owned).ok_or_else(|| "Couldn’t confirm the follow.".into())
                }))
            },
            move |s, tx, result, fresh| {
                let handle = match result {
                    Ok(handle) => handle,
                    Err(error) => {
                        if let Some(typed) = typed {
                            s.open_dialog(Dialog::Follow, "follow-node");
                            s.draft = TextEdit::new(&typed);
                        }
                        s.message = error;
                        return;
                    }
                };
                if !fresh {
                    return;
                }
                if open_feed && s.page == 3 {
                    s.show_following(tx);
                }
                s.message = format!("Following @{handle}");
            },
        );
    }

    fn writable_board(&self) -> Option<usize> {
        if self.read_only() {
            return None;
        }
        if self.demo {
            return self.board.or_else(|| self.boards.iter().position(|b| !b.smart()));
        }
        self.board
            .filter(|&i| self.page != 3 || self.boards[i].private_destination())
            .or_else(|| self.boards.iter().position(|b| b.slug == "inbox" && b.private_destination()))
    }

    fn choosing_draft_board(&self) -> bool {
        self.draft_targets.as_ref().is_some_and(|targets| targets.choosing)
    }

    fn choose_draft_board(&mut self, slug: &str) {
        let new_inbox = self.dialog == Some(Dialog::Link) && slug == "inbox" && !self.boards.iter().any(|b| b.slug == slug);
        if self.busy || !(new_inbox || self.boards.iter().any(|b| b.slug == slug && b.private_destination())) {
            return;
        }
        if let Some(targets) = &mut self.draft_targets
            && targets.choosing
        {
            match self.dialog {
                Some(Dialog::Link) => targets.link = slug.into(),
                Some(Dialog::Tokens) => targets.tokens = (slug.into(), true),
                _ => targets.regular = (slug.into(), true),
            }
            targets.choosing = false;
            self.message.clear();
        }
    }

    fn destination(&self) -> Result<Option<usize>, &'static str> {
        let tokens = self.dialog == Some(Dialog::Tokens);
        if matches!(self.dialog, Some(Dialog::Note | Dialog::Save | Dialog::Link | Dialog::Batch | Dialog::Tokens))
            && let Some(targets) = &self.draft_targets
        {
            let (slug, private) = match self.dialog {
                Some(Dialog::Link) => (&targets.link, true),
                Some(Dialog::Tokens) => (&targets.tokens.0, targets.tokens.1),
                _ => (&targets.regular.0, targets.regular.1),
            };
            return match self.boards.iter().position(|b| b.slug == *slug) {
                Some(i) if !self.boards[i].smart() && (!private || self.boards[i].private_destination()) => Ok(Some(i)),
                None if slug == "inbox" && private => Ok(None),
                _ => Err("The destination changed. Choose a private board."),
            };
        }
        if self.read_only() {
            return Err("Smart boards are read-only. Choose an original board.");
        }
        let dest = if tokens { self.token_board() } else { self.writable_board() };
        if dest.is_none() && self.boards.iter().any(|b| b.slug == "inbox") {
            return Err("Inbox isn’t a private destination. Choose a board on the Wall first.");
        }
        Ok(dest)
    }

    fn destination_name(&self) -> String {
        match self.destination() {
            Ok(Some(b)) => {
                let board = &self.boards[b];
                if self.demo || board.private_destination() { board.title.clone() } else { format!("{} · {}", board.visibility, board.title) }
            }
            Ok(None) => "Inbox".into(),
            Err(_) => "Choose a board".into(),
        }
    }
    fn already_saved(&self, b: usize, i: usize) -> bool {
        self.writable_board().is_some_and(|dest| {
            let items = &self.boards[dest].items;
            if self.demo {
                let id = format!("repour-{b}-{i}");
                return items.iter().any(|it| it.id == id);
            }
            let board = &self.remote_boards()[b];
            let key = board.items[i].published_key(board);
            items.iter().any(|it| it.repour_key() == Some(key))
        })
    }
    fn repour(&mut self, b: usize, index: Option<usize>) {
        let dest = match self.destination() {
            Ok(dest) => dest,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        if self.demo {
            let board = &self.network[b];
            let Some(target) = dest else { return };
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
            let board = &self.remote_boards()[b];
            let search = self.pictures.results.is_some();
            let revision = self.pictures.revision;
            let hash = index.filter(|_| search).map(|i| board.items[i].hash.clone());
            if search && hash.is_none() {
                return;
            }
            let owner = board.owner.trim_start_matches('@').to_owned();
            let origin =
                if self.pictures.recent { (!owner.contains('.')).then(|| board.node_url.clone()) } else { board.listed_origin().map(str::to_owned) };
            let mut reference = match &origin {
                Some(origin) => format!("{origin}/b/{}", board.slug),
                None => format!("@{owner}/{}", board.slug),
            };
            if let Some(i) = index {
                reference.push('/');
                reference.push_str(&board.items[i].id);
            }
            let slug = dest.map(|i| self.boards[i].slug.clone()).filter(|slug| slug != "inbox");
            self.background(
                "Repouring…",
                move |socket| {
                    let mut args = vec!["repour", &reference, "--require-private"];
                    if let Some(hash) = &hash {
                        args.extend(["--hash", hash]);
                    }
                    if origin.is_some() {
                        args.extend(["--handle", &owner]);
                    }
                    if let Some(slug) = &slug {
                        args.extend(["--into", slug]);
                    }
                    let reply = library::remote_command(socket, &args)?;
                    let expected = slug.as_deref().unwrap_or("inbox");
                    if reply["board"]["slug"] != expected || reply["dry_run"] != false {
                        return Err("Couldn’t confirm the repour.".into());
                    }
                    Ok((expected.to_owned(), reply["changed"] == true))
                },
                move |s, tx, (slug, changed), fresh| {
                    if !fresh {
                        return;
                    }
                    let Some(b) = s.boards.iter().position(|board| board.slug == slug) else {
                        s.message = "Couldn’t find the destination. Refresh the library.".into();
                        return;
                    };
                    if s.page == 3 && !search && revision == s.pictures.revision {
                        s.go(0);
                        s.select_board(Some(b));
                        tx.scroll_to_instant("wall-scroll", 0., 0.);
                    }
                    let name = &s.boards[b].title;
                    s.message = if changed { format!("Saved to {name}") } else { format!("Already in {name}") };
                },
            );
        }
    }
}

fn shortcuts(s: &mut Pour, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.startup_error.is_some()
        || s.pictures.flows.review.is_some()
        || tx.text_focused()
        || s.audit.is_some()
        || s.studio.is_some()
        || s.commands.is_some()
        || s.dialog.is_some()
        || s.comparison.is_some()
        || s.share.is_some()
        || s.brief.is_some()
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
    if s.updates.applying() {
        return true;
    }
    match e.key {
        Key::Command('w') => tx.close_window(),
        _ if s.startup_error.is_some() => return false,
        Key::Escape if s.pictures.flows.review.is_some() => s.close_public_flow(tx),
        _ if s.pictures.flows.review.is_some() => return false,
        Key::Escape if s.audit.is_some() => s.audit = None,
        _ if s.audit.is_some() => return false,
        Key::Escape if s.shortcuts.is_some() => s.shortcuts = None,
        _ if s.shortcuts.is_some() => return false,
        Key::Escape if s.studio.is_some() => s.dismiss_studio(tx),
        _ if s.studio.is_some() => return false,
        Key::Escape if s.commands.is_some() => s.commands = None,
        Key::Escape if s.comparison.is_some() => s.comparison = None,
        Key::Escape if s.brief.is_some() => brief::close(s, tx),
        Key::Down | Key::PageDown if s.brief.is_some() && !tx.text_focused() => tx.scroll_page("brief-scroll", 1),
        Key::Up | Key::PageUp if s.brief.is_some() && !tx.text_focused() => tx.scroll_page("brief-scroll", -1),
        _ if s.brief.is_some() => return false,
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
        Key::Escape if s.page == 3 && s.pictures.has_query() => s.clear_pictures(tx),
        Key::Escape if s.page == 3 && s.feed_color.is_some() => s.filter_feed(None, tx),
        Key::Text(ref ch) if ch == "/" && !tx.text_focused() && !s.lightbox => s.find(tx),
        Key::Command(n @ '1'..='4') if !tx.text_focused() => s.go(n as usize - '1' as usize),
        Key::Command('f') if !tx.text_focused() && !s.lightbox => s.find(tx),
        Key::Escape if s.page == 0 => s.reset(),
        _ if matches!(s.page, 0 | 3) && !tx.text_focused() => return gallery::key(s, &e.key, tx),
        _ => return false,
    }
    tx.instant();
    true
}

fn launch_path(path: impl AsRef<Path>) -> PathBuf {
    static LAUNCH_DIR: LazyLock<PathBuf> = LazyLock::new(|| std::env::current_dir().unwrap_or_default());
    LAUNCH_DIR.join(path)
}

fn prepare_inspector(run: &Path, supplied: Option<&Path>, args: &mut Vec<String>) {
    let door = run.join("window.sock");
    if supplied.is_some_and(|path| path != door)
        || std::fs::DirBuilder::new().recursive(true).mode(0o700).create(run).is_err()
        || !std::fs::symlink_metadata(run).is_ok_and(|m| m.is_dir())
        || UnixStream::connect(&door).is_ok()
        || std::env::set_current_dir(run).is_err()
    {
        return;
    }
    if supplied.is_none() {
        args.extend(["--inspect-socket".to_string(), door.display().to_string()]);
    }
}

fn main() {
    rune::set_app_id("si.wlkr.pour");
    let run = library::home().join("run");
    let mut socket = run.join("pour.sock");
    let mut page = 0;
    let mut explicit_socket = false;
    let usage = || -> ! {
        eprintln!("Expected --page wall|pinboard|flows|discover or --socket PATH");
        std::process::exit(2)
    };
    let mut given = std::env::args().skip(1);
    let mut args = vec![];
    while let Some(arg) = given.next() {
        match arg.as_str() {
            "--socket" => {
                explicit_socket = true;
                socket = given.next().unwrap_or_else(|| usage()).into();
            }
            "--inspect-socket" => {
                args.push(arg);
                args.push(launch_path(given.next().unwrap_or_else(|| usage())).display().to_string());
            }
            "--page" => {
                let name = given.next().unwrap_or_default();
                page = TABS.iter().position(|t| t.eq_ignore_ascii_case(&name)).unwrap_or_else(|| usage());
            }
            _ => args.push(arg),
        }
    }
    let scene = args.iter().any(|a| a == "--scene" || a.starts_with("--scene="));
    let tooling = rune::tooling::Args::parse_from(args.clone());
    let headless = tooling.headless();
    let managed = !headless && !scene && (!explicit_socket || socket == run.join("pour.sock"));
    if explicit_socket {
        socket = socket.canonicalize().unwrap_or_else(|_| launch_path(&socket));
    }
    if !headless {
        prepare_inspector(&run, tooling.inspect_socket.as_deref(), &mut args);
    }
    let spec = AppSpec::<Pour> {
        min_size: Some((760., 540.)),
        fonts: FONTS,
        families: ("Geist", "Geist Mono"),
        on_key: Some(keys),
        setup: Some(|s, waker| {
            s.pictures.flows.previews.set_waker(waker.clone());
            s.pictures.flows.request.set_waker(waker.clone());
            s.pictures.request.set_waker(waker);
        }),
        poll: Some(|s, now, tx| {
            s.poll_updates(tx) || s.poll_pictures(tx) || s.finish_transfer(tx) || s.poll_promotion(tx) || gallery::poll(s, now, tx)
        }),
        scenes: &[("wall", |s| s.go(0)), ("pinboard", |s| s.go(1)), ("flows", |s| s.go(2)), ("discover", |s| s.go(3))],
        ..AppSpec::without_init("Pour", (1280., 800.), view::view)
    };
    let app = App::new(spec).on_key_capture(shortcuts).args(args).titlebar(Titlebar::new(brand::shared("header", "height"))).open_inactive();
    let handle = app.handle();
    app.init(move || {
        let mut state = Pour::new(handle, socket, page, scene, managed);
        state.start_updates(managed);
        state
    })
    .run();
}
