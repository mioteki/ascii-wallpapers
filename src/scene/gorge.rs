use super::{Cell, Grid, Material::*, Scene, hash, mix, noise, smooth};

pub struct Gorge;

type Point = [f32; 2];

struct Canvas {
    grid: Grid,
    span: f32,
    seed: u32,
}

impl Scene for Gorge {
    fn animation_shader(&self) -> &'static str {
        include_str!("gorge.frag")
    }

    fn build(&self, size: [u32; 2], aspect: f32, seed: u32) -> Grid {
        let span = (aspect / 1.74).clamp(0.60, 1.48);
        let mut canvas = Canvas {
            grid: Grid {
                size,
                cells: Vec::with_capacity((size[0] * size[1]) as usize),
            },
            span,
            seed,
        };
        for row in 0..size[1] {
            for col in 0..size[0] {
                let [x, y] = canvas.point(col, row);
                canvas
                    .grid
                    .cells
                    .push(terrain(x, y, seed, hash(col as i32, row as i32, seed)));
            }
        }

        // Trees sit on the silhouettes of the two rims.
        for (side, start, end) in [(0, -0.22, 0.431), (1, 0.676, 1.25)] {
            let count = if side == 0 { 41 } else { 37 };
            for i in 0..count {
                let variation = hash(i, side, seed);
                let x = start + (end - start) * (i as f32 + 0.75 * variation) / count as f32;
                let (top, _) = cliff(x, side == 0, seed);
                let grove = noise(x * 29.0, side as f32 * 2.8, seed);
                if grove < 0.32 && variation < 0.78 {
                    continue;
                }
                let height = 0.014 + 0.105 * variation.powi(2) * (0.50 + grove * 0.58);
                canvas.pine(
                    [x, top + 0.007],
                    height,
                    0.004 + height * 0.21,
                    i as u32 + 20,
                    true,
                );
            }
        }

        for (i, (x, y, height, width)) in [
            (0.012, 0.749, 0.148, 0.034),
            (0.059, 0.751, 0.123, 0.029),
            (0.101, 0.746, 0.082, 0.018),
            (0.127, 0.744, 0.060, 0.017),
            (0.741, 0.756, 0.089, 0.022),
            (0.777, 0.78, 0.139, 0.031),
            (0.819, 0.804, 0.186, 0.039),
            (0.883, 0.829, 0.292, 0.061),
            (0.957, 0.851, 0.238, 0.053),
            (1.049, 0.886, 0.366, 0.084),
            (-0.045, 0.872, 0.278, 0.054),
        ]
        .into_iter()
        .enumerate()
        {
            canvas.pine([x, y], height, width, i as u32 + 230, i < 7);
        }

        for (i, (x, y, width, height)) in [
            (0.392, 0.808, 0.025, 0.019),
            (0.686, 0.818, 0.023, 0.021),
            (0.772, 0.894, 0.031, 0.029),
            (0.112, 0.930, 0.044, 0.024),
            (0.933, 0.952, 0.051, 0.041),
            (0.467, 0.943, 0.028, 0.016),
            (0.592, 0.866, 0.013, 0.013),
            (0.974, 0.992, 0.042, 0.025),
            (0.039, 0.860, 0.028, 0.017),
            (0.722, 0.855, 0.018, 0.014),
            (0.456, 0.771, 0.011, 0.008),
            (0.627, 0.764, 0.016, 0.009),
        ]
        .into_iter()
        .enumerate()
        {
            canvas.boulder([x, y], [width, height], i as u32);
        }

        canvas.aspen();
        canvas.bench();

        for i in 0..98 {
            let x = hash(i, 302, seed) * 1.30 - 0.15;
            let y = 0.794 + hash(i, 304, seed) * 0.237;
            let (middle, width) = river(y);
            if (x - middle).abs() < width + 0.026 || (0.30..0.42).contains(&x) && y < 0.91 {
                continue;
            }
            let height = 0.007 + hash(i, 305, seed).powi(2) * 0.022;
            let grass = Cell::new([137, 122, 134], [112, 129, 83], Foliage, 7);
            for (dx, length) in [(-0.005, 0.64), (0.002, 1.0), (0.007, 0.75)] {
                canvas.stroke(
                    [x, y],
                    [x + dx, y - height * length],
                    0.0007,
                    0.00038,
                    grass,
                );
            }
        }
        canvas.grid
    }
}

fn profile(at: f32, points: &[(f32, f32)]) -> f32 {
    let next = points.partition_point(|&(position, _)| position <= at);
    let next = next.clamp(1, points.len() - 1);
    let (a, v) = points[next - 1];
    let (b, w) = points[next];
    v + (w - v) * ((at - a) / (b - a)).clamp(0.0, 1.0)
}

fn cliff(x: f32, left: bool, seed: u32) -> (f32, f32) {
    let ridge = if left {
        profile(
            x,
            &[
                (-0.25, 0.094),
                (0.0, 0.123),
                (0.115, 0.178),
                (0.245, 0.232),
                (0.337, 0.243),
                (0.448, 0.288),
            ],
        )
    } else {
        profile(
            x,
            &[
                (0.66, 0.276),
                (0.684, 0.236),
                (0.719, 0.249),
                (0.753, 0.191),
                (0.799, 0.183),
                (0.827, 0.132),
                (0.914, 0.095),
                (1.24, 0.081),
            ],
        )
    };
    let top = ridge
        + (noise(x * 19.0, 7.0, seed) - 0.5) * 0.026
        + (noise(x * 79.0, 11.0, seed) - 0.5) * 0.011;
    let foot = 0.735 + 0.026 * noise(x * 9.0, 5.0, seed);
    (top, foot)
}

fn canyon_edges(y: f32, seed: u32) -> (f32, f32) {
    let left = profile(
        y,
        &[
            (0.0, 0.445),
            (0.288, 0.446),
            (0.344, 0.429),
            (0.404, 0.416),
            (0.493, 0.417),
            (0.535, 0.406),
            (0.615, 0.402),
            (0.761, 0.383),
        ],
    );
    let right = profile(
        y,
        &[
            (0.0, 0.667),
            (0.284, 0.659),
            (0.344, 0.667),
            (0.405, 0.668),
            (0.505, 0.675),
            (0.602, 0.677),
            (0.647, 0.687),
            (0.760, 0.720),
        ],
    );
    (
        left + (noise(2.0, y * 37.0, seed) - 0.5) * 0.007,
        right + (noise(6.0, y * 31.0, seed) - 0.5) * 0.008,
    )
}

// Major fractures outline unequal slabs. Each path gives the fracture's x at several heights.
const LEFT_FRACTURES: [[(f32, f32); 4]; 4] = [
    [
        (0.10, -0.072),
        (0.31, -0.014),
        (0.49, -0.031),
        (0.75, 0.007),
    ],
    [(0.14, 0.107), (0.32, 0.113), (0.48, 0.130), (0.74, 0.106)],
    [(0.18, 0.231), (0.36, 0.244), (0.52, 0.240), (0.74, 0.293)],
    [(0.21, 0.348), (0.41, 0.340), (0.56, 0.307), (0.74, 0.321)],
];
const RIGHT_FRACTURES: [[(f32, f32); 4]; 4] = [
    [(0.17, 0.697), (0.38, 0.723), (0.57, 0.734), (0.76, 0.767)],
    [(0.13, 0.790), (0.34, 0.787), (0.54, 0.803), (0.76, 0.799)],
    [(0.09, 0.892), (0.32, 0.876), (0.55, 0.900), (0.76, 0.925)],
    [(0.06, 1.014), (0.29, 1.039), (0.51, 1.030), (0.76, 1.072)],
];

fn cliff_face(
    [x, y]: Point,
    left: bool,
    (top, foot): (f32, f32),
    [n, fine]: [f32; 2],
    seed: u32,
    glyph: u8,
) -> Cell {
    let fractures = if left {
        &LEFT_FRACTURES
    } else {
        &RIGHT_FRACTURES
    };
    let roughness = (noise(x * 33.0, y * 34.0, seed.wrapping_add(17)) - 0.5) * 0.010;
    let mut bounds = if left { [-0.31, 0.45] } else { [0.655, 1.31] };
    let mut slab = 0;
    for (i, path) in fractures.iter().enumerate() {
        let fault = profile(y, path) + roughness;
        if x < fault {
            bounds[1] = fault;
            break;
        }
        bounds[0] = fault;
        slab = i + 1;
    }

    let relief = noise(x * 10.0, y * 14.0, seed.wrapping_add(9));
    let variation = hash(slab as i32, i32::from(left), seed);
    let shadow_edge = bounds[1] - x;
    let bright_edge = x - bounds[0];
    let fracture = (1.0 - smooth(0.002, 0.013 + relief * 0.015, shadow_edge))
        * smooth(0.07, 0.32, n + fine * 0.18);
    let bevel =
        smooth(0.0, 0.02, bright_edge) * (1.0 - smooth(0.018, 0.068 + relief * 0.025, bright_edge));
    let face = smooth(0.003, 0.041 + relief * 0.021, shadow_edge);

    let slope = if left {
        -0.27 + variation * 0.10
    } else {
        0.16 - variation * 0.07
    };
    let bedding = y
        + (x - bounds[0]) * slope
        + (variation - 0.5) * 0.066
        + (relief - 0.5) * 0.016
        + (n - 0.5) * 0.011;
    let levels = [
        0.112, 0.164, 0.199, 0.248, 0.278, 0.349, 0.392, 0.432, 0.489, 0.552, 0.588, 0.649, 0.699,
        0.754,
    ];
    let bed = levels.partition_point(|&level| level <= bedding);
    let above = levels.get(bed).map_or(1.0, |level| level - bedding);
    let below = bed.checked_sub(1).map_or(1.0, |i| bedding - levels[i]);
    let band = hash(bed as i32, slab as i32, seed.wrapping_add(2));
    let shelf = (1.0 - smooth(0.003, 0.011 + band * 0.015, below)) * (0.19 + n * 0.56);
    let flakes = noise(x * 128.0, (y + x * slope) * 175.0, seed.wrapping_add(5));
    let depth = smooth(top + 0.05, foot, y);
    let light = if left {
        0.40 + face * 0.27 + bevel * 0.20 + relief * 0.15 + band * 0.12
            - fracture * 0.33
            - shelf * 0.33
            - depth * 0.13
    } else {
        0.22 + face * 0.24 + bevel * 0.25 + relief * 0.12 + band * 0.10
            - fracture * 0.25
            - shelf * 0.31
            - depth * 0.06
    };
    let light = light + (flakes - 0.5) * 0.07 + (fine - 0.5) * 0.06;
    let rock = if left {
        mix([58, 45, 70], [211, 151, 129], light)
    } else {
        mix([33, 32, 56], [110, 108, 139], light)
    };
    let rock = if left {
        let overhang = profile(
            y,
            &[
                (0.28, 0.452),
                (0.33, 0.425),
                (0.41, 0.367),
                (0.48, 0.327),
                (0.56, 0.225),
                (0.65, 0.149),
                (0.76, 0.10),
            ],
        );
        let edge = x - overhang + roughness * 1.4;
        let shadow = smooth(-0.006, 0.027, edge) * (1.0 - smooth(0.52, 0.75, y) * 0.32);
        mix(rock, mix([68, 51, 72], [122, 79, 89], light), shadow * 0.88)
    } else {
        let inward = 1.0 - smooth(0.675, 0.725, x + roughness);
        mix(rock, [43, 41, 65], inward * 0.32)
    };
    let haze = smooth(foot - 0.20, foot + 0.01, y) * (0.25 + relief * 0.12);
    let rock = mix(rock, [127, 132, 160], haze);
    let summer = mix(rock, [112, 104, 76], 0.13);

    let cap = y - top < 0.007 + n * 0.018 + fine * 0.004;
    let snow_pocket = smooth(0.29, 0.74, noise(x * 38.0, bed as f32 * 0.91, seed))
        * smooth(0.03, 0.23, face + fine * 0.09);
    let shelf_snow = above < (0.002 + band * 0.010) * snow_pocket
        && snow_pocket > if left { 0.44 } else { 0.55 };
    let ice_column = (x * 405.0).floor() as i32;
    let ice = hash(ice_column, 86, seed);
    let seep = (1.0 - smooth(0.002, 0.028, (x - 0.729).abs()))
        .max((1.0 - smooth(0.002, 0.025, (x - 0.826).abs())) * 0.75)
        .max((1.0 - smooth(0.001, 0.020, (x - 0.901).abs())) * 0.49);
    let icicle = !left
        && seep > 0.07
        && ice > 0.41
        && y - top < 0.021 + seep * (0.025 + 0.114 * ((ice - 0.4) / 0.6).powi(3));

    if cap || shelf_snow || icicle {
        let (shade, highlight) = if left {
            ([156, 162, 181], [235, 221, 214])
        } else {
            ([106, 136, 169], [216, 226, 236])
        };
        let light = (1.0 - depth) * 0.41 + fine * 0.34 + snow_pocket * 0.13;
        let tint = if icicle && !cap {
            light * (0.64 + ice * 0.48)
        } else {
            light + 0.10
        };
        return Cell::new(
            mix(shade, highlight, tint),
            summer,
            Snow,
            if icicle && !cap { 7 } else { 10 },
        );
    }
    Cell::new(rock, summer, Stone, if shelf > 0.36 { 10 } else { glyph })
}

fn river(y: f32) -> (f32, f32) {
    let t = ((y - 0.718) / 0.282).max(0.0);
    let middle = 0.55 + 0.257 * t.powi(2) - 0.018 * (t * 6.0).sin();
    let width = 0.122 + 0.118 * t.powi(2) + 0.040 * (t * 7.2 + 0.4).cos();
    (middle, width)
}

fn terrain(x: f32, y: f32, seed: u32, grain: f32) -> Cell {
    let n = noise(x * 19.0, y * 24.0, seed);
    let fine = noise(x * 92.0, y * 106.0, seed.wrapping_add(1));
    let (near_left, near_right) = canyon_edges(y, seed);
    let (middle, width) = river(y);
    let edge = (x - middle).abs() - width + (n - 0.5) * 0.031 + (fine - 0.5) * 0.008;
    let shore = 0.759 - 0.053 * smooth(0.08, 0.43, (x - 0.55).abs())
        + (noise(x * 13.0, 8.0, seed) - 0.5) * 0.025;
    let glyph = (grain * 8.0) as u8;

    if y > shore && edge > 0.0 {
        let shadow = smooth(0.22, 0.75, noise(x * 8.0 + y * 7.0, y * 25.0, seed));
        let drifts = smooth(0.34, 0.67, n) * 0.21 + fine * 0.1;
        if edge < 0.009 + fine * 0.018 {
            return Cell::new(
                mix([72, 81, 103], [145, 153, 170], n),
                [94, 97, 77],
                Stone,
                10,
            );
        }
        let snow = mix([216, 225, 233], [114, 139, 173], shadow * 0.57 + drifts);
        let meadow = mix([172, 181, 124], [61, 99, 86], shadow * 0.71 + drifts);
        return Cell::new(snow, meadow, Snow, if fine < 0.24 { 10 } else { glyph });
    }
    if y > 0.732 + (x - 0.54).abs() * 0.08 && edge <= 0.0 {
        let reflection = (1.0 - (x - 0.545 - (n - 0.5) * 0.08).abs() * 5.5).max(0.0);
        let shallows = smooth(-0.055, 0.0, edge) * 0.3;
        let tint = reflection * 0.50 + fine * 0.09 + shallows;
        return Cell::new(
            mix([45, 80, 110], [146, 196, 209], tint),
            mix([32, 99, 107], [155, 201, 168], tint),
            River,
            10,
        );
    }

    let left = x < near_left;
    if left || x > near_right {
        let (top, foot) = cliff(x, left, seed);
        if y >= top && y < foot {
            return cliff_face([x, y], left, (top, foot), [n, fine], seed, glyph);
        }
    }

    let lip = 0.289 + (x - 0.48) * 0.018;
    let falls_left = (0.444 - 0.027 * smooth(0.29, 0.70, y) + 0.004 * n).max(near_left);
    let falls_right = 0.663 + 0.020 * smooth(0.30, 0.72, y);
    if x >= falls_left && x <= falls_right && y > lip && y < 0.776 {
        let u = (x - falls_left) / (falls_right - falls_left);
        let threads = noise(x * 260.0, y * 7.0, seed) * 0.28
            + noise(x * 62.0, y * 3.0, seed.wrapping_add(3)) * 0.72;
        let ribbons = 0.20 * (1.0 - smooth(0.018, 0.182, (u - 0.30).abs()))
            + 0.13 * (1.0 - smooth(0.038, 0.166, (u - 0.78).abs()));
        let light = 0.25 + threads * 0.48 + ribbons - (u - 0.45).abs() * 0.48
            + (1.0 - smooth(lip, lip + 0.028, y)) * 0.30;
        return Cell::new(
            mix([76, 118, 153], [179, 216, 229], light),
            mix([50, 124, 130], [171, 224, 214], light),
            Falls,
            7,
        );
    }

    if y > lip {
        return Cell::new(
            mix([57, 67, 94], [112, 128, 157], n * 0.53 + y * 0.20),
            [101, 126, 117],
            Stone,
            glyph,
        );
    }

    let cloud = smooth(
        0.47,
        0.75,
        noise(x * 7.0 + y * 2.0, y * 41.0, seed) * 0.73 + n * 0.27,
    );
    let sky = mix(
        [93, 117, 153],
        [234, 188, 171],
        smooth(-0.02, 0.316, y) * 0.9,
    );
    let sky = mix(sky, [240, 218, 198], cloud * 0.36);
    let ridge = 0.245 + 0.058 * noise(x * 16.0, 1.0, seed) + 0.009 * noise(x * 63.0, 2.0, seed);
    if y > ridge {
        return Cell::new(
            mix([125, 139, 168], [184, 174, 182], n * 0.40 + 0.33),
            [132, 157, 157],
            Stone,
            glyph,
        );
    }
    Cell::new(sky, mix(sky, [158, 196, 209], 0.24), Sky, glyph)
}

impl Canvas {
    fn point(&self, col: u32, row: u32) -> Point {
        [
            0.5 + ((col as f32 + 0.5) / self.grid.size[0] as f32 - 0.5) * self.span,
            (row as f32 + 0.5) / self.grid.size[1] as f32,
        ]
    }

    fn paint(&mut self, min: Point, max: Point, mut brush: impl FnMut(f32, f32) -> Option<Cell>) {
        let [cols, rows] = self.grid.size;
        let grid_x = |x: f32| ((x - 0.5) / self.span + 0.5) * cols as f32;
        let grid_y = |y: f32| y * rows as f32;
        for row in grid_y(min[1]).floor().max(0.0) as u32..(grid_y(max[1]).ceil() as u32).min(rows)
        {
            for col in
                grid_x(min[0]).floor().max(0.0) as u32..(grid_x(max[0]).ceil() as u32).min(cols)
            {
                let [x, y] = self.point(col, row);
                if let Some(cell) = brush(x, y) {
                    self.grid.cells[(row * cols + col) as usize] = cell;
                }
            }
        }
    }

    fn stroke(&mut self, a: Point, b: Point, width: f32, tip: f32, cell: Cell) {
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let aspect_squared = 1.74 * 1.74;
        let length_squared = dx * dx + dy * dy / aspect_squared;
        let pad = width.max(tip);
        self.paint(
            [a[0].min(b[0]) - pad, a[1].min(b[1]) - pad * 1.74],
            [a[0].max(b[0]) + pad, a[1].max(b[1]) + pad * 1.74],
            |x, y| {
                let u = (((x - a[0]) * dx + (y - a[1]) * dy / aspect_squared) / length_squared)
                    .clamp(0.0, 1.0);
                let distance =
                    (x - a[0] - dx * u).powi(2) + (y - a[1] - dy * u).powi(2) / aspect_squared;
                (distance < (width + (tip - width) * u).powi(2)).then_some(cell)
            },
        );
    }

    fn shadow(&mut self, center: Point, radius: Point) {
        self.paint(
            [center[0] - radius[0], center[1] - radius[1]],
            [center[0] + radius[0], center[1] + radius[1]],
            |x, y| {
                let d =
                    ((x - center[0]) / radius[0]).powi(2) + ((y - center[1]) / radius[1]).powi(2);
                (d < 1.0).then(|| {
                    Cell::new(
                        mix([127, 148, 179], [174, 189, 210], d.sqrt()),
                        mix([69, 105, 88], [110, 142, 106], d.sqrt()),
                        Snow,
                        10,
                    )
                })
            },
        );
    }

    fn pine(&mut self, base: Point, height: f32, width: f32, salt: u32, distant: bool) {
        let [x, y] = base;
        let seed = self.seed ^ salt.wrapping_mul(251);
        let bark = Cell::new([66, 65, 83], [71, 66, 62], Wood, 7);
        self.stroke(
            base,
            [x + width * 0.08, y - height * 0.94],
            width * 0.105,
            width * 0.015,
            bark,
        );
        self.paint(
            [x - width, y - height],
            [x + width, y - height * 0.10],
            |px, py| {
                let v = (py - (y - height)) / height;
                let u = (px - x) / width + (v - 1.0) * 0.16;
                let grain = noise(px * 215.0, py * 229.0, seed);
                let bend = noise(px * 47.0, py * 59.0, seed);
                let branch = v * (7.5 + 2.0 * hash(salt as i32, 44, seed))
                    + u.abs() * (0.67 + bend * 0.20)
                    + grain * 0.26;
                let tier = branch.rem_euclid(1.0);
                let reach = hash(branch.floor() as i32, i32::from(u > 0.0), seed);
                let tip = v * (0.30 + 0.47 * tier + reach * 0.21) + grain * 0.15;
                if !(0.0..0.90).contains(&v) || u.abs() > tip {
                    return None;
                }
                let a = smooth(0.16, 0.80, grain) * 0.57 + (0.5 - u) * 0.19;
                let (shade, light) = if distant {
                    ([61, 72, 94], [116, 135, 153])
                } else {
                    ([35, 54, 74], [92, 123, 140])
                };
                let snow = smooth(0.37, 0.69, tier + grain * 0.24) * (0.45 + v * 0.42);
                let snow_color = if distant {
                    [166, 183, 197]
                } else {
                    [196, 214, 225]
                };
                let winter = mix(mix(shade, light, a), snow_color, snow * (0.76 + a * 0.30));
                Some(Cell::new(
                    winter,
                    mix([25, 72, 67], [107, 151, 110], a + tier * 0.12),
                    Evergreen,
                    if grain > 0.48 {
                        if u < 0.0 { 8 } else { 9 }
                    } else {
                        1
                    },
                ))
            },
        );
    }

    fn boulder(&mut self, base: Point, size: Point, salt: u32) {
        let seed = self.seed ^ salt;
        self.paint(
            [base[0] - size[0], base[1] - size[1]],
            [base[0] + size[0], base[1] + size[1] * 0.18],
            |x, y| {
                let u = (x - base[0]) / size[0];
                let v = (y - base[1]) / size[1];
                let n = noise(x * 98.0, y * 135.0, seed);
                let top = -0.93 + 0.61 * u.abs().powi(2) + 0.35 * n;
                if v < top || v > 0.12 - 0.19 * u.abs() || u.abs() > 0.98 {
                    return None;
                }
                let slate = mix([66, 73, 94], [135, 144, 154], n * 0.66 + (1.0 - u) * 0.15);
                if v < top + 0.19 + n * 0.24 {
                    return Some(Cell::new(
                        mix([148, 170, 192], [226, 230, 233], n + 0.18),
                        slate,
                        Snow,
                        10,
                    ));
                }
                Some(Cell::new(
                    slate,
                    mix(slate, [120, 130, 105], 0.24),
                    Stone,
                    8,
                ))
            },
        );
    }

    fn aspen(&mut self) {
        self.shadow([0.232, 0.873], [0.100, 0.016]);
        let bark = Cell::new([58, 52, 69], [68, 51, 52], Wood, 7);
        let lit_bark = Cell::new([117, 91, 100], [134, 101, 78], Wood, 7);
        let limbs = [
            ([0.227, 0.875], [0.233, 0.747], 0.012, 0.007),
            ([0.233, 0.747], [0.254, 0.641], 0.008, 0.004),
            ([0.254, 0.641], [0.236, 0.528], 0.005, 0.0016),
            ([0.236, 0.528], [0.260, 0.454], 0.0022, 0.0007),
            ([0.239, 0.714], [0.194, 0.650], 0.0051, 0.0023),
            ([0.194, 0.650], [0.150, 0.584], 0.0025, 0.0006),
            ([0.200, 0.659], [0.160, 0.674], 0.0023, 0.0005),
            ([0.246, 0.682], [0.291, 0.624], 0.0055, 0.0027),
            ([0.291, 0.624], [0.344, 0.600], 0.0028, 0.0006),
            ([0.294, 0.623], [0.306, 0.558], 0.0024, 0.0006),
            ([0.246, 0.591], [0.205, 0.555], 0.0032, 0.0011),
            ([0.205, 0.555], [0.175, 0.500], 0.0015, 0.0006),
            ([0.241, 0.555], [0.287, 0.517], 0.0028, 0.0007),
            ([0.228, 0.857], [0.204, 0.878], 0.0071, 0.0013),
            ([0.229, 0.855], [0.247, 0.871], 0.0065, 0.0010),
        ];
        for (a, b, width, tip) in limbs {
            self.stroke(a, b, width, tip, bark);
            self.stroke(
                [a[0] - width * 0.54, a[1]],
                [b[0] - tip * 0.41, b[1]],
                width * 0.28,
                tip * 0.45,
                lit_bark,
            );
        }
        let clusters = [
            (0.151, 0.639, 0.050, 0.036),
            (0.312, 0.620, 0.061, 0.035),
            (0.183, 0.592, 0.069, 0.049),
            (0.277, 0.585, 0.069, 0.055),
            (0.338, 0.572, 0.047, 0.035),
            (0.145, 0.551, 0.044, 0.052),
            (0.197, 0.530, 0.071, 0.049),
            (0.308, 0.530, 0.050, 0.053),
            (0.269, 0.498, 0.061, 0.053),
            (0.182, 0.487, 0.041, 0.044),
            (0.222, 0.434, 0.051, 0.047),
            (0.270, 0.451, 0.036, 0.032),
            (0.120, 0.582, 0.025, 0.029),
            (0.356, 0.618, 0.023, 0.020),
        ];
        for (i, (x, y, rx, ry)) in clusters.into_iter().enumerate() {
            let seed = self.seed ^ (i as u32 * 241);
            self.paint(
                [x - rx * 1.24, y - ry * 1.24],
                [x + rx * 1.24, y + ry * 1.24],
                |px, py| {
                    let u = (px - x) / rx;
                    let v = (py - y) / ry;
                    let clump = noise(px * 95.0, py * 84.0, seed);
                    let fleck = noise(px * 281.0, py * 237.0, seed);
                    let edge = u * u + v * v + clump * 0.86 + fleck * 0.21;
                    if edge > 1.32 || (edge > 0.84 && fleck < 0.18) {
                        return None;
                    }
                    let light = 0.34 - v * 0.38 - u * 0.10 + clump * 0.44 + fleck * 0.19;
                    let shade = mix([105, 131, 171], [234, 233, 236], light);
                    let shade = mix(shade, [247, 216, 203], smooth(0.50, 1.0, light) * 0.30);
                    Some(Cell::new(
                        shade,
                        mix([54, 104, 97], [178, 191, 131], light),
                        Foliage,
                        if fleck > 0.54 { 13 } else { 4 },
                    ))
                },
            );
        }
        self.stroke([0.248, 0.675], [0.261, 0.625], 0.0036, 0.0008, bark);
        self.stroke([0.207, 0.670], [0.193, 0.647], 0.0018, 0.0005, bark);
    }

    fn bench(&mut self) {
        self.shadow([0.359, 0.899], [0.063, 0.013]);
        let iron = Cell::new([53, 56, 68], [58, 63, 64], Wood, 7);
        let dark = Cell::new([87, 67, 74], [99, 70, 58], Wood, 10);
        let wood = Cell::new([146, 104, 91], [165, 111, 73], Wood, 10);
        let snow = Cell::new([220, 220, 228], [183, 132, 89], Wood, 10);
        for x in [0.320, 0.388] {
            self.stroke(
                [x, 0.889 + (x - 0.32) * 0.12],
                [x + 0.005, 0.830 + (x - 0.32) * 0.16],
                0.0028,
                0.0021,
                iron,
            );
            self.stroke(
                [x + 0.011, 0.901 + (x - 0.32) * 0.13],
                [x + 0.012, 0.877 + (x - 0.32) * 0.10],
                0.0023,
                0.0022,
                iron,
            );
        }
        for y in [0.839, 0.851, 0.863] {
            self.stroke([0.320, y], [0.392, y + 0.011], 0.0034, 0.0034, dark);
            self.stroke([0.321, y - 0.002], [0.392, y + 0.009], 0.0019, 0.0019, wood);
        }
        self.stroke([0.321, 0.834], [0.392, 0.845], 0.0016, 0.0014, snow);
        self.stroke([0.326, 0.870], [0.399, 0.882], 0.0051, 0.0052, dark);
        self.stroke([0.329, 0.868], [0.399, 0.881], 0.0044, 0.0042, wood);
        self.stroke([0.325, 0.867], [0.392, 0.878], 0.0020, 0.0013, snow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Material;

    #[test]
    fn gorge_is_reproducible_and_contains_all_materials() {
        let first = Gorge.build([256, 102], 16.0 / 9.0, 19);
        let second = Gorge.build([256, 102], 16.0 / 9.0, 19);
        assert_eq!(first.textures(), second.textures());
        assert_ne!(
            first.textures(),
            Gorge.build([256, 102], 16.0 / 9.0, 20).textures()
        );
        for material in 0..=Material::Evergreen as u8 {
            assert!(
                first
                    .cells
                    .iter()
                    .any(|cell| cell.material as u8 == material)
            );
        }
    }
}
