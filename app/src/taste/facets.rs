use super::{Entry, domain, ranked, tags, top};
use crate::{
    MOODS, Pour,
    brand::*,
    library::{self, Board, Exif},
    search,
    studio::Studio,
    view::{link, radio},
};
use rune::{El, row};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
pub(super) struct Facets {
    #[serde(skip)]
    extra_rows: usize,
    kinds: Vec<Entry>,
    tags: Vec<Entry>,
    domains: Vec<Entry>,
    cameras: Vec<Entry>,
    orientations: Vec<Entry>,
    moods: Vec<Entry>,
}

pub(super) fn read(socket: &Path, slug: Option<&str>) -> Result<Facets, String> {
    let mut args = vec!["facets"];
    args.extend(slug);
    let value = library::call(socket, &args)?;
    serde_json::from_value(value).map_err(|_| "Couldn’t read the facet counts.".into())
}

pub(super) fn local(boards: &[Board], scope: Option<usize>) -> Facets {
    let boards = boards.iter().enumerate().filter(|(i, b)| scope.map_or(!b.smart(), |index| *i == index)).map(|(_, b)| b);
    let items = boards.clone().flat_map(|b| &b.items);
    let flows = boards.clone().flat_map(|b| &b.flows);
    let covers = boards.flat_map(|b| {
        b.flows.iter().filter_map(|f| f.steps.iter().find_map(|step| b.items.iter().find(|it| it.id == step.item_id && !it.palette.is_empty())))
    });
    let moods = items.clone().chain(covers).flat_map(|it| MOODS.into_iter().filter(move |(id, _)| it.matches_mood(id)).map(|(id, _)| id.to_owned()));
    let orientations =
        items.clone().filter_map(|it| ["portrait", "landscape", "square"].into_iter().find(|id| search::oriented(it, id)).map(String::from));
    Facets {
        extra_rows: 0,
        kinds: ranked(items.clone().map(|it| it.kind.clone()).chain(flows.clone().map(|_| "flow".into())), usize::MAX),
        tags: tags(items.clone().map(|it| &it.tags).chain(flows.map(|f| &f.tags)), usize::MAX),
        domains: ranked(items.clone().filter_map(|it| domain(&it.source_url)), usize::MAX),
        cameras: ranked(items.filter_map(|it| it.exif.as_ref().map(Exif::camera)), usize::MAX),
        orientations: ranked(orientations, 3),
        moods: ranked(moods, 6),
    }
}

impl Pour {
    fn scope_facets(&mut self, scope: Option<usize>) {
        if self.busy {
            return;
        }
        let Some(Studio::Taste(t)) = &mut self.studio else { return };
        if t.scope == scope {
            return;
        }
        if self.demo {
            t.facets = Some(local(&self.boards, scope));
            t.scope = scope;
            return;
        }
        let slug = scope.map(|i| self.boards[i].slug.clone());
        self.studio_request(
            move |socket| read(socket, slug.as_deref()),
            move |s, data| {
                if let Some(Studio::Taste(t)) = &mut s.studio {
                    t.facets = Some(data);
                    t.scope = scope;
                }
            },
        );
    }
}

pub(super) fn view(s: &Pour, data: &Facets, scope: Option<usize>, k: Theme, width: f32, height: f32) -> El {
    let compact = height < 624.;
    let mut page = crate::studio::page(width, height).key("taste-facets").pt(16.).pb(16.).gap(if compact { 16. } else { 24. });
    if let Some(i) = s.active_board() {
        let choices = row()
            .role("radiogroup")
            .label("Facet scope")
            .center_y()
            .gap(4.)
            .child(radio(k, "facets-library", "Library", scope.is_none(), |s, _| s.scope_facets(None)).aria_disabled(s.busy))
            .child(
                radio(k, "facets-board", "Board", scope.is_some(), move |s, _| s.scope_facets(Some(i)))
                    .label(format!("Board · {}", s.boards[i].title))
                    .aria_disabled(s.busy),
            );
        let mut header = row().w_full().center_y().gap(16.).child(choices);
        if scope.is_some() {
            header = header.child(label(&s.boards[i].title, "body", k.soft).min_w(0.).truncate());
        }
        page = page.child(header);
    }
    let gap = if width < 900. { 32. } else { 64. };
    let column = (width - gap * 2.) / 3.;
    let limit = 12 + data.extra_rows;
    let mut more = false;
    for groups in [
        [("Kinds", &data.kinds), ("Orientations", &data.orientations), ("Moods", &data.moods)],
        [("Top tags", &data.tags), ("Top domains", &data.domains), ("Cameras", &data.cameras)],
    ] {
        let mut line = row().gap(gap);
        for (title, entries) in groups {
            more |= entries.len() > limit;
            line = line.child(top(k, title, &entries[..entries.len().min(limit)], column, if compact { 20. } else { 24. }));
        }
        page = page.child(line);
    }
    if more {
        page = page.child(
            link(k, "facets-more", "Show more", true, |s, _| {
                if let Some(Studio::Taste(t)) = &mut s.studio
                    && let Some(data) = &mut t.facets
                {
                    data.extra_rows += 24;
                }
            })
            .disabled(s.busy),
        );
    }
    page
}
