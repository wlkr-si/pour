const GAP: f32 = 32.;
const OVERSCAN: f64 = 168.;
const BLOCK: usize = 5;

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

    pub fn cards(self, size: [f32; 2], viewport: [f32; 2], count: usize, community: bool, aspect: impl Fn(usize) -> f32) -> Vec<Card> {
        let mut cards = Vec::new();
        if count == 0 {
            return cards;
        }
        let [cx, cy] = size.map(|v| v * 0.5);
        let [rx, ry] = size.map(|v| f64::from(v * 0.5 / self.zoom) + OVERSCAN);
        let mut place = |card: Card| {
            let x = f64::from(card.x) - self.x;
            let y = f64::from(card.y) - self.y;
            if x < rx && x + f64::from(card.w) > -rx && y < ry && y + f64::from(card.h) > -ry {
                cards.push(Card { x: cx + x as f32 * self.zoom, y: cy + y as f32 * self.zoom, w: card.w * self.zoom, h: card.h * self.zoom, ..card });
            }
        };
        if count <= 12 {
            collection(viewport, count, community, aspect, place);
        } else {
            let columns = (1.55 * count as f32).sqrt() as usize | 1;
            let unit = if community { 324. } else { 264. };
            let middle = columns / 2;
            let column = |x: f64| (middle as f64 + x / f64::from(unit)).clamp(0., columns as f64) as usize;
            let first = column(self.x - rx).saturating_sub(1);
            let last = column(self.x + rx).saturating_add(1).min(columns - 1);
            for col in first..=last {
                let offset = col as i32 - middle as i32;
                let edge = |i: i32| (i as f32 + [-0.70, -0.30, -0.44, -0.52][i.rem_euclid(4) as usize]) * unit;
                let x = edge(offset) + GAP * 0.5;
                let w = edge(offset + 1) - x - GAP * 0.5;
                if f64::from(x) >= self.x + rx || f64::from(x + w) <= self.x - rx {
                    continue;
                }
                let index = center_out(col, columns);
                let rows = (count - index).div_ceil(columns);
                let stride = 0.6 * unit + 0.52 * (w + GAP);
                let height = rows as f32 * stride;
                let top = -height * 0.5 + ((offset * 3 + 3).rem_euclid(7) - 3) as f32 * stride * 0.08;
                let row = |y: f64| ((y - f64::from(top)) / f64::from(stride)).clamp(0., rows as f64) as usize;
                let first = row(self.y - ry) / BLOCK;
                let last = row(self.y + ry) / BLOCK;
                for block in first..=last {
                    let start = block * BLOCK;
                    let end = (start + BLOCK).min(rows);
                    let mut group = [Card::default(); BLOCK];
                    let mut sum = 0.;
                    for r in start..end {
                        let item = center_out(r, rows) * columns + index;
                        let h = aspect(item).clamp(0.58, 1.85) * w + if community { 68. } else { 0. };
                        group[r - start] = Card { item, x, y: 0., w, h };
                        sum += h;
                    }
                    let mut y = top + start as f32 * stride + GAP * 0.5;
                    for mut card in group.into_iter().take(end - start) {
                        card.h *= (end - start) as f32 * (stride - GAP) / sum;
                        card.y = y;
                        y += card.h + GAP;
                        place(card);
                    }
                }
            }
        }
        cards.sort_unstable_by_key(|card| card.item);
        cards
    }
}

#[derive(Clone, Copy, Default)]
pub struct Card {
    pub item: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

fn center_out(i: usize, len: usize) -> usize {
    let mid = len / 2;
    if i < mid { (mid - i) * 2 - 1 } else { (i - mid) * 2 }
}

fn collection([width, height]: [f32; 2], count: usize, community: bool, aspect: impl Fn(usize) -> f32, mut place: impl FnMut(Card)) {
    let capacity = if community {
        if width >= 1080. {
            4
        } else if width >= 900. {
            3
        } else {
            2
        }
    } else if width >= 1140. {
        5
    } else if width >= 900. {
        4
    } else {
        3
    };
    let columns = capacity.min(match count {
        1..=3 => count,
        4..=6 => 3,
        7..=8 => 4,
        _ => 5,
    });
    let mut weights = [1.; 5];
    if count >= 3 {
        weights[columns / 2] = if columns == 2 {
            1.18
        } else if columns == count {
            1.28
        } else {
            1.48
        };
    }
    let max_width = match count {
        1 => 604.,
        2 => 480.,
        _ => 396.,
    };
    let unit = ((width - (columns + 1) as f32 * GAP) / weights[..columns].iter().sum::<f32>()).clamp(1., max_width);
    let mut cards = Vec::with_capacity(count);
    let mut bottoms = [0.0_f32; 5];
    let limit = (height - if community { 138. } else { 128. }).max(216.);
    for item in 0..count {
        let column = (0..columns).min_by(|a, b| bottoms[*a].total_cmp(&bottoms[*b])).unwrap();
        let ratio = aspect(item).clamp(0.25, 4.);
        let cell = unit * weights[column];
        let (w, h) = if community {
            (cell, (cell * ratio + 68.).clamp(216., limit))
        } else {
            let w = cell.min(limit / ratio);
            (w, w * ratio)
        };
        let y = bottoms[column];
        bottoms[column] += h + GAP;
        cards.push((column, Card { item, x: 0., y, w, h }));
    }
    let mut widths = [0.0_f32; 5];
    for (column, card) in &cards {
        widths[*column] = widths[*column].max(card.w);
    }
    let total = widths.iter().sum::<f32>() + (columns - 1) as f32 * GAP;
    for (column, mut card) in cards {
        card.x = -total * 0.5 + widths[..column].iter().sum::<f32>() + column as f32 * GAP + (widths[column] - card.w) * 0.5;
        card.y -= ((bottoms[column] - GAP) * 0.5 + if community { 44. } else { 24. }).min(height * 0.5 - 24.);
        place(card);
    }
}
