use crate::{
    Pour,
    brand::*,
    library::{self, Source, Step},
    view::{button, link, radio},
};
use rune::{El, Latest, Pixels, ScrollSpec, Tx, col, el, row};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

#[derive(Deserialize)]
struct Screen {
    #[serde(flatten)]
    step: Step,
    hash: String,
}

#[derive(Deserialize)]
pub struct Sequence {
    slug: String,
    title: String,
    app_name: String,
    revision: String,
    steps: Vec<Screen>,
}

#[derive(Default)]
pub struct Browser {
    pub request: Latest<Result<Vec<Sequence>, String>>,
    pub previews: Latest<Result<HashMap<String, Pixels>, String>>,
    pub review: Option<Review>,
}

pub struct Review {
    source: Source,
    board: String,
    trigger: String,
    sequences: Vec<Sequence>,
    selected: Option<usize>,
    pictures: HashMap<String, Pixels>,
    destination: String,
    picking: bool,
    error: Option<String>,
}

fn matches_source(reply: &Value, source: &Source) -> bool {
    reply["handle"] == source.handle && reply["node_url"] == source.node_url && reply["board_slug"] == source.board_slug
}

fn load(socket: &Path, source: Source) -> Result<Vec<Sequence>, String> {
    let mut reply = library::remote_command(socket, &["public-flows", &source.url(), "--handle", &source.handle])
        .map_err(|error| library::feature_error(error, "review public flows"))?;
    if !matches_source(&reply, &source) {
        return Err("The creator or board changed. Reopen it in Discover.".into());
    }
    let sequences: Vec<Sequence> = serde_json::from_value(reply["flows"].take()).map_err(|_| "Couldn’t read these flows.")?;
    if sequences.is_empty() {
        return Err("This board has no available flows.".into());
    }
    Ok(sequences)
}

fn previews(socket: &Path, source: Source, slug: &str, revision: &str, hashes: HashSet<String>) -> Result<HashMap<String, Pixels>, String> {
    let args = ["public-flows", &source.url(), "--handle", &source.handle, "--flow", slug, "--flow-revision", revision, "--cache"];
    let reply = library::remote_command(socket, &args).map_err(|error| library::feature_error(error, "load flow previews"))?;
    if !matches_source(&reply, &source)
        || reply["dry_run"] != false
        || !reply["flows"].as_array().is_some_and(|flows| flows.iter().any(|f| f["slug"] == slug && f["revision"] == revision))
    {
        return Err("Couldn’t verify the selected flow. Review the sequence again.".into());
    }
    let failed = reply["failed_hashes"].as_array().map(Vec::as_slice).unwrap_or_default();
    if reply["failed"] != failed.len() || failed.iter().any(|value| !value.as_str().is_some_and(|hash| hashes.contains(hash))) {
        return Err("Some previews could not be verified. Review the sequence again.".into());
    }
    let root = library::root(socket);
    let pictures = hashes
        .into_iter()
        .filter(|hash| !failed.iter().any(|value| value == hash))
        .filter_map(|hash| library::discovery_thumbnail(&root, &source.handle, &hash).map(|pixels| (hash, pixels)))
        .collect();
    Ok(pictures)
}

impl Browser {
    pub fn close(&mut self) {
        self.request.cancel();
        self.previews.cancel();
        self.review = None;
    }

    fn reload(&mut self, socket: &Path) {
        let Some(review) = &mut self.review else { return };
        review.sequences.clear();
        review.selected = None;
        review.error = None;
        self.previews.cancel();
        let socket = socket.to_owned();
        self.request.request(review.source.clone(), move |source| load(&socket, source));
    }

    fn choose(&mut self, socket: &Path, index: usize, tx: &mut Tx) {
        let Some(review) = &mut self.review else { return };
        if review.selected == Some(index) {
            return;
        }
        review.selected = Some(index);
        review.pictures.clear();
        self.load_previews(socket);
        tx.scroll_to_instant("public-flow-steps", 0., 0.);
    }

    fn load_previews(&self, socket: &Path) {
        let Some(review) = &self.review else { return };
        let Some(index) = review.selected else { return };
        let sequence = &review.sequences[index];
        let hashes = sequence.steps.iter().map(|screen| screen.hash.clone()).collect();
        let (slug, revision) = (sequence.slug.clone(), sequence.revision.clone());
        let socket = socket.to_owned();
        self.previews.request(review.source.clone(), move |source| previews(&socket, source, &slug, &revision, hashes));
    }

    pub fn poll(&mut self, socket: &Path, tx: &mut Tx) -> bool {
        let Some(review) = &mut self.review else { return false };
        if let Some(result) = self.request.take() {
            match result {
                Ok(sequences) => {
                    review.sequences = sequences;
                    if review.sequences.len() == 1 {
                        self.choose(socket, 0, tx);
                    }
                }
                Err(error) => review.error = Some(error),
            }
        } else if let Some(result) = self.previews.take() {
            match result {
                Ok(pictures) => review.pictures = pictures,
                Err(error) => {
                    review.error = Some(error);
                    if !review.picking {
                        tx.focus("reload-public-flow", true);
                    }
                }
            }
        } else {
            return false;
        }
        tx.instant();
        true
    }
}

impl Pour {
    pub fn open_public_flow(&mut self, b: usize, trigger: &str) {
        if self.busy || self.transfer.is_some() || self.demo {
            return;
        }
        let board = &self.remote_boards()[b];
        let source = Source {
            handle: board.owner.clone(),
            board_slug: board.slug.clone(),
            node_url: board.node_url.trim_end_matches('/').to_owned(),
            ..Default::default()
        };
        self.pictures.flows.review = Some(Review {
            source,
            board: board.title.clone(),
            trigger: trigger.into(),
            destination: self.writable_board().map_or_else(|| "inbox".into(), |i| self.boards[i].slug.clone()),
            sequences: vec![],
            selected: None,
            pictures: HashMap::new(),
            picking: false,
            error: None,
        });
        self.message.clear();
        self.pictures.flows.reload(&self.socket);
    }

    pub fn close_public_flow(&mut self, tx: &mut Tx) {
        if self.busy || self.transfer.is_some() {
            return;
        }
        if let Some(review) = &mut self.pictures.flows.review
            && review.picking
        {
            review.picking = false;
            tx.focus("flow-destination", true);
        } else {
            self.pictures.flows.close();
        }
        tx.instant();
    }

    fn save_public_flow(&mut self, _: &mut Tx) {
        let Some(review) = &self.pictures.flows.review else { return };
        let Some(sequence) = review.selected.map(|i| &review.sequences[i]) else { return };
        if review.error.is_some() || self.pictures.flows.previews.is_busy() || review.destination_name(self).is_none() {
            return;
        }
        let (source, dest) = (review.source.clone(), review.destination.clone());
        let (slug, revision, count) = (sequence.slug.clone(), sequence.revision.clone(), sequence.steps.len());
        self.background(
            "Saving flow…",
            move |socket| {
                let args = [
                    "repour",
                    &source.url(),
                    "--handle",
                    &source.handle,
                    "--flow",
                    &slug,
                    "--flow-revision",
                    &revision,
                    "--require-private",
                    "--into",
                    &dest,
                ];
                let result = library::remote_command(socket, &args).and_then(|reply| {
                    let flow = &reply["flow"];
                    if reply["dry_run"] != false
                        || reply["board"]["slug"] != dest
                        || !matches_source(flow, &source)
                        || flow["revision"] != revision
                        || flow["flow_slug"] != slug
                        || flow["step_count"] != count
                    {
                        return Err("Couldn’t confirm the saved flow.".into());
                    }
                    let local = flow["local_slug"].as_str().ok_or("Missing saved flow.")?;
                    Ok((dest, local.to_owned(), reply["changed"] == true))
                });
                Ok(result)
            },
            |s, tx, result, fresh| {
                if !fresh {
                    s.pictures.flows.close();
                    return;
                }
                match result {
                    Err(error) => {
                        if let Some(review) = &mut s.pictures.flows.review {
                            review.error = Some(error);
                            tx.focus("reload-public-flow", true);
                        }
                    }
                    Ok((dest, local, changed)) => {
                        s.pictures.flows.close();
                        let Some(index) = s.flow_index(&dest, &local) else {
                            s.message = "Couldn’t find the saved flow. Refresh the library.".into();
                            return;
                        };
                        s.go(2);
                        s.flow = index;
                        tx.scroll_to_instant("flow-strip", 0., 0.);
                        tx.scroll_to_instant("flow-jumps", 0., 0.);
                        tx.scroll_into_view(format!("flow-{dest}-{local}"));
                        let (b, _) = s.current_flow().unwrap();
                        let name = &s.boards[b].title;
                        s.message = if changed { format!("Flow saved to {name}") } else { format!("Flow already in {name}") };
                    }
                }
            },
        );
    }
}

impl Review {
    fn destination_name<'a>(&self, s: &'a Pour) -> Option<&'a str> {
        match s.boards.iter().find(|b| b.slug == self.destination) {
            Some(board) => board.private_destination().then_some(&board.title),
            None => (self.destination == "inbox").then_some("Inbox"),
        }
    }

    fn destinations(&self, s: &Pour, k: Theme) -> El {
        let mut list = col().w_full().key("flow-destinations").gap(4.);
        let entry = |slug: &str, title: &str| {
            let selected = self.destination == slug;
            let slug = slug.to_owned();
            radio(k, format!("flow-into-{slug}"), title, selected, move |s, tx| {
                if let Some(review) = &mut s.pictures.flows.review {
                    review.destination = slug.clone();
                    s.close_public_flow(tx);
                }
            })
            .justify_start()
            .w_full()
        };
        if !s.boards.iter().any(|b| b.slug == "inbox") {
            list = list.child(entry("inbox", "Inbox"));
        }
        for board in s.boards.iter().filter(|b| b.private_destination()) {
            list = list.child(entry(&board.slug, &board.title));
        }
        list
    }

    fn strip(&self, s: &Pour, sequence: &Sequence, k: Theme, width: f32, height: f32) -> El {
        let mut strip = row().key("public-flow-steps").w_full().scroll_x().scroll_x_wheel(true).gap(16.).pb(8.);
        let h = (height - 360.).clamp(176., 356.);
        let column = ((width - 64.) / 5.).max(154.);
        for (i, screen) in sequence.steps.iter().enumerate() {
            let step = &screen.step;
            let name = if step.screen_name.is_empty() { "Screen" } else { &step.screen_name };
            let title = format!("{:02}   {name}", i + 1);
            let pixels = self.pictures.get(&screen.hash);
            let aspect = pixels.map_or(0.5, |px| {
                let (w, h) = px.size();
                w as f32 / h as f32
            });
            let w = (aspect * h).min(width * 0.75).max(column);
            let plate = el().key(format!("public-flow-step-{}", i + 1)).role("image").label(&title).size(w, h);
            let plate = if let Some(px) = pixels {
                plate.pixels_fit(px, rune::SurfaceFit::Fit)
            } else {
                let text = if s.pictures.flows.previews.is_busy() { "Loading…" } else { "Preview unavailable" };
                plate.fill(k.sunken).center().child(label(text, "caption", k.soft))
            };
            let mut card = col().w(w).gap(6.).child(plate).child(label(title, "label", k.ink).max_w(w).wrap());
            if !step.caption.is_empty() {
                card = card.child(label(&step.caption, "caption", k.soft).max_w(w).wrap());
            }
            if !step.interaction.is_empty() {
                card = card.child(label(&step.interaction, "caption", k.ink).max_w(w).wrap());
            }
            strip = strip.child(card);
        }
        strip
    }
}

pub fn view(s: &Pour, review: &Review, k: Theme, w: f32, height: f32) -> El {
    let width = if review.picking { 420. } else { (w - 96.).min(1056.) };
    let inner = width - 50.;
    let saving = s.busy || s.transfer.is_some();
    let current = review.selected.map(|i| &review.sequences[i]);
    let title = if review.picking { "Private board" } else { current.map_or("Board flows", |f| f.title.as_str()) };
    let mut panel = col()
        .key("public-flow-review")
        .label("Review public flow")
        .role("dialog")
        .modal_tx(true, Pour::close_public_flow)
        .focus_return(&review.trigger)
        .w(width)
        .max_h(height - 48.)
        .scroll(ScrollSpec::default())
        .px(24.)
        .py(20.)
        .gap(16.)
        .fill(k.raised)
        .radius(shared("radius", "panel"))
        .border(1., k.strong)
        .child(row().w_full().center_y().gap(16.).child(label(title, "title", k.ink).min_w(0.).grow(1.).truncate()).child(
            link(k, "close-public-flow", if review.picking { "Back" } else { "Close" }, false, Pour::close_public_flow).disabled(saving).autofocus(),
        ));
    if review.picking {
        panel = panel.child(review.destinations(s, k));
    } else {
        let mut credit = format!("@{}  ·  {}", review.source.handle, review.board);
        if let Some(sequence) = current {
            if !sequence.app_name.is_empty() {
                credit.push_str(&format!("  ·  {}", sequence.app_name));
            }
            let n = sequence.steps.len();
            credit.push_str(&format!("  ·  {n} {}", if n == 1 { "step" } else { "steps" }));
        }
        panel = panel.child(label(credit, "body", k.soft).max_w(inner).wrap());
        if s.pictures.flows.request.is_busy() {
            panel = panel.child(label("Loading flows…", "body", k.soft).role("status"));
        }
        if let Some(error) = &review.error {
            panel = panel.child(
                row().w_full().center_y().gap(16.).child(label(error, "body", k.danger).role("alert").min_w(0.).grow(1.).wrap()).child(button(
                    k,
                    "reload-public-flow",
                    "Review again",
                    true,
                    |s, _| s.pictures.flows.reload(&s.socket),
                )),
            );
        } else {
            if review.sequences.len() > 1 {
                let mut choices = row().w_full().key("public-flow-options").scroll_x().scroll_x_wheel(true).gap(8.);
                for (i, sequence) in review.sequences.iter().enumerate() {
                    choices = choices.child(
                        radio(k, format!("choose-flow-{}", sequence.slug), &sequence.title, review.selected == Some(i), move |s, tx| {
                            s.pictures.flows.choose(&s.socket, i, tx);
                        })
                        .disabled(saving),
                    );
                }
                panel = panel.child(choices);
            }
            if let Some(sequence) = current {
                let destination = review.destination_name(s);
                let dest = destination.map_or_else(|| "Choose a private board".into(), |name| format!("Private  ·  {name}"));
                let mut status = row().grow(1.).gap(12.).center_y().justify_end();
                let missing = sequence.steps.iter().filter(|step| !review.pictures.contains_key(&step.hash)).count();
                if missing > 0 && !s.pictures.flows.previews.is_busy() {
                    let message = if missing == 1 { "1 preview unavailable".into() } else { format!("{missing} previews unavailable") };
                    status = status.child(label(message, "caption", k.soft).role("status").key("public-flow-missing")).child(
                        link(k, "retry-flow-previews", "Retry previews", true, |s, _| s.pictures.flows.load_previews(&s.socket)).disabled(saving),
                    );
                }
                panel = panel.child(review.strip(s, sequence, k, inner, height)).child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(16.)
                        .child(
                            crate::view::action("flow-destination", &dest, |s, _| {
                                if let Some(review) = &mut s.pictures.flows.review {
                                    review.picking = true;
                                }
                            })
                            .h(36.)
                            .min_w(0.)
                            .gap(8.)
                            .hover_group()
                            .child(label(dest, "label", k.soft).group_color(k.ink).min_w(0.).truncate())
                            .child(label("⌄", "body", k.soft).a11y_hidden())
                            .disabled(saving),
                        )
                        .child(status)
                        .child(
                            button(k, "repour-flow", if saving { "Saving…" } else { "Save flow" }, true, Pour::save_public_flow)
                                .disabled(saving || s.pictures.flows.previews.is_busy() || destination.is_none()),
                        ),
                );
            }
        }
    }
    el().absolute(0., 0.).w_full().h_full().fill(k.scrim).center().child(panel)
}
