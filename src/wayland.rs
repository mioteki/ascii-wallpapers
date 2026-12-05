use std::time::{Duration, Instant};

use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_xdg_shell,
    delegate_xdg_window,
    output::{OutputHandler, OutputState},
    reexports::{calloop::EventLoop, calloop_wayland_source::WaylandSource},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        WaylandSurface,
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
        xdg::{
            XdgShell,
            window::{Window, WindowConfigure, WindowDecorations, WindowHandler},
        },
    },
};
use wayland_client::{
    Connection, Proxy, QueueHandle,
    globals::registry_queue_init,
    protocol::{wl_output::WlOutput, wl_surface::WlSurface},
};

use crate::{Mode, Options, egl::Egl, renderer::Renderer, settings::LiveSettings};

enum WindowRole {
    Layer(LayerSurface),
    Preview(Window),
}

impl WindowRole {
    fn surface(&self) -> &WlSurface {
        match self {
            Self::Layer(layer) => layer.wl_surface(),
            Self::Preview(window) => window.wl_surface(),
        }
    }
}

struct Graphics {
    renderer: Renderer,
    egl: Egl,
    size: [u32; 2],
}

struct App {
    registry: RegistryState,
    outputs: OutputState,
    graphics: Option<Graphics>,
    role: WindowRole,
    logical_size: [u32; 2],
    scale: u32,
    configured: bool,
    waiting: bool,
    closed: bool,
}

pub fn run(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let mut settings = LiveSettings::new(options.settings, options.settings_file, Duration::ZERO)?;
    let conn = Connection::connect_to_env().map_err(|e| format!("Connecting to Wayland: {e}"))?;
    let (globals, queue) = registry_queue_init(&conn)?;
    let qh = queue.handle();
    let compositor = CompositorState::bind(&globals, &qh)?;
    let outputs = OutputState::new(&globals, &qh);
    let surface = compositor.create_surface(&qh);

    let role = if options.mode == Mode::Wallpaper {
        let shell = LayerShell::bind(&globals, &qh)
            .map_err(|e| format!("This compositor does not offer wlr-layer-shell ({e}). Launch without --wallpaper for a preview."))?;
        let layer = shell.create_layer_surface(
            &qh,
            surface,
            Layer::Background,
            Some("ascii-wallpaper"),
            None,
        );
        layer.set_anchor(Anchor::all());
        layer.set_size(0, 0);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        let empty = Region::new(&compositor)?;
        layer.wl_surface().set_input_region(Some(empty.wl_region()));
        layer.commit();
        WindowRole::Layer(layer)
    } else {
        let shell = XdgShell::bind(&globals, &qh)?;
        let window = shell.create_window(surface, WindowDecorations::ServerDefault, &qh);
        window.set_title("Ascii Wallpaper");
        window.set_app_id("ascii-wallpaper");
        window.set_min_size(Some((160, 90)));
        window.commit();
        WindowRole::Preview(window)
    };

    let mut app = App {
        registry: RegistryState::new(&globals),
        outputs,
        role,
        graphics: None,
        logical_size: options.size,
        scale: 1,
        configured: false,
        waiting: false,
        closed: false,
    };
    let mut events = EventLoop::try_new()?;
    WaylandSource::new(conn.clone(), queue).insert(events.handle())?;

    let interval = Duration::from_secs_f64(1.0 / f64::from(options.fps));
    let start = Instant::now();
    let mut next = start;
    let mut sample_start = start;
    let mut frames = 0u32;

    while !app.closed {
        if app.configured && !app.waiting && Instant::now() >= next {
            let size = app.logical_size.map(|n| n.saturating_mul(app.scale));
            if size.iter().any(|&n| n == 0 || n > 16_384) {
                return Err(
                    format!("Unsupported Wayland buffer size {}x{}", size[0], size[1]).into(),
                );
            }
            let surface = app.role.surface();
            if app.graphics.is_none() {
                // App drops the EGL window before its Wayland role and before the connection.
                let egl = unsafe {
                    Egl::wayland(
                        conn.backend().display_ptr().cast(),
                        surface.id().as_ptr().cast(),
                        size,
                    )?
                };
                let renderer = Renderer::new(&crate::scene::Gorge, options.cell, options.seed)?;
                if options.stats {
                    eprintln!("{}", renderer.device());
                }
                app.graphics = Some(Graphics {
                    renderer,
                    egl,
                    size: [0; 2],
                });
            }
            let graphics = app.graphics.as_mut().expect("graphics initialized");
            if graphics.size != size {
                if surface.version() >= 3 {
                    surface.set_buffer_scale(app.scale as i32);
                }
                let opaque = Region::new(&compositor)?;
                opaque.add(0, 0, app.logical_size[0] as i32, app.logical_size[1] as i32);
                surface.set_opaque_region(Some(opaque.wl_region()));
                graphics.egl.resize(size);
                graphics.renderer.resize(size)?;
                graphics.size = size;
            }
            let frame_start = Instant::now();
            let elapsed = frame_start - start;
            if frames == 0 {
                sample_start = frame_start;
            }
            graphics
                .renderer
                .draw(elapsed.as_secs_f32(), settings.phases(elapsed));
            surface.frame(&qh, surface.clone());
            graphics.egl.present()?;
            app.waiting = true;
            let now = Instant::now();
            // Keep the frame deadline independent of the time spent drawing or swapping.
            next = if frame_start - next > interval {
                frame_start + interval
            } else {
                next + interval
            };
            if options.stats {
                frames += 1;
                let sample = now - sample_start;
                if sample >= Duration::from_secs(5) {
                    eprintln!(
                        "{:.1} FPS · {}×{} · {} cells",
                        f64::from(frames) / sample.as_secs_f64(),
                        size[0],
                        size[1],
                        graphics.renderer.cell_count()
                    );
                    sample_start = now;
                    frames = 0;
                }
            }
        }

        let timeout = (app.configured && !app.waiting)
            .then(|| next.saturating_duration_since(Instant::now()));
        events.dispatch(timeout, &mut app)?;
    }
    Ok(())
}

impl CompositorHandler for App {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        surface: &WlSurface,
        factor: i32,
    ) {
        self.scale = if surface.version() >= 3 {
            factor.max(1) as u32
        } else {
            1
        };
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: wayland_client::protocol::wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &WlSurface, _: u32) {
        self.waiting = false;
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &WlSurface,
        _: &WlOutput,
    ) {
    }
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
}

impl WindowHandler for App {
    fn request_close(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &Window) {
        self.closed = true;
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &Window,
        config: WindowConfigure,
        _: u32,
    ) {
        if let Some(width) = config.new_size.0 {
            self.logical_size[0] = width.get();
        }
        if let Some(height) = config.new_size.1 {
            self.logical_size[1] = height.get();
        }
        self.configured = true;
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.closed = true;
    }
    fn configure(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &LayerSurface,
        config: LayerSurfaceConfigure,
        _: u32,
    ) {
        let (width, height) = config.new_size;
        if width != 0 {
            self.logical_size[0] = width;
        }
        if height != 0 {
            self.logical_size[1] = height;
        }
        self.configured = true;
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState];
}

delegate_compositor!(App);
delegate_output!(App);
delegate_layer!(App);
delegate_xdg_shell!(App);
delegate_xdg_window!(App);
delegate_registry!(App);
