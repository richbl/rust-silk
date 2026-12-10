//! Main application entry point (get it, main?)

mod app;
mod constants;
mod fonts;
mod installer;
mod preferences;
mod render;
mod settings;

use crate::constants::APP_ID;
use crate::installer::CommandLineAction;
use relm4::RelmApp;
use relm4::gtk::gio;
use std::path::PathBuf;
use std::process::ExitCode;

// Start the application, passing along filename (if present)
fn run_gui(file: Option<PathBuf>) {
    relm4::gtk::gio::resources_register_include!("silk.gresource")
        .expect("unable to register application resources");

    let init = file.map(|p| gio::File::for_commandline_arg(&p));
    let gtk_app = relm4::adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    let program_name = std::env::args().next().unwrap_or_default();
    let app = RelmApp::from_app(gtk_app).with_args(vec![program_name]);
    app.run::<app::App>(init);
}

fn main() -> ExitCode {
    match installer::parse_command_line(std::env::args_os().skip(1)) {
        Ok(CommandLineAction::Launch(file)) => run_gui(file),
        Ok(CommandLineAction::Help) => installer::print_help(),
        Ok(CommandLineAction::Install) => {
            if let Err(error) = installer::install() {
                eprintln!("installation failed: {error:#}");
                return ExitCode::FAILURE;
            }
        }
        Ok(CommandLineAction::Uninstall) => {
            if let Err(error) = installer::uninstall() {
                eprintln!("uninstallation failed: {error:#}");
                return ExitCode::FAILURE;
            }
        }
        Err(error) => {
            eprintln!("{error:#}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
