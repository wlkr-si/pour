use crate::{Pour, brand::*, view::image};
use rune::{Color, El, col, el, row};
pub fn phone(s: &Pour, k: Theme, flow: usize, n: usize, w: f32, h: f32) -> El {
    let unit = w / 202.;
    let label = |word: &str, size: f32, weight: f32, color| {
        rune::text(word.to_string())
            .font(rune::TextStyle { size: size * unit, weight, line_height: size * unit * 1.22, tracking: -size * unit * 0.02, ..font("body") })
            .color(color)
    };
    let travel = flow == 0;
    let ink = rgb(if travel { "#122C29" } else { "#1C1828" });
    let paper = rgb(if travel { "#F4F2E9" } else { "#FFF8EE" });
    let bright = if travel { rgb("#D8F6B9") } else { rgb("#FE643D") };
    let art = |id: usize, width, height| {
        s.boards
            .iter()
            .flat_map(|b| &b.items)
            .find(|a| a.poster == Some(id))
            .map_or_else(|| el().size(width, height).fill(k.tint), |item| image(item, width, height, k))
    };
    let words = if travel {
        ["Roam", "Where next?", "Costa Blanca", "Choose dates", "You’re going."]
    } else {
        ["Folio", "New editions", "Phase shift", "Select edition", "On its way."]
    };
    let buttons = if travel {
        ["Start exploring", "See all trips", "Choose dates", "Reserve trip", "View itinerary"]
    } else {
        ["Shop prints", "View collection", "Pick an edition", "Add to bag", "Track delivery"]
    };
    let ids = if travel { [0, 9, 3, 14, 0] } else { [1, 12, 6, 8, 7] };
    let mut screen = col().size(w, h).clip_rounded(0.).border(1., k.edge).fill(paper);
    let pad = 16. * unit;
    let inside = w - pad * 2.;
    let status = row().w(inside).center_y().justify_between().child(label("9:41", 10., 500., ink)).child(
        row()
            .gap(3.)
            .center_y()
            .child(el().size(9., 6.).radius(2.).fill(ink))
            .child(el().size(14., 7.).radius(2.).border(1., ink).child(el().absolute(1., 1.).size(9., 5.).fill(ink))),
    );
    screen = screen.child(status.absolute(pad, 12. * unit));
    if n == 0 {
        screen = screen.child(art(ids[0], w, h).absolute(0., 0.)).child(label(words[0], 48., 500., Color::WHITE).absolute(pad, h * 0.54)).child(
            label(if travel { "Small trips, longer days." } else { "Prints in small numbers." }, 13., 400., Color::WHITE).absolute(pad, h * 0.72),
        );
    } else {
        let heading = if travel { "ROAM    /    TRIPS" } else { "FOLIO    /    SHOP" };
        screen =
            screen.child(label(heading, 10., 500., ink).absolute(pad, 46. * unit)).child(label(words[n], 21., 500., ink).absolute(pad, 67. * unit));
        if n == 1 {
            screen = screen
                .child(art(ids[n], inside, h * 0.26).absolute(pad, 111. * unit))
                .child(label(if travel { "Island escapes" } else { "Échos, 03" }, 15., 500., ink).absolute(pad, 117. * unit + h * 0.26));
            for i in 0..2 {
                let width = (inside - 10.) / 2.;
                screen = screen.child(art(ids[i + 2], width, h * 0.17).absolute(pad + i as f32 * (width + 10.), 150. * unit + h * 0.26));
            }
        } else if n == 3 {
            let opts = if travel {
                ["May 06  –  May 12", "May 19  –  May 25", "Jun 03  –  Jun 09"]
            } else {
                ["30 × 40 cm", "50 × 70 cm", "70 × 100 cm"]
            };
            screen = screen.child(art(ids[n], inside, h * 0.18).absolute(pad, 112. * unit));
            for (i, name) in opts.into_iter().enumerate() {
                let opt = row()
                    .size(inside, 36. * unit)
                    .px(12.)
                    .center_y()
                    .gap(10.)
                    .radius(9.)
                    .border(1., ink.alpha(if i == 0 { 0.9 } else { 0.18 }))
                    .child(el().size(10., 10.).border(1., ink).radius(5.).fill(if i == 0 { ink } else { paper }))
                    .child(label(name, 12., 500., ink));
                screen = screen.child(opt.absolute(pad, 127. * unit + h * 0.18 + i as f32 * 42. * unit));
            }
        } else {
            screen = screen
                .child(art(ids[n], inside, h * 0.35).absolute(pad, 109. * unit))
                .child(
                    label(if travel { "A week by the sea" } else { "Screen print on cotton" }, 16., 500., ink).absolute(pad, 123. * unit + h * 0.35),
                )
                .child(
                    label(if travel { "7 days    ·    4 stops    ·    Spain" } else { "Signed edition    ·    1 of 50" }, 12., 400., ink.alpha(0.68))
                        .absolute(pad, 148. * unit + h * 0.35),
                );
        }
    }
    screen
        .child(
            row().absolute(pad, h - 60. * unit).size(inside, 40. * unit).radius(22.).center().fill(if n == 0 { bright } else { ink }).child(label(
                buttons[n],
                13.,
                500.,
                if n == 0 { ink } else { paper },
            )),
        )
        .child(el().absolute(w * 0.35, h - 11. * unit).size(w * 0.3, 3.).radius(2.).fill(if n == 0 { paper } else { ink }))
}
