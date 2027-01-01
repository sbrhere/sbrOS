// RGB is kept separate until the final BGRA conversion.
type Rgb = [f32; 3];
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * f)
}
fn pack(c: Rgb) -> u32 {
    let [r, g, b] = c.map(|x| x.round().clamp(0., 255.) as u32);
    (r << 16) | (g << 8) | b
}
fn circle(x: f32, y: f32, r: f32) -> f32 {
    r + 0.5 - (x * x + y * y).sqrt()
}
fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let a = x.abs() - w + r;
    let b = y.abs() - h + r;
    circle(a.max(0.), b.max(0.), r) - a.max(b).min(0.)
}
fn dusk(x: f32, y: f32) -> Rgb {
    let mut sky = mix([67., 36., 91.], [246., 95., 100.], y * 2.);
    sky = mix(sky, [255., 190., 105.], (y - 0.37) * 3.4);
    sky = mix(
        sky,
        [255., 225., 158.],
        1. - ((x - 0.63).powi(2) + (y - 0.45).powi(2)) * 11.,
    );
    if (x - 0.63).powi(2) + (y - 0.46).powi(2) < 0.0225 {
        sky = [255., 248., 212.]
    }
    let mut c = sky;
    for (i, color) in [
        [163., 62., 85.],
        [90., 41., 76.],
        [40., 25., 54.],
        [21., 16., 35.],
    ]
    .into_iter()
    .enumerate()
    {
        let n = i as f32;
        let ridge = 0.52
            + 0.105 * n
            + 0.10 * (x * 6. + n * 1.9).sin()
            + 0.036 * (17. * x + n).cos()
            + 0.009 * (58. * x + n).sin();
        if y > ridge {
            c = color
        }
    }
    c
}
fn cover_color(art: Option<&[u8]>, x: f32, y: f32, side: f32) -> Rgb {
    let mut sum = [0.; 3];
    for i in 0..3 {
        for j in 0..3 {
            let u = ((x + (i as f32 - 1.) / 3.) / side).clamp(0., 0.99999);
            let v = ((y + (j as f32 - 1.) / 3.) / side).clamp(0., 0.99999);
            let sample = if let Some(bytes) = art {
                let k = ((v * 96.) as usize * 96 + (u * 96.) as usize) * 4;
                [bytes[k + 2] as f32, bytes[k + 1] as f32, bytes[k] as f32]
            } else {
                dusk(u, v)
            };
            for k in 0..3 {
                sum[k] += sample[k] / 9.;
            }
        }
    }
    sum
}
fn triangle(x: f32, y: f32, s: f32) -> f32 {
    (x + s * 0.57 + 0.5).min((s * 0.92 - x - y.abs() * 1.64) * 0.52 + 0.5)
}
pub struct Frame<'a> {
    pub width: i32,
    pub height: i32,
    pub step: i32,
    pub art: Option<&'a [u8]>,
    pub alert: Option<(i32, bool)>,
    pub mic: bool,
    pub volume: Option<(u8, bool)>,
    pub playing: bool,
    pub active: bool,
    pub progress: Option<f32>,
}
impl Frame<'_> {
    pub fn draw(&self, buf: &mut [u32]) {
        let (w, h) = (self.width as f32, self.height as f32);
        let art = self.art.filter(|p| p.len() == 96 * 96 * 4);
        let mut tint = [218., 87., 82.];
        if let Some(bytes) = art {
            let mut best = 0.;
            for p in bytes.chunks_exact(4).step_by(37) {
                let c = [p[2] as f32, p[1] as f32, p[0] as f32];
                let score = c.into_iter().fold(0., f32::max) - c.into_iter().fold(255., f32::min);
                if score > best {
                    best = score;
                    tint = c;
                }
            }
        }
        let accent = mix(tint, [255., 246., 233.], 0.53);
        let fg = if self.active {
            [255., 248., 242.]
        } else {
            [183., 164., 171.]
        };
        let side = (24 + 3 * self.step) as f32;
        let l = (7 + self.step) as f32;
        let top = (7 + self.step * 2 / 3) as f32;
        let mid = top + side / 2.;
        for (k, pix) in buf.iter_mut().enumerate() {
            let x = (k % self.width as usize) as f32 + 0.5;
            let y = (k / self.width as usize) as f32 + 0.5;
            let glow = (1.
                - ((x - l - side * 0.55) / (w * 0.76)).powi(2)
                - ((y - mid * 0.6) / (h * 1.22)).powi(2))
            .max(0.);
            let mut c = mix(
                [15., 14., 20.],
                tint,
                0.22 * glow * glow + 0.035 * (1. - y / h),
            );
            let ax = x - l - side / 2.;
            let ay = y - mid;
            if let Some((level, flag)) = self.alert {
                let color = if level < 0 && flag {
                    [91., 245., 135.]
                } else {
                    accent
                };
                c = mix(c, color, 0.14 * circle(x - 21., y - 19., 14.).clamp(0., 1.));
                if level >= 0 && !flag {
                    c = mix(
                        c,
                        color,
                        0.16 * rounded(x - 112., y - 34., (0.80 * level as f32).max(1.), 1.5, 1.5)
                            .clamp(0., 1.),
                    );
                }
            } else if ax.abs() <= side / 2. && ay.abs() <= side / 2. {
                let mask = rounded(ax, ay, side / 2., side / 2., side * 0.215);
                let image = cover_color(art, x - l, y - top, side);
                c = mix(
                    c,
                    mix(image, [255.; 3], (1.3 - mask).clamp(0., 1.) * 0.18),
                    mask,
                );
            }
            if self.mic {
                let dx = x - w + if h >= 90. { 30. } else { 24. };
                if dx.abs() < 16. && ay.abs() < 16. {
                    c = mix(
                        c,
                        [255., 121., 21.],
                        0.23 * (1. - (dx * dx + ay * ay) / 196.).clamp(0., 1.),
                    );
                    c = mix(c, [255., 149., 0.], circle(dx, ay, 5.));
                }
            } else if self.alert.is_none() && x > w - 46. && ay.abs() < 15. {
                let offset = x - w + if h >= 90. { 41. } else { 35. };
                let i = (offset / 4.).round() as i32;
                if (0..6).contains(&i) {
                    let heights = if self.playing {
                        [7., 14., 21., 12., 17., 7.]
                    } else {
                        [4., 8., 12., 8., 6., 4.]
                    };
                    c = mix(
                        c,
                        accent,
                        rounded(
                            offset - 4. * i as f32,
                            ay,
                            1.18,
                            heights[i as usize] / 2.,
                            1.15,
                        ),
                    );
                }
            }
            if h >= 106. {
                let dx = x - w / 2.;
                let dy = y - 125.;
                if (y - 91.).abs() < 4. {
                    let len = w / 2. - if self.progress.is_some() { 63. } else { 20. };
                    let bar = rounded(
                        dx,
                        y - 91.,
                        len,
                        if self.progress.is_some() { 2. } else { 0.6 },
                        0.6,
                    );
                    let fill = self.progress.is_some_and(|v| dx + len < 2. * len * v);
                    c = mix(
                        c,
                        if fill {
                            accent
                        } else {
                            mix(c, [255.; 3], 0.16)
                        },
                        bar,
                    );
                }
                if dy.abs() < 23. {
                    let button = if self.active {
                        mix(accent, [255.; 3], 0.7)
                    } else {
                        mix(c, accent, 0.20)
                    };
                    c = mix(c, button, circle(dx, dy, 20.));
                    let glyph = if self.playing {
                        rounded(dx.abs() - 4., dy, 2.25, 7.6, 1.5)
                    } else {
                        triangle(dx, dy, 9.)
                    };
                    c = mix(c, if self.active { [24., 18., 25.] } else { fg }, glyph);
                    let d = dx.abs() - 62.;
                    c = mix(
                        c,
                        fg,
                        triangle(d - 5., dy, 7.6).max(triangle(d + 5., dy, 7.6)),
                    );
                }
            }
            if h >= 150. && (x - 340.).abs() < 21. && (y - 125.).abs() < 21. {
                let open = h > 160.;
                let a = if open { accent } else { fg };
                c = mix(
                    c,
                    a,
                    0.13 * rounded(x - 340., y - 125., 20., 18., 12.).clamp(0., 1.),
                );
                for (row, d) in [(-5., 4.), (5., -4.)] {
                    let v = y - 125. - row;
                    c = mix(c, a, rounded(x - 340., v, 10., 1., 1.));
                    c = mix(c, a, circle(x - 340. - d, v, 3.));
                }
            }
            if y > 155. {
                if y < 157. && x > 20. && x < 364. {
                    c = mix(c, [255.; 3], 0.09);
                }
                if (y - 226.).abs() < 30. {
                    let col = ((x - 72.) / 120.).round().clamp(0., 2.);
                    let dx = x - 72. - col * 120.;
                    let tile = rounded(dx, y - 226., 56., 28., 15.);
                    c = mix(c, [235., 220., 226.], 0.085 * tile.clamp(0., 1.));
                    c = mix(c, [255.; 3], 0.07 * (1. - (tile - 0.8).abs()).clamp(0., 1.));
                }
                if (y - 285.).abs() < 22. {
                    let muted = self.volume.is_some_and(|v| v.1);
                    c = mix(
                        c,
                        accent,
                        circle(x - 37., y - 285., 19.).clamp(0., 1.)
                            * if muted { 0.28 } else { 0.10 },
                    );
                    c = mix(
                        c,
                        [70., 64., 72.],
                        rounded(x - 186., y - 285., 115., 4., 4.),
                    );
                    if let Some((vol, _)) = self.volume {
                        let n = 230. * vol as f32 / 100.;
                        let tone = if muted { fg } else { accent };
                        c = mix(
                            c,
                            tone,
                            rounded(x - 71. - n / 2., y - 285., n / 2., 4., n.min(4.)),
                        );
                        c = mix(c, [255., 245., 240.], circle(x - 71. - n, y - 285., 7.));
                    }
                }
            }
            let edge = rounded(x - w / 2., y - h / 2., w / 2., h / 2., (h / 2.).min(28.));
            c = mix(
                c,
                [255., 241., 237.],
                (1.5 - edge).clamp(0., 1.) * (0.07 + 0.13 * (1. - y / h)),
            );
            *pix = pack(c);
        }
    }
    // GDI text overwrites the alpha byte. Apply coverage only after GdiFlush.
    pub fn composite(&self, buf: &mut [u32]) {
        let (w, h) = (self.width as f32, self.height as f32);
        for (k, p) in buf.iter_mut().enumerate() {
            let x = (k % self.width as usize) as f32 + 0.5;
            let y = (k / self.width as usize) as f32 + 0.5;
            let a = (rounded(x - w / 2., y - h / 2., w / 2., h / 2., (h / 2.).min(28.))
                .clamp(0., 1.)
                * 255.)
                .round() as u32;
            if a == 255 {
                *p |= 0xff000000;
            } else {
                let mul = |n: u32| (((*p >> n) & 255) * a / 255) << n;
                *p = (a << 24) | mul(16) | mul(8) | mul(0);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dock_hover_and_transparency() {
        let mut pixels = vec![0; 360 * 96];
        dock(&mut pixels, [0; 6], -1);
        assert_eq!(pixels[0], 0);
        assert_eq!(pixels[15 * 360 + 40], 0);
        let idle = pixels[37 * 360 + 40];
        dock(&mut pixels, [10, 0, 0, 0, 0, 0], 0);
        assert_ne!(pixels[37 * 360 + 40], idle);
        assert_ne!(pixels[15 * 360 + 40], 0);
        assert_eq!(pixels[0], 0);
    }
    #[test]
    fn channels() {
        assert_eq!(pack([280., 0., 18.]), 0xff0012);
    }
    #[test]
    fn edges() {
        for step in 0..=12 {
            let (width, height) = crate::dimensions(step * 20);
            let f = Frame {
                width,
                height,
                step,
                art: None,
                mic: false,
                alert: None,
                volume: None,
                playing: false,
                active: false,
                progress: None,
            };
            let mut p = vec![0; (width * height) as usize];
            f.draw(&mut p);
            f.composite(&mut p);
            assert_eq!(p[0], 0);
            if step == 0 || step == 12 {
                let x = if step == 0 { 200 } else { 354 };
                let y = if step == 0 { 19 } else { 45 };
                let index = (y * width + x) as usize;
                assert_ne!(p[index] & 0xffffff, 0xff9500);
                Frame { mic: true, ..f }.draw(&mut p);
                assert_eq!(p[index], 0xff9500);
                f.draw(&mut p);
                f.composite(&mut p);
            }
            assert_eq!(p[(height / 2 * width + width / 2) as usize] >> 24, 255);
            assert!(p.iter().any(|v| (1..255).contains(&(v >> 24))));
        }
    }
}

pub fn dock(buf: &mut [u32], grow: [i32; 6], focus: i32) {
    let palette = [
        [207., 122., 76.],
        [40., 138., 125.],
        [163., 87., 132.],
        [99., 80., 156.],
        [86., 102., 132.],
        [211., 85., 67.],
    ];
    for (i, p) in buf.iter_mut().enumerate() {
        let x = (i % 360) as f32 + 0.5;
        let y = (i / 360) as f32 + 0.5;
        let slot = (((x - 12.) / 56.).floor() as i32).clamp(0, 5) as usize;
        let n = grow[slot] as f32;
        let edge = rounded(x - 180., y - 62., 180., 34., 23.);
        let tile = rounded(
            x - 40. - 56. * slot as f32,
            y - 62. + n / 2.,
            21. + n / 2.,
            21. + n / 2.,
            12. + n / 4.,
        );
        let hint = if focus >= 0 {
            rounded(
                x - (focus as f32 * 56. + 40.).clamp(60., 300.),
                y - 12.,
                58.,
                11.,
                10.,
            )
        } else {
            -1.
        };
        let a = edge.max(tile).max(hint).clamp(0., 1.);
        let base = mix([21., 18., 26.], [63., 39., 46.], 1. - x / 360.);
        let rim = mix(base, [245.; 3], 0.18 * (1.5 - edge).clamp(0., 1.));
        let color = mix(
            rim,
            mix(palette[slot], [255.; 3], 0.3 * (80. - y) / 50.),
            tile,
        );
        let color = mix(color, [29., 24., 34.], hint);
        *p = pack(color.map(|v| v * a)) | (((a * 255.).round() as u32) << 24);
    }
}
