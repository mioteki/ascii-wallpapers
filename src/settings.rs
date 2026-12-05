use std::{fs, path::PathBuf, time::Duration};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Fixed(u8),
    Auto,
}

impl Phase {
    pub fn parse(input: &str, names: [&str; 4]) -> Result<Self, String> {
        if input == "auto" {
            return Ok(Self::Auto);
        }
        names
            .iter()
            .position(|name| *name == input)
            .map(|index| Self::Fixed(index as u8))
            .ok_or_else(|| format!("{input}: expected {} or auto", names.join(", ")))
    }

    fn at(self, elapsed: f32, interval: f32) -> f32 {
        match self {
            Self::Fixed(index) => f32::from(index),
            Self::Auto => (elapsed / interval).rem_euclid(4.0),
        }
    }
}

pub const SEASONS: [&str; 4] = ["winter", "spring", "summer", "autumn"];
pub const TIMES: [&str; 4] = ["dawn", "day", "dusk", "night"];

#[derive(Clone, Copy)]
pub struct Settings {
    pub season: Phase,
    pub time: Phase,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            season: Phase::Fixed(0),
            time: Phase::Fixed(0),
        }
    }
}

impl Settings {
    fn read(path: &PathBuf, defaults: Self) -> Result<Self, String> {
        let contents = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut settings = defaults;
        for (index, line) in contents.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let parse = || -> Result<(bool, Phase), String> {
                let (key, value) = line.split_once('=').ok_or("expected key=value")?;
                match key.trim() {
                    "season" => Ok((true, Phase::parse(value.trim(), SEASONS)?)),
                    "time" => Ok((false, Phase::parse(value.trim(), TIMES)?)),
                    key => Err(format!("unknown key {key}")),
                }
            };
            let (season, phase) = parse().map_err(|e| format!("line {}: {e}", index + 1))?;
            if season {
                settings.season = phase;
            } else {
                settings.time = phase;
            }
        }
        Ok(settings)
    }

    fn phases(self, elapsed: f32) -> [f32; 2] {
        [self.season.at(elapsed, 180.0), self.time.at(elapsed, 60.0)]
    }
}

pub struct LiveSettings {
    defaults: Settings,
    settings: Settings,
    file: Option<PathBuf>,
    checked: Duration,
    last_good: [f32; 2],
    transition: Option<(Duration, [f32; 2])>,
    last_error: Option<String>,
}

impl LiveSettings {
    pub fn new(defaults: Settings, file: Option<PathBuf>, at: Duration) -> Result<Self, String> {
        let settings = match &file {
            Some(path) => {
                Settings::read(path, defaults).map_err(|e| format!("{}: {e}", path.display()))?
            }
            None => defaults,
        };
        Ok(Self {
            defaults,
            settings,
            file,
            checked: at,
            last_good: settings.phases(at.as_secs_f32()),
            transition: None,
            last_error: None,
        })
    }

    pub fn phases(&mut self, elapsed: Duration) -> [f32; 2] {
        if elapsed.saturating_sub(self.checked) >= Duration::from_secs(1) {
            self.checked = elapsed;
            if let Some(path) = &self.file {
                match Settings::read(path, self.defaults) {
                    Ok(next) => {
                        self.last_error = None;
                        if next.season != self.settings.season || next.time != self.settings.time {
                            self.transition = Some((elapsed, self.last_good));
                            self.settings = next;
                        }
                    }
                    Err(error) if self.last_error.as_ref() != Some(&error) => {
                        eprintln!("{}: {error}", path.display());
                        self.last_error = Some(error);
                    }
                    Err(_) => {}
                }
            }
        }
        let target = self.settings.phases(elapsed.as_secs_f32());
        self.last_good = match self.transition {
            Some((since, origin)) => {
                let t = (elapsed.saturating_sub(since).as_secs_f32() / 2.4).min(1.0);
                if t >= 1.0 {
                    self.transition = None;
                    target
                } else {
                    std::array::from_fn(|i| {
                        let distance = (target[i] - origin[i] + 2.0).rem_euclid(4.0) - 2.0;
                        (origin[i] + distance * t * t * (3.0 - 2.0 * t)).rem_euclid(4.0)
                    })
                }
            }
            None => target,
        };
        self.last_good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_reload_and_keep_the_last_valid_values_on_error() {
        let path =
            std::env::temp_dir().join(format!("ascii-wallpaper-settings-{}", std::process::id()));
        fs::write(&path, "season=winter\ntime=dawn\n").unwrap();
        let mut settings =
            LiveSettings::new(Settings::default(), Some(path.clone()), Duration::ZERO).unwrap();
        let initial = settings.phases(Duration::ZERO);
        fs::write(&path, "season=autumn\ntime=night\n").unwrap();
        let transition_start = settings.phases(Duration::from_secs(1));
        let changed = settings.phases(Duration::from_secs(4));
        fs::write(&path, "time=invalid\n").unwrap();
        let after_error = settings.phases(Duration::from_secs(5));
        fs::remove_file(path).unwrap();

        assert_eq!(initial, [0.0, 0.0]);
        assert_eq!(transition_start, initial);
        assert_eq!(changed, [3.0, 3.0]);
        assert_eq!(after_error, changed);
    }
}
