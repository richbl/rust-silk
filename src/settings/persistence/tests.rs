//! Tests for `Settings` serialization, loading and saving

use std::ffi::OsString;

use tempfile::TempDir;

use super::*;
use crate::constants::{DEFAULT_HEIGHT, DEFAULT_WIDTH};
use crate::fonts::FontPreference;

type TestResult = Result<(), Box<dyn std::error::Error>>;

// A fresh temp dir plus a `config.toml` path inside it
fn temp_config() -> io::Result<(TempDir, PathBuf)> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("config.toml");
    Ok((dir, path))
}

// Names of the entries directly inside `dir`
fn file_names(dir: &Path) -> io::Result<Vec<OsString>> {
    fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.file_name()))
        .collect()
}

// -------------------------------------------------------------------------
// Defaults and serde
// -------------------------------------------------------------------------

#[test]
fn default_values() {
    assert_eq!(
        Settings::default(),
        Settings {
            view_mode: ViewMode::Both,
            color_scheme: ColorScheme::System,
            sync_scroll: true,
            line_numbers: false,
            format_toolbar: false,
            indent_spaces: true,
            indent_width: 4,
            spell_check: true,
            spell_language: None,
            remote_images: true,
            editor_background: PaneBackground::default(),
            preview_background: PaneBackground::default(),
            font: FontPreference::default(),
            window: WindowSettings::default(),
        }
    );
}

// A list marker is a task if it starts with "[ ]" or "[x]" (case-insensitive)
fn assert_toml_round_trip(original: &Settings) -> TestResult {
    let text = toml::to_string_pretty(&original)?;
    let parsed: Settings = toml::from_str(&text)?;
    assert_eq!(parsed, original.clone());
    Ok(())
}

#[test]
fn toml_round_trip_defaults() -> TestResult {
    assert_toml_round_trip(&Settings::default())
}

#[test]
fn toml_round_trip_fully_populated() -> TestResult {
    assert_toml_round_trip(&Settings {
        view_mode: ViewMode::PreviewOnly,
        color_scheme: ColorScheme::Dark,
        editor_background: PaneBackground::on("rgb(10,20,30)"),
        preview_background: PaneBackground::on("#abcdef"),
        font: FontPreference {
            custom: true,
            name: Some("Example Mono 12".to_owned()),
        },
        sync_scroll: true,
        line_numbers: false,
        format_toolbar: false,
        indent_spaces: false,
        indent_width: 8,
        spell_check: false,
        spell_language: Some("en_GB".to_owned()),
        remote_images: false,
        window: WindowSettings {
            width: 1024,
            height: 768,
            maximized: true,
            fullscreened: false,
        },
    })
}

#[test]
fn empty_toml_yields_defaults() -> TestResult {
    let parsed: Settings = toml::from_str("")?;
    assert_eq!(parsed, Settings::default());
    Ok(())
}

#[test]
fn partial_toml_fills_missing_fields() -> TestResult {
    let parsed: Settings = toml::from_str("color_scheme = \"dark\"")?;
    assert_eq!(parsed.color_scheme, ColorScheme::Dark);
    assert_eq!(parsed.view_mode, ViewMode::default());
    assert_eq!(parsed.window, WindowSettings::default());
    Ok(())
}

#[test]
fn missing_format_toolbar_falls_back_to_off() -> TestResult {
    let parsed: Settings = toml::from_str("line_numbers = true")?;
    assert!(!parsed.format_toolbar);
    assert!(parsed.line_numbers);
    Ok(())
}

#[test]
fn missing_indent_settings_fall_back_to_spaces_and_four() -> TestResult {
    let parsed: Settings = toml::from_str("line_numbers = true")?;
    assert!(parsed.indent_spaces);
    assert_eq!(parsed.indent_width, 4);
    Ok(())
}

#[test]
fn indent_settings_round_trip() -> TestResult {
    let original = Settings {
        indent_spaces: false,
        indent_width: 2,
        ..Settings::default()
    };
    let parsed: Settings = toml::from_str(&toml::to_string_pretty(&original)?)?;
    assert!(!parsed.indent_spaces);
    assert_eq!(parsed.indent_width, 2);
    Ok(())
}

#[test]
fn load_from_replaces_an_unsupported_indent_width() -> TestResult {
    let (_dir, path) = temp_config()?;
    fs::write(&path, "indent_width = 3\nindent_spaces = false\n")?;

    let settings = Settings::load_from(&path);
    assert_eq!(settings.indent_width, 4);
    assert!(!settings.indent_spaces);
    Ok(())
}

#[test]
fn missing_spell_settings_fall_back_to_on_and_system_language() -> TestResult {
    let parsed: Settings = toml::from_str("line_numbers = true")?;
    assert!(parsed.spell_check);
    assert_eq!(parsed.spell_language, None);
    Ok(())
}

#[test]
fn format_toolbar_round_trips() -> TestResult {
    let original = Settings {
        format_toolbar: true,
        ..Settings::default()
    };
    let parsed: Settings = toml::from_str(&toml::to_string_pretty(&original)?)?;
    assert!(parsed.format_toolbar);
    Ok(())
}

#[test]
fn missing_line_numbers_falls_back_to_the_default() -> TestResult {
    let parsed: Settings = toml::from_str("sync_scroll = false")?;
    assert_eq!(parsed.line_numbers, Settings::default().line_numbers);
    assert!(!parsed.sync_scroll);
    Ok(())
}

#[test]
fn partial_window_table_fills_missing_fields() -> TestResult {
    let parsed: Settings = toml::from_str("[window]\nwidth = 900\n")?;
    assert_eq!(parsed.window.width, 900);
    assert_eq!(parsed.window.height, DEFAULT_HEIGHT);
    assert!(!parsed.window.maximized);
    Ok(())
}

#[test]
fn enums_use_kebab_case() -> TestResult {
    let parsed: Settings = toml::from_str("view_mode = \"editor-only\"")?;
    assert_eq!(parsed.view_mode, ViewMode::EditorOnly);

    let parsed: Settings = toml::from_str("view_mode = \"preview-only\"")?;
    assert_eq!(parsed.view_mode, ViewMode::PreviewOnly);

    let text = toml::to_string_pretty(&Settings {
        view_mode: ViewMode::EditorOnly,
        ..Settings::default()
    })?;
    assert!(text.contains("view_mode = \"editor-only\""), "got: {text}");
    Ok(())
}

#[test]
fn unknown_fields_are_ignored() -> TestResult {
    let parsed: Settings = toml::from_str("future_option = true\nview_mode = \"both\"")?;
    assert_eq!(parsed, Settings::default());
    Ok(())
}

#[test]
fn invalid_enum_value_is_an_error() {
    assert!(toml::from_str::<Settings>("view_mode = \"sideways\"").is_err());
    assert!(toml::from_str::<Settings>("color_scheme = \"purple\"").is_err());
}

#[test]
fn wrong_type_is_an_error() {
    assert!(toml::from_str::<Settings>("window = 5").is_err());
    assert!(toml::from_str::<Settings>("[window]\nwidth = \"wide\"").is_err());
}

#[test]
fn malformed_toml_is_an_error() {
    assert!(toml::from_str::<Settings>("this is = = not toml").is_err());
}

// -------------------------------------------------------------------------
// to_config_text (pure)
// -------------------------------------------------------------------------

#[test]
fn to_config_text_starts_with_header_and_version() -> TestResult {
    let text = Settings::default().to_config_text()?;
    assert!(
        text.starts_with(&format!("{CONFIG_HEADER}{APP_VER}\n")),
        "got: {text}"
    );
    Ok(())
}

#[test]
fn to_config_text_is_valid_toml_that_round_trips() -> TestResult {
    let original = Settings {
        view_mode: ViewMode::EditorOnly,
        color_scheme: ColorScheme::Light,
        editor_background: PaneBackground::on("#123456"),
        preview_background: PaneBackground::default(),
        font: FontPreference::default(),
        sync_scroll: true,
        line_numbers: true,
        format_toolbar: false,
        indent_spaces: true,
        indent_width: 4,
        spell_check: true,
        spell_language: None,
        remote_images: false,
        window: WindowSettings {
            width: 800,
            height: 600,
            maximized: true,
            fullscreened: false,
        },
    };
    let parsed: Settings = toml::from_str(&original.to_config_text()?)?;
    assert_eq!(parsed, original);
    Ok(())
}

// -------------------------------------------------------------------------
// load_from
// -------------------------------------------------------------------------

#[test]
fn load_from_missing_file_returns_defaults() -> TestResult {
    let (_dir, path) = temp_config()?;
    assert_eq!(Settings::load_from(&path), Settings::default());
    Ok(())
}

#[test]
fn load_from_empty_file_returns_defaults() -> TestResult {
    let (_dir, path) = temp_config()?;
    fs::write(&path, "")?;
    assert_eq!(Settings::load_from(&path), Settings::default());
    Ok(())
}

#[test]
fn load_from_valid_file_returns_stored_values() -> TestResult {
    let (_dir, path) = temp_config()?;
    fs::write(
        &path,
        "view_mode = \"preview-only\"\ncolor_scheme = \"dark\"\n\n[window]\nwidth = 900\nheight = 700\n",
    )?;

    let settings = Settings::load_from(&path);
    assert_eq!(settings.view_mode, ViewMode::PreviewOnly);
    assert_eq!(settings.color_scheme, ColorScheme::Dark);
    assert_eq!(settings.window.width, 900);
    assert_eq!(settings.window.height, 700);
    Ok(())
}

#[test]
fn load_from_malformed_file_returns_defaults() -> TestResult {
    let (_dir, path) = temp_config()?;
    fs::write(&path, "this is = = not toml")?;
    assert_eq!(Settings::load_from(&path), Settings::default());
    Ok(())
}

#[test]
fn load_from_invalid_enum_value_returns_defaults() -> TestResult {
    // One bad field discards the whole file (documents current behavior)
    let (_dir, path) = temp_config()?;
    fs::write(&path, "color_scheme = \"dark\"\nview_mode = \"sideways\"\n")?;
    assert_eq!(Settings::load_from(&path), Settings::default());
    Ok(())
}

#[test]
fn load_from_unreadable_path_returns_defaults() -> TestResult {
    // Reading a directory as a file is an I/O error, not a parse error
    let dir = tempfile::tempdir()?;
    assert_eq!(Settings::load_from(dir.path()), Settings::default());
    Ok(())
}

#[test]
fn load_from_sanitizes_window_geometry() -> TestResult {
    let (_dir, path) = temp_config()?;
    fs::write(
        &path,
        "[window]\nwidth = 10\nheight = -5\nmaximized = true\n",
    )?;

    let settings = Settings::load_from(&path);
    assert_eq!(settings.window.width, DEFAULT_WIDTH);
    assert_eq!(settings.window.height, DEFAULT_HEIGHT);
    assert!(settings.window.maximized);
    Ok(())
}

// -------------------------------------------------------------------------
// save_to
// -------------------------------------------------------------------------

#[test]
fn save_to_creates_missing_parent_directories() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("a").join("b").join("config.toml");

    Settings::default().save_to(&path)?;
    assert!(path.is_file());
    Ok(())
}

#[test]
fn save_to_writes_header_and_valid_toml() -> TestResult {
    let (_dir, path) = temp_config()?;

    Settings::default().save_to(&path)?;
    let text = fs::read_to_string(&path)?;
    assert!(text.starts_with(CONFIG_HEADER), "got: {text}");
    assert!(text.contains(APP_VER));
    toml::from_str::<Settings>(&text)?;
    Ok(())
}

#[test]
fn save_then_load_round_trips() -> TestResult {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("silk").join("config.toml");
    let original = Settings {
        view_mode: ViewMode::PreviewOnly,
        color_scheme: ColorScheme::Dark,
        editor_background: PaneBackground::on("rgb(1,2,3)"),
        preview_background: PaneBackground::on("#fedcba"),
        font: FontPreference::default(),
        sync_scroll: true,
        line_numbers: false,
        format_toolbar: false,
        indent_spaces: true,
        indent_width: 4,
        spell_check: true,
        spell_language: None,
        remote_images: false,
        window: WindowSettings {
            width: 1111,
            height: 777,
            maximized: false,
            fullscreened: true,
        },
    };

    original.save_to(&path)?;
    assert_eq!(Settings::load_from(&path), original);
    Ok(())
}

#[test]
fn save_to_overwrites_existing_file() -> TestResult {
    let (_dir, path) = temp_config()?;

    Settings::default().save_to(&path)?;
    let updated = Settings {
        color_scheme: ColorScheme::Light,
        ..Settings::default()
    };
    updated.save_to(&path)?;

    assert_eq!(Settings::load_from(&path), updated);
    Ok(())
}

#[test]
fn save_to_leaves_no_temp_file_behind() -> TestResult {
    let (dir, path) = temp_config()?;
    Settings::default().save_to(&path)?;

    let mut names = file_names(dir.path())?;
    names.sort();
    assert_eq!(names, ["config.toml", "config.toml.lock"]);
    Ok(())
}

#[test]
fn save_to_fails_when_parent_is_a_file() -> TestResult {
    let dir = tempfile::tempdir()?;
    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "I am a file, not a directory")?;

    let result = Settings::default().save_to(&blocker.join("config.toml"));
    assert!(result.is_err());
    Ok(())
}

// Since renaming a file over an existing directory fails on Unix, we can test the error path and
// verify the temp file is cleaned up
#[cfg(unix)]
#[test]
fn save_to_cleans_up_temp_file_when_rename_fails() -> TestResult {
    let (dir, path) = temp_config()?;
    fs::create_dir(&path)?; // the "config file" is actually a directory

    let result = Settings::default().save_to(&path);
    assert!(result.is_err());
    assert!(path.is_dir(), "original directory must be untouched");

    // Only config.toml and config.toml.lock should remain: no stray .tmp files
    let mut names = file_names(dir.path())?;
    names.sort();
    assert_eq!(
        names,
        ["config.toml", "config.toml.lock"],
        "temp file should have been removed"
    );
    Ok(())
}

// -------------------------------------------------------------------------
// Concurrent saves (locking)
// -------------------------------------------------------------------------

/// Multiple instances saving to the same path concurrently must never corrupt the file.
/// So each thread writes a distinct `ColorScheme` value. After all threads finish, the file
/// must contain valid TOML that round-trips to one of the written settings.
#[test]
fn concurrent_saves_produce_valid_toml() -> TestResult {
    const THREADS: usize = 8;
    const ITERS_PER_THREAD: usize = 10;

    use std::sync::Arc;
    use std::thread;

    let (dir, path) = temp_config()?;
    // Keep the TempDir alive for the duration of the test
    let _dir = dir;
    let path = Arc::new(path);

    let handles: Vec<_> = (0..THREADS)
        .map(|t| {
            let path = Arc::clone(&path);
            thread::spawn(move || {
                let scheme = match t % 3 {
                    0 => ColorScheme::System,
                    1 => ColorScheme::Light,
                    _ => ColorScheme::Dark,
                };
                let settings = Settings {
                    color_scheme: scheme,
                    ..Settings::default()
                };
                for _ in 0..ITERS_PER_THREAD {
                    settings
                        .save_to(&path)
                        .expect("concurrent save_to must not error");
                }
            })
        })
        .collect();

    for h in handles {
        h.join().expect("thread panicked");
    }

    // The final file must be valid TOML
    let text = fs::read_to_string(path.as_ref())?;
    let parsed: Settings = toml::from_str(&text)
        .map_err(|e| format!("config.toml is not valid TOML after concurrent writes: {e}"))?;

    // The color_scheme must be one of the values we wrote
    assert!(
        matches!(
            parsed.color_scheme,
            ColorScheme::System | ColorScheme::Light | ColorScheme::Dark
        ),
        "unexpected color_scheme after concurrent writes: {:?}",
        parsed.color_scheme
    );

    Ok(())
}

#[test]
fn font_is_saved_in_its_own_table() -> TestResult {
    let mut settings = Settings::default();
    settings.font.set_custom(true, "Monospace 11");

    let text = settings.to_config_text()?;
    assert!(text.contains("[font]\ncustom = true\nname = \"Monospace 11\""));
    Ok(())
}
