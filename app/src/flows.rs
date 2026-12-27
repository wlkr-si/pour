use crate::{
    Dialog, Pick, Pour,
    brand::*,
    library::{self, Board, Flow, Step},
    view::{action, button, field_rule, image, link},
};
use rune::{El, Key, ScrollSpec, TextEdit, Tx, col, el, row, text_input};

pub struct Editor {
    name: TextEdit,
    caption: TextEdit,
    original: Step,
}

fn screen_name(title: &str) -> String {
    if title.starts_with("--") { format!("Screen {title}") } else { title.to_owned() }
}

#[derive(Clone)]
pub struct NewFlow {
    board: String,
    slug: String,
    title: String,
    screens: Vec<String>,
    private: bool,
}

impl NewFlow {
    pub fn new(board: String, first: &str, screens: Vec<String>, private: bool, now: i64) -> Self {
        let title = format!("{} flow", screen_name(first).chars().take(48).collect::<String>());
        Self { board, slug: format!("flow-{now}"), title, screens, private }
    }

    pub fn count(&self) -> usize {
        self.screens.len()
    }
}

impl Pour {
    fn flows(&self) -> impl Iterator<Item = (usize, &Flow)> {
        self.boards.iter().enumerate().flat_map(|(b, board)| board.flows.iter().map(move |f| (b, f)))
    }

    pub fn current_flow(&self) -> Option<(usize, &Flow)> {
        self.flows().nth(self.flow)
    }

    pub fn flow_source(&self, b: usize, flow: &Flow) -> &Board {
        if self.boards[b].smart() {
            self.boards
                .iter()
                .find(|board| !board.smart() && board.flows.iter().any(|f| f.id == flow.id && f.slug == flow.slug))
                .unwrap_or(&self.boards[b])
        } else {
            &self.boards[b]
        }
    }

    fn flow_pick(&self, source: &Board, id: &str) -> Option<Pick> {
        self.pick(&source.slug, id).or_else(|| {
            if !self.demo {
                return None;
            }
            self.boards.iter().find_map(|board| self.pick(&board.slug, id))
        })
    }

    pub fn step_preview(&mut self, back: bool, tx: &mut Tx) -> Option<Pick> {
        let (b, flow) = self.current_flow()?;
        let source = self.flow_source(b, flow);
        let mut index = self.step;
        loop {
            index = if back { index.checked_sub(1)? } else { index + 1 };
            let step = flow.steps.get(index)?;
            if let Some(p) = self.flow_pick(source, &step.item_id) {
                self.choose_step(index, tx);
                return Some(p);
            }
        }
    }

    pub fn flow_index(&self, board: &str, slug: &str) -> Option<usize> {
        self.flows().position(|(b, f)| self.boards[b].slug == board && f.slug == slug)
    }

    fn choose_step(&mut self, i: usize, tx: &mut Tx) {
        self.caption = None;
        self.selection = None;
        self.step = i;
        self.message.clear();
        tx.scroll_into_view(format!("step-{i}"));
        tx.scroll_into_view(format!("jump-{i}"));
    }

    fn show_flow(&mut self, board: &str, slug: &str, tx: &mut Tx) {
        let Some(index) = self.flow_index(board, slug) else {
            self.message = "Couldn’t confirm flow".into();
            return;
        };
        self.go(2);
        self.flow = index;
        tx.scroll_to_instant("flow-strip", 0., 0.);
        tx.scroll_to_instant("flow-jumps", 0., 0.);
        tx.scroll_into_view(format!("flow-{board}-{slug}"));
    }

    pub fn new_flow(&mut self, tx: &mut Tx) {
        let Some(picks) = self.bulk.as_ref().filter(|ps| !ps.is_empty()) else { return };
        if self.busy {
            return;
        }
        if picks.iter().any(|&p| p.remote || self.group(p).smart() || self.item(p).original.is_some()) {
            self.message = "Choose screens from their original local boards.".into();
            return;
        }
        if picks.iter().any(|&p| self.item(p).kind != "save") {
            self.message = "Choose only screens for a flow".into();
            return;
        }
        let b = picks[0].b;
        let mixed = picks.iter().any(|p| p.b != b);
        let private = mixed || self.boards[b].private_destination();
        let screens = if mixed { vec![] } else { picks.iter().map(|&p| self.item(p).id.clone()).collect() };
        let mut draft = NewFlow::new(self.boards[b].slug.clone(), &self.item(picks[0]).title, screens, private, tx.unix_ms());
        if self.demo {
            let steps: Vec<_> = picks
                .iter()
                .map(|&p| {
                    let it = self.item(p);
                    Step { item_id: it.id.clone(), screen_name: it.title.clone(), ..Default::default() }
                })
                .collect();
            if steps.windows(2).any(|pair| pair[0] == pair[1]) {
                self.message = "Choose distinct screens for adjacent steps".into();
                return;
            }
            self.boards[b].flows.push(Flow { id: draft.slug.clone(), slug: draft.slug.clone(), title: draft.title, steps, ..Default::default() });
            crate::smart::resolve(&mut self.boards, true);
            self.show_flow(&draft.board, &draft.slug, tx);
            return;
        }
        let sources = if mixed {
            draft.board.clone_from(&draft.slug);
            picks.iter().map(|&p| (self.group(p).slug.clone(), self.item(p).id.clone())).collect()
        } else {
            vec![]
        };
        self.create_flow(draft, sources);
    }

    pub fn create_flow(&mut self, draft: NewFlow, sources: Vec<(String, String)>) {
        let NewFlow { board, slug, title, mut screens, private } = draft;
        self.update_library(
            move |socket| {
                if !sources.is_empty() {
                    let created = library::call(socket, &["board", "create", &board, "--title", &title])?;
                    if created["changed"] != true {
                        return Err("Choose a new board for these screens".into());
                    }
                    for (from, id) in sources {
                        let reply = library::call(socket, &["copy", &id, "--from", &from, "--to", &board, "--require-private"])?;
                        let error = "Couldn’t verify a copied screen. Check the new board.";
                        if reply["dry_run"] != false || reply["id"] != id || !reply["changed"].is_boolean() {
                            return Err(error.into());
                        }
                        let copied = reply.get("destination_id").unwrap_or(&reply["id"]).as_str().filter(|v| !v.is_empty()).ok_or(error)?;
                        screens.push(copied.to_owned());
                    }
                }
                let ids = screens.join(",");
                let mut args = vec!["flow", "create", &board, &slug, "--title", &title, "--screens", &ids];
                if private {
                    args.push("--require-private");
                }
                let created = library::call(socket, &args)?;
                let error = "Couldn’t confirm the complete flow. Check the board before retrying.";
                let flow: Flow = serde_json::from_value(created["flow"].clone()).map_err(|_| error)?;
                if created["dry_run"] != false || flow.slug != slug || !flow.steps.iter().map(|step| &step.item_id).eq(&screens) {
                    return Err(error.into());
                }
                Ok((board, slug))
            },
            |s, tx, (board, slug)| s.show_flow(&board, &slug, tx),
        );
    }

    fn edit_step(&mut self, tx: &mut Tx) {
        let Some(step) = self.current_flow().and_then(|(_, f)| f.steps.get(self.step)) else { return };
        self.editor = Some(Editor { name: TextEdit::new(&step.screen_name), caption: TextEdit::new(&step.caption), original: step.clone() });
        self.caption = None;
        self.selection = None;
        tx.focus("step-name", true);
    }

    fn save_step(&mut self, tx: &mut Tx) {
        let Some(editor) = &self.editor else { return };
        let name = editor.name.text.trim().to_owned();
        let caption = editor.caption.text.trim().to_owned();
        if name.starts_with("--") || caption.starts_with("--") {
            self.message = "Choose text that doesn’t start with a command flag".into();
            return;
        }
        self.modify_step(Edit::Update(name, caption), tx);
    }

    pub fn add_step(&mut self, i: usize, tx: &mut Tx) {
        let Some((b, _)) = self.current_flow() else { return };
        let item = &self.boards[b].items[i];
        self.modify_step(Edit::Append(Step { item_id: item.id.clone(), screen_name: screen_name(&item.title), ..Default::default() }), tx);
    }

    fn modify_step(&mut self, edit: Edit, tx: &mut Tx) {
        if self.busy {
            return;
        }
        let Some((b, flow)) = self.current_flow() else { return };
        let board = self.boards[b].slug.clone();
        let slug = flow.slug.clone();
        let current = self.step;
        if let Some(editor) = &self.editor
            && flow.steps.get(current) != Some(&editor.original)
        {
            self.message = "This step changed. Cancel and reopen the editor.".into();
            return;
        }
        let mut steps = flow.steps.clone();
        let mut i = current;
        let mut args = vec!["flow".to_owned(), String::new(), board, slug];
        let moving = matches!(edit, Edit::Move(_));
        match edit {
            Edit::Append(step) => {
                if steps.last() == Some(&step) {
                    self.message = "That screen is already the last step".into();
                    return;
                }
                i = steps.len();
                args[1] = "add-step".into();
                args.extend([step.item_id.clone(), "--screen-name".into(), step.screen_name.clone()]);
                if self.boards[b].private_destination() {
                    args.push("--require-private".into());
                }
                steps.push(step);
            }
            other => {
                let Some(step) = steps.get_mut(current) else { return };
                args.extend(["--index".into(), current.to_string(), "--item".into(), step.item_id.clone()]);
                if let Edit::Update(name, caption) = other {
                    args[1] = "edit-step".into();
                    args.extend(["--screen-name".into(), name.clone(), "--caption".into(), caption.clone()]);
                    step.screen_name = name;
                    step.caption = caption;
                } else if let Edit::Move(to) = other {
                    if to >= steps.len() {
                        return;
                    }
                    args[1] = "move-step".into();
                    args.extend(["--to".into(), to.to_string()]);
                    steps.swap(current, to);
                    i = to;
                }
            }
        }
        let finish = move |s: &mut Pour, tx: &mut Tx, ()| {
            s.dialog = None;
            if !moving {
                s.editor = None;
            }
            s.choose_step(i, tx);
            if !moving {
                tx.focus("btn-edit-step", false);
            }
        };
        if self.demo {
            let offset = self.boards[..b].iter().map(|b| b.flows.len()).sum::<usize>();
            self.boards[b].flows[self.flow - offset].steps = steps;
            crate::smart::resolve(&mut self.boards, true);
            finish(self, tx, ());
        } else {
            let original = flow.steps.clone();
            self.update_library(
                move |socket| {
                    let before = library::call(socket, &["flow", "show", &args[2], &args[3]])?;
                    let before: Flow = serde_json::from_value(before["flow"].clone()).map_err(|_| "Couldn’t read this flow")?;
                    if before.steps != original {
                        return Err("The flow changed. Check the latest steps.".into());
                    }
                    let reply = library::command(socket, &args)?;
                    let changed: Flow = serde_json::from_value(reply["flow"].clone()).map_err(|_| "Couldn’t read updated flow")?;
                    if changed.steps != steps {
                        return Err("The flow changed. Check the latest steps.".into());
                    }
                    Ok(())
                },
                finish,
            );
        }
    }
}

enum Edit {
    Move(usize),
    Update(String, String),
    Append(Step),
}

fn tools(s: &Pour, k: Theme, flow: &Flow, margin: f32) -> El {
    let i = s.step;
    let mut bar = row()
        .w_full()
        .px(margin)
        .h(64.)
        .center_y()
        .gap(16.)
        .child(label(format!("Step {} of {}", i + 1, flow.steps.len()), "label", k.ink))
        .child(
            link(k, "flow-step-prev", "Move left", false, |s, tx| s.modify_step(Edit::Move(s.step.saturating_sub(1)), tx)).disabled(i == 0 || s.busy),
        )
        .child(
            link(k, "flow-step-next", "Move right", false, |s, tx| s.modify_step(Edit::Move(s.step + 1), tx))
                .disabled(i + 1 >= flow.steps.len() || s.busy),
        );
    if let Some(edit) = &s.editor {
        let field = |value: &TextEdit, key: &'static str, title: &'static str, bind: fn(&mut Editor) -> &mut TextEdit| {
            col().grow(1.).min_w(0.).gap(4.).child(label(title, "caption", k.soft)).child(field_rule(
                text_input(value, font("body"))
                    .key(key)
                    .label(title)
                    .single_line()
                    .w_full()
                    .h(32.)
                    .color(k.ink)
                    .selection_color(k.selected)
                    .on_edit_opt(move |s: &mut Pour| s.editor.as_mut().map(bind))
                    .on_submit(Pour::save_step)
                    .on_key_preview(|s: &mut Pour, e, tx| {
                        if e.key != Key::Escape {
                            return false;
                        }
                        s.editor = None;
                        tx.focus("btn-edit-step", false);
                        tx.instant();
                        true
                    }),
                s,
                k,
                key,
                false,
            ))
        };
        bar = bar
            .child(field(&edit.name, "step-name", "Screen name", |e| &mut e.name))
            .child(field(&edit.caption, "step-caption", "Caption", |e| &mut e.caption))
            .child(
                link(k, "cancel-step", "Cancel", false, |s, tx| {
                    s.editor = None;
                    tx.focus("btn-edit-step", false)
                })
                .disabled(s.busy),
            )
            .child(button(k, "save-step", "Save", true, Pour::save_step).disabled(s.busy));
    } else {
        bar = bar.child(link(k, "btn-edit-step", "Edit step", true, Pour::edit_step).disabled(s.busy));
    }
    bar
}

pub fn view(s: &Pour, k: Theme, width: f32, height: f32) -> El {
    let margin = Grid::new(width).margin;
    let Some((b, flow)) = s.current_flow() else {
        return col().px(margin).pt(32.).gap(12.).child(label("No flows yet.", "heading", k.ink)).child(link(
            k,
            "btn-new-flow",
            "New flow",
            true,
            |s, _| s.toggle_bulk(),
        ));
    };
    let mut selector = row().key("flow-selector").center_y().gap(24.).scroll_x().shrink().min_w(0.);
    for (i, (board, f)) in s.flows().enumerate() {
        let slug = if s.boards[board].smart() { &f.id } else { &f.slug };
        let title = if f.app_name.is_empty() { f.title.clone() } else { format!("{}   /   {}", f.title, f.app_name) };
        selector = selector.child(
            link(k, format!("flow-{}-{}", s.boards[board].slug, slug), &title, s.flow == i, move |s, tx| {
                s.flow = i;
                s.editor = None;
                s.choose_step(0, tx);
                tx.scroll_to_instant("flow-strip", 0., 0.);
                tx.scroll_to_instant("flow-jumps", 0., 0.);
            })
            .disabled(s.busy),
        );
    }
    let source = s.flow_source(b, flow);
    let lookup = |id: &str| s.flow_pick(source, id);
    let aspect = |step: &Step| if step.demo_screen.is_some() { 2.08 } else { lookup(&step.item_id).map_or(1., |p| s.item(p).aspect()) };
    let first = flow.steps.first().map_or(1., aspect);
    let t = tier("flow", width);
    let gap = t["gap"].as_f64().unwrap() as f32;
    let n = t[if first > 1. { "tallScreens" } else { "wideScreens" }].as_f64().unwrap() as f32;
    let h = (first * (width - margin - n * gap) / (n + shared("flow", "peek"))).min((height - 280.).max(160.));
    let mut jump = row().key("flow-jumps").center_y().gap(24.).w_full().scroll_x().px(margin).h(36.);
    let mut strip = row().key("flow-strip").scroll_x().scroll_x_wheel(true).w_full().gap(gap).px(margin).pt(6.).pb(8.);
    for (i, step) in flow.steps.iter().enumerate() {
        let name = if step.screen_name.is_empty() { format!("Screen {}", i + 1) } else { step.screen_name.clone() };
        let pick = lookup(&step.item_id);
        let w = h / aspect(step);
        let index = format!("{:02}", i + 1);
        let active = s.step == i;
        let lock = s.busy || s.editor.is_some();
        jump = jump.child(link(k, format!("jump-{i}"), &format!("{index}  {name}"), active, move |s, tx| s.choose_step(i, tx)).disabled(lock));
        let mut screen = if let Some(p) = pick {
            let pic =
                if let Some((flow, screen)) = step.demo_screen { crate::phone::phone(s, k, flow, screen, w, h) } else { image(s.item(p), w, h, k) };
            action(format!("step-{i}"), &name, move |s, tx| {
                s.choose_step(i, tx);
                s.inspect(p, format!("step-{i}"), tx);
            })
            .a11y_selected(active)
            .disabled(lock)
            .child(pic.a11y_hidden())
        } else {
            el().size(w, h).fill(k.tint).center().child(label("Missing screen", "body", k.soft))
        };
        if active {
            screen = screen.outline(2., 3., k.focus);
        }
        let note = [step.caption.as_str(), step.interaction.as_str()].into_iter().filter(|a| !a.is_empty()).collect::<Vec<_>>().join("  ·  ");
        let detail = if note.is_empty() { &name } else { &note };
        let caption = action(format!("select-step-{i}"), format!("Select {name} · {index} {detail}"), move |s, tx| s.choose_step(i, tx))
            .w(w)
            .min_h(24.)
            .gap(8.)
            .justify_start()
            .a11y_selected(active)
            .disabled(lock)
            .child(label(index, "body", k.soft))
            .child(label(detail, "body", k.ink).wrap().max_w((w - 28.).max(1.)));
        strip = strip.child(col().w(w).gap(12.).child(screen).child(caption));
    }
    let header = row().w_full().px(margin).gap(24.).center_y().justify_between().child(selector).child(
        row()
            .gap(24.)
            .center_y()
            .child(
                link(k, "btn-export-poster", "Export poster", true, Pour::export_poster)
                    .disabled(s.busy || s.editor.is_some() || source.smart() || flow.steps.is_empty()),
            )
            .child(
                link(k, "btn-add-step", "+ Add step", true, |s, _| s.open_dialog(Dialog::AddStep, "btn-add-step"))
                    .disabled(s.busy || s.editor.is_some() || s.boards[b].smart()),
            ),
    );
    let mut page = col().w(width).h_full().scroll(ScrollSpec::default()).pt(16.).gap(12.).child(header);
    if !flow.steps.is_empty() {
        page = page.child(jump);
        if !s.boards[b].smart() {
            page = page.child(tools(s, k, flow, margin));
        }
        page = page.child(strip);
    }
    page
}
