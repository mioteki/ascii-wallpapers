mod egl;
mod renderer;
mod scene;
mod settings;
mod wayland;

use std::{env, path::PathBuf, process::ExitCode, time::Duration};

use egl::Egl;
use renderer::Renderer;
use settings::{LiveSettings, Phase, SEASONS, Settings, TIMES};

const HELP: &str = "ascii-wallpaper [--wallpaper | --snapshot FILE] [options]

Default mode opens a Wayland preview window.

  --wallpaper     Use the desktop background layer (wlr-layer-shell)
  --snapshot FILE Render a PNG without a display server
  --size WxH      Preview or PNG size [1280x720]
  --fps 30..60    Frame rate cap [30]
  --cell 3..16    Approximate glyph width in pixels [5]
  --seed N        Procedural seed [19]
  --season NAME   winter, spring, summer, autumn, auto [winter]
  --time NAME     dawn, day, dusk, night, auto [dawn]
  --settings FILE Watch a text file containing season=... and time=...
  --at SECONDS    Animation time for a snapshot [2.4]
  --stats         Print renderer and frame rate
  --help          Show this help
";

#[derive(PartialEq, Eq)]
enum Mode {
    Preview,
    Wallpaper,
    Snapshot(PathBuf),
}

struct Options {
    mode: Mode,
    size: [u32; 2],
    cell: u32,
    seed: u32,
    fps: u32,
    at: Duration,
    settings: Settings,
    settings_file: Option<PathBuf>,
    stats: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::Preview,
            size: [1280, 720],
            cell: 5,
            seed: 19,
            fps: 30,
            at: Duration::from_secs_f32(2.4),
            settings: Settings::default(),
            settings_file: None,
            stats: false,
        }
    }
}

fn number(value: &str, name: &str, range: std::ops::RangeInclusive<u32>) -> Result<u32, String> {
    let n: u32 = value
        .parse()
        .map_err(|_| format!("{name}: expected an integer"))?;
    if !range.contains(&n) {
        return Err(format!(
            "{name}: expected {}..={}",
            range.start(),
            range.end()
        ));
    }
    Ok(n)
}

impl Options {
    fn parse() -> Result<Option<Self>, String> {
        let mut options = Self::default();
        let mut args = env::args_os().skip(1);
        while let Some(flag) = args.next() {
            let flag = flag.to_str().ok_or("Option names must be valid UTF-8")?;
            let mut value = || args.next().ok_or_else(|| format!("{flag}: missing value"));
            let mut word = || {
                value()?
                    .into_string()
                    .map_err(|_| format!("{flag}: expected UTF-8"))
            };
            match flag {
                "-h" | "--help" => return Ok(None),
                "--wallpaper" | "--snapshot" if options.mode != Mode::Preview => {
                    return Err("Choose one display mode".into());
                }
                "--wallpaper" => options.mode = Mode::Wallpaper,
                "--snapshot" => options.mode = Mode::Snapshot(value()?.into()),
                "--size" => {
                    let resolution = word()?;
                    let (width, height) = resolution
                        .split_once('x')
                        .ok_or("--size: expected WIDTHxHEIGHT")?;
                    options.size = [
                        number(width, "width", 32..=8192)?,
                        number(height, "height", 32..=8192)?,
                    ];
                }
                "--cell" => options.cell = number(&word()?, flag, 3..=16)?,
                "--fps" => options.fps = number(&word()?, flag, 30..=60)?,
                "--seed" => options.seed = number(&word()?, flag, 0..=u32::MAX)?,
                "--time" => options.settings.time = Phase::parse(&word()?, TIMES)?,
                "--season" => options.settings.season = Phase::parse(&word()?, SEASONS)?,
                "--settings" => options.settings_file = Some(value()?.into()),
                "--stats" => options.stats = true,
                "--at" => {
                    let seconds: f32 = word()?.parse().map_err(|_| "--at: expected seconds")?;
                    if !(0.0..=86_400.0).contains(&seconds) {
                        return Err("--at: expected 0..86400 seconds".into());
                    }
                    options.at = Duration::from_secs_f32(seconds);
                }
                _ => return Err(format!("Unknown option {flag}. See --help.")),
            }
        }
        Ok(Some(options))
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(options) = Options::parse()? else {
        print!("{HELP}");
        return Ok(());
    };
    if let Mode::Snapshot(ref path) = options.mode {
        let mut settings = LiveSettings::new(options.settings, options.settings_file, options.at)?;
        let _egl = Egl::headless(options.size)?;
        let mut renderer = Renderer::new(&crate::scene::Gorge, options.cell, options.seed)?;
        renderer.resize(options.size)?;
        renderer.draw(options.at.as_secs_f32(), settings.phases(options.at));
        renderer.snapshot(path)?;
        if options.stats {
            eprintln!("{} · {} cells", renderer.device(), renderer.cell_count());
        }
    } else {
        wayland::run(options)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ascii-wallpaper: {error}");
            ExitCode::FAILURE
        }
    }
}
