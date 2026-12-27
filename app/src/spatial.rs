const GAP: f32 = 32.;
const OVERSCAN: f64 = 260.;
const PER_BAND: usize = 9;
const PER_TILE: usize = 3 * PER_BAND;
const CENTER_OUT: [usize; PER_TILE] = [13, 4, 22, 2, 24, 12, 14, 26, 23, 1, 0, 11, 15, 3, 20, 7, 19, 6, 17, 9, 8, 18, 5, 21, 16, 25, 10];

#[derive(Clone, Copy, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self { x: 0., y: 0., zoom: 1. }
    }
}

impl Camera {
    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.x -= f64::from(dx) / f64::from(self.zoom);
        self.y -= f64::from(dy) / f64::from(self.zoom);
    }

    pub fn magnify(&mut self, factor: f32, [x, y]: [f32; 2]) {
        let next = (self.zoom * factor).clamp(0.25, 2.);
        let delta = 1. / self.zoom - 1. / next;
        self.x += f64::from(x * delta);
        self.y += f64::from(y * delta);
        self.zoom = next;
    }

    pub fn cards(self, size: [f32; 2], count: usize, community: bool, aspect: impl Fn(usize) -> f32) -> Vec<Card> {
        let mut cards = Vec::new();
        if count == 0 {
            return cards;
        }
        let side = if community { 1920. } else { 1584. };
        let half = size.map(|v| v * 0.5);
        let [rx, ry] = half.map(|v| f64::from(v / self.zoom) + OVERSCAN);
        let tile = |v: f64| (v / side + 0.5).floor() as i64;
        for cy in tile(self.y - ry)..=tile(self.y + ry) {
            let y = (cy as f64 * side - self.y) as f32;
            for cx in tile(self.x - rx)..=tile(self.x + rx) {
                let x = (cx as f64 * side - self.x) as f32;
                let n = spiral(cx, cy);
                for (slot, r) in chunk(n, side as f32, count, &aspect).into_iter().enumerate() {
                    let left = x + r.x + GAP / 2.;
                    let top = y + r.y + GAP / 2.;
                    let w = r.w - GAP;
                    let h = r.h - GAP;
                    if left >= rx as f32 || top >= ry as f32 || left + w <= -rx as f32 || top + h <= -ry as f32 {
                        continue;
                    }
                    cards.push(Card {
                        item: r.item,
                        location: (cx, cy, slot),
                        x: half[0] + left * self.zoom,
                        y: half[1] + top * self.zoom,
                        w: w * self.zoom,
                        h: h * self.zoom,
                    });
                }
            }
        }
        let distance = |r: &Card| (r.x + r.w / 2. - half[0]).powi(2) + (r.y + r.h / 2. - half[1]).powi(2);
        cards.sort_unstable_by(|a, b| distance(a).total_cmp(&distance(b)));
        cards
    }
}

#[derive(Clone, Copy, Default)]
pub struct Card {
    pub item: usize,
    pub location: (i64, i64, usize),
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn spiral(x: i64, y: i64) -> u64 {
    let radius = x.unsigned_abs().max(y.unsigned_abs());
    if radius == 0 {
        return 0;
    }
    let r = radius as i128;
    let (x, y) = (x as i128, y as i128);
    let edge = if x == r {
        r - y
    } else if y == -r {
        3 * r - x
    } else if x == -r {
        5 * r + y
    } else {
        7 * r + x
    };
    ((2 * r - 1) as u64).wrapping_pow(2).wrapping_add((edge % (8 * r)) as u64)
}

fn hash(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
    n ^ (n >> 31)
}

fn chunk(n: u64, side: f32, count: usize, aspect: &impl Fn(usize) -> f32) -> [Card; PER_TILE] {
    let seed = hash(n);
    let mix = |i: usize| hash(seed.wrapping_add(i as u64 + 1));
    let fraction = |i| (mix(i) % 1000) as f32 * 0.001;
    let unit = side / 6.;
    let mut slots = [Card::default(); PER_TILE];
    let mut order: [usize; PER_TILE] = std::array::from_fn(|i| i);
    if n == 0 {
        order = CENTER_OUT;
    } else {
        for i in (1..PER_TILE).rev() {
            order.swap(i, mix(i) as usize % (i + 1));
        }
    }
    for (i, slot) in order.into_iter().enumerate() {
        slots[slot].item = (n.wrapping_mul(PER_TILE as u64).wrapping_add(i as u64) % count as u64) as usize;
    }
    let cuts = [-3., -1.14 + fraction(30) * 0.28, 0.86 + fraction(31) * 0.28, 3.].map(|v| v * unit);
    for band in 0..3 {
        let left = cuts[band];
        let width = cuts[band + 1] - left;
        let start = band * PER_BAND;
        let before = if n == 0 { [0, 2, 4][band] } else { (mix(32 + band) % 3) as usize * 2 };
        let hero = start + before * 2;
        let photo = &mut slots[hero];
        let ratio = (aspect(photo.item) * (0.84 + 0.24 * fraction(hero))).clamp(0.61, 1.18);
        let height = width
            * match before {
                0 => ratio.min(0.94),
                4 => ratio.max(1.09),
                _ => ratio,
            };
        let top = -side / 2. + (side - height) * before as f32 / 4.;
        (photo.x, photo.y, photo.w, photo.h) = (left, top, width, height);
        for (first, rows, y, extent) in [(start, before, -side / 2., top + side / 2.), (hero + 1, 4 - before, top + height, side / 2. - top - height)]
        {
            if rows == 0 {
                continue;
            }
            let split = width * if n == 0 && band != 1 { 0.50 } else { 0.44 + 0.12 * fraction(first + 40) };
            for (lane, (x, w)) in [(left, split), (left + split, width - split)].into_iter().enumerate() {
                let mut sum = 0.;
                for row in 0..rows {
                    let index = first + row * 2 + lane;
                    let slot = &mut slots[index];
                    slot.h = aspect(slot.item).clamp(0.7, 1.65) * (0.78 + 0.44 * fraction(index));
                    sum += slot.h;
                }
                let mut at = y;
                for row in 0..rows {
                    let slot = &mut slots[first + row * 2 + lane];
                    slot.x = x;
                    slot.y = at;
                    slot.w = w;
                    slot.h *= extent / sum;
                    at += slot.h;
                }
            }
        }
    }
    slots
}
