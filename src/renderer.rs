use std::ffi::{CStr, c_char, c_void};
use std::ptr::{null, null_mut};

use crate::scene::Scene;

const TEXTURE: u32 = 0x0DE1;
const FRAMEBUFFER: u32 = 0x8D40;
const RGBA: u32 = 0x1908;
const BYTE: u32 = 0x1401;

#[link(name = "GLESv2")]
unsafe extern "C" {
    fn glCreateShader(kind: u32) -> u32;
    fn glShaderSource(shader: u32, count: i32, strings: *const *const c_char, lengths: *const i32);
    fn glCompileShader(shader: u32);
    fn glGetShaderiv(shader: u32, parameter: u32, value: *mut i32);
    fn glGetShaderInfoLog(shader: u32, length: i32, written: *mut i32, text: *mut c_char);
    fn glDeleteShader(shader: u32);
    fn glCreateProgram() -> u32;
    fn glAttachShader(program: u32, shader: u32);
    fn glLinkProgram(program: u32);
    fn glGetProgramiv(program: u32, parameter: u32, value: *mut i32);
    fn glGetProgramInfoLog(program: u32, length: i32, written: *mut i32, text: *mut c_char);
    fn glDeleteProgram(program: u32);
    fn glUseProgram(program: u32);
    fn glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    fn glUniform1i(location: i32, value: i32);
    fn glUniform1f(location: i32, value: f32);
    fn glUniform2f(location: i32, x: f32, y: f32);
    fn glUniform4f(location: i32, x: f32, y: f32, z: f32, w: f32);
    fn glGenTextures(count: i32, textures: *mut u32);
    fn glDeleteTextures(count: i32, textures: *const u32);
    fn glBindTexture(target: u32, texture: u32);
    fn glActiveTexture(unit: u32);
    fn glTexParameteri(target: u32, parameter: u32, value: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        kind: u32,
        pixels: *const c_void,
    );
    fn glGenFramebuffers(count: i32, buffers: *mut u32);
    fn glDeleteFramebuffers(count: i32, buffers: *const u32);
    fn glBindFramebuffer(target: u32, framebuffer: u32);
    fn glFramebufferTexture2D(
        target: u32,
        attachment: u32,
        texture_target: u32,
        texture: u32,
        level: i32,
    );
    fn glCheckFramebufferStatus(target: u32) -> u32;
    fn glViewport(x: i32, y: i32, width: i32, height: i32);
    fn glDisable(capability: u32);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
    fn glPixelStorei(parameter: u32, value: i32);
    fn glReadPixels(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        format: u32,
        kind: u32,
        pixels: *mut c_void,
    );
    fn glGetString(parameter: u32) -> *const u8;
    fn glGetError() -> u32;
}

const VERTEX: &str = "#version 300 es
void main() {
    vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
    gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}";

// 5×7 bitmaps for . , : ; + * = | / \ - ~ o # x @
const GLYPHS: [[u8; 7]; 16] = [
    [0, 0, 0, 0, 0, 4, 0],
    [0, 0, 0, 0, 0, 4, 8],
    [0, 0, 4, 0, 0, 4, 0],
    [0, 0, 4, 0, 0, 4, 8],
    [0, 0, 4, 14, 4, 0, 0],
    [0, 21, 14, 31, 14, 21, 0],
    [0, 0, 14, 0, 14, 0, 0],
    [0, 4, 4, 4, 4, 4, 0],
    [0, 1, 2, 4, 8, 16, 0],
    [0, 16, 8, 4, 2, 1, 0],
    [0, 0, 0, 14, 0, 0, 0],
    [0, 0, 8, 21, 2, 0, 0],
    [0, 0, 14, 17, 17, 14, 0],
    [10, 10, 31, 10, 31, 10, 10],
    [0, 0, 17, 10, 4, 10, 17],
    [14, 17, 23, 21, 23, 16, 14],
];

pub struct Renderer {
    scene: &'static dyn Scene,
    animation: Program,
    canvas: Program,
    textures: [u32; 4],
    framebuffer: u32,
    weather: i32,
    viewport: i32,
    size: [u32; 2],
    grid: [u32; 2],
    span: f32,
    cell: u32,
    seed: u32,
}

impl Renderer {
    pub fn new(scene: &'static dyn Scene, cell: u32, seed: u32) -> Result<Self, String> {
        let animation = Program::new(scene.animation_shader())?;
        let canvas = Program::new(include_str!("scene/canvas.frag"))?;
        let mut textures = [0; 4];
        let mut framebuffer = 0;
        let mut atlas = Vec::with_capacity(GLYPHS.len() * 5 * 7);
        for row in 0..7 {
            for glyph in GLYPHS {
                for col in (0..5).rev() {
                    atlas.push(if glyph[row] & (1 << col) == 0 { 0 } else { 255 });
                }
            }
        }
        unsafe {
            glDisable(0x0BD0); // GL_DITHER would perturb the packed material and glyph IDs.
            glGenTextures(4, textures.as_mut_ptr());
            glGenFramebuffers(1, &mut framebuffer);
            glPixelStorei(0x0CF5, 1);
            texture(textures[3], 0x8229, [80, 7], 0x1903, atlas.as_ptr());
            glUseProgram(animation.0);
            glUniform1i(animation.uniform(c"winter_map"), 0);
            glUniform1i(animation.uniform(c"summer_map"), 1);
            glUniform1f(animation.uniform(c"seed"), (seed % 65_521) as f32);
            glUseProgram(canvas.0);
            glUniform1i(canvas.uniform(c"cell_map"), 0);
            glUniform1i(canvas.uniform(c"glyph_map"), 1);
        }
        let weather = animation.uniform(c"weather");
        let viewport = canvas.uniform(c"viewport");
        Ok(Self {
            scene,
            animation,
            canvas,
            textures,
            framebuffer,
            weather,
            viewport,
            cell,
            seed,
            size: [0; 2],
            grid: [0; 2],
            span: 1.0,
        })
    }

    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), String> {
        if self.size == size {
            return Ok(());
        }
        let [width, height] = size;
        let aspect = width as f32 / height as f32;
        let cell = self.cell.max(width.div_ceil(768)).max(height.div_ceil(660));
        let grid = [(width / cell).max(1), (height * 5 / (cell * 7)).max(1)];
        let [winter, summer] = self.scene.build(grid, aspect, self.seed).textures();
        unsafe {
            texture(self.textures[0], 0x8058, grid, RGBA, winter.as_ptr());
            texture(self.textures[1], 0x8058, grid, RGBA, summer.as_ptr());
            texture(self.textures[2], 0x8058, grid, RGBA, null());
            glBindFramebuffer(FRAMEBUFFER, self.framebuffer);
            glFramebufferTexture2D(FRAMEBUFFER, 0x8CE0, TEXTURE, self.textures[2], 0);
            let status = glCheckFramebufferStatus(FRAMEBUFFER);
            glBindFramebuffer(FRAMEBUFFER, 0);
            if status != 0x8CD5 {
                return Err(format!("ASCII framebuffer status {status:#06x}"));
            }
        }
        gl_result("Uploading scene")?;
        self.size = size;
        self.grid = grid;
        self.span = (aspect / 1.74).clamp(0.60, 1.48);
        Ok(())
    }

    pub fn draw(&self, seconds: f32, [season, light]: [f32; 2]) {
        unsafe {
            glBindFramebuffer(FRAMEBUFFER, self.framebuffer);
            glViewport(0, 0, self.grid[0] as i32, self.grid[1] as i32);
            glUseProgram(self.animation.0);
            glUniform4f(self.weather, seconds, season, light, self.span);
            bind_pair(self.textures[0], self.textures[1]);
            glDrawArrays(4, 0, 3);

            glBindFramebuffer(FRAMEBUFFER, 0);
            glViewport(0, 0, self.size[0] as i32, self.size[1] as i32);
            glUseProgram(self.canvas.0);
            glUniform2f(self.viewport, self.size[0] as f32, self.size[1] as f32);
            bind_pair(self.textures[2], self.textures[3]);
            glDrawArrays(4, 0, 3);
        }
    }

    pub fn snapshot(&self, path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
        let [width, height] = self.size;
        let mut pixels = vec![0; (width * height * 4) as usize];
        unsafe {
            glReadPixels(
                0,
                0,
                width as i32,
                height as i32,
                RGBA,
                BYTE,
                pixels.as_mut_ptr().cast(),
            )
        };
        gl_result("Reading rendered pixels")?;
        let mut encoder = png::Encoder::new(
            std::io::BufWriter::new(std::fs::File::create(path)?),
            width,
            height,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut png_writer = encoder.write_header()?;
        let mut writer = png_writer.stream_writer()?;
        use std::io::Write;
        for row in pixels.chunks_exact((width * 4) as usize).rev() {
            writer.write_all(row)?;
        }
        writer.finish()?;
        png_writer.finish()?;
        Ok(())
    }

    pub fn device(&self) -> String {
        let string = unsafe { glGetString(0x1F01) };
        if string.is_null() {
            "Unknown OpenGL ES renderer".to_owned()
        } else {
            unsafe { CStr::from_ptr(string.cast()) }
                .to_string_lossy()
                .into_owned()
        }
    }

    pub fn cell_count(&self) -> u32 {
        self.grid[0] * self.grid[1]
    }
}

fn gl_result(operation: &str) -> Result<(), String> {
    let code = unsafe { glGetError() };
    if code == 0 {
        Ok(())
    } else {
        Err(format!("{operation}: OpenGL ES error {code:#06x}"))
    }
}

unsafe fn texture(id: u32, internal: i32, [width, height]: [u32; 2], format: u32, data: *const u8) {
    unsafe {
        glBindTexture(TEXTURE, id);
        glTexParameteri(TEXTURE, 0x2801, 0x2600);
        glTexParameteri(TEXTURE, 0x2800, 0x2600);
        glTexImage2D(
            TEXTURE,
            0,
            internal,
            width as i32,
            height as i32,
            0,
            format,
            BYTE,
            data.cast(),
        );
    }
}

unsafe fn bind_pair(a: u32, b: u32) {
    unsafe {
        glActiveTexture(0x84C0);
        glBindTexture(TEXTURE, a);
        glActiveTexture(0x84C1);
        glBindTexture(TEXTURE, b);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            glDeleteFramebuffers(1, &self.framebuffer);
            glDeleteTextures(4, self.textures.as_ptr());
        }
    }
}

struct Program(u32);

impl Program {
    fn new(fragment: &str) -> Result<Self, String> {
        let vertex = compile(0x8B31, VERTEX)?;
        let frag = compile(0x8B30, fragment)?;
        unsafe {
            let program = Self(glCreateProgram());
            glAttachShader(program.0, vertex.0);
            glAttachShader(program.0, frag.0);
            glLinkProgram(program.0);
            let mut ok = 0;
            glGetProgramiv(program.0, 0x8B82, &mut ok);
            if ok != 0 {
                return Ok(program);
            }
            let mut length = 0;
            glGetProgramiv(program.0, 0x8B84, &mut length);
            let mut message = vec![0; length.max(1) as usize];
            glGetProgramInfoLog(program.0, length, null_mut(), message.as_mut_ptr().cast());
            Err(format!(
                "Linking shader: {}",
                String::from_utf8_lossy(&message).trim_matches('\0')
            ))
        }
    }

    fn uniform(&self, name: &CStr) -> i32 {
        unsafe { glGetUniformLocation(self.0, name.as_ptr()) }
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe { glDeleteProgram(self.0) };
    }
}

struct Shader(u32);

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe { glDeleteShader(self.0) };
    }
}

fn compile(kind: u32, source: &str) -> Result<Shader, String> {
    unsafe {
        let shader = Shader(glCreateShader(kind));
        glShaderSource(
            shader.0,
            1,
            &source.as_ptr().cast::<c_char>(),
            &(source.len() as i32),
        );
        glCompileShader(shader.0);
        let mut ok = 0;
        glGetShaderiv(shader.0, 0x8B81, &mut ok);
        if ok != 0 {
            return Ok(shader);
        }
        let mut length = 0;
        glGetShaderiv(shader.0, 0x8B84, &mut length);
        let mut message = vec![0; length.max(1) as usize];
        glGetShaderInfoLog(shader.0, length, null_mut(), message.as_mut_ptr().cast());
        Err(format!(
            "Compiling shader: {}",
            String::from_utf8_lossy(&message).trim_matches('\0')
        ))
    }
}
