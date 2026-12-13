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
    assert!(parse_command_line([OsString::from("--install"), OsString::from("notes.md")]).is_err());
    // file before flag
    assert!(parse_command_line([OsString::from("notes.md"), OsString::from("--install")]).is_err());
}

#[test]
fn command_line_rejects_unsupported_or_combined_options() {
    assert!(parse_command_line([OsString::from("--version")]).is_err());
    assert!(parse_command_line([OsString::from("--help"), OsString::from("--install")]).is_err());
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
    let out = render_desktop(DESKTOP_TEMPLATE, &Path::new("/x/bin/").join(APP_EXECUTABLE)).unwrap();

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

#[test]
fn installing_is_refused_only_when_the_sandbox_marker_exists() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join(".flatpak-info");
    assert!(ensure_not_sandboxed(&marker).is_ok());
    std::fs::write(&marker, "").unwrap();
    assert!(ensure_not_sandboxed(&marker).is_err());
}
