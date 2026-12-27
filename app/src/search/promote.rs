use crate::{
    Dialog, Pour,
    library::{self, Board, Smart},
};
use rune::{TextEdit, Tx};
use std::path::Path;

#[derive(Default)]
pub struct Promotion {
    pub slug: TextEdit,
    pub matches: Option<usize>,
    generation: u64,
    due: Option<i64>,
}

struct Proposal {
    title: String,
    slug: String,
    spec: Smart,
}

impl Proposal {
    fn read(s: &Pour) -> Result<Self, &'static str> {
        let spec = s.search_spec()?;
        let title = s.draft.text.trim();
        let slug = &s.promotion.slug.text;
        if !s.has_search() {
            return Err("Choose a search or filter first.");
        }
        if title.is_empty() {
            return Err("Give the smart board a title.");
        }
        if title.starts_with("--") || slug.trim_start().starts_with("--") {
            return Err("The title and slug can’t start with --.");
        }
        if !library::valid_slug(slug) {
            return Err("Use 1–80 lowercase letters, digits or underscores. Hyphens go inside the slug.");
        }
        if s.boards.iter().any(|b| b.slug == *slug) {
            return Err("A board with this slug already exists.");
        }
        Ok(Self { title: title.into(), slug: slug.clone(), spec })
    }

    fn send(&self, socket: &Path, dry: bool) -> Result<usize, String> {
        let mut args = vec!["search".into()];
        self.spec.add_rules(&mut args);
        args.extend(["--save-smart".into(), self.slug.clone(), "--title".into(), self.title.clone()]);
        if dry {
            args.push("--dry-run".into());
        }
        let reply = library::command(socket, &args).map_err(|e| library::feature_error(e, "save searches as smart boards"))?;
        let board = &reply["board"];
        let invalid = if dry {
            "Couldn’t confirm this search. Update Pour and restart the daemon."
        } else {
            "Couldn’t confirm the saved board. Refresh the library before retrying."
        };
        let count = board["items"].as_array().ok_or(invalid)?.len() + board["flows"].as_array().ok_or(invalid)?.len();
        if reply["changed"] != true
            || reply["dry_run"] != dry
            || reply["matches"] != count
            || board["slug"] != self.slug
            || board["title"] != self.title
            || board["visibility"] != "private"
            || serde_json::from_value::<Smart>(board["smart"].clone()).ok().as_ref() != Some(&self.spec)
        {
            return Err(invalid.into());
        }
        Ok(count)
    }
}

impl Pour {
    pub fn start_promotion(&mut self) {
        let mut title = self.query.text.trim().to_owned();
        if title.is_empty() {
            let kind = self.kind.map(|value| match value {
                "styleguide" => "style guides",
                "save" => "images",
                "note" => "notes",
                _ => value,
            });
            let mut parts = [self.mood, self.tag.as_deref(), self.section.as_deref(), self.orientation, kind, Some(self.camera.text.trim())]
                .into_iter()
                .flatten()
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if !self.min_width.text.trim().is_empty() {
                parts.push(format!("{} px and up", self.min_width.text.trim()));
            }
            title = parts.join(" ");
        }
        if let Some(first) = title.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        let mut base = library::board_slug(&title);
        base.truncate(70);
        let base = if base.is_empty() { "saved-search" } else { base.trim_end_matches('-') };
        let mut slug = base.to_owned();
        let mut n = 2;
        while self.boards.iter().any(|b| b.slug == slug) {
            slug = format!("{base}-{n}");
            n += 1;
        }
        self.draft = TextEdit::new(title);
        self.promotion.slug = TextEdit::new(slug);
        self.promotion.generation += 1;
        self.check_promotion();
    }

    pub fn draft_changed(&mut self, tx: &mut Tx) {
        self.message.clear();
        if self.dialog == Some(Dialog::SaveSearch) {
            self.promotion.generation += 1;
            self.promotion.matches = None;
            let due = tx.unix_ms() + 180;
            self.promotion.due = Some(due);
            tx.wake_at_unix(due);
            tx.instant();
        }
    }

    pub fn poll_promotion(&mut self, tx: &mut Tx) -> bool {
        if self.dialog == Some(Dialog::SaveSearch) && self.promotion.due.is_some_and(|at| tx.unix_ms() >= at) {
            self.check_promotion();
            tx.instant();
            return true;
        }
        false
    }

    fn check_promotion(&mut self) {
        self.promotion.due = None;
        self.promotion.matches = None;
        let proposal = match Proposal::read(self) {
            Ok(value) => value,
            Err(error) => {
                self.message = error.into();
                return;
            }
        };
        if self.demo {
            let (items, flows) = proposal.spec.demo_matches(&self.boards);
            self.promotion.matches = Some(items.len() + flows.len());
            return;
        }
        let (socket, handle, generation) = (self.socket.clone(), self.handle.clone(), self.promotion.generation);
        std::thread::spawn(move || {
            let result = proposal.send(&socket, true);
            handle.update(move |s, tx| {
                if s.dialog == Some(Dialog::SaveSearch) && generation == s.promotion.generation {
                    match result {
                        Ok(count) => s.promotion.matches = Some(count),
                        Err(error) => s.message = error,
                    }
                    tx.instant();
                }
            });
        });
    }

    pub fn save_search(&mut self) {
        if self.busy || self.promotion.matches.is_none() || !self.message.is_empty() {
            return;
        }
        let Ok(proposal) = Proposal::read(self) else { return };
        self.promotion.matches = None;
        if self.demo {
            let Proposal { title, slug, spec } = proposal;
            let (items, flows) = spec.demo_matches(&self.boards);
            self.boards.push(Board { title, slug, visibility: "private".into(), smart: Some(spec), items, flows, ..Default::default() });
            self.search_saved(self.boards.len() - 1);
            return;
        }
        self.update_library(
            move |socket| {
                proposal.send(socket, false)?;
                Ok(proposal)
            },
            |s, tx, p| {
                if let Some(index) = s
                    .boards
                    .iter()
                    .position(|b| b.slug == p.slug && b.title == p.title && b.visibility == "private" && b.smart.as_ref() == Some(&p.spec))
                {
                    s.search_saved(index);
                    tx.scroll_to_instant("wall-scroll", 0., 0.);
                    tx.focus("toggle-boards", false);
                } else {
                    s.message = "Couldn’t confirm the smart board. Refresh the library.".into();
                }
            },
        );
    }

    fn search_saved(&mut self, index: usize) {
        self.go(0);
        self.select_board(Some(index));
        self.message = format!("Saved smart board {}", self.boards[index].title);
    }
}
