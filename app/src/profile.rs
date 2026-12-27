use crate::{
    Pour,
    brand::*,
    library,
    studio::Studio,
    view::{action, button, field_rule, image},
};
use rune::{El, ScrollSpec, TextEdit, Tx, col, el, row, text_input};
use serde::Deserialize;
use std::path::Path;

#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub handle: String,
    pub node_url: String,
    pub display_name: String,
    pub bio: String,
    pub website: String,
    pub pinned_boards: Vec<String>,
}

impl Profile {
    pub fn read(socket: &Path) -> Result<Self, String> {
        std::fs::File::open(library::root(socket).join("pour.json"))
            .ok()
            .and_then(|f| serde_json::from_reader(f).ok())
            .ok_or_else(|| "Couldn’t read your profile. Check pour.json.".into())
    }

    fn save(&self, socket: &Path, original: &Self) -> Result<(), String> {
        if Self::read(socket)? != *original {
            return Err("Profile changed. Reopen it to see the latest version.".into());
        }
        let pins = self.pinned_boards.join(",");
        let result = library::call(
            socket,
            &["profile", "--display-name", &self.display_name, "--bio", &self.bio, "--website", &self.website, "--pin-boards", &pins],
        )
        .map_err(|error| {
            if error == "Unsupported socket command" || error.starts_with("Unknown option") {
                "Update Pour and restart the daemon to edit your profile.".to_string()
            } else {
                error
            }
        })?;
        if result["dry_run"] != false || Self::read(socket)? != *self {
            return Err("Couldn’t confirm the saved profile. Reopen it to check.".into());
        }
        Ok(())
    }
}

pub fn sample() -> Profile {
    Profile {
        handle: "ines".into(),
        display_name: "Inés Mora".into(),
        bio: "Collecting quiet places, printed matter and the last light of the day.".into(),
        website: "https://ines.example".into(),
        pinned_boards: vec!["nature".into(), "graphic-design".into()],
        ..Default::default()
    }
}

pub struct Editor {
    original: Profile,
    name: TextEdit,
    bio: TextEdit,
    website: TextEdit,
    pins: Vec<String>,
}

impl Editor {
    fn error(&self) -> Option<(&'static str, &'static str)> {
        if self.bio.text.len() > 280 {
            return Some(("profile-bio", "Keep your bio within 280 bytes."));
        }
        let url = &self.website.text;
        let host = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://")).and_then(|s| s.split(['/', '?', '#']).next());
        if !url.is_empty() && (host.is_none_or(str::is_empty) || url.contains(|c: char| c.is_whitespace() || c.is_control() || c == '\\')) {
            return Some(("profile-website", "Use an http:// or https:// address without spaces."));
        }
        for (key, text) in [("profile-name", &self.name.text), ("profile-bio", &self.bio.text)] {
            if text.starts_with("--") {
                return Some((key, "Names and bios can’t start with --."));
            }
        }
        None
    }
}

impl Pour {
    pub fn open_profile(&mut self, trigger: &str) {
        if self.busy {
            return;
        }
        let original = if self.scene {
            self.sample_profile.clone()
        } else if self.demo {
            self.message = "Connect to the library to edit your profile.".into();
            return;
        } else {
            match Profile::read(&self.socket) {
                Ok(profile) => profile,
                Err(message) => {
                    self.message = message;
                    return;
                }
            }
        };
        let pins =
            original.pinned_boards.iter().filter(|slug| self.boards.iter().any(|b| b.visibility == "public" && b.slug == **slug)).cloned().collect();
        self.start_studio(
            trigger,
            Studio::Profile(Box::new(Editor {
                name: TextEdit::new(&original.display_name),
                bio: TextEdit::new(&original.bio),
                website: TextEdit::new(&original.website),
                pins,
                original,
            })),
        );
    }

    fn profile_editor(&mut self) -> &mut Editor {
        let Some(Studio::Profile(editor)) = &mut self.studio else { unreachable!() };
        editor
    }

    fn save_profile(&mut self, _: &mut Tx) {
        let Some(Studio::Profile(editor)) = &self.studio else { return };
        if self.busy || editor.error().is_some() {
            return;
        }
        let profile = Profile {
            display_name: editor.name.text.clone(),
            bio: editor.bio.text.clone(),
            website: editor.website.text.clone(),
            pinned_boards: editor.pins.clone(),
            ..editor.original.clone()
        };
        if self.scene {
            self.sample_profile = profile;
            self.close_studio();
            self.message = "Sample profile saved".into();
            return;
        }
        let original = editor.original.clone();
        self.studio_request(
            move |socket| profile.save(socket, &original),
            |s, ()| {
                s.close_studio();
                s.message = "Profile saved".into();
            },
        );
    }
}

pub fn view(s: &Pour, editor: &Editor, k: Theme, height: f32, now: i64) -> El {
    let edited = editor.name.text != editor.original.display_name
        || editor.bio.text != editor.original.bio
        || editor.website.text != editor.original.website
        || editor.pins != editor.original.pinned_boards;
    let error = editor.error();
    let compact = height < 736.;
    let field = |key: &'static str, title: &'static str, value: &TextEdit, bind: fn(&mut Editor) -> &mut TextEdit| {
        let bio = key == "profile-bio";
        let invalid = error.is_some_and(|(field, _)| field == key);
        let mut heading = row().w_full().justify_between().child(label(title, "caption", k.soft));
        let mut input = text_input(value, font("body"))
            .key(key)
            .label(title)
            .w_full()
            .color(k.ink)
            .selection_color(k.selected)
            .on_edit(move |s: &mut Pour| bind(s.profile_editor()))
            .on_input_change(|s: &mut Pour, tx| {
                s.message.clear();
                tx.instant();
            })
            .disabled(s.busy);
        if bio {
            let bytes = value.text.len();
            let chars = value.text.chars().count();
            let count = if chars == bytes { format!("{chars} / 280") } else { format!("{chars} characters  ·  {bytes} / 280 bytes") };
            heading = heading.child(label(count, "caption", if invalid { k.danger } else { k.soft }).key("profile-count"));
            input = input.h(64.).return_inserts_newline(true).indent_with_tab(false);
        } else {
            input = input.h(36.).single_line();
        }
        if key == "profile-name" {
            input = input.autofocus();
        }
        col().w_full().gap(4.).child(heading).child(field_rule(input, s, k, key, invalid))
    };
    let mut pins = col()
        .key("profile-pins")
        .w_full()
        .max_h(if height < 620. {
            80.
        } else if compact {
            120.
        } else {
            160.
        })
        .scroll(ScrollSpec::default());
    let mut empty = true;
    for board in s.boards.iter().filter(|b| b.visibility == "public" && !b.smart()) {
        empty = false;
        let slug = board.slug.clone();
        let pinned = editor.pins.contains(&slug);
        let mut title = row().center_y().gap(12.).min_w(0.).shrink();
        if let Some(index) = board.cover_indices().next() {
            title = title.child(image(&board.items[index], 28., 28., k).a11y_hidden());
        }
        let mut check = el().size(16., 16.).border(1., if pinned { k.ink } else { k.soft }).radius(4.).center();
        if pinned {
            check = check.child(el().size(8., 8.).radius(2.).fill(k.ink));
        }
        pins = pins.child(
            action(format!("profile-pin-{slug}"), &board.title, move |s, _| {
                let editor = s.profile_editor();
                if let Some(index) = editor.pins.iter().position(|id| id == &slug) {
                    editor.pins.remove(index);
                } else {
                    editor.pins.push(slug.clone());
                }
                s.message.clear();
            })
            .role("checkbox")
            .checked(pinned)
            .disabled(s.busy)
            .w_full()
            .h(40.)
            .justify_between()
            .gap(12.)
            .hover_fill(k.tint)
            .child(title.child(label(&board.title, "body", k.ink).min_w(0.).truncate().a11y_hidden()))
            .child(check),
        );
    }
    if empty {
        pins = pins.child(label("No public boards yet.", "body", k.soft));
    }
    let mut header = row().w_full().center_y().justify_between().child(label("Edit profile", "title", k.ink));
    if !editor.original.handle.is_empty() {
        header = header.child(label(format!("@{}", editor.original.handle.trim_start_matches('@')), "body", k.soft).max_w(200.).truncate());
    }
    let mut panel = col()
        .key("profile-modal")
        .role("dialog")
        .label("Edit profile")
        .modal_tx(true, |s: &mut Pour, tx: &mut Tx| {
            s.close_studio();
            tx.instant()
        })
        .focus_return(&s.layer_trigger)
        .w(496.)
        .max_h(height - 32.)
        .scroll(ScrollSpec::default())
        .px(32.)
        .py(if compact { 20. } else { 28. })
        .gap(if compact { 12. } else { 20. })
        .fill(k.raised)
        .border(1., k.strong)
        .radius(10.)
        .child(header)
        .child(field("profile-name", "Display name", &editor.name, |e| &mut e.name))
        .child(field("profile-bio", "Bio", &editor.bio, |e| &mut e.bio))
        .child(field("profile-website", "Website", &editor.website, |e| &mut e.website))
        .child(col().gap(6.).w_full().child(label("Pinned boards", "caption", k.soft)).child(pins))
        .child(crate::portfolio::view(s, k, now, 430., s.busy, edited).pt(12.).border_sides([1., 0., 0., 0.], k.line));
    if let Some(message) = error.map(|(_, message)| message).or_else(|| (!s.message.is_empty()).then_some(&s.message)) {
        panel = panel.child(label(message, "body", k.danger).role("alert").max_w(430.).wrap());
    }
    panel = panel.child(
        row().w_full().gap(8.).justify_end().child(button(k, "profile-cancel", "Cancel", false, |s, _| s.close_studio()).disabled(s.busy)).child(
            button(k, "profile-save", if s.busy { "Saving…" } else { "Save profile" }, true, Pour::save_profile)
                .disabled(s.busy || s.portfolio.working || error.is_some()),
        ),
    );
    el().absolute(0., 0.).w_full().h_full().center().fill(k.scrim).child(panel)
}
