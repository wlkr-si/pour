use crate::{
    art,
    library::{Board, Exif, Flow, Item, Smart, Step, Swatch},
};
use serde_json::json;

const SAVES: [(&str, usize, u32, [u32; 5]); 15] = [
    ("Last light, Seto", 0, 570, [0x43659e, 0xf49582, 0xffdbad, 0x806284, 0x102349]),
    ("Forma 08", 1, 650, [0xff4a24, 0x19151a, 0x28171c, 0x451b1c, 0x19161a]),
    ("Liquid loop", 2, 480, [0xd5d8b9, 0x899464, 0xfcfdff, 0x98a5b8, 0x141516]),
    ("Casa del Sol", 3, 620, [0x325696, 0xcee7ee, 0xffd0a2, 0xcf6944, 0x622c22]),
    ("Dahlia study", 0, 525, [0x100e13, 0x430727, 0xba153d, 0xff5546, 0xffad54]),
    ("Market, 10 am", 2, 545, [0xf8d991, 0xe6a868, 0x7e210c, 0xed4c04, 0xffcf45]),
    ("Phase shift", 1, 590, [0x161719, 0x5364f7, 0xd3edfc, 0xd2aad6, 0xfc6456]),
    ("Spectral field", 2, 435, [0x161384, 0x1a41ed, 0x64d2ef, 0xeac2e4, 0xff7148]),
    ("Continuum", 1, 510, [0xede4cb, 0x40522d, 0x346840, 0x284337, 0x192f28]),
    ("North sound", 0, 372, [0x9fb8bd, 0xdce2c8, 0xffecbb, 0x7f9a93, 0x0a342f]),
    ("Blue hour", 0, 560, [0x111126, 0x162688, 0x3042ed, 0x7a92fd, 0xf2e6ff]),
    ("Bubble form", 2, 580, [0xd6a791, 0x855758, 0xffddac, 0xb56747, 0x32172c]),
    ("Échos", 1, 640, [0xe6dbb3, 0x271aac, 0x4436b8, 0x533fcc, 0x2214af]),
    ("Atrium", 3, 536, [0x44788a, 0xb5ded8, 0xffedd3, 0xbba892, 0x46494b]),
    ("First train", 0, 420, [0x263b85, 0x635aa8, 0xff9e8a, 0x374988, 0x0c1335]),
];

pub fn note(id: String, note: String, author: String, section: String) -> Item {
    Item {
        id,
        kind: "note".into(),
        title: note.chars().take(96).collect(),
        note,
        author,
        section,
        width: 960,
        height: 760,
        palette: ["#eeeae1", "#161513", "#625f58"].map(|hex| Swatch::from_hex(hex.into())).into(),
        ..Default::default()
    }
}

pub fn library() -> (Vec<Board>, Vec<Board>) {
    let mut boards: Vec<_> = ["Nature", "Graphic design", "Objects", "Architecture"]
        .into_iter()
        .map(|title| Board { title: title.into(), visibility: "public".into(), slug: title.to_lowercase().replace(' ', "-"), ..Default::default() })
        .collect();
    boards[0].description = "Light on water, from first train to blue hour.".into();
    boards[0].tags = vec!["Landscape".into(), "Light".into()];
    let mut art = vec![];
    for (id, (title, b, h, p)) in SAVES.into_iter().enumerate() {
        let slug = title.to_lowercase().replace(',', "").replace('é', "e").replace(' ', "-");
        let (width, height) = if id == 0 { (1440, h * 3) } else { (480, h) };
        let item = Item {
            id: slug.clone(),
            kind: "save".into(),
            title: title.into(),
            phash: (id as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15),
            exif: (id == 0).then(|| Exif {
                make: Some("Leica".into()),
                model: Some("Q3".into()),
                focal_mm: Some(28.),
                aperture: Some(2.),
                iso: Some(200),
                ..Default::default()
            }),
            width,
            height,
            source_url: format!("https://studio.example/works/{slug}"),
            section: match id {
                1 | 6 | 8 | 12 => "Print",
                2 | 4 | 7 | 11 => "Studies",
                3 | 5 | 9 | 13 | 14 => "Places",
                _ => "",
            }
            .into(),
            tags: vec![boards[b].title.clone(), ["Landscape", "Poster", "Still life", "Interiors"][b].into()],
            palette: p.into_iter().map(|hex| Swatch::from_hex(format!("#{hex:06X}"))).collect(),
            pixels: Some(art::render(id, &p, width, height)),
            poster: Some(id),
            demo_order: id * 2 + 2,
            styleguide: json!({"fonts":["Geist","Geist Mono"],"type_scale":["12","16","32"],"spacing":["8","16","24"],"radii":["6"]}),
            ..Default::default()
        };
        boards[b].items.push(item.clone());
        art.push(item);
    }
    boards[0].items[0].caption = "Keep the horizon low. The band of peach between the blues gives the title room to breathe.".into();
    for (b, order, id, body, author) in [
        (1, 3, "circles", "The eye is the first circle.", "Ralph Waldo Emerson"),
        (0, 7, "possibility", "I dwell in Possibility —", "Emily Dickinson"),
    ] {
        let mut item = note(id.into(), body.into(), author.into(), "Reading".into());
        item.demo_order = order;
        boards[b].items.insert(1, item);
    }
    for (b, app, title, steps) in [
        (
            0,
            "Roam",
            "Plan a trip",
            [
                (0, "Welcome", "Start with a destination in mind."),
                (9, "Explore", "Browse trips by landscape."),
                (3, "Trip details", "Review the route and dates."),
                (14, "Choose dates", "Pick an available departure."),
                (0, "Confirmation", "Save the itinerary for later."),
            ],
        ),
        (
            1,
            "Folio",
            "Collect a print",
            [
                (1, "Opening", "Enter the print shop."),
                (12, "Collection", "Browse limited editions."),
                (6, "Artwork", "Inspect the selected print."),
                (8, "Edition", "Choose the size and finish."),
                (7, "Receipt", "Keep a copy of the order."),
            ],
        ),
    ] {
        boards[b].flows.push(Flow {
            id: app.to_lowercase(),
            tags: Vec::new(),
            slug: app.to_lowercase(),
            title: title.into(),
            app_name: app.into(),
            steps: steps
                .into_iter()
                .enumerate()
                .map(|(n, (i, name, caption))| Step {
                    demo_screen: Some((b, n)),
                    item_id: art[i].id.clone(),
                    screen_name: name.into(),
                    caption: caption.into(),
                    interaction: String::new(),
                })
                .collect(),
        });
    }
    let mut copy = art[0].clone();
    copy.id = "seto-print".into();
    copy.title = "Seto, print study".into();
    copy.width = 400;
    copy.height = 460;
    copy.demo_order = 34;
    copy.phash ^= 0x4804;
    copy.pixels = Some(art::render(0, &[0x45639d, 0xf38674, 0xffcf9c, 0x805f84, 0x162952], copy.width, copy.height));
    boards[1].items.push(copy);
    boards[1].items.push(Item {
        id: "print-guide".into(),
        title: "Type and colour".into(),
        kind: "styleguide".into(),
        palette: art[8].palette.clone(),
        styleguide: {
            let mut guide = art[8].styleguide.clone();
            guide["colors"] = json!(art[8].palette.iter().map(|sw| &sw.hex).collect::<Vec<_>>());
            guide
        },
        demo_order: 36,
        ..Default::default()
    });
    boards.push(Board {
        title: "Warm studies".into(),
        slug: "warm-studies".into(),
        smart: Some(Smart { mood: "warm".into(), kind: "save".into(), ..Default::default() }),
        ..Default::default()
    });
    crate::smart::resolve(&mut boards, true);
    let network = [
        ("mira", "Light in transit", [0, 3, 9]),
        ("jun", "Material studies", [2, 11, 5]),
        ("sol", "Garden after dark", [4, 10, 14]),
        ("noa", "Printed sound", [1, 12, 6]),
        ("ellis", "New geometry", [8, 7, 13]),
        ("vera", "Slow structures", [13, 3, 11]),
        ("rowan", "Beyond the coast", [9, 13, 8]),
        ("mari", "Soft focus", [7, 2, 11]),
        ("fia", "Citrus season", [5, 4, 1]),
        ("ori", "Night editions", [6, 14, 7]),
        ("luca", "Intervals", [12, 13, 2]),
        ("rene", "Above the water", [14, 0, 10]),
        ("alba", "Warm surfaces", [11, 5, 3]),
        ("otto", "Afternoon sun", [3, 0, 5]),
        ("lia", "Ultraviolet", [10, 6, 12]),
    ]
    .into_iter()
    .enumerate()
    .map(|(n, (owner, title, ids))| Board {
        slug: owner.into(),
        title: title.into(),
        owner: owner.into(),
        following: n <= 1 || n == 3,
        cover_item_id: if n == 1 { art[ids[1]].id.clone() } else { String::new() },
        items: ids.map(|i| art[i].clone()).into(),
        ..Default::default()
    })
    .collect();
    (boards, network)
}
