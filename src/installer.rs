//! User-level installer for the `Silk` application
//!
//! Everything goes under the user's home (no root needed):
//!
//! A. the executable (silk-markdown-editor) in `~/.local/bin`
//! B. the `.desktop` file in `~/.local/share/applications`
//! C. the icon in `~/.local/share/icons/hicolor/scalable/apps`
//!
//! The `.desktop` file and icon are embedded in the binary, so only the executable needs to be
//! present at install time

use crate::constants::{ABOUT, APP_EXECUTABLE, APP_ID, APP_NAME, APP_VER};
use anyhow::{Context, Result, bail};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The `.desktop` template; its `Exec=` line is rewritten at install time
const DESKTOP_TEMPLATE: &str = include_str!("../data/io.github.richbl.Silk.desktop");

/// The application icon
const ICON: &[u8] = include_bytes!("../data/silk.svg");

/// Permissions for the installed executable
const EXEC_MODE: u32 = 0o755;

/// Permissions for installed data files
const DATA_MODE: u32 = 0o644;

/// The non-GUI action requested on Silk's command line
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandLineAction {
    /// Start the GTK application, optionally opening `file`
    Launch(Option<PathBuf>),
    /// Print the command-line help and exit
    Help,
    /// Install Silk for the current user and exit
    Install,
    /// Uninstall Silk for the current user and exit
    Uninstall,
}

const ANSI_UNDERLINE_ON: &str = "\x1b[4m";
const ANSI_UNDERLINE_OFF: &str = "\x1b[24m";

fn help_text() -> String {
    format!(
        "{APP_NAME} {APP_VER}\n\n\
        {ABOUT}\n\n\
        {ANSI_UNDERLINE_ON}Usage:{ANSI_UNDERLINE_OFF} {APP_EXECUTABLE} [FILE | OPTION]\n\n\
        {ANSI_UNDERLINE_ON}Arguments:{ANSI_UNDERLINE_OFF}\n\
          FILE             Markdown file to open on startup\n\n\
        {ANSI_UNDERLINE_ON}Options:{ANSI_UNDERLINE_OFF}\n\
          -h, --help       Print this help and exit\n\
          -i, --install    Install {APP_NAME} for the current user\n\
          -u, --uninstall  Remove {APP_NAME} for the current user\n"
    )
}

/// Parse Silk-specific command-line options
///
/// With no arguments Silk starts its graphical interface. A single positional `FILE` path
/// (not starting with `-`) opens that file on startup
///
/// # Errors
/// Returns an error for invalid UTF-8, unsupported options, multiple options, or a flag
/// combined with a file path
pub fn parse_command_line(args: impl IntoIterator<Item = OsString>) -> Result<CommandLineAction> {
    let mut action: CommandLineAction = CommandLineAction::Launch(None);

    for arg in args {
        let arg = arg
            .to_str()
            .context("command-line arguments must be valid UTF-8")?;

        // A non-flag argument is treated as a file path
        if !arg.starts_with('-') {
            match action {
                CommandLineAction::Launch(None) => {
                    action = CommandLineAction::Launch(Some(PathBuf::from(arg)));
                }
                CommandLineAction::Launch(Some(_)) => {
                    bail!("only one file path may be supplied\n\n{}", help_text());
                }
                _ => bail!(
                    "a file path and an option flag may not be combined\n\n{}",
                    help_text()
                ),
            }
            continue;
        }

        let requested = match arg {
            "-h" | "--help" => CommandLineAction::Help,
            "-i" | "--install" => CommandLineAction::Install,
            "-u" | "--uninstall" => CommandLineAction::Uninstall,
            _ => bail!("unknown option `{arg}`\n\n{}", help_text()),
        };

        // A flag and a file path may not be combined
        if matches!(action, CommandLineAction::Launch(Some(_))) {
            bail!(
                "a file path and an option flag may not be combined\n\n{}",
                help_text()
            );
        }

        // Two flags may not be combined
        if !matches!(action, CommandLineAction::Launch(None)) {
            bail!("only one option may be supplied\n\n{}", help_text());
        }

        action = requested;
    }

    Ok(action)
}

/// Print the command-line help text
pub fn print_help() {
    print!("{}", help_text());
}

/// Every location the installer reads or writes
#[derive(Debug, Clone, PartialEq, Eq)]
struct Paths {
    bin_dir: PathBuf,
    apps_dir: PathBuf,

    // The `.../icons/hicolor` directory (what `gtk-update-icon-cache` uses)
    theme_dir: PathBuf,
    icon_dir: PathBuf,
    executable: PathBuf,
    desktop: PathBuf,
    icon: PathBuf,
}

impl Paths {
    /// Lay out all paths under `bin_dir` and the XDG data directory `data_dir`
    fn new(bin_dir: PathBuf, data_dir: &Path) -> Self {
        let apps_dir = data_dir.join("applications");
        let theme_dir = data_dir.join("icons").join("hicolor");
        let icon_dir = theme_dir.join("scalable").join("apps");

        Self {
            executable: bin_dir.join(APP_EXECUTABLE),
            desktop: apps_dir.join(format!("{APP_ID}.desktop")),
            icon: icon_dir.join(format!("{APP_ID}.svg")),
            bin_dir,
            apps_dir,
            theme_dir,
            icon_dir,
        }
    }

    /// Resolve paths from the environment (`HOME`, `XDG_DATA_HOME`, `XDG_BIN_HOME`)
    fn from_env() -> Result<Self> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|h| h.is_absolute())
            .context("HOME is not set to an absolute path")?;

        let data = xdg_dir(std::env::var_os("XDG_DATA_HOME"), || {
            home.join(".local").join("share")
        });

        let bin = xdg_dir(std::env::var_os("XDG_BIN_HOME"), || {
            home.join(".local").join("bin")
        });

        Ok(Self::new(bin, &data))
    }
}

/// An XDG directory from an environment value, ignoring empty or relative values per the spec
fn xdg_dir(value: Option<OsString>, fallback: impl FnOnce() -> PathBuf) -> PathBuf {
    value
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(fallback)
}

/// Quote a path for use as the program in an `Exec=` line
fn exec_quote(path: &Path) -> Result<String> {
    const RESERVED: &[char] = &[
        ' ', '\t', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(', ')', '`',
    ];

    let s = path
        .to_str()
        .filter(|s| !s.contains(['\n', '\r']))
        .context("install path must be valid UTF-8 without line breaks")?;

    let quote = s.contains(RESERVED);
    let mut out = String::with_capacity(s.len() + 2);

    if quote {
        out.push('"');
    }

    for c in s.chars() {
        match c {
            '%' => out.push_str("%%"),
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            _ => out.push(c),
        }
    }

    if quote {
        out.push('"');
    }

    Ok(out)
}

/// The `.desktop` file text with `Exec=` pointing at the installed executable
fn render_desktop(template: &str, executable: &Path) -> Result<String> {
    let program = exec_quote(executable)?;
    let mut found = false;
    let mut out = String::with_capacity(template.len() + program.len());

    for line in template.lines() {
        if let Some(rest) = line.strip_prefix("Exec=") {
            // Keep the template's field codes (e.g. `%U`) that follow the program name
            let args = rest.split_once(' ').map_or("", |(_, args)| args.trim());
            out.push_str("Exec=");
            out.push_str(&program);
            if !args.is_empty() {
                out.push(' ');
                out.push_str(args);
            }
            found = true;
        } else if line.starts_with("Icon=") {
            out.push_str("Icon=");
            out.push_str(APP_ID);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }

    if !found {
        bail!("desktop template has no Exec= line");
    }

    Ok(out)
}

/// Create `dst` atomically: write a sibling temp file, set its mode, then rename it into place
///
/// Renaming (rather than overwriting) means a running binary can be replaced without contention
/// errors (and an interrupted install never leaves a truncated file behind)
fn write_atomic(
    dst: &Path,
    mode: u32,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<()> {
    let name = dst.file_name().context("destination has no file name")?;
    let mut tmp_name = OsString::from(".");

    tmp_name.push(name);
    tmp_name.push(".tmp");

    let tmp = dst.with_file_name(tmp_name);

    let write = || -> io::Result<()> {
        let mut f = File::create(&tmp)?;
        fill(&mut f)?;
        f.set_permissions(fs::Permissions::from_mode(mode))?;
        f.sync_all()?;
        fs::rename(&tmp, dst)
    };

    if let Err(e) = write() {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("writing {}", dst.display()));
    }

    Ok(())
}

/// Copy an executable into its rightful place
fn copy_binary(src: &Path, dst: &Path) -> Result<()> {
    let mut input = File::open(src).with_context(|| format!("opening {}", src.display()))?;

    write_atomic(dst, EXEC_MODE, |f| io::copy(&mut input, f).map(|_| ()))
}

/// Create a directory (and parents)
fn ensure_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))
}

/// Install the executable, desktop entry, and icon
fn install_to(paths: &Paths, executable_src: &Path) -> Result<()> {
    // Validate so a bad template or path fails before anything is written
    let desktop = render_desktop(DESKTOP_TEMPLATE, &paths.executable)?;

    ensure_dir(&paths.bin_dir)?;
    ensure_dir(&paths.apps_dir)?;
    ensure_dir(&paths.icon_dir)?;
    copy_binary(executable_src, &paths.executable)?;
    write_atomic(&paths.desktop, DATA_MODE, |f| {
        f.write_all(desktop.as_bytes())
    })?;
    write_atomic(&paths.icon, DATA_MODE, |f| f.write_all(ICON))?;

    Ok(())
}

/// Remove every installed file, reporting for each whether it was present. Directories are left
/// alone since other applications share them
fn uninstall_from(paths: &Paths) -> Result<Vec<(PathBuf, bool)>> {
    [&paths.executable, &paths.desktop, &paths.icon]
        .into_iter()
        .map(|p| match fs::remove_file(p) {
            Ok(()) => Ok((p.clone(), true)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok((p.clone(), false)),
            Err(e) => Err(e).with_context(|| format!("removing {}", p.display())),
        })
        .collect()
}

/// Run a cache-refresh tool on `dir`
fn refresh(program: &str, flags: &[&str], dir: &Path) {
    if !dir.is_dir() {
        return;
    }

    let status = Command::new(program)
        .args(flags)
        .arg(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();

    match status {
        Ok(s) if s.success() => {}
        Ok(s) => eprintln!("note: `{program}` exited with {s}"),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            eprintln!("note: `{program}` not found; skipping");
        }
        Err(e) => eprintln!("note: could not run `{program}`: {e}"),
    }
}

/// Ask the desktop environment to notice the changes right away
fn refresh_caches(paths: &Paths) {
    refresh("update-desktop-database", &[], &paths.apps_dir);
    refresh(
        "gtk-update-icon-cache",
        &["-f", "-t", "-q"],
        &paths.theme_dir,
    );
}

/// `true` if `dir` is one of the entries in `PATH`
fn on_path(dir: &Path) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|entry| entry == dir))
}

/// Print the pre-install/uninstall summary
fn print_plan(action: &str, paths: &Paths) {
    println!();
    println!("{action} {APP_NAME} {APP_VER} files:");
    println!();
    println!("Executable:   {}", paths.executable.display());
    println!("Desktop file: {}", paths.desktop.display());
    println!("Icon:         {}", paths.icon.display());
    println!();
}

/// Install Silk for the current user
///
/// # Errors
/// Returns an error if paths cannot be resolved or a file cannot be written
pub fn install() -> Result<()> {
    let paths = Paths::from_env()?;
    let executable_src = std::env::current_exe()
        .and_then(fs::canonicalize)
        .context("cannot locate the running executable")?;

    print_plan("Installing", &paths);
    install_to(&paths, &executable_src)?;
    refresh_caches(&paths);

    if !on_path(&paths.bin_dir) {
        eprintln!(
            "note: {} is not in your PATH; add it to run `{APP_EXECUTABLE}` from a shell",
            paths.bin_dir.display()
        );
    }

    println!("Installation completed successfully.");
    println!();

    Ok(())
}

/// Remove the files placed by `install`. Missing files are not an error, and the config file is
/// left untouched
///
/// # Errors
/// Returns an error if paths cannot be resolved or a file cannot be removed
pub fn uninstall() -> Result<()> {
    let paths = Paths::from_env()?;

    print_plan("Uninstalling", &paths);

    let results = uninstall_from(&paths)?;
    refresh_caches(&paths);

    println!("Result:");
    println!();
    for (path, removed) in &results {
        let label = if *removed {
            "Removed:   "
        } else {
            "Not found: "
        };
        println!("{label} {}", path.display());
    }
    println!();
    println!("Uninstallation completed successfully (configuration file not removed).");
    println!();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, Paths, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let build = tmp.path().join("build");
        fs::create_dir(&build).unwrap();
        let executable = build.join(APP_EXECUTABLE);
        fs::write(&executable, b"executable-bytes").unwrap();
        let paths = Paths::new(
            tmp.path().join("home/.local/bin"),
            &tmp.path().join("home/.local/share"),
        );

        (tmp, paths, executable, build)
    }

    fn mode(p: &Path) -> u32 {
        fs::metadata(p).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn command_line_options_select_the_requested_action() {
        assert_eq!(
            parse_command_line(Vec::<OsString>::new()).unwrap(),
            CommandLineAction::Launch(None)
        );
        assert_eq!(
            parse_command_line([OsString::from("-h")]).unwrap(),
            CommandLineAction::Help
        );
        assert_eq!(
            parse_command_line([OsString::from("--install")]).unwrap(),
            CommandLineAction::Install
        );
        assert_eq!(
            parse_command_line([OsString::from("-u")]).unwrap(),
            CommandLineAction::Uninstall
        );
    }

    #[test]
    fn command_line_accepts_a_file_path() {
        assert_eq!(
            parse_command_line([OsString::from("/home/user/notes.md")]).unwrap(),
            CommandLineAction::Launch(Some(PathBuf::from("/home/user/notes.md")))
        );
        // Relative paths are also accepted as-is
        assert_eq!(
            parse_command_line([OsString::from("notes.md")]).unwrap(),
            CommandLineAction::Launch(Some(PathBuf::from("notes.md")))
        );
    }

    #[test]
    fn command_line_rejects_two_file_paths() {
        assert!(parse_command_line([OsString::from("a.md"), OsString::from("b.md")]).is_err());
    }

    #[test]
    fn command_line_rejects_flag_combined_with_file_path() {
        // flag before file
        assert!(
            parse_command_line([OsString::from("--install"), OsString::from("notes.md")]).is_err()
        );
        // file before flag
        assert!(
            parse_command_line([OsString::from("notes.md"), OsString::from("--install")]).is_err()
        );
    }

    #[test]
    fn command_line_rejects_unsupported_or_combined_options() {
        assert!(parse_command_line([OsString::from("--version")]).is_err());
        assert!(
            parse_command_line([OsString::from("--help"), OsString::from("--install")]).is_err()
        );
    }

    #[test]
    fn paths_follow_the_xdg_layout() {
        let p = Paths::new(PathBuf::from("/h/.local/bin"), Path::new("/h/.local/share"));
        assert_eq!(
            p.executable,
            Path::new("/h/.local/bin").join(APP_EXECUTABLE)
        );
        assert_eq!(
            p.desktop,
            Path::new("/h/.local/share/applications").join(format!("{APP_ID}.desktop"))
        );
        assert_eq!(
            p.icon,
            Path::new("/h/.local/share/icons/hicolor/scalable/apps").join(format!("{APP_ID}.svg"))
        );
        assert_eq!(p.theme_dir, Path::new("/h/.local/share/icons/hicolor"));
    }

    #[test]
    fn xdg_dir_ignores_missing_empty_and_relative_values() {
        let fb = || PathBuf::from("/fallback");
        assert_eq!(xdg_dir(None, fb), Path::new("/fallback"));
        assert_eq!(xdg_dir(Some(OsString::new()), fb), Path::new("/fallback"));
        assert_eq!(xdg_dir(Some("rel/dir".into()), fb), Path::new("/fallback"));
        assert_eq!(xdg_dir(Some("/abs/dir".into()), fb), Path::new("/abs/dir"));
    }

    #[test]
    fn exec_quoting() {
        let q = |s: &str| exec_quote(Path::new(s)).unwrap();

        let executable = format!("/h/.local/bin/{APP_EXECUTABLE}");
        assert_eq!(q(&executable), executable);

        let executable = format!("/h/a b/{APP_EXECUTABLE}");
        assert_eq!(q(&executable), format!("\"{executable}\""));

        assert_eq!(q("/h/$x/g"), r#""/h/\\$x/g""#);
        assert_eq!(q("/h/100%/g"), "/h/100%%/g");
        assert!(exec_quote(Path::new("/h/a\nb")).is_err());
    }

    // Return the arguments (e.g. field codes like `%U`) in the template's`Exec= line`
    fn template_exec_args() -> &'static str {
        DESKTOP_TEMPLATE
            .lines()
            .find_map(|l| l.strip_prefix("Exec="))
            .and_then(|rest| rest.split_once(' '))
            .map_or("", |(_, args)| args.trim())
    }

    // The full `Exec=` line expected after rendering for a given program
    fn expected_exec_line(quoted_program: &str) -> String {
        match template_exec_args() {
            "" => format!("Exec={quoted_program}"),
            args => format!("Exec={quoted_program} {args}"),
        }
    }

    #[test]
    fn desktop_exec_line_is_rewritten() {
        let out =
            render_desktop(DESKTOP_TEMPLATE, &Path::new("/x/bin/").join(APP_EXECUTABLE)).unwrap();

        assert!(out.contains(&format!(
            "\n{}\n",
            expected_exec_line(&format!("/x/bin/{APP_EXECUTABLE}"))
        )));

        // The template's bare, relative program name must not survive
        assert!(!out.contains(&format!("Exec={APP_EXECUTABLE}")));

        assert!(out.contains(&format!("Icon={APP_ID}")));
        assert!(render_desktop("[Desktop Entry]\nName=x\n", Path::new("/x")).is_err());
    }
    #[test]
    fn embedded_icon_is_an_svg() {
        assert!(String::from_utf8_lossy(ICON).contains("<svg"));
    }

    fn assert_installed_contents(paths: &Paths) {
        assert_eq!(fs::read(&paths.executable).unwrap(), b"executable-bytes");
        assert_eq!(fs::read(&paths.icon).unwrap(), ICON);

        let desktop = fs::read_to_string(&paths.desktop).unwrap();
        let exec = exec_quote(&paths.executable).unwrap();
        assert!(desktop.contains(&format!("{}\n", expected_exec_line(&exec))));
    }

    fn assert_installed_modes(paths: &Paths) {
        assert_eq!(mode(&paths.executable), 0o755);
        assert_eq!((mode(&paths.desktop), mode(&paths.icon)), (0o644, 0o644));
    }

    fn assert_no_tmp_files_remain(paths: &Paths) {
        assert!(
            !paths
                .bin_dir
                .join(".")
                .join(APP_EXECUTABLE)
                .join(".tmp")
                .exists()
        );
    }

    #[test]
    fn install_places_every_file() {
        let (_tmp, paths, executable, _build) = fixture();
        install_to(&paths, &executable).unwrap();

        assert_installed_contents(&paths);
        assert_installed_modes(&paths);
        assert_no_tmp_files_remain(&paths);
    }

    #[test]
    fn reinstall_overwrites() {
        let (_tmp, paths, executable, _build) = fixture();
        install_to(&paths, &executable).unwrap();
        fs::write(&executable, b"new-executable").unwrap();
        install_to(&paths, &executable).unwrap();
        assert_eq!(fs::read(&paths.executable).unwrap(), b"new-executable");
    }

    #[test]
    fn uninstall_removes_files_and_is_idempotent() {
        let (_tmp, paths, executable, _build) = fixture();
        install_to(&paths, &executable).unwrap();

        let first = uninstall_from(&paths).unwrap();
        assert!(first.iter().all(|(_, removed)| *removed));
        assert!(!paths.executable.exists() && !paths.desktop.exists() && !paths.icon.exists());
        assert!(paths.bin_dir.is_dir(), "directories are left in place");

        let second = uninstall_from(&paths).unwrap();
        assert!(second.iter().all(|(_, removed)| !*removed));
    }
}
