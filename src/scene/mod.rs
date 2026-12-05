mod gorge;

pub use gorge::Gorge;

pub trait Scene {
    fn animation_shader(&self) -> &'static str;
    fn build(&self, size: [u32; 2], aspect: f32, seed: u32) -> Grid;
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Sky,
    Stone,
    Snow,
    Foliage,
    Falls,
    River,
    Wood,
    Evergreen,
}

pub type Color = [u8; 3];

#[derive(Clone, Copy)]
pub struct Cell {
    winter: Color,
    summer: Color,
    material: Material,
    glyph: u8,
}

impl Cell {
    pub fn new(winter: Color, summer: Color, material: Material, glyph: u8) -> Self {
        Self {
            winter,
            summer,
            material,
            glyph,
        }
    }
}

pub struct Grid {
    pub size: [u32; 2],
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn textures(&self) -> [Vec<u8>; 2] {
        let mut winter = Vec::with_capacity(self.cells.len() * 4);
        let mut summer = Vec::with_capacity(self.cells.len() * 4);
        for cell in &self.cells {
            winter.extend([
                cell.winter[0],
                cell.winter[1],
                cell.winter[2],
                cell.material as u8,
            ]);
            summer.extend([cell.summer[0], cell.summer[1], cell.summer[2], cell.glyph]);
        }
        [winter, summer]
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t).round() as u8
    })
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e3779b1) ^ (y as u32).wrapping_mul(0x85ebca77) ^ seed;
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    ((n ^ (n >> 16)) >> 8) as f32 / 16_777_216.0
}

fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = smooth(0.0, 1.0, x - ix as f32);
    let fy = smooth(0.0, 1.0, y - iy as f32);
    let top = hash(ix, iy, seed);
    let bottom = hash(ix, iy + 1, seed);
    let left = top + (bottom - top) * fy;
    let top = hash(ix + 1, iy, seed);
    let bottom = hash(ix + 1, iy + 1, seed);
    let right = top + (bottom - top) * fy;
    left + (right - left) * fx
}
