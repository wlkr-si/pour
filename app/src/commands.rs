use crate::{
    Dialog, MOODS, Pour, TABS,
    brand::*,
    screens,
    view::{action, link},
};
use rune::{El, GrowthSpec, Key, ScrollSpec, TextEdit, Tx, col, row, text_input};

#[derive(Clone, Copy)]
enum Command {
    View(usize),
    New(Dialog),
    Board(usize),
    Flow(usize),
    Section(usize),
    Mood(&'static str),
    Select,
    Layout,
    Center,
    Zoom(u16),
    Minimap,
    Theme,
    Share,
    EditBoard,
    Taxonomy,
    Palette,
    UiTheme,
    Color,
    Font,
    Sample,
    Audit,
    Taste,
    Digest,
    Cluster,
    Harmonies,
    Shortcuts,
    Profile,
    Snapshots,
    Duplicates,
    Diff,
    Health,
    Updates,
    Activity,
    Trash,
    Starter,
    Refresh,
}

struct Choice {
    key: String,
    name: String,
    detail: String,
    terms: String,
    command: Command,
}

pub struct Palette {
    input: TextEdit,
    choices: Vec<Choice>,
    results: Vec<usize>,
    active: usize,
    trigger: String,
}

fn score(query: &str, words: &str) -> Option<usize> {
    if let Some(pos) = words.find(query) {
        return Some(pos);
    }
    let mut chars = words.chars().enumerate();
    let mut weight = 100;
    let mut last = None;
    for c in query.chars().filter(|c| !c.is_whitespace()) {
        let (pos, _) = chars.find(|&(_, ch)| c == ch)?;
        weight += match last {
            Some(prev) if pos == prev + 1 => 0,
            Some(prev) => pos - prev + 4,
            None => pos,
        };
        last = Some(pos);
    }
    Some(weight)
}

impl Palette {
    fn filter(&mut self, tx: &mut Tx) {
        let query = self.input.text.trim().to_lowercase();
        let mut ranked: Vec<_> = self
            .choices
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let rank = score(&query, &c.terms)?;
                let rank =
                    if let Command::View(tab) = c.command { rank.min(score(&query, &TABS[tab].to_lowercase()).unwrap_or(usize::MAX)) } else { rank };
                Some((rank, i))
            })
            .collect();
        ranked.sort_unstable();
        self.results = ranked.into_iter().map(|(_, i)| i).collect();
        self.active = 0;
        tx.scroll_to_instant("cmd-results", 0., 0.);
        tx.instant();
    }

    fn choice(&self, n: usize) -> &Choice {
        &self.choices[self.results[n]]
    }
}

impl Pour {
    pub fn open_commands(&mut self, tx: &mut Tx) {
        self.show_boards = false;
        let mut choices = vec![];
        let mut add = |key: String, name: &str, detail: &str, command| {
            choices.push(Choice { key, name: name.into(), detail: detail.into(), terms: format!("{name} {detail}").to_lowercase(), command });
        };
        for (n, name) in TABS.iter().enumerate() {
            add(format!("cmd-{}", name.to_lowercase()), &format!("Switch to {name}"), "View", Command::View(n));
        }
        if self.has_search() {
            add("cmd-save-smart".into(), "Save as smart board", "Current search", Command::New(Dialog::SaveSearch));
        }
        if self.caption.is_none() {
            add("cmd-new-save".into(), "New save", "File, URL, batch list or tokens", Command::New(Dialog::Save));
            if !self.demo {
                add("cmd-new-link".into(), "Save a link", "Private bookmark · No download", Command::New(Dialog::Link));
            }
        }
        if !self.demo {
            add("cmd-import-web".into(), "Import from web", "Saved · pour-references.json", Command::New(Dialog::WebImport));
        }
        add("cmd-select-mode".into(), if self.bulk.is_some() { "Exit Select mode" } else { "Select mode" }, "Wall", Command::Select);
        add("cmd-new-board".into(), "New board", "Create", Command::New(Dialog::Board));
        if let Some(b) = self.editable_board() {
            add("cmd-edit-board".into(), "Edit board", &self.boards[b].title, Command::EditBoard);
        }
        add("cmd-smart-board".into(), "+ Smart board", "Create", Command::New(Dialog::Smart));
        add("cmd-taxonomy".into(), "Manage tags & sections", "Library", Command::Taxonomy);
        add("cmd-audit".into(), "Board audit", "Accessibility and design", Command::Audit);
        add("cmd-palette-studio".into(), "Palette studio", "Board", Command::Palette);
        add("cmd-ui-theme".into(), "UI theme", "Palette studio", Command::UiTheme);
        add("cmd-inspect-color".into(), "Inspect color", "Hex, RGB or HSL", Command::Color);
        add("cmd-sample-image".into(), "Sample image", "PNG, JPEG, WebP or GIF", Command::Sample);
        add("cmd-inspect-font".into(), "Inspect font", "TTF or OTF", Command::Font);
        add("cmd-taste".into(), "Library taste", "Stats and facets", Command::Taste);
        add("cmd-digest".into(), "Weekly digest", "Library", Command::Digest);
        add("cmd-cluster".into(), "Cluster board", if self.read_only() { "Read-only smart board" } else { "Sections" }, Command::Cluster);
        add("cmd-harmonies".into(), "Color harmonies", "Palette studio", Command::Harmonies);
        add("cmd-shortcuts".into(), "Keyboard shortcuts", "?", Command::Shortcuts);
        add("cmd-dedupe".into(), "Find duplicates", "Library", Command::Duplicates);
        add("cmd-diff".into(), "Diff two boards", "Library", Command::Diff);
        add("cmd-doctor".into(), "Library health", "Maintenance", Command::Health);
        add("cmd-updates".into(), "Check for updates", &format!("Pour {}", self.updates.note()), Command::Updates);
        add("cmd-trash".into(), "Trash", "Restore boards and saves", Command::Trash);
        add("cmd-activity".into(), "Activity history", "Library", Command::Activity);
        add("cmd-new-note".into(), "New note", "Create", Command::New(Dialog::Note));
        add("cmd-layout".into(), "Toggle Spatial / List", "Canvas", Command::Layout);
        add("cmd-center".into(), "Center canvas", "Canvas", Command::Center);
        for percent in [50, 100, 150] {
            add(format!("cmd-zoom-{percent}"), &format!("Zoom {percent}%"), "Canvas", Command::Zoom(percent));
        }
        add("cmd-minimap".into(), if self.show_minimap() { "Hide minimap" } else { "Show minimap" }, "Canvas", Command::Minimap);
        add("btn-theme".into(), "Switch theme", "Paper / Obsidian", Command::Theme);
        add(
            "cmd-snapshots".into(),
            "Board snapshots",
            if self.active_board().is_some_and(|i| self.boards[i].smart()) { "Read-only smart board" } else { "History" },
            Command::Snapshots,
        );
        add("cmd-profile".into(), "Edit profile", "Creator", Command::Profile);
        add("cmd-share".into(), "Open Share / Export", "Board", Command::Share);
        add("cmd-refresh".into(), "Refresh Discover", "Community", Command::Refresh);
        add("cmd-starter-packs".into(), "Starter packs", "Export or follow", Command::Starter);
        for (mood, title) in MOODS {
            add(format!("cmd-mood-{mood}"), title, "Mood", Command::Mood(mood));
        }
        let mut flow = 0;
        for (b, board) in self.boards.iter().enumerate() {
            add(format!("cmd-board-{}", board.slug), &board.title, if board.smart() { "Smart board" } else { "Board" }, Command::Board(b));
            for f in &board.flows {
                let detail = if f.app_name.is_empty() { "Flow".to_string() } else { format!("Flow · {}", f.app_name) };
                let slug = if board.smart() { &f.id } else { &f.slug };
                add(format!("cmd-flow-{}-{}", board.slug, slug), &f.title, &detail, Command::Flow(flow));
                flow += 1;
            }
            let sections: std::collections::BTreeSet<_> = board.items.iter().map(|it| &it.section).filter(|v| !v.is_empty()).collect();
            for section in sections {
                add(format!("cmd-section-{}-{section}", board.slug), section, &format!("Section · {}", board.title), Command::Section(b));
            }
        }
        let trigger = tx.focused().unwrap_or(if self.searching { "search-input" } else { "btn-command" }).to_string();
        self.commands = Some(Palette { input: TextEdit::new(""), results: (0..choices.len()).collect(), choices, active: 0, trigger });
        tx.focus("cmd-input", false);
        tx.instant();
    }

    fn execute(&mut self, n: usize, k: Theme, w: f32, h: f32, tx: &mut Tx) {
        let Some(palette) = self.commands.take() else { return };
        let choice = palette.choice(n);
        tx.blur();
        tx.instant();
        match choice.command {
            Command::Select => self.toggle_bulk(),
            Command::View(n) => self.go(n),
            Command::New(dialog) => self.open_dialog(dialog, &palette.trigger),
            Command::Board(b) | Command::Section(b) => {
                self.go(0);
                self.select_board(Some(b));
                if matches!(choice.command, Command::Section(_)) {
                    self.section = Some(choice.name.clone());
                    self.apply_filters();
                }
                tx.scroll_to_instant("wall-scroll", 0., 0.);
            }
            Command::Flow(i) => {
                self.go(2);
                self.flow = i;
                tx.scroll_to_instant("flow-strip", 0., 0.);
            }
            Command::Mood(mood) => {
                self.go(0);
                self.mood = Some(mood);
                self.apply_filters();
                tx.scroll_to_instant("wall-scroll", 0., 0.);
            }
            Command::Layout | Command::Minimap => {
                if !matches!(self.page, 0 | 3) {
                    self.go(0);
                }
                if matches!(choice.command, Command::Layout) {
                    self.toggle_layout(tx);
                } else {
                    self.toggle_minimap();
                }
            }
            Command::Center | Command::Zoom(_) => {
                let scale = if let Command::Zoom(percent) = choice.command { Some(percent as f32 / 100.) } else { None };
                if self.page == 1 {
                    if let Some(scale) = scale {
                        screens::zoom(self, scale / self.zoom, w / 2., (h - 128.) / 2.);
                    } else {
                        self.pan = [0., 0.];
                    }
                } else {
                    if self.page == 2 {
                        self.go(0);
                    }
                    self.position_canvas(scale);
                }
            }
            Command::Theme => self.dark = Some(!k.dark),
            Command::Share => self.open_share(&palette.trigger),
            Command::EditBoard => self.open_board_editor(&palette.trigger),
            Command::Snapshots => self.open_snapshots(&palette.trigger),
            Command::Taxonomy => self.open_taxonomy(&palette.trigger),
            Command::Taste => self.open_taste(&palette.trigger),
            Command::Digest => self.open_digest(&palette.trigger),
            Command::Cluster => self.open_cluster(&palette.trigger),
            Command::Audit => self.open_audit(&palette.trigger),
            Command::Palette => self.open_palette(&palette.trigger),
            Command::UiTheme => self.open_ui_theme(&palette.trigger),
            Command::Color => self.open_color(&palette.trigger, "#98904a"),
            Command::Sample => self.open_sample(&palette.trigger),
            Command::Font => self.open_font(&palette.trigger),
            Command::Harmonies => self.open_harmonies(&palette.trigger),
            Command::Shortcuts => self.shortcuts = Some(palette.trigger),
            Command::Profile => self.open_profile(&palette.trigger),
            Command::Duplicates => self.open_duplicates(&palette.trigger),
            Command::Diff => self.open_diff(&palette.trigger),
            Command::Health => self.open_health(&palette.trigger),
            Command::Updates => {
                self.open_updates(&palette.trigger);
                if matches!(self.updates.phase(), "idle" | "current" | "error") {
                    self.check_updates();
                }
            }
            Command::Activity => self.open_activity(&palette.trigger),
            Command::Trash => self.open_trash(&palette.trigger),
            Command::Starter => self.open_starter(&palette.trigger),
            Command::Refresh => self.refresh_discover(),
        }
    }
}

const ROW: f32 = 40.;

pub fn shortcuts(trigger: &str, k: Theme, w: f32, h: f32) -> El {
    let width = (w - 64.).min(824.);
    let pad = if w < 900. || h < 640. { 32. } else { 48. };
    let gap = if w < 900. { 40. } else { 72. };
    let column = (width - 2. * pad - gap) / 2.;
    let group = |title: &str, lines: &[(&str, &str)]| {
        let mut list = col().w(column).child(label(title, "heading", k.ink).mb(12.));
        for &(name, chord) in lines {
            list =
                list.child(row().w_full().h(32.).center_y().justify_between().child(label(name, "body", k.soft)).child(label(chord, "label", k.ink)));
        }
        list
    };
    let left = col()
        .gap(32.)
        .child(group(
            "Navigation",
            &[
                ("Wall, Pinboard, Flows, Discover", "⌘1 – ⌘4"),
                ("Command palette", "⌘K"),
                ("Search", "/   or   ⌘F"),
                ("Board snapshots", "⌘⇧S"),
                ("Keyboard shortcuts", "?"),
            ],
        ))
        .child(group("Curation", &[("Choose multiple saves", "Select"), ("Restore trashed saves", "Undo")]));
    let right = col()
        .gap(32.)
        .child(group(
            "Canvas",
            &[
                ("Pan Wall or Discover", "Arrows"),
                ("Zoom in or out", "+   /   −"),
                ("Recenter Wall or Discover", "0"),
                ("Nudge pin", "Arrows"),
                ("Large nudge", "Shift + Arrows"),
                ("Fit Pinboard", "0"),
            ],
        ))
        .child(group(
            "Lightbox & compare",
            &[
                ("Preview selected save", "Space"),
                ("Previous or next save", "←   /   →"),
                ("View two saves", "Compare"),
                ("Close the top layer", "Esc"),
            ],
        ));
    let panel = col()
        .key("keyboard-shortcuts")
        .role("dialog")
        .label("Keyboard shortcuts")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.shortcuts = None;
            tx.instant();
        })
        .focus_return(trigger)
        .w(width)
        .max_h(h - 48.)
        .scroll(ScrollSpec::default())
        .px(pad)
        .py(pad)
        .gap(32.)
        .radius(shared("radius", "panel"))
        .fill(k.raised)
        .border(1., k.strong)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(label("Keyboard shortcuts", "title", k.ink))
                .child(link(k, "shortcuts-close", "Close", false, |s, _| s.shortcuts = None).autofocus()),
        )
        .child(row().gap(gap).child(left).child(right));
    col().absolute(0., 0.).w_full().h_full().center().fill(k.scrim).child(panel)
}

pub fn view(palette: &Palette, k: Theme, w: f32, h: f32) -> El {
    let width = (w - 64.).clamp(240., 536.);
    let rows = ((h - 192.) / ROW).clamp(2., 9.) as usize;
    let mut input = text_input(&palette.input, font("heading"))
        .key("cmd-input")
        .label("Search commands")
        .single_line()
        .autofocus()
        .no_focus_ring()
        .placeholder("Search boards, flows and actions", k.soft)
        .color(k.ink)
        .selection_color(k.selected)
        .min_w(0.)
        .grow(1.)
        .on_edit(|s: &mut Pour| &mut s.commands.as_mut().unwrap().input)
        .on_input_change(|s: &mut Pour, tx| s.commands.as_mut().unwrap().filter(tx))
        .on_key_preview(move |s: &mut Pour, e, tx| {
            let Some(p) = &mut s.commands else { return false };
            let count = p.results.len();
            match e.key {
                Key::Escape | Key::Command('k') => s.commands = None,
                Key::Up | Key::Down if count > 0 => {
                    p.active = if e.key == Key::Up { (p.active + count - 1) % count } else { (p.active + 1) % count };
                    tx.scroll_to_instant("cmd-results", 0., p.active.saturating_sub(rows / 2).min(count.saturating_sub(rows)) as f32 * ROW);
                }
                Key::Enter if count > 0 => {
                    let active = p.active;
                    s.execute(active, k, w, h, tx);
                }
                _ => return false,
            }
            tx.instant();
            true
        });
    let count = palette.results.len();
    let results = if count == 0 {
        row().h(ROW).px(12.).center_y().child(label("No matches", "body", k.soft).role("status"))
    } else {
        input = input.active_descendant(&palette.choice(palette.active).key);
        let entries = col().w_full().growth(GrowthSpec::default()).virtual_rows(
            count,
            ROW,
            |s: &Pour, i| s.commands.as_ref().unwrap().choice(i).key.as_str().into(),
            move |s: &Pour, i| {
                let p = s.commands.as_ref().unwrap();
                let c = p.choice(i);
                let active = p.active == i;
                let disabled = matches!(c.command, Command::Snapshots | Command::Cluster) && s.active_board().is_some_and(|b| s.boards[b].smart())
                    || matches!(c.command, Command::Cluster) && s.read_only();
                let item = action(&c.key, format!("{} · {}", c.name, c.detail), move |s, tx| s.execute(i, k, w, h, tx))
                    .role("option")
                    .disabled(disabled)
                    .a11y_selected(active)
                    .tab_index(-1)
                    .preserve_focus_on_press(true)
                    .w_full()
                    .h(ROW)
                    .px(12.)
                    .gap(16.)
                    .justify_between()
                    .radius(6.)
                    .hover_fill(k.tint)
                    .press_fill(k.pressed)
                    .child(label(&c.name, "body", k.ink).min_w(0.).truncate().a11y_hidden())
                    .child(label(&c.detail, "caption", k.soft).max_w(width * 0.4).truncate().a11y_hidden());
                if active { item.fill(k.pressed) } else { item }
            },
        );
        col()
            .key("cmd-results")
            .role("listbox")
            .label(format!("Selected · {}", palette.choice(palette.active).name))
            .scroll(ScrollSpec::default())
            .w_full()
            .h(count.min(rows) as f32 * ROW)
            .child(entries)
    };
    let panel = col()
        .key("cmd-palette")
        .role("dialog")
        .label("Command palette")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.commands = None;
            tx.instant()
        })
        .focus_return(&palette.trigger)
        .w(width)
        .px(12.)
        .py(12.)
        .gap(12.)
        .radius(shared("radius", "panel"))
        .fill(k.raised)
        .border(1., k.strong)
        .child(row().w_full().px(12.).child(
            row().w_full().h(44.).center_y().gap(12.).border_sides([0., 0., 2., 0.], k.ink).child(input).child(link(
                k,
                "cmd-close",
                "Close",
                false,
                |s, _| s.commands = None,
            )),
        ))
        .child(results);
    col().absolute(0., 0.).w_full().h_full().items_center().pt((h * 0.19).min(160.)).fill(k.scrim).child(panel)
}
