//! Build script for the project

/// Build the application `GResource` bundle (app image and bundled toolbar icons)
fn main() {
    glib_build_tools::compile_resources(&["data"], "data/silk.gresource.xml", "silk.gresource");
}
