//! Settings persistence: the `Settings` struct and its TOML load/save

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::Duration,
};

use relm4::gtk::glib;
use rustix::fs::{FlockOperation, flock};
use serde::{Deserialize, Serialize};

use super::view::DEFAULT_INDENT_WIDTH;
use super::{ColorScheme, PaneBackground, ViewMode, WindowSettings, sanitize_indent_width};
use crate::constants::APP_VER;
use crate::fonts::FontPreference;

const CONFIG_HEADER: &str = "# Silk Configuration (TOML)\n# ";

/// How many times to retry acquiring the exclusive write lock before giving up
const LOCK_RETRIES: u32 = 5;

/// How long to sleep between lock-acquisition attempts
const LOCK_RETRY_DELAY: Duration = Duration::from_millis(20);

/// Counter used to build unique temp-file names within a process
static WRITE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Settings elements
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub view_mode: ViewMode,
    pub color_scheme: ColorScheme,
    pub sync_scroll: bool,
    pub line_numbers: bool,
    pub format_toolbar: bool,
    pub indent_spaces: bool,
    pub indent_width: u32,
    pub spell_check: bool,
    /// Dictionary language code; `None` follows the system locale
    pub spell_language: Option<String>,
    pub editor_background: PaneBackground,
    pub preview_background: PaneBackground,
    pub font: FontPreference,
    pub window: WindowSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            view_mode: ViewMode::default(),
            color_scheme: ColorScheme::default(),
            sync_scroll: true,
            line_numbers: false,
            format_toolbar: false,
            indent_spaces: true,
            indent_width: DEFAULT_INDENT_WIDTH,
            spell_check: true,
            spell_language: None,
            editor_background: PaneBackground::default(),
            preview_background: PaneBackground::default(),
            font: FontPreference::default(),
            window: WindowSettings::default(),
        }
    }
}

impl Settings {
    /// Location of the config file on this system
    fn path() -> PathBuf {
        glib::user_config_dir().join("silk").join("config.toml")
    }

    /// Load settings from the config file or return default values
    pub fn load() -> Self {
        Self::load_from(&Self::path())
    }

    /// Save settings to the config file, serializing concurrent writes
    pub fn save(&self) -> io::Result<()> {
        self.save_to(&Self::path())
    }

    // Load settings from a given path
    fn load_from(path: &Path) -> Self {
        let mut settings: Self = match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                eprintln!("Silk: ignoring malformed settings: {e}");
                Self::default()
            }),
            Err(_) => Self::default(),
        };
        settings.window = settings.window.sanitized();
        settings.indent_width = sanitize_indent_width(settings.indent_width);
        settings
    }

    // Text formatting (header + TOML) separated from the file I/O around it
    fn to_config_text(&self) -> io::Result<String> {
        let body = toml::to_string_pretty(self).map_err(io::Error::other)?;
        Ok(format!("{CONFIG_HEADER}{APP_VER}\n\n{body}"))
    }

    // Write a sibling temp file, then rename it over `path` so users never see a partial file
    fn save_to(&self, path: &Path) -> io::Result<()> {
        use std::io::Write;

        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }

        let text = self.to_config_text()?;

        // Stable sibling lock file
        let lock_path = path.with_extension("toml.lock");
        let lock_file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;

        // Get an exclusive (non-blocking) lock, retrying a few times
        let mut locked = false;
        for _ in 0..LOCK_RETRIES {
            match flock(&lock_file, FlockOperation::NonBlockingLockExclusive) {
                Ok(()) => {
                    locked = true;
                    break;
                }
                Err(rustix::io::Errno::WOULDBLOCK) => thread::sleep(LOCK_RETRY_DELAY),
                Err(e) => {
                    eprintln!("Silk: flock on config file failed ({e}); saving without lock");
                    break;
                }
            }
        }
        if !locked {
            eprintln!(
                "Silk: could not acquire config lock after {LOCK_RETRIES} retries; \
                 saving best-effort"
            );
        }

        // Unique temp file name: PID + counter
        let seq = WRITE_SEQ.fetch_add(1, Ordering::Relaxed);
        let stem = path
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("config");
        let tmp_name = format!(".{stem}.{}.{seq}.tmp", std::process::id());
        let tmp = path.with_file_name(tmp_name);

        // Write: temp file + rename
        let result = (|| {
            let mut file = fs::File::create(&tmp)?;
            file.write_all(text.as_bytes())?;
            file.sync_all()?;
            fs::rename(&tmp, path)
        })();

        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }

        // `lock_file` drops here, releasing the lock... be free!
        drop(lock_file);

        result
    }
}

#[cfg(test)]
mod tests;
