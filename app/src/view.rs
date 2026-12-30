use crate::{Dialog, Pick, Pour, TABS, brand::*, commands, compare, curate, flows, gallery, library::Item, screens, share};
use rune::{Cx, El, Icon, ScrollSpec, SurfaceFit, TextEdit, Tx, col, el, icon, row, text, text_input};

static RELOAD: Icon =
    Icon { name: "refresh", view: 20., body: r#"<path stroke="currentColor" stroke-width="1.5" fill="none" d="M17 9a7 7 0 1 0 -1 5M17 3v6h-6"/>"# };

pub fn action(key: impl Into<String>, name: impl Into<String>, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    row().key(key.into()).label(name.into()).role("button").focusable(true).center().on_press(move |s: &mut Pour, tx: &mut Tx| {
        tx.instant();
        f(s, tx)
    })
}

pub fn link(k: Theme, key: impl Into<String>, name: &str, active: bool, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    action(key, name, f)
        .min_w(24.)
        .h(shared("control", "height"))
        .hover_group()
        .a11y_selected(active)
        .child(label(name, "label", if active { k.ink } else { k.soft }).group_color(k.ink).a11y_hidden())
}

pub fn quiet_link(k: Theme, key: &'static str, name: &str, disabled: bool, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    if disabled {
        action(key, name, |_, _| {}).h(shared("control", "height")).disabled(true).child(label(name, "label", k.disabled).a11y_hidden())
    } else {
        link(k, key, name, false, f)
    }
}

pub fn radio(k: Theme, key: impl Into<String>, name: &str, active: bool, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    let control = action(key, name, f)
        .role("radio")
        .checked(active)
        .h(32.)
        .px(10.)
        .radius(shared("radius", "control"))
        .hover_fill(k.tint)
        .press_fill(k.pressed)
        .child(label(name, "label", if active { k.ink } else { k.soft }).a11y_hidden());
    if active { control.fill(k.selected) } else { control }
}

pub fn button(k: Theme, key: impl Into<String>, name: &str, filled: bool, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    let [rest, hover, pressed, ink] = k.action;
    let btn = action(key, name, f).px(shared("control", "padX")).h(shared("control", "height")).radius(shared("radius", "control"));
    if filled {
        btn.fill(rest).hover_fill(hover).press_fill(pressed).child(label(name, "label", ink).a11y_hidden())
    } else {
        btn.hover_fill(k.tint).press_fill(k.pressed).child(label(name, "label", k.ink).a11y_hidden())
    }
}

fn bar(s: &Pour, k: Theme, cx: &Cx<Pour>, g: Grid) -> El {
    let w = cx.window_width();
    let compact = w < 1160.;
    let welcome = s.welcome();
    let gap = if w < 900. { 12. } else { shared("header", if compact { "linkGapPhone" } else { "linkGap" }) };
    let mut left = row().center_y().gap(shared("header", if compact { "nameGapPhone" } else { "nameGap" })).child(logo(k));
    let mut right = row().gap(gap).center_y();
    if s.searching {
        let input = text_input(&s.query, rune::TextStyle { weight: 400., tracking: 0., ..font("heading") })
            .key("search-input")
            .label("Search library")
            .on_key_preview(|s: &mut Pour, event, tx| {
                if event.key == rune::Key::Command('k') {
                    s.open_commands(tx);
                    return true;
                }
                if event.key != rune::Key::Escape {
                    return false;
                }
                if s.bulk.is_some() {
                    s.clear_bulk();
                } else {
                    s.close_search(tx);
                }
                tx.instant();
                true
            })
            .single_line()
            .color(k.ink)
            .selection_color(k.selected)
            .no_focus_ring()
            .placeholder("A word, a tag or a colour", k.soft)
            .on_edit(|s: &mut Pour| &mut s.query)
            .on_input_change(|s: &mut Pour, tx| {
                let q = s.query.text.trim();
                s.set_filter((q.len() == 7 && rune::hex(q).is_some()).then(|| q.to_string()));
                tx.instant();
                tx.scroll_to_instant("wall-scroll", 0., 0.);
            })
            .grow(1.)
            .min_w(0.);
        let mut field = row().w(shared("search", "fieldWidth").min(w - 280.)).h(36.).center_y().border_sides([0., 0., 2., 0.], k.ink).child(input);
        if !s.query.text.is_empty() || s.has_search() {
            field = field.child(link(k, if s.filter.is_some() { "clear-color" } else { "clear-search" }, "Clear", false, |s, tx| {
                s.clear_search();
                tx.focus("search-input", false);
            }));
        }
        left = left.child(field);
        right = right.child(link(k, "btn-select-mode", if s.bulk.is_some() { "Done" } else { "Select" }, s.bulk.is_some(), |s, _| s.toggle_bulk()));
        right = right.child(link(k, "close-search", "Close", true, Pour::close_search));
    } else {
        let mut tabs = row().gap(gap).center_y().role("tablist").label("Views");
        for (n, name) in TABS.iter().enumerate() {
            if w < 600. && n == 1 {
                continue;
            }
            tabs = tabs.child(link(k, format!("tab-{}", name.to_lowercase()), name, n == s.page, move |s, _| s.go(n)).role("tab"));
        }
        left = left.child(tabs);
        if !s.scene && w >= 800. {
            right = right.child(crate::update::version(s, k, w >= 1060.));
        }
        if !s.scene && w >= 1220. {
            right = right.child(
                action("refresh-library", "Refresh library", Pour::retry_library)
                    .size(36., 36.)
                    .radius(6.)
                    .hover_fill(k.tint)
                    .press_fill(k.pressed)
                    .child(icon(&RELOAD, 16.).color(k.soft)),
            );
        }
        if s.read_only() && w >= 840. {
            right = right.child(label("Read-only", "caption", k.soft));
        }
        if s.page == 0 && !welcome && w >= 760. {
            right =
                right.child(link(k, "btn-select-mode", if s.bulk.is_some() { "Done" } else { "Select" }, s.bulk.is_some(), |s, _| s.toggle_bulk()));
        }
        if s.page == 0 && !s.boards.is_empty() {
            let title = if w < 840. { "Boards" } else { s.board.map_or("All saves", |b| s.boards[b].title.as_str()) };
            right = right.child(
                action("toggle-boards", format!("Choose board · {title}"), |s, _| s.show_boards = !s.show_boards)
                    .h(36.)
                    .gap(8.)
                    .hover_group()
                    .a11y_selected(s.show_boards)
                    .child(
                        label(title, "label", if s.board.is_some() { k.ink } else { k.soft })
                            .max_w(if compact { 76. } else { 160. })
                            .truncate()
                            .group_color(k.ink),
                    )
                    .child(label(if s.show_boards { "−" } else { "⌄" }, "body", k.soft).a11y_hidden()),
            );
        }
        if !s.boards.is_empty() {
            right = right.child(link(
                k,
                "search-input",
                if s.page == 3 && !s.following && !s.demo { "Search library" } else { "Search" },
                false,
                |s, tx| s.open_search(tx, false),
            ));
        }
        if !s.boards.is_empty() || s.selection.is_some_and(|p| p.remote) {
            right = right.child(link(k, "btn-share", "Share", false, |s, _| s.open_share("btn-share")));
        }
        if w >= 1040. && !s.read_only() && !s.boards.is_empty() {
            right = right.child(link(k, "btn-new-note", "+ Note", false, |s, _| s.open_dialog(Dialog::Note, "btn-new-note")));
        }
        if w >= 940. && !(welcome && s.boards.is_empty()) {
            right = right.child(link(k, "btn-new-board", "+ Board", true, |s, _| s.open_dialog(Dialog::Board, "btn-new-board")));
        }
        if !s.read_only() && !welcome && s.caption.is_none() {
            right = right.child(link(k, "btn-new-save", "+ Save", true, |s, _| s.open_dialog(Dialog::Save, "btn-new-save")));
        }
        right = right.child(
            action("btn-command", "Command palette", |s, tx| s.open_commands(tx))
                .size(44., 32.)
                .radius(6.)
                .hover_fill(k.tint)
                .press_fill(k.pressed)
                .child(label("⌘ K", "label", k.soft).a11y_hidden()),
        );
    }
    row()
        .h(shared("header", "height"))
        .w_full()
        .pl((cx.chrome_insets().leading + 12.).max(g.margin))
        .pr(g.margin)
        .justify_between()
        .center_y()
        .window_drag()
        .child(left)
        .child(right)
}

pub fn field_rule(field: El, s: &Pour, k: Theme, key: &'static str, invalid: bool) -> El {
    let focused = s.field_focus == Some(key);
    let color = if invalid {
        k.danger
    } else if focused {
        k.ink
    } else {
        k.soft
    };
    field.no_focus_ring().border_sides([0., 0., if invalid || focused { 2. } else { 1. }, 0.], color).on_focus_change(
        move |s: &mut Pour, active, tx| {
            if active || s.field_focus == Some(key) {
                s.field_focus = active.then_some(key);
                tx.instant();
            }
        },
    )
}

pub fn composer(s: &Pour, k: Theme, key: &'static str, title: &str, h: f32, width: f32) -> El {
    col()
        .key(key)
        .label(title)
        .role("dialog")
        .modal_tx(true, |s: &mut Pour, tx| {
            tx.instant();
            s.close_dialog()
        })
        .focus_return(&s.layer_trigger)
        .w(width)
        .max_h(h - 32.)
        .scroll(ScrollSpec::default())
        .px(shared("dialog", "padding"))
        .py(shared("dialog", "padding"))
        .fill(k.raised)
        .radius(shared("radius", "panel"))
        .border(1., k.strong)
}

fn dialog(s: &Pour, k: Theme, d: Dialog, h: f32) -> El {
    if s.choosing_draft_board() || matches!(d, Dialog::AddStep | Dialog::Move | Dialog::Copy) {
        return curate::picker(s, k, d, h);
    }
    if let Some(review) = &s.intake {
        return review.view(s, k, h);
    }
    let save = matches!(d, Dialog::Save | Dialog::Link | Dialog::Batch | Dialog::Tokens);
    let bookmark = d == Dialog::Link;
    let draft = if bookmark { &s.link.url } else { &s.draft };
    let url = draft.text.trim();
    let web = url.starts_with("https://") || url.starts_with("http://");
    let batch = d == Dialog::Batch;
    let tokens = d == Dialog::Tokens;
    let promote = d == Dialog::SaveSearch;
    let (title, input, placeholder, send) = match d {
        Dialog::WebImport => return crate::references::view(s, k, h),
        Dialog::Tag => ("Add tags", "bulk-tags", "Tags, separated by commas", "Add tags"),
        Dialog::Save => ("New save", "save-source", "File path or media URL", if web && !s.demo { "Save media" } else { "Save" }),
        Dialog::Link => ("New save", "link-url", "Web address", "Save link"),
        Dialog::Batch => ("New save", "save-list-path", "File list (.txt)", "Save list"),
        Dialog::Tokens => ("New save", "save-tokens-path", "CSS or DTCG file (.css, .json)", if s.demo { "Preview tokens" } else { "Import tokens" }),
        Dialog::Move | Dialog::Copy | Dialog::AddStep => unreachable!(),
        Dialog::Smart => ("New smart board", "smart-name", "Board name", "Create smart board"),
        Dialog::SaveSearch => ("Save as smart board", "save-smart-title", "Title", "Save board"),
        Dialog::Board => ("New board", "board-name", "Board name", "Create"),
        Dialog::Note => ("New note", "note-body", "Quote or note", "Save note"),
        Dialog::Follow => ("Follow node", "node-input", "@handle or node URL", "Follow"),
    };
    let invalid = !s.message.is_empty();
    let field = text_input(draft, font(if batch || tokens { "code" } else { "body" }))
        .key(input)
        .label(placeholder)
        .w_full()
        .color(k.ink)
        .selection_color(k.selected)
        .placeholder(
            if bookmark {
                "https://"
            } else if save || promote {
                ""
            } else {
                placeholder
            },
            k.soft,
        )
        .disabled(s.busy)
        .on_edit(move |s: &mut Pour| if bookmark { &mut s.link.url } else { &mut s.draft })
        .on_input_change(Pour::draft_changed)
        .on_submit(|s: &mut Pour, tx| {
            tx.instant();
            s.submit()
        })
        .autofocus();
    let title_error = s.draft.text.trim().is_empty() || s.draft.text.trim_start().starts_with("--");
    let field = field_rule(field, s, k, input, invalid && (!promote || title_error));
    let field = if d == Dialog::Note { field.h(96.).return_inserts_newline(true).indent_with_tab(false) } else { field.h(36.).single_line() };
    let mut head = row().w_full().center_y().justify_between().gap(12.).child(label(title, "heading", k.ink));
    if promote {
        head = head.child(label(if s.demo { "Private · Demo" } else { "Private" }, "caption", k.soft));
    }
    let stale = (d == Dialog::Note || save) && s.draft_targets.is_some() && s.destination().is_err();
    let choose_board = |s: &mut Pour, _: &mut Tx| {
        if let Some(targets) = &mut s.draft_targets {
            targets.choosing = true;
        }
    };
    if bookmark {
        let name = if stale { "Choose a private board".into() } else { format!("Private · {}", s.destination_name()) };
        head = head.child(
            action("draft-destination", name.clone(), choose_board)
                .h(36.)
                .gap(8.)
                .min_w(0.)
                .hover_group()
                .disabled(s.busy)
                .child(label(name, "label", k.soft).max_w(204.).truncate().group_color(k.ink))
                .child(label("⌄", "body", k.soft).a11y_hidden()),
        );
    } else if stale {
        head = head.child(button(k, "draft-destination", "Choose a board", true, choose_board).disabled(s.busy));
    } else if d == Dialog::Note || save {
        head = head.child(label(format!("In {}", s.destination_name()), "body", k.soft).min_w(0.).truncate());
    }
    let labeled = |title: &str, field: El| col().w_full().gap(2.).child(label(title, "caption", k.soft)).child(field);
    let key = match d {
        Dialog::Save | Dialog::Link | Dialog::Batch | Dialog::Tokens => "save-modal",
        Dialog::Smart => "smart-modal",
        Dialog::SaveSearch => "save-smart-modal",
        _ => "composer",
    };
    let width = if d == Dialog::Smart { 520. } else { shared("dialog", "width") };
    let mut form = composer(s, k, key, title, h, width).gap(if save || promote { 16. } else { 24. }).child(head);
    if save {
        let mut modes = row().gap(24.).role("tablist").label("Save mode");
        for (mode, key, name, field_key) in [
            (Dialog::Save, "save-single", if s.demo { "Single" } else { "Media" }, "save-source"),
            (Dialog::Link, "save-link", "Link", "link-url"),
            (Dialog::Batch, "save-batch", "Batch list", "save-list-path"),
            (Dialog::Tokens, "save-tokens", "Tokens", "save-tokens-path"),
        ] {
            if (mode == Dialog::Link && (s.demo || s.caption.is_some())) || (mode != Dialog::Link && s.read_only()) {
                continue;
            }
            let active = mode == d;
            let mut tab = link(k, key, name, active, move |s, tx| {
                if !s.busy {
                    if mode == Dialog::Save && !active {
                        s.check_capture();
                    } else if mode == Dialog::Link && d == Dialog::Save && web && s.link.url.text.is_empty() {
                        s.link.url = TextEdit::new(s.draft.text.trim());
                        if s.link.title.text.is_empty() {
                            s.link.title = TextEdit::new(s.title.text.trim());
                        }
                    }
                    s.dialog = Some(mode);
                    s.message.clear();
                    tx.focus(field_key, false);
                }
            })
            .role("tab")
            .disabled(s.busy);
            if active {
                tab = tab.border_sides([0., 0., 2., 0.], k.ink);
            }
            modes = modes.child(tab);
        }
        let trailing = if bookmark {
            label("No page download", "caption", k.soft)
        } else {
            let choose = if d == Dialog::Save && !s.demo { "Choose files…" } else { "Choose file…" };
            link(k, "save-choose-file", choose, true, Pour::choose_file).disabled(s.busy)
        };
        let source = row().w_full().center_y().justify_between().child(label(placeholder, "caption", k.soft)).child(trailing);
        form = form.child(modes).child(col().w_full().child(source).child(field));
    } else if promote {
        let slug = text_input(&s.promotion.slug, font("code"))
            .key("save-smart-slug")
            .label("Slug")
            .w_full()
            .h(36.)
            .single_line()
            .color(k.ink)
            .selection_color(k.selected)
            .disabled(s.busy)
            .on_edit(|s: &mut Pour| &mut s.promotion.slug)
            .on_input_change(Pour::draft_changed)
            .on_submit(|s: &mut Pour, _| s.submit());
        let slug_error = invalid && (!crate::library::valid_slug(&s.promotion.slug.text) || s.boards.iter().any(|b| b.slug == s.promotion.slug.text));
        form = form.child(labeled(placeholder, field)).child(labeled("Slug", field_rule(slug, s, k, "save-smart-slug", slug_error)));
        if !invalid && !s.busy {
            let status = match s.promotion.matches {
                Some(1) => "1 match across the library".into(),
                Some(n) => format!("{n} matches across the library"),
                None => "Checking matches…".into(),
            };
            form = form.child(label(status, "body", k.soft).key("save-smart-matches").role("status"));
        }
    } else {
        form = form.child(field);
    }
    if d == Dialog::Note || save {
        let extra = |edit: &TextEdit, key: &'static str, name: &str, bind: fn(&mut Pour) -> &mut TextEdit| {
            let field = text_input(edit, font("body"))
                .key(key.to_owned())
                .label(name.to_owned())
                .placeholder(if save { String::new() } else { name.to_owned() }, k.soft)
                .disabled(s.busy)
                .w_full()
                .h(36.)
                .single_line()
                .color(k.ink)
                .selection_color(k.selected)
                .on_edit(bind)
                .on_input_change(|s: &mut Pour, _| s.message.clear())
                .on_submit(|s: &mut Pour, _| s.submit());
            let field = field_rule(field, s, k, key, false);
            if save { labeled(name, field) } else { field }
        };
        if bookmark {
            form = form.child(extra(&s.link.title, "link-title", "Title (optional)", |s| &mut s.link.title)).child(extra(
                &s.link.caption,
                "link-caption",
                "Caption (optional)",
                |s| &mut s.link.caption,
            ));
        } else if save {
            if !batch {
                form = form.child(extra(&s.title, "save-title", "Title", |s| &mut s.title));
            }
            form = form.child(extra(&s.tags, "save-tags", "Tags, separated by commas", |s| &mut s.tags)).child(extra(
                &s.note_section,
                "save-section",
                "Section",
                |s| &mut s.note_section,
            ));
        } else {
            form = form.child(extra(&s.author, "note-author", "Author (optional)", |s| &mut s.author)).child(extra(
                &s.note_section,
                "note-section",
                "Section (optional)",
                |s| &mut s.note_section,
            ));
        }
    }
    if d == Dialog::Smart {
        form = form.child(crate::smart::fields(s, k));
    }
    if invalid {
        form = form.child(label(&s.message, "body", k.danger).role("alert").wrap().max_w(350.));
    }
    let disabled = s.busy || stale || url.is_empty() || (promote && (s.promotion.matches.is_none() || invalid));
    let submit = if disabled {
        action("submit-draft", send, |_, _| {}).disabled(true).px(14.).h(36.).child(label(if s.busy { "Saving…" } else { send }, "label", k.disabled))
    } else {
        button(k, "submit-draft", send, true, |s, _| s.submit())
    };
    let mut buttons = row().w_full().justify_end().gap(8.);
    if d == Dialog::Save && !s.demo && web {
        match &s.capture {
            Some(Ok(())) => {
                buttons = buttons
                    .child(
                        link(k, "capture-page", "Capture page", false, |s, _| s.submit_save(s.draft.text.trim().to_owned(), true))
                            .disabled(s.busy || stale),
                    )
                    .child(el().grow(1.));
            }
            result => {
                let text = match result {
                    Some(Err(error)) => error.as_str(),
                    _ => "Checking page capture…",
                };
                form = form.child(label(text, "caption", k.soft).key("capture-status").role("status").max_w(336.).wrap());
            }
        }
    }
    let buttons = buttons.child(button(k, "cancel-draft", "Cancel", false, |s, _| s.close_dialog()).disabled(s.busy)).child(submit);
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(form.child(buttons))
}

pub fn boards(s: &Pour, k: Theme) -> El {
    let mut r = row().min_w(0.).shrink().scroll_x().scroll_x_wheel(true).center_y().gap(24.).child(link(
        k,
        "board-all",
        "All saves",
        s.board.is_none(),
        |s, _| {
            s.select_board(None);
            s.message.clear();
            s.show_boards = false;
        },
    ));
    for (i, b) in s.boards.iter().enumerate() {
        let summary = b.smart.as_ref().map(|spec| spec.description());
        let title = summary.as_ref().map_or_else(|| b.title.clone(), |line| format!("{} · {line}", b.title));
        let mut choice = action(format!("board-{}", b.slug), title, move |s, _| {
            s.select_board(Some(i));
            s.message.clear();
            s.show_boards = false;
        })
        .h(36.)
        .gap(8.)
        .hover_group()
        .a11y_selected(s.board == Some(i));
        if let Some(index) = b.cover_indices().next() {
            choice = choice.child(image(&b.items[index], 28., 28., k).a11y_hidden());
        }
        let mut name = col().child(label(&b.title, "label", if s.board == Some(i) { k.ink } else { k.soft }).group_color(k.ink).a11y_hidden());
        if let Some(line) = summary {
            name = name.child(label(line, "caption", k.soft).max_w(260.).truncate().a11y_hidden());
        }
        r = r.child(choice.child(name));
    }
    r
}

fn board_menu(s: &Pour, k: Theme, w: f32, h: f32) -> El {
    let width = 368.;
    let smart = s.active_board().is_some_and(|b| s.boards[b].smart());
    let destination = s.page == 3;
    let mut list = col().key("board-list").w_full().max_h((h - 300.).min(408.)).scroll(ScrollSpec::default()).gap(4.);
    if !destination || !s.boards.iter().any(|b| b.slug == "inbox") {
        list = list.child(
            link(k, "board-all", if destination { "Inbox" } else { "All saves" }, s.board.is_none(), |s, _| {
                s.select_board(None);
                s.message.clear();
                s.show_boards = false;
            })
            .justify_start()
            .px(12.),
        );
    }
    for (i, board) in s.boards.iter().enumerate() {
        if destination && !board.private_destination() && !s.demo {
            continue;
        }
        let active = if destination { s.writable_board() == Some(i) } else { s.board == Some(i) };
        let mut line = col().min_w(0.).grow(1.).gap(2.).child(label(&board.title, "label", k.ink).truncate().a11y_hidden());
        let mut name = board.title.clone();
        if let Some(spec) = &board.smart {
            let caption = spec.description();
            name.push_str(&format!(" · {caption}"));
            line = line.child(label(caption, "caption", k.soft).max_w(width - 92.).wrap().a11y_hidden());
        }
        let mut entry = action(format!("board-{}", board.slug), name, move |s, _| {
            s.select_board(Some(i));
            s.message.clear();
            s.show_boards = false;
        })
        .w_full()
        .min_h(56.)
        .py(8.)
        .px(12.)
        .gap(12.)
        .justify_start()
        .a11y_selected(active)
        .radius(6.)
        .hover_fill(k.tint)
        .press_fill(k.pressed);
        if active {
            entry = entry.fill(k.pressed);
        }
        if let Some(cover) = board.cover_indices().next() {
            entry = entry.child(image(&board.items[cover], 36., 36., k).a11y_hidden());
        }
        list = list.child(entry.child(line));
    }
    if destination {
        return col()
            .absolute(w - width - Grid::new(w).margin, 116.)
            .w(width)
            .key("repour-picker")
            .label("Repour to a private board")
            .role("dialog")
            .modal_tx(true, |s: &mut Pour, tx| {
                s.show_boards = false;
                tx.instant();
            })
            .focus_return("repour-destination")
            .fill(k.raised)
            .border(1., k.strong)
            .radius(10.)
            .px(8.)
            .py(8.)
            .gap(8.)
            .child(list)
            .child(
                link(k, "new-repour-board", "Create a private board", true, |s, _| {
                    s.show_boards = false;
                    s.open_dialog(Dialog::Board, "repour-destination")
                })
                .justify_start()
                .px(12.),
            );
    }
    let pair = || row().w_full().justify_between().center_y();
    let mut edit = pair().child(link(k, "btn-smart-board", "+ Smart board", true, |s, _| s.open_dialog(Dialog::Smart, "toggle-boards")));
    if s.editable_board().is_some() {
        edit = edit.child(link(k, "btn-edit-board", "Edit board", true, |s, _| s.open_board_editor("toggle-boards")).disabled(s.busy));
    }
    let actions = col()
        .w_full()
        .px(12.)
        .pt(4.)
        .border_sides([1., 0., 0., 0.], k.line)
        .child(edit)
        .child(
            pair()
                .child(link(k, "btn-dedupe", "Find duplicates", false, |s, _| s.open_duplicates("toggle-boards")))
                .child(link(k, "board-snapshots", "Snapshots", !smart, |s, _| s.open_snapshots("toggle-boards")).disabled(smart || s.busy)),
        )
        .child(
            pair()
                .child(link(k, "board-taxonomy", "Manage tags & sections", false, |s, _| s.open_taxonomy("toggle-boards")).disabled(s.busy))
                .child(link(k, "board-cluster", "Cluster board", !smart, |s, _| s.open_cluster("toggle-boards")).disabled(s.busy || smart)),
        )
        .child({
            let mut line = pair();
            if !s.demo {
                line = line.child(
                    link(k, "board-import-web", "Import from web", true, |s, _| s.open_dialog(Dialog::WebImport, "toggle-boards")).disabled(s.busy),
                );
            }
            line.child(link(k, "board-trash", "Trash", false, |s, _| s.open_trash("toggle-boards")).disabled(s.busy))
        });
    let actions = if smart {
        col().w_full().gap(4.).child(actions).child(label("Saves on smart boards are read-only.", "caption", k.soft).px(12.).pb(4.))
    } else {
        actions
    };
    col()
        .absolute((w * 0.52).min(w - width - 24.), 60.)
        .w(width)
        .key("board-picker")
        .role("dialog")
        .label("Choose board")
        .modal_tx(true, |s: &mut Pour, tx| {
            s.show_boards = false;
            tx.instant()
        })
        .focus_return("toggle-boards")
        .fill(k.raised)
        .border(1., k.strong)
        .radius(10.)
        .px(4.)
        .py(4.)
        .gap(8.)
        .child(list)
        .child(actions)
}

pub fn colors(s: &Pour, k: Theme) -> El {
    let mut r = row().key("color-filter").label("Filter by color").center_y();
    for hex in ["#ef5446", "#f69c53", "#e7cc66", "#8db373", "#48b9aa", "#5387da", "#8c70df", "#de82a6", "#f2ede0", "#898989", "#17171a"] {
        let active = if s.page == 3 { s.feed_color } else { s.filter.as_deref() } == Some(hex);
        let mut button = action(format!("color-filter-{}", &hex[1..]), format!("Filter {hex}"), move |s, tx| {
            if s.page == 3 {
                s.filter_feed((!active).then_some(hex), tx);
            } else if active {
                s.query = TextEdit::new("");
                s.set_filter(None);
                Pour::reflow(tx);
            } else {
                s.search_color(hex, tx)
            }
        })
        .size(24., 24.)
        .radius(12.)
        .hover_fill(k.pressed)
        .a11y_selected(active)
        .child(el().size(12., 12.).radius(6.).fill(rgb(hex)).border(1., k.edge));
        if active {
            button = button.border(1., k.ink);
        }
        r = r.child(button);
    }
    r
}

impl Pour {
    fn search_color(&mut self, hex: &str, tx: &mut Tx) {
        if self.page != 0 {
            self.go(0);
            self.select_board(None);
        }
        self.search_trigger = tx.focused().filter(|key| key.starts_with("color-filter-")).unwrap_or("search-input").into();
        self.searching = true;
        self.query = TextEdit::new(hex);
        self.set_filter(Some(hex.into()));
        Self::reflow(tx);
    }

    pub fn reflow(tx: &mut Tx) {
        tx.animated();
        tx.motion_curve(rune::Curve::tween(0.24, rune::Easing::cubic(0.2, 0.8, 0.2, 1.)));
        tx.scroll_to_instant("wall-scroll", 0., 0.);
    }
}

pub fn picture_name(item: &Item) -> String {
    if item.kind != "note" {
        return item.title.clone();
    }
    let body = if item.note.is_empty() { &item.title } else { &item.note };
    if item.author.is_empty() { body.clone() } else { format!("{body} {}", item.author) }
}

fn note_plate(item: &Item, w: f32, h: f32, k: Theme) -> El {
    let pad = (w * 0.10).min(h * 0.15).min(48.);
    let inner = w - pad * 2.;
    let mut body = if item.note.is_empty() { item.title.as_str() } else { item.note.as_str() };
    let mut byline = item.author.as_str();
    let mut address_only = false;
    if byline.is_empty()
        && let Some((_, address)) = item.source_url.split_once("://")
    {
        if body == item.source_url {
            (body, byline) = address.split_at(address.find(['/', '?', '#']).unwrap_or(address.len()));
            address_only = true;
        } else {
            byline = address;
        }
    }
    let mut size = (w * match body.chars().take(112).count() {
        0..=48 => 0.108,
        49..=110 => 0.081,
        _ => 0.066,
    })
    .min(h * 0.22)
    .min(56.);
    if address_only {
        let style = rune::TextStyle { size, tracking: -size * 0.035, ..font("body") };
        let width = rune::text::measure(body, &[], style, None).0;
        let fit = inner * 0.97 / width.max(1.);
        size *= if fit >= 0.62 { fit.min(1.) } else { (fit * 2.).clamp(0.56, 0.78) };
    }
    let line = size * 1.15;
    let credit = (w * 0.053).min(h * 0.15).min(16.);
    let reserve = if byline.is_empty() { 0. } else { credit * 1.9 };
    let lines = ((h - pad * 2. - reserve) / line).floor().max(1.) as usize;
    let face = rune::TextStyle { size, line_height: line, tracking: -size * 0.035, ..font("body") };
    let heading = text(body).font(face).color(k.ink).w(inner).max_lines(lines).absolute(pad, pad);
    let mut plate =
        el().size(w, h).fill(k.raised).border(1., k.line).clip_rounded(0.).child(if address_only { heading.wrap_anywhere() } else { heading });
    if !byline.is_empty() {
        let face = rune::TextStyle { size: credit, line_height: credit * 1.35, ..font(if item.author.is_empty() { "caption" } else { "code" }) };
        plate = plate.child(text(byline).font(face).color(k.soft).max_w(inner).truncate().absolute(pad, h - pad - credit * 1.35));
    }
    plate
}

pub fn image(item: &Item, w: f32, h: f32, k: Theme) -> El {
    if item.kind == "note" {
        return note_plate(item, w, h, k);
    }
    let tile = el().size(w, h).clip_rounded(0.).border(1., k.edge);
    if item.kind == "styleguide" && !item.palette.is_empty() && item.pixels.is_none() {
        let count = item.palette.len().min(5);
        let mut strip = row().w(w).h(h * 0.36);
        for swatch in item.palette.iter().take(count) {
            strip = strip.child(el().size(w / count as f32, h * 0.36).fill(rgb(&swatch.hex)));
        }
        let pad = (w * 0.08).min(24.);
        let scale = w.min(h * 1.5);
        let specimen = rune::TextStyle { size: scale * 0.24, line_height: scale * 0.28, tracking: -scale * 0.01, ..font("heading") };
        let mut tile = tile.fill(k.raised).child(strip).child(text("Aa").font(specimen).color(k.ink).absolute(pad, h * 0.42).a11y_hidden());
        if h * 0.42 + specimen.line_height + pad + 16. <= h {
            tile = tile.child(label(&item.title, "caption", k.soft).truncate().max_w(w - pad * 2.).absolute(pad, h - pad - 16.));
        }
        return tile;
    }
    let Some(pixels) = &item.pixels else {
        return tile.fill(k.tint).child(label(&item.title, "caption", k.soft).truncate().max_w((w - 24.).max(0.)).absolute(12., (h - 28.).max(0.)));
    };
    let mut tile = tile.pixels_fit(pixels, SurfaceFit::Fill);
    if matches!(item.poster, Some(1 | 6 | 12)) && h > w * 0.83 {
        let (title, series, c) = match item.poster {
            Some(1) => ("Forma", "08     /     STUDI SONORI", rgb("#1C1515")),
            Some(6) => ("phase", "FIELD RECORDINGS    01", rgb("#E9EDF7")),
            _ => ("Échos", "LYON     /     N° 032", rgb("#241FAE")),
        };
        let face = |size: f32, style| rune::TextStyle { size, line_height: size * 1.1, tracking: -size * 0.04, ..font(style) };
        tile = tile
            .child(text(title).font(face(w * 0.226, "heading")).color(c).absolute(w * 0.055, 0.).a11y_hidden())
            .child(text(series).font(face(w * 0.039, "code")).color(c).absolute(w * 0.07, h - w * 0.1).a11y_hidden());
    }
    tile
}

pub fn filter_button(k: Theme, key: String, name: &str, active: bool, f: impl Fn(&mut Pour, &mut Tx) + 'static) -> El {
    let chip = action(key, name, f)
        .h(28.)
        .px(10.)
        .radius(6.)
        .a11y_selected(active)
        .hover_fill(k.tint)
        .press_fill(k.pressed)
        .child(label(name, "caption", if active { k.ink } else { k.soft }).max_w(160.).truncate().a11y_hidden());
    if active { chip.fill(k.pressed) } else { chip }
}

fn section_button(s: &Pour, k: Theme, key: String, name: &str) -> El {
    let active = s.section.as_deref() == Some(name);
    let section = name.to_owned();
    filter_button(k, key, name, active, move |s, tx| {
        if s.page != 0 {
            s.go(0);
        }
        s.section = (!active).then(|| section.clone());
        s.apply_filters();
        Pour::reflow(tx);
    })
}

fn filters(s: &Pour, k: Theme, g: Grid) -> El {
    let gap = if g.margin < 48. { 16. } else { 24. };
    let mut moods = row().key("mood-filter").label("Filter by mood").center_y().gap(2.);
    for (mood, name) in crate::MOODS {
        let active = s.mood == Some(mood);
        let choice = filter_button(k, format!("mood-{mood}"), name, active, move |s, tx| {
            s.mood = (!active).then_some(mood);
            s.apply_filters();
            Pour::reflow(tx);
        });
        moods = moods.child(if g.margin < 32. { choice.px(6.) } else { choice });
    }
    let mut filters = row().min_w(0.).shrink().scroll_x().scroll_x_wheel(true).gap(gap).center_y().child(colors(s, k)).child(moods);
    let sections = s.sections.get_or_init(|| {
        s.boards
            .iter()
            .enumerate()
            .filter(|(i, board)| s.board.map_or(!board.smart(), |b| b == *i))
            .flat_map(|(_, b)| &b.items)
            .filter(|it| !it.section.is_empty())
            .map(|it| it.section.clone())
            .collect()
    });
    if !sections.is_empty() {
        let mut choices = row().key("filter-by-section").label("Filter by section").gap(4.).center_y();
        for name in sections {
            choices = choices.child(section_button(s, k, format!("section-{name}"), name));
        }
        filters = filters.child(el().size(1., 16.).fill(k.line)).child(choices);
    }
    let mut bar = row().w_full().h(48.).px(g.margin).gap(24.).center_y().justify_between().child(filters);
    if s.has_search() {
        bar = bar.child(link(k, "save-smart", "Save as smart board", true, |s, _| s.open_dialog(Dialog::SaveSearch, "save-smart")).disabled(s.busy));
    }
    bar
}

impl Pour {
    fn welcome(&self) -> bool {
        self.page == 0
            && !self.demo
            && !self.searching
            && !self.read_only()
            && !self.has_search()
            && self.similar.is_none()
            && self.saves().is_empty()
    }
}

fn welcome(s: &Pour, k: Theme, width: f32, height: f32, margin: f32) -> El {
    static PAINTING: std::sync::LazyLock<rune::Pixels> = std::sync::LazyLock::new(|| {
        let bytes = include_bytes!("../../site/bedroom.jpg");
        let (w, h, pixels) = rune::image::raster_rgba_contain(bytes, 1686, 1320, rune::image::ImageLimits::new()).expect("The Bedroom");
        rune::Pixels::from_rgba(w, h, pixels)
    });
    let first = s.boards.is_empty();
    let gap = (width * 0.06).clamp(32., 96.);
    let inner = (width - margin * 2.).min(1360.);
    let picture = (inner * 0.57).min(inner - gap - 288.).min((height - 100.) * 1686. / 1320.);
    let copy = (inner - gap - picture).min(464.);
    let figure = col()
        .w(picture)
        .gap(12.)
        .child(
            el().key("welcome-art")
                .label("The Bedroom by Vincent van Gogh")
                .size(picture, picture * 1320. / 1686.)
                .pixels(&PAINTING)
                .border(1., k.edge),
        )
        .child(label("Vincent van Gogh, The Bedroom, 1889", "caption", k.soft));
    let title = if first { "Start a collection" } else { s.board.map_or("Your wall", |b| &s.boards[b].title) };
    let heading = if copy >= 450. && !first {
        "display"
    } else if copy >= 360. {
        "displaySmall"
    } else {
        "title"
    };
    let actions = row()
        .gap(8.)
        .center_y()
        .child(button(k, "btn-new-link", "Save a link", true, |s, _| {
            s.open_link("", "btn-new-link");
        }))
        .child(button(k, "btn-new-save", "Save images", false, |s, _| s.open_dialog(Dialog::Save, "btn-new-save")));
    let mut more = col();
    if first {
        more = more.child(link(k, "btn-new-board", "Create a board", false, |s, _| s.open_dialog(Dialog::Board, "btn-new-board")).justify_start());
    }
    let intro = if first {
        "Drop images, URL text or .webloc files here. Your library stays on this device."
    } else {
        "Drop images, URL text or .webloc files here."
    };
    let words = col()
        .w(copy)
        .gap(16.)
        .child(label(title, heading, k.ink).max_w(copy).truncate())
        .child(label(intro, "body", k.soft).max_w(copy.min(336.)).wrap())
        .child(actions.mt(8.))
        .child(more.child(link(k, "welcome-discover", "Browse community boards →", false, |s, _| s.refresh_discover()).justify_start()).child(
            link(k, "welcome-import-web", "Import from web", false, |s, _| s.open_dialog(Dialog::WebImport, "welcome-import-web")).justify_start(),
        ));
    row().key("welcome").label("Start collecting").size(width, height).center().gap(gap).child(figure).child(words)
}

fn wall(s: &Pour, k: Theme, width: f32, mut height: f32, g: Grid, reduced: bool) -> El {
    if s.welcome() {
        return welcome(s, k, width, height, g.margin);
    }
    let mut page = col().w_full().h_full();
    height -= 48.;
    page = page.child(filters(s, k, g));
    if s.searching {
        height -= 96.;
        page = page
            .child(crate::search::filters(s, k, g))
            .child(row().w_full().h(48.).px(g.margin).gap(24.).justify_between().center_y().child(boards(s, k)));
    }
    if let Some(b) = s.board.filter(|&b| {
        s.kind.is_none()
            && s.orientation.is_none()
            && s.camera.text.trim().is_empty()
            && s.min_width.text.trim().is_empty()
            && s.boards[b].smart()
            && !s.boards[b].flows.is_empty()
    }) {
        let mut matches =
            row().w_full().h(48.).px(g.margin).center_y().gap(24.).scroll_x().scroll_x_wheel(true).child(label("Flows", "body", k.soft));
        let offset: usize = s.boards[..b].iter().map(|b| b.flows.len()).sum();
        for (i, flow) in s.boards[b].flows.iter().enumerate() {
            matches = matches.child(link(k, format!("smart-flow-{}", flow.id), &flow.title, true, move |s, tx| {
                s.go(2);
                s.flow = offset + i;
                tx.scroll_to_instant("flow-strip", 0., 0.);
            }));
        }
        height -= 48.;
        page = page.child(matches);
        if s.boards[b].items.is_empty() {
            return page;
        }
    }
    if let Some(tag) = &s.tag {
        height -= 48.;
        page = page.child(
            row()
                .w_full()
                .h(48.)
                .px(g.margin)
                .gap(24.)
                .center_y()
                .child(label(format!("Tagged {tag}"), "heading", k.ink).max_w(width * 0.6).truncate())
                .child(link(k, "clear-tag", "Clear", false, |s, tx| {
                    s.tag = None;
                    s.apply_filters();
                    Pour::reflow(tx);
                })),
        );
    }
    if let Some(title) = &s.similar {
        height -= 48.;
        page = page.child(
            row()
                .w_full()
                .h(48.)
                .px(g.margin)
                .gap(24.)
                .center_y()
                .child(label(format!("Similar to {title}"), "heading", k.ink).max_w(width * 0.6).truncate())
                .child(link(k, "clear-similar", "Clear", false, |s, _| s.reset())),
        );
    }
    let top = shared("wall", "topGap");
    if s.saves().is_empty() {
        let mut blank = col().px(g.margin).pt(top).gap(12.);
        let message = if let Err(error) = s.search_spec() {
            error.into()
        } else if s.has_filters() {
            "No matching saves.".into()
        } else if s.filter.is_some() {
            "Nothing in that colour yet.".into()
        } else if !s.query.text.is_empty() {
            format!("No {} yet.", s.query.text.trim())
        } else if s.similar.is_some() {
            "No similar saves yet.".into()
        } else {
            "No saves yet.".into()
        };
        blank = blank.child(label(message, "heading", k.ink).max_w(width - g.margin * 2.).truncate());
        if s.searching || s.similar.is_some() || s.has_search() {
            blank = blank.child(link(k, "reset-filters", "Clear", false, |s, _| s.reset()));
        }
        return page.child(blank);
    }
    page.child(gallery::explore(s, k, width, height, reduced))
}

fn brief(s: &Pour, p: Pick) -> String {
    let item = s.item(p);
    let board = s.group(p);
    let mut lines = vec![if item.kind == "note" { item.note.clone() } else { item.title.clone() }, format!("Board: {}", board.title)];
    if !item.caption.is_empty() {
        lines.push(item.caption.clone());
    }
    if !item.author.is_empty() {
        lines.push(format!("Author: {}", item.author));
    }
    if !item.section.is_empty() {
        lines.push(format!("Section: {}", item.section));
    }
    if !board.owner.is_empty() {
        lines.push(format!("By @{}", board.owner));
    }
    for (credit, _, source) in item.credits() {
        let mut reference = format!("{credit} @{}/{}", source.handle, source.board_slug);
        if !source.item_id.is_empty() {
            reference.push('/');
            reference.push_str(&source.item_id);
        }
        lines.push(reference);
    }
    if !item.author.is_empty() {
        lines.push(format!("Creator: {}", item.author));
    }
    if let Some(rights) = &item.rights {
        lines.extend(
            [rights.credit.clone(), rights.provider.clone(), format!("{} · {}", rights.license, rights.license_url), rights.changes.clone()]
                .into_iter()
                .filter(|v| !v.is_empty()),
        );
    }
    if !item.source_url.is_empty() {
        lines.push(format!("Source: {}", item.source_url));
    }
    if item.width > 0 && item.height > 0 {
        lines.push(format!("Size: {} × {} px", item.width, item.height));
    }
    if !item.tags.is_empty() {
        lines.push(format!("Tags: {}", item.tags.join(", ")));
    }
    if !item.palette.is_empty() {
        lines.push(format!("Palette: {}", item.palette.iter().map(|sw| sw.hex.as_str()).collect::<Vec<_>>().join(" ")));
    }
    if let Some(style) = item.styleguide.as_object() {
        for (key, value) in style {
            lines.push(format!("{}: {}", key.replace('_', " "), value));
        }
    }
    lines.join("\n")
}

pub fn outside_canvas([width, height]: [f32; 2], x: f32, y: f32, w: f32, h: f32) -> bool {
    width <= 0. || x >= width || y >= height || x + w <= 0. || y + h <= 0.
}

pub fn canvas_width(s: &Pour, w: f32) -> f32 {
    if s.selection.is_some() { w - inspector_width(w) } else { w }
}

pub fn inspector_width(w: f32) -> f32 {
    if w < shared("inspector", "pageBelow") { w } else { Grid::new(w).column + tier("inspector", w)["extra"].as_f64().unwrap() as f32 }
}

fn drawer(s: &Pour, k: Theme, p: Pick, w: f32, h: f32, now: i64) -> El {
    let item = s.item(p);
    let board = s.group(p);
    let copied = |key: &str| s.copied.as_ref().is_some_and(|(id, until)| id == key && *until > now);
    let pad = shared("inspector", "padding");
    let inner = w - pad * 2.;
    let pinboard = s.page == 1;
    let preview_height = if pinboard { (h - 372.).clamp(120., 280.) } else { 280. };
    let pw = inner.min(preview_height / item.aspect());
    let mut head = row().w_full().h(shared("inspector", "barHeight")).justify_between().center_y().child(link(
        k,
        "btn-lightbox",
        "Full size",
        false,
        move |s, _| s.preview(p, "btn-lightbox"),
    ));
    if s.can_compare(p) {
        head = head.child(link(k, "btn-compare", "Compare", true, move |s, _| s.compare(p)));
    }
    head = head.child(link(k, "close-inspector", "Close", false, Pour::close_inspector));
    let preview = action(
        "preview-image",
        if item.kind == "note" { format!("Read full note · {}", picture_name(item)) } else { format!("View full picture · {}", item.title) },
        move |s, _| s.preview(p, "preview-image"),
    )
    .w(inner)
    .child(image(item, pw, pw * item.aspect(), k));
    let body = col()
        .key("inspector-drawer")
        .label("Inspector")
        .size(w, h)
        .fill(k.raised)
        .border_sides([1., 0., 0., 1.], k.line)
        .px(pad)
        .pb(pad)
        .scroll(ScrollSpec::default())
        .child(head)
        .child(preview);
    let mut contents = col().w(inner).pt(12.).gap(if pinboard {
        8.
    } else if p.remote {
        10.
    } else {
        16.
    });
    let public_image = p.remote && board.listed && !s.demo && item.hash.len() == 64 && item.id.len() == 16;
    let disabled = s.busy || s.transfer.is_some() || (board.listed && s.offline);
    if p.remote {
        let saved = s.already_saved(p.b, p.i);
        let name = if saved { "Saved" } else { "Repour" };
        let mut buttons = row()
            .w(inner)
            .center_y()
            .gap(18.)
            .child(button(k, "repour-item", name, !saved, move |s, _| s.repour(p.b, Some(p.i))).disabled(saved || disabled));
        if public_image {
            buttons = buttons.child(link(k, "discover-more-like", "More like this", true, move |s, tx| s.related_pictures(p, tx)).disabled(disabled));
        }
        contents = contents.child(buttons);
    }
    contents = contents.child(curate::caption(s, k, p, inner));
    if pinboard && let Some([x, y]) = s.pin_origin(p) {
        contents = contents.child(label(format!("X {} · Y {}", x + 0., y + 0.), "body", k.ink).key("pin-coordinates"));
    }
    let can_cover = !p.remote && !board.smart() && !s.viewing_smart_flow() && item.kind != "styleguide";
    let cover = || {
        let active = item.id == board.cover_item_id;
        let name = if active {
            "Board cover"
        } else if pinboard {
            "Set cover"
        } else {
            "Set as board cover"
        };
        link(k, "btn-set-cover", name, true, move |s, _| s.set_cover(p))
            .border(1., k.strong)
            .radius(6.)
            .hover_fill(k.tint)
            .disabled(active || s.busy)
            .a11y_selected(active)
    };
    if !p.remote {
        let copy = button(k, "inspector-copy", "Copy to board", false, |s, _| s.open_dialog(Dialog::Copy, "inspector-copy"))
            .border(1., k.strong)
            .disabled(s.busy);
        contents = contents.child(if pinboard && can_cover {
            let width = (inner - 8.) / 2.;
            row().gap(8.).child(copy.px(4.).w(width)).child(cover().w(width))
        } else {
            copy
        });
    }
    if item.kind == "styleguide" && !p.remote {
        contents = contents.child(share::guide_button(k, "inspector-export-styleguide", s.busy, false));
    }
    if let Some(exif) = &item.exif {
        let caption = exif.caption();
        if !caption.is_empty() {
            contents = contents.child(label(caption, "caption", k.soft).key("camera-info").wrap().max_w(inner));
        }
    }
    let original = if s.viewing_smart_flow() && !board.smart() { Some(p) } else { item.original };
    if let Some(original) = original.filter(|_| !p.remote) {
        contents = contents.child(
            link(k, "open-original-board", "Open original board", true, move |s, tx| {
                s.go(0);
                s.select_board(Some(original.b));
                s.inspect(original, format!("save-{}", s.key(original)), tx);
                tx.scroll_into_view(format!("save-{}", s.key(original)));
            })
            .justify_start()
            .label(format!("Open original board · {}", s.group(original).title)),
        );
    }
    if !item.section.is_empty() {
        let badge = if p.remote {
            row().center().h(28.).px(10.).radius(6.).child(label(&item.section, "caption", k.soft).max_w(160.).truncate())
        } else {
            section_button(s, k, "inspector-section".into(), &item.section)
        };
        contents = contents.child(row().gap(8.).center_y().child(label("Section", "body", k.soft)).child(badge.border(1., k.line)));
    }
    if can_cover && !pinboard {
        contents = contents.child(cover());
    }
    if !board.owner.is_empty() {
        let verified = if board.verified { " · Verified site" } else { "" };
        let follow = p.remote && !board.following && !s.network.iter().any(|b| b.following && b.owner == board.owner && b.node_url == board.node_url);
        let mut publisher = row()
            .w(inner)
            .center_y()
            .gap(10.)
            .justify_between()
            .child(label(format!("@{}{verified}", board.owner), "body", k.soft).key("inspector-publisher").min_w(0.).shrink().wrap());
        if follow {
            publisher = publisher.child(link(k, "follow-creator", "Follow", true, move |s, _| s.follow(p.b)).disabled(disabled));
        }
        contents = contents.child(publisher);
    }
    if !item.author.is_empty() && !item.caption.contains(&item.author) {
        contents = contents.child(label(&item.author, "body", k.ink).key("image-maker").max_w(inner).wrap());
    }
    if let Some(rights) = &item.rights {
        let mut block = col().w(inner).gap(5.);
        let mut seen = vec![&item.author];
        for (key, line) in [("image-credit", &rights.credit), ("image-provider", &rights.provider), ("image-changes", &rights.changes)] {
            let repeats_license = !item.author.is_empty() && line == &format!("{} ({})", item.author, rights.license);
            if !line.is_empty() && !repeats_license && !seen.contains(&line) && !item.caption.contains(line) {
                if key == "image-credit" && line.chars().count() > 280 {
                    let reference = item.hash.clone();
                    let expanded = s.expanded_credit.as_ref() == Some(&reference);
                    let title = if expanded { "Hide full credit" } else { "Show full credit" };
                    block = block.child(
                        link(k, "expand-credit", title, true, move |s, _| {
                            s.expanded_credit = if expanded { None } else { Some(reference.clone()) };
                        })
                        .justify_start(),
                    );
                    if !expanded {
                        continue;
                    }
                }
                block = block.child(label(line, "caption", k.soft).key(key).max_w(inner).wrap());
                seen.push(line);
            }
        }
        let url = rights.license_url.clone();
        let name = if copied("copy-license") { "Copied" } else { &rights.license };
        contents = contents.child(
            block.child(
                link(k, "copy-license", name, true, move |s, tx| s.copy("copy-license", url.clone(), tx))
                    .justify_start()
                    .label(format!("Copy license link · {}", rights.license)),
            ),
        );
    }
    if public_image && !s.offline {
        contents = contents.child(crate::discovery::report::controls(s, k, p, inner));
    }
    if !item.palette.is_empty() {
        let count = item.palette.len().min(shared("palette", "swatches") as usize);
        let cell = inner / count as f32;
        let mut strip = row().w(inner).label("OkLab palette");
        for (n, swatch) in item.palette.iter().take(count).enumerate() {
            let hex = swatch.hex.to_lowercase();
            let color = rgb(&hex);
            let filter = hex.clone();
            let sample = action(format!("swatch-{n}"), format!("Filter Wall by {hex}"), move |s, tx| s.search_color(&filter, tx))
                .size(cell, shared("palette", "inspectorHeight"))
                .fill(color)
                .border(1., k.edge);
            let key = format!("palette-copy-{n}");
            let code = if copied(&key) { "Copied" } else { hex.trim_start_matches('#') }.to_string();
            let copy = action(key.clone(), format!("Copy {hex}"), move |s, tx| s.copy(&key, hex.clone(), tx))
                .size(cell, 24.)
                .hover_group()
                .child(label(code, "code", k.soft).group_color(k.ink));
            strip = strip.child(col().w(cell).gap(4.).child(sample).child(copy));
        }
        contents = contents.child(strip);
    }
    let field = |title: &str, content: El| row().w(inner).gap(8.).child(label(title, "body", k.soft).w(48.)).child(content);
    let value = |name: &str, v: String| field(name, label(v, "body", k.ink).max_w(inner - 56.).wrap());
    for (title, key, source) in item.credits() {
        let url = source.url();
        let credit = if copied(key) { "Copied".into() } else { format!("@{}/{}", source.handle, source.board_slug) };
        let width = if key == "copy-original" { 64. } else { 48. };
        contents = contents.child(
            row().w(inner).gap(8.).child(label(title, "body", k.soft).w(width)).child(
                action(key, format!("Copy {url}"), move |s, tx| s.copy(key, url.clone(), tx))
                    .min_h(24.)
                    .child(label(credit, "body", k.ink).max_w(inner - width - 8.).truncate()),
            ),
        );
    }
    if !item.source_url.is_empty() {
        let url = item.source_url.clone();
        let address = url.split_once("://").map_or(url.as_str(), |(_, rest)| rest);
        let source = if item.kind == "note" { address } else { address.split(['/', '?', '#']).next().unwrap_or_default() };
        let name = if copied("copy-source") { "Copied" } else { source }.to_string();
        contents = contents.child(field(
            if item.kind == "note" { "Link" } else { "From" },
            action("copy-source", format!("Copy {url}"), move |s, tx| s.copy("copy-source", url.clone(), tx))
                .min_h(24.)
                .min_w(24.)
                .child(label(name, "body", k.ink).max_w(inner - 56.).truncate()),
        ));
    }
    contents = contents.child(value("Board", board.title.clone()));
    if !item.tags.is_empty() {
        contents = contents.child(value("Tags", item.tags.join(", ")));
    }
    if item.width > 0 && item.height > 0 {
        contents = contents.child(value("Size", format!("{} × {} px", item.width, item.height)));
    }
    let mut actions = row().w_full().gap(24.).center_y();
    if p.remote && !s.demo && board.has_public_flows() {
        contents = contents.child(
            link(k, "inspect-board-flows", "View board flows", true, move |s, _| s.open_public_flow(p.b, "inspect-board-flows"))
                .justify_start()
                .disabled(disabled),
        );
    }
    actions = actions
        .child(link(k, "btn-similar", if p.remote { "In my library" } else { "Find similar" }, true, move |s, tx| {
            s.find_similar(p);
            tx.scroll_to_instant("wall-scroll", 0., 0.);
        }))
        .child(link(k, "btn-copy-brief", if copied("btn-copy-brief") { "Copied" } else { "Copy brief" }, true, move |s, tx| {
            s.copy("btn-copy-brief", brief(s, p), tx)
        }));
    contents = contents.child(actions);
    for flow in s.boards.iter().filter(|b| s.demo || (!p.remote && b.slug == board.slug)).flat_map(|b| &b.flows) {
        if flow.steps.iter().any(|step| step.item_id == item.id) {
            contents = contents.child(value("Flow", flow.title.clone()));
        }
    }
    if let Some(style) = item.styleguide.as_object().filter(|style| !style.is_empty()) {
        contents = contents.child(label("Style guide", "heading", k.ink));
        for (name, val) in style {
            let values = val.as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("  ");
            if !values.is_empty() {
                contents = contents.child(
                    col().gap(4.).child(label(name.replace('_', " "), "caption", k.soft)).child(label(values, "body", k.ink).max_w(inner).wrap()),
                );
            }
        }
    }
    body.child(contents)
}

fn lightbox(s: &Pour, k: Theme, p: Pick, width: f32, height: f32) -> El {
    let item = s.item(p);
    let available = height - 128. - if item.caption.is_empty() { 0. } else { 76. };
    let w = (width - 96.).min(available / item.aspect());
    let h = w * item.aspect();
    let pic = if item.kind == "note" {
        let width = (width - 96.).min(760.);
        let credit = if item.author.is_empty() && item.source_url != item.note { &item.source_url } else { &item.author };
        col()
            .w(width)
            .max_h(available)
            .px(40.)
            .py(40.)
            .gap(32.)
            .fill(k.raised)
            .border(1., k.line)
            .scroll(ScrollSpec::default())
            .child(label(&item.note, "title", k.ink).wrap().w(width - 80.))
            .child(label(credit, if item.author.is_empty() { "body" } else { "code" }, k.soft).wrap().w(width - 80.))
    } else if let Some(original) = &s.original {
        el().key("lightbox-file").role("image").label(&item.title).size(w, h).pixels_fit(original, SurfaceFit::Fit).border(1., k.edge)
    } else {
        image(item, w, h, k)
    };
    let mut content = col()
        .center()
        .gap(16.)
        .child(action("dismiss-preview", format!("Return to inspector · {}", picture_name(item)), |s, _| s.close_preview()).child(pic));
    if !item.caption.is_empty() {
        let line = (width - 96.).min(w.clamp(360., 680.));
        content = content.child(
            col().w(line).max_h(60.).scroll(ScrollSpec::default()).child(label(&item.caption, "body", k.soft).key("lightbox-caption").w(line).wrap()),
        );
    }
    col()
        .absolute(0., 0.)
        .w_full()
        .h_full()
        .key("lightbox")
        .label(&item.title)
        .role("dialog")
        .fill(k.bg)
        .modal_tx(false, |s: &mut Pour, tx| {
            tx.instant();
            s.close_preview()
        })
        .focus_return(&s.layer_trigger)
        .center()
        .child(
            row()
                .absolute(0., 0.)
                .w_full()
                .h(64.)
                .px(48.)
                .center_y()
                .justify_between()
                .child(label(&item.title, "heading", k.ink).max_w(width - 200.).truncate())
                .child(link(k, "close-lightbox", "Close", true, |s, _| s.close_preview()).autofocus()),
        )
        .child(content)
}

pub fn view(s: &Pour, cx: &mut Cx<Pour>) -> El {
    let k = Theme::new(s.dark.unwrap_or_else(|| cx.system_dark()));
    cx.focus_ring(shared("stroke", "focus"), shared("stroke", "focusOffset"), k.focus);
    let mut root = workspace(s, k, cx);
    if s.updates.applying() {
        root = root.child(crate::update::installing(s, k));
    }
    if let Some(audit) = &s.audit { root.child(crate::audit::view(s, audit, k, cx.window_width(), cx.window_height())) } else { root }
}

fn workspace(s: &Pour, k: Theme, cx: &Cx<Pour>) -> El {
    let w = cx.window_width();
    let height = cx.window_height();
    let h = height - shared("header", "height");
    let g = Grid::new(w);
    let mut root = col().key("window").label(TABS[s.page]).w_full().h_full().fill(k.bg);
    if let Some(error) = &s.startup_error {
        let restart = error == crate::library::RESTART_SERVICE;
        let action = if s.busy {
            "Opening…"
        } else if restart {
            "Restart service"
        } else {
            "Try again"
        };
        if let Some(studio @ crate::studio::Studio::Updates) = &s.studio {
            return root.child(crate::studio::view(s, studio, k, cx));
        }
        return root
            .center()
            .gap(16.)
            .child(logo(k))
            .child(label(if restart { "Finish updating Pour" } else { "Couldn’t open your library" }, "title", k.ink))
            .child(label(error, "body", k.soft).key("library-error").role("alert").max_w((w - 64.).min(448.)).wrap())
            .child(button(k, if restart { "restart-service" } else { "retry-library" }, action, true, Pour::retry_library).disabled(s.busy))
            .child(link(k, "library-updates", "Check for updates", false, |s, _| {
                s.open_updates("library-updates");
                s.check_updates();
            }));
    }
    if let Some(studio) = &s.studio
        && !matches!(
            studio,
            crate::studio::Studio::Activity(_)
                | crate::studio::Studio::Health(_)
                | crate::studio::Studio::Updates
                | crate::studio::Studio::Profile(_)
                | crate::studio::Studio::Starter(_)
                | crate::studio::Studio::Trash(_)
                | crate::studio::Studio::Board(_)
        )
    {
        return root.child(crate::studio::view(s, studio, k, cx));
    }
    let reduced = cx.is_reduced_motion() || cx.system_reduced_motion();
    let page = match s.page {
        0 => wall(s, k, w, h, g, reduced),
        1 => screens::pinboard(s, k, w, h),
        2 => {
            let width = canvas_width(s, w);
            if width > 0. { flows::view(s, k, width, h) } else { flows::view(s, k, w, h).inert() }
        }
        _ => screens::discover(s, k, w, h, reduced),
    };
    let mut body = row().w_full().h(h).child(page);
    if let Some(p) = s.selection {
        let dw = inspector_width(w);
        let top = match s.page {
            0 if s.searching => 144.,
            0 => 48.,
            1 => screens::PIN_BAR,
            3 if s.following => 64. + s.following_height(),
            3 if s.split_discovery(w) => 112.,
            3 => 64.,
            _ => 0.,
        };
        body = body.child(drawer(s, k, p, dw, h - top, cx.unix_ms()).absolute(w - dw, top));
    }
    if s.page == 0 && !s.demo && s.dialog.is_none() && s.bulk.is_none() && s.studio.is_none() && s.share.is_none() && s.commands.is_none() {
        body = body.key("wall-drop").on_drop_files(Pour::review_files).on_drop_text(Pour::review_link_text);
    }
    root = root.child(bar(s, k, cx, g)).child(body);
    if s.scrolled {
        root = root.child(el().absolute(0., 63.).w_full().h(1.).fill(k.line));
    }
    if let Some(drawer) = &s.brief {
        return root.child(crate::brief::view(s, drawer, k, w, h));
    }
    if let Some(picks) = &s.bulk {
        root = root.child(curate::bar(s, k, w, height, picks));
    }
    if let Some(review) = &s.pictures.flows.review {
        root = root.child(crate::discovery::flows::view(s, review, k, w, height));
    } else if let Some(trigger) = &s.shortcuts {
        root = root.child(commands::shortcuts(trigger, k, w, height));
    } else if let Some(studio) = &s.studio {
        root = root.child(crate::studio::view(s, studio, k, cx));
    } else if let Some(palette) = &s.commands {
        root = root.child(commands::view(palette, k, w, height));
    } else if let Some(pair) = &s.comparison {
        root = root.child(compare::view(s, pair, k, w, height, cx.unix_ms()));
    } else if let Some(drawer) = &s.share {
        root = root.child(share::view(s, drawer, k, w, h, cx.unix_ms()));
    } else if let Some(d) = s.dialog {
        root = root.child(dialog(s, k, d, height));
    } else if let Some(p) = s.selection
        && s.lightbox
    {
        root = root.child(lightbox(s, k, p, w, height));
    } else if s.show_boards && !s.searching && matches!(s.page, 0 | 3) {
        root = root.child(board_menu(s, k, w, height));
    } else if (s.busy && s.saving_pin.is_none()) || !s.message.is_empty() || s.transfer.is_some() {
        root = root.child(notice(s, k, w, height));
    }
    root
}

pub fn notice(s: &Pour, k: Theme, w: f32, height: f32) -> El {
    let msg = if s.busy {
        "Syncing…"
    } else if s.message.is_empty() {
        s.transfer.unwrap_or_default()
    } else {
        &s.message
    };
    let mut notice = row().role("status").center_y().h(44.).px(16.).gap(16.).radius(10.).fill(k.raised).border(1., k.strong).child(
        action("dismiss-notice", format!("Dismiss · {msg}"), |s, _| {
            s.message.clear();
            s.undo = None;
        })
        .h(44.)
        .child(label(msg, "body", k.ink).max_w(w - 160.).truncate()),
    );
    if s.undo.is_some() && !s.busy {
        notice = notice
            .on_hover_change(|s: &mut Pour, active, tx| {
                s.undo_hover = active;
                if !active {
                    tx.wake_at_unix(s.undo_until.max(tx.unix_ms() + 1));
                }
            })
            .child(link(k, "bulk-undo", "Undo", true, |s, _| s.undo_delete()));
    }
    row().absolute(0., height - if s.bulk.is_some() { 136. } else { 68. }).w_full().center().child(notice)
}
