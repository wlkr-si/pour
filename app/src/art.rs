use rune::Pixels;

type Rgb = [f32; 3];

fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb {
    let k = k.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
fn ramp(p: &[Rgb], t: f32) -> Rgb {
    let x = t.clamp(0., 1.) * (p.len() - 1) as f32;
    let j = (x as usize).min(p.len() - 2);
    mix(p[j], p[j + 1], x - j as f32)
}
fn hash(mut x: u32) -> f32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}
fn noise(x: f32) -> f32 {
    let n = x.floor() as i32 as u32;
    let k = x - x.floor();
    hash(n) + (hash(n.wrapping_add(1)) - hash(n)) * k * k * (3. - 2. * k)
}

fn coast(p: &[Rgb], x: f32, y: f32, ar: f32) -> Rgb {
    let d = (x - 0.68).hypot((y - 0.32) * ar);
    let mut c = mix(ramp(&p[0..3], y * 1.9), p[2], (0.38 - d) * 0.9);
    if d < 0.087 {
        c = [255., 248., 210.];
    }
    if y < 0.72 {
        for n in 0..5 {
            let a = n as f32;
            let z = x + 19.235 * a;
            let ridge = 0.55 + 0.047 * a - 0.19 * noise(3.8 * z) - 0.042 * noise(15. * z) - 0.015 * noise(70. * z) - 0.007 * noise(175. * z);
            if y > ridge {
                c = mix(p[3], p[4], 0.24 * a + 0.14 - 1.45 * (y - ridge));
            }
        }
        return c;
    }
    let v = (y - 0.72) / 0.28;
    let wave = noise(410. * y + noise(30. * x + 80. * y) * 0.9 + 4. * (x + y).sin());
    let shaft = (x - 0.68 + (wave - 0.5) * 0.26).abs();
    mix(mix(p[2], p[4], 0.28 + v * 0.76 + 0.32 * (wave - 0.5)), p[2], (0.12 - shaft) * 6. * wave)
}

fn chrome(p: &[Rgb], x: f32, y: f32) -> Rgb {
    let angle = y.atan2(x);
    let r = x.hypot(y);
    let radius = 0.275 + 0.06 * (3. * angle + 0.4).sin();
    let a = (r - radius) / (0.122 + 0.033 * (angle * 2.).cos());
    let shadow = (-19. * (x * x + 10. * (y - 0.345).powi(2))).exp();
    if a.abs() >= 1. {
        return mix(mix(p[0], p[1], 0.3 + x * 0.37 - y * 0.52), p[4], shadow * 0.74);
    }
    let z = (1. - a * a).sqrt();
    let theta = angle - 0.55 * (3. * angle + 0.4).cos();
    let u = z * a * 2. * theta.sin() + 0.18 * (5. * angle).sin() + 0.25;
    let b = 0.65 * (theta * 3. + a).sin() + 0.35 * (angle * 6. - a).cos();
    let spec = (1. - (u + 0.16 + b * 0.27).abs() * 8.).max(0.);
    let t = if u < 0. { 0.15 - 0.8 * u } else { 0.93 - 0.64 * u };
    let metal = ramp(&[p[2], p[3], p[4], p[3], p[2], p[4]], t + 0.09 * b);
    mix(metal, [255.; 3], spec + 0.9 * (1. - z).powi(3))
}

fn flower(p: &[Rgb], x: f32, y: f32) -> Rgb {
    let r = x.hypot(y);
    let a = y.atan2(x);
    let mut c = mix(p[0], p[1], 0.14 + 0.18 * (x * 7. + y * 6.).cos());
    for n in (0..4).rev() {
        let f = n as f32;
        let phi = (5. + f * 1.5) * a + 2.15 * f + r * 1.8;
        let edge = 0.145 + f * 0.122;
        let k = r / edge;
        let span = phi.cos().abs();
        if k < 0.46 + 0.54 * span.sqrt() + 0.013 * (93. * a).sin() {
            let veins = 0.055 * (125. * a + 9. * k).sin() + 0.036 * (222. * a - 4. * k).cos();
            c = ramp(&p[1..], k * 0.81 + veins + 0.27 * span - 0.23 * (phi * 2.).sin());
        }
    }
    if r < 0.053 + 0.008 * (35. * a).cos() {
        c = mix(p[0], p[4], noise(91. * a + 8. * r) * noise(812. * r));
    }
    c
}
fn arcade(p: &[Rgb], x: f32, y: f32) -> Rgb {
    let mut c = mix(p[0], p[1], y);
    for i in 0..4 {
        let t = i as f32;
        let xc = 0.54 - 0.058 * t;
        let yc = 0.4 + 0.025 * t;
        let d = (x - xc).hypot(((y - yc) * 1.3).min(0.));
        if d > 0.36 - t * 0.085 {
            let sun = if x + 1.5 * y > 0.86 + t * 0.11 { 0.87 } else { 0.1 };
            c = mix(p[2], p[3], sun + 0.18 * (x - y));
            if d < 0.39 - t * 0.085 {
                c = mix(p[3], p[4], 0.4 + 0.48 * (x - xc));
            }
            break;
        }
    }
    let stair = ((x * 12.).floor() + 1.) * 0.031;
    if y > 0.935 - stair {
        c = if y > 0.949 - stair { mix(p[4], p[3], x * 0.5) } else { p[2] };
        if x - y > 0.03 {
            c = mix(p[3], p[4], 0.18);
        }
    }
    c
}

fn paint(id: usize, p: &[Rgb], u: f32, v: f32, ar: f32) -> Rgb {
    let x = u - 0.5;
    let y = (v - 0.5) * ar;
    match id {
        0 | 9 | 14 => coast(p, if id == 9 { 1. - u } else { u }, v, ar),
        1 | 12 => {
            let a = (v - 0.55) * ar;
            let r = (x * 0.86 + a * 0.49).hypot((a * 0.86 - x * 0.49) * 1.3);
            if r < 0.425 && v > 0.22 && v < 0.88 {
                if ((a + 0.14 * (6. * x + 1.).sin()) * 34.).fract().abs() < 0.21 { p[0] } else { ramp(&p[1..], r * 2.25) }
            } else {
                p[0]
            }
        }
        2 | 11 => chrome(p, x, y),
        3 | 13 => arcade(p, u, v),
        4 | 10 => flower(p, x + 0.04, y - 0.04),
        5 => {
            let mut c = mix(p[0], p[1], v * 0.7 + 0.25 * u);
            for (cx, cy, r) in [(-0.29, 0.09, 0.19), (0.19, 0.02, 0.27), (-0.09, -0.16, 0.18)] {
                let (xx, yy) = ((x - cx) / r, (y - cy) / r);
                let z = 1. - xx * xx - yy * yy;
                if z > 0. {
                    let lit = 0.53 * z.sqrt() - xx * 0.42 - yy * 0.65;
                    c = ramp(&p[2..], 0.32 + 0.63 * lit);
                } else {
                    c = mix(c, p[2], 0.66 * (-2. * ((xx - 0.5).powi(2) + (yy - 0.62).powi(2))).exp());
                }
            }
            c
        }
        6 => {
            let a = (x * 5.5 + 3. * v).sin() * 0.19 + x * 0.35;
            let t = 0.5 + (v - 0.55 + a) * 2.1;
            if (0.03..1.).contains(&t) && (t * 62.).fract() < 0.64 { ramp(&p[1..], t) } else { p[0] }
        }
        7 => {
            let t = 0.49 + 0.28 * (x * 5. + v * 6.).sin() + 0.23 * (x * 6. - v * 3.).cos();
            let r = (x + 0.07).hypot(y);
            if r < 0.31 { ramp(p, 1. - t + 0.09 * (r * 85.).sin()) } else { ramp(p, t) }
        }
        _ => {
            let a = y.atan2(x);
            let r = x.hypot(y);
            let t = (10. * a + 9. * r).sin() * (r * 41. - 3. * a).sin();
            if t > 0. { p[0] } else { ramp(&p[1..], r * 1.4) }
        }
    }
}

pub fn render(id: usize, palette: &[u32], w: u32, h: u32) -> Pixels {
    let p: Vec<Rgb> = palette.iter().map(|&c| [(c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32]).collect();
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for i in 0..w * h {
        let x = (i % w) as f32 / w as f32;
        let y = (i / w) as f32 / h as f32;
        let c = paint(id, &p, x, y, h as f32 / w as f32);
        let grain = (hash(i) + hash(i + 87301) - 1.) * if id == 5 { 24. } else { 14. };
        data.extend(c.map(|v| (v + grain) as u8));
        data.push(255);
    }
    Pixels::from_rgba(w, h, data)
}
