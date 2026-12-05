use std::{ffi::c_void, ptr::null_mut};

type Handle = *mut c_void;
const NONE: i32 = 0x3038;
const WINDOW_BIT: i32 = 0x0004;
const PBUFFER_BIT: i32 = 0x0001;

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetPlatformDisplay(platform: u32, native: Handle, attributes: *const isize) -> Handle;
    fn eglInitialize(display: Handle, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(
        display: Handle,
        attributes: *const i32,
        config: *mut Handle,
        size: i32,
        count: *mut i32,
    ) -> u32;
    fn eglBindAPI(api: u32) -> u32;
    fn eglCreateContext(
        display: Handle,
        config: Handle,
        share: Handle,
        attributes: *const i32,
    ) -> Handle;
    fn eglCreatePbufferSurface(display: Handle, config: Handle, attributes: *const i32) -> Handle;
    fn eglCreateWindowSurface(
        display: Handle,
        config: Handle,
        window: Handle,
        attributes: *const i32,
    ) -> Handle;
    fn eglMakeCurrent(display: Handle, draw: Handle, read: Handle, context: Handle) -> u32;
    fn eglSwapInterval(display: Handle, interval: i32) -> u32;
    fn eglSwapBuffers(display: Handle, surface: Handle) -> u32;
    fn eglDestroySurface(display: Handle, surface: Handle) -> u32;
    fn eglDestroyContext(display: Handle, context: Handle) -> u32;
    fn eglTerminate(display: Handle) -> u32;
    fn eglGetError() -> i32;
}

#[link(name = "wayland-egl")]
unsafe extern "C" {
    fn wl_egl_window_create(surface: Handle, width: i32, height: i32) -> Handle;
    fn wl_egl_window_resize(window: Handle, width: i32, height: i32, dx: i32, dy: i32);
    fn wl_egl_window_destroy(window: Handle);
}

pub struct Egl {
    display: Handle,
    context: Handle,
    surface: Handle,
    window: Handle,
}

fn error(operation: &str) -> String {
    format!("{operation}: EGL error {:#06x}", unsafe { eglGetError() })
}

impl Egl {
    pub fn headless(size: [u32; 2]) -> Result<Self, String> {
        Self::open(0x31DD, null_mut(), null_mut(), size)
    }

    /// The caller keeps the Wayland display and surface alive until this instance is dropped.
    pub unsafe fn wayland(
        display: Handle,
        surface: Handle,
        size: [u32; 2],
    ) -> Result<Self, String> {
        Self::open(0x31D8, display, surface, size)
    }

    fn open(
        platform: u32,
        native: Handle,
        wl_surface: Handle,
        [width, height]: [u32; 2],
    ) -> Result<Self, String> {
        let windowed = !wl_surface.is_null();
        let kind = if windowed { WINDOW_BIT } else { PBUFFER_BIT };
        let display = unsafe { eglGetPlatformDisplay(platform, native, std::ptr::null()) };
        if display.is_null() || unsafe { eglInitialize(display, null_mut(), null_mut()) } == 0 {
            return Err(error("Initializing EGL"));
        }

        let mut egl = Self {
            display,
            context: null_mut(),
            surface: null_mut(),
            window: null_mut(),
        };
        let attrs = [
            0x3033, kind, 0x3040, 0x0040, // surface type, OpenGL ES 3
            0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 0, // RGBA
            0x3025, 0, 0x3026, 0, 0x3032, 0, // depth, stencil, multisampling
            NONE,
        ];
        let mut config = null_mut();
        let mut count = 0;
        unsafe {
            if eglChooseConfig(display, attrs.as_ptr(), &mut config, 1, &mut count) == 0 {
                return Err(error("Selecting EGL configuration"));
            }
            if count == 0 {
                return Err("No EGL configuration supports OpenGL ES 3".into());
            }
            if eglBindAPI(0x30A0) == 0 {
                return Err(error("Selecting OpenGL ES"));
            }
            egl.context = eglCreateContext(display, config, null_mut(), [0x3098, 3, NONE].as_ptr());
            if egl.context.is_null() {
                return Err(error("Creating OpenGL ES 3 context"));
            }
            egl.surface = if windowed {
                egl.window = wl_egl_window_create(wl_surface, width as i32, height as i32);
                if egl.window.is_null() {
                    return Err("Creating Wayland EGL window failed".into());
                }
                eglCreateWindowSurface(display, config, egl.window, [NONE].as_ptr())
            } else {
                eglCreatePbufferSurface(
                    display,
                    config,
                    [0x3057, width as i32, 0x3056, height as i32, NONE].as_ptr(),
                )
            };
            if egl.surface.is_null() {
                return Err(error("Creating EGL surface"));
            }
            if eglMakeCurrent(display, egl.surface, egl.surface, egl.context) == 0 {
                return Err(error("Binding EGL context"));
            }
            if windowed {
                // Wayland frame callbacks and the application timer already pace rendering.
                eglSwapInterval(display, 0);
            }
        }
        Ok(egl)
    }

    pub fn resize(&self, [width, height]: [u32; 2]) {
        debug_assert!(!self.window.is_null());
        unsafe { wl_egl_window_resize(self.window, width as i32, height as i32, 0, 0) };
    }

    pub fn present(&self) -> Result<(), String> {
        if unsafe { eglSwapBuffers(self.display, self.surface) } == 0 {
            return Err(error("Presenting Wayland frame"));
        }
        Ok(())
    }
}

impl Drop for Egl {
    fn drop(&mut self) {
        unsafe {
            eglMakeCurrent(self.display, null_mut(), null_mut(), null_mut());
            if !self.surface.is_null() {
                eglDestroySurface(self.display, self.surface);
            }
            if !self.context.is_null() {
                eglDestroyContext(self.display, self.context);
            }
            if !self.window.is_null() {
                wl_egl_window_destroy(self.window);
            }
            eglTerminate(self.display);
        }
    }
}
