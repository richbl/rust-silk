<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->
<p align="left">
<img width="275" alt="Silk logo" src="https://raw.githubusercontent.com/richbl/rust-silk/refs/heads/main/.github/assets/ui/silk_logo_title.png">
</p>
<!-- markdownlint-enable MD041 -->

<a href="https://github.com/richbl/rust-silk/releases"><img align="middle" alt="Link to Releases" src="https://badgen.net/github/tag/richbl/rust-silk?icon=github&label=release"></a>
<a href="https://github.com/richbl/rust-silk/pulls?q=is%3Apr+state%3Aclosed"><img align="middle" alt="Link to PRs" src="https://badgen.net/github/last-commit/richbl/rust-silk?color=blue&icon=github"></a>
<a href="https://rust-reportcard.xuri.me/report/github.com/richbl/rust-silk"><img align="middle" alt="Link to Rust Report Card" src="https://rust-reportcard.xuri.me/badge/github.com/richbl/rust-silk"></a>
<a href="https://app.codacy.com/gh/richbl/rust-silk/dashboard?utm_source=gh&utm_medium=referral&utm_content=&utm_campaign=Badge_grade"><img align="middle" alt="Link to Codacy Report" src="https://app.codacy.com/project/badge/Grade/595889e53f25475da18dea64b5a60419"></a>
<a href="https://sonarcloud.io/summary/new_code?id=richbl_rust-silk"><img align="middle" alt="Link to SonarCloud Report" src="https://sonarcloud.io/api/project_badges/measure?project=richbl_rust-silk&metric=alert_status"></a>

<!-- <a href="https://codeberg.org/richbl/rust-silk"><img align="middle" width="85" alt="Gitberg logo" src="https://raw.githubusercontent.com/richbl/rust-cli-sysinfo/refs/heads/main/.github/assets/gitberg_logo.png"></a> -->
<!-- markdownlint-enable MD033 -->

**Silk** **is a minimal Markdown editor/viewer for GNOME, written in Rust**

## About

**Silk** is just that: a minimal Markdown editor/viewer. Nothing fancy. One window for Markdown editing, and another for a rendered Markdown preview. You decide which one you want to use, or use them both.

Lightweight. Quick and simple. Done.

I originally had planned to call this project **My Own Minimal Markdown Editor**, or **MOMME** and then discovered that "momme" is _a unit of measure for... silk_ (read more here about [momme](https://en.wikipedia.org/wiki/Units_of_textile_measurement#Momme)). Hence the odd but relevant origin of the **Silk** project name.

### Motivation

Many Markdown editors are either bare text boxes with no preview or heavyweight tools with far more features than a quick document revision needs. **Silk** aims for the space in between: a configurable focused editor with a live preview, sensible defaults, and nothing in the way. Smooth!

It's also a practical exercise in building a modern, idiomatic [GTK4](https://docs.gtk.org/gtk4/)/[Libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/) application using the [Relm4](https://relm4.org/) GUI framework in Rust.

### Silk in Action

<!-- markdownlint-disable MD033 -->

<p align="center">
<img width="90%" alt="Screenshot showing app light" src="https://raw.githubusercontent.com/richbl/rust-silk/refs/heads/main/.github/assets/ui/silk_ui_light.png">
</p>

<p align="center">
<img width="90%" alt="Screenshot showing app dark" src="https://raw.githubusercontent.com/richbl/rust-silk/refs/heads/main/.github/assets/ui/silk_ui_dark.png">
</p>

<p align="center">
<img width="90%" alt="Screenshot showing app custom" src="https://raw.githubusercontent.com/richbl/rust-silk/refs/heads/main/.github/assets/ui/silk_ui_custom.png">
</p>

<!-- markdownlint-enable MD033 -->

## Features

* **Live Markdown Preview**
  * The rendered Markdown preview window updates as you type
* **Flexible Window Layout**
  * Show the editor and preview windows side by side, or show just one of them
* **Rich Markdown**
  * Based on [CommonMark](https://commonmark.org/),  which includes tables, strike-throughs, task lists and footnotes
* **Synchronized Scrolling**
  * Optionally, keep the editor and preview windows synchronized while you scroll through a file
* **Line Numbering**
  * Optionally, display line numbers in the editor window
* **Formatting Toolbar**
  * Optionally, show a toolbar below the editor window for quick Markdown formatting options
* **Indentation**
  * Choose between spaces (the default) and tabs, and set the indent width (2, 4 or 8) used by `Tab` and `Shift`+`Tab` for nesting lists
* **Search and Replace**
  * Find and replace text in the editor with match highlighting and counter. Options for case, whole words and regular expressions (regex)
* **Printing**
  * Print your rendered Markdown document via the `Print...` menu
* **List Continuation**
  * Pressing `Enter` in a list item or block quote continues it on the next line (numbers count up, new tasks start unchecked); `Enter` on an empty item ends the list. `Shift`+`Enter` always inserts a plain newline
* **Light, Dark or System Color Themes**
  * Quickly toggle through light/dark theme options or follow your system's color theme
* **Custom Backgrounds**
  * Set custom color backgrounds for both the editor and preview windows
* **Custom Fonts**
  * Set custom fonts for both the editor and preview windows
* **Silk Remembers Your Configuration**
  * Window size, maximized and fullscreen state, and application preferences persist between sessions
* **Safe, Sandboxed Preview Window**
  * Scripts, remote stylesheets, frames and network access are blocked inside the preview window in compliance with [Content-Security-Policy (CSP)](https://en.wikipedia.org/wiki/Content_Security_Policy) standards
    * Optionally, enable display of remote images

## Installation

There are two ways to install **Silk**:

* Installing the native **Silk** binary application
* Installing the **Silk** Flatpak bundle

### Installing the Silk Application

**Silk** includes its own installer/uninstaller built directly into the `silk-markdown-editor` binary file. This binary file is available in each GitHub release.

To install **Silk**, run the following command:

```text
silk-markdown-editor --install
```

Everything is installed for the current user (no root access needed):

| Item | Location |
| ------ | ---------- |
| `silk-markdown-editor` binary | `~/.local/bin` |
| Desktop entry (`io.github.richbl.rust-silk.desktop`) | `~/.local/share/applications` |
| Icon (`io.github.richbl.rust-silk.svg`) | `~/.local/share/icons/hicolor/scalable/apps` |

The installer honors `XDG_BIN_HOME` and `XDG_DATA_HOME` if set, and warns if the bin directory is not on your `PATH`.

To remove **Silk**:

```text
silk-markdown-editor --uninstall
```

> **Note:** Your **Silk** configuration file is intentionally not removed during the uninstallation process. You must manually remove it from `~/.config/silk/config.toml`.

### Installing the Silk Flatpak

Each GitHub release also includes a Flatpak bundle (`silk-x86_64.flatpak`).

To install the **Silk** Flatpak:

```text
flatpak install --user silk-x86_64.flatpak
```

To remove the Flatpak (add `--delete-data` to also remove its settings):

```text
flatpak uninstall --user io.github.richbl.rust-silk
```

By design, the Flatpak build runs in a sandbox, so it differs from the native binary in several ways:

* **Updates**
  * A Flatpak bundle downloaded from GitHub does not update itself. Download and install a newer bundle to update
* **Silk Installer**
  * The native `--install` and `--uninstall` command-line options are disabled. Use `flatpak install` and `flatpak uninstall` instead
* **Configuration**
  * Settings are stored in `~/.var/app/io.github.richbl.rust-silk/config/silk/config.toml`, and are not shared with a native **Silk** install, so while you can run both independently, they will persist different configuration settings
* **Network**
  * Access is allowed so that only secure `https://` images load in the preview
* **Themes**
  * By default, custom GTK themes and CSS in `~/.config/gtk-4.0/` do not apply inside a Flatpak sandbox. To use them, run `flatpak override --user --filesystem=xdg-config/gtk-4.0:ro io.github.richbl.rust-silk`

### Building Silk from Source

There are two ways to build **Silk** from GitHub source files:

* Installing native build dependencies and building the **Silk** binary
* Installing Flatpak dependencies and building the **Silk** Flatpak

#### Installing Build Dependencies for the Silk Binary

Building **Silk** requires:

* Rust 1.95 or later
* Cargo (included with the Rust toolchain)
* GTK4 development libraries
* Libadwaita development libraries (version 1.5 or later)
* WebKit for GTK4 development libraries
* GtkSourceView 5 and libspelling development libraries
* A spelling dictionary for your language (e.g., `hunspell-en-US`)
* The `pkg-config` package
* The `glib2-devel` package

##### Fedora

```text
sudo dnf install gcc pkgconf-pkg-config glib2-devel gtk4-devel libadwaita-devel webkitgtk6.0-devel gtksourceview5-devel libspelling-devel
```

##### Debian/Ubuntu

```text
sudo apt install build-essential pkg-config libglib2.0-dev-bin libgtk-4-dev libadwaita-1-dev libwebkitgtk-6.0-dev libgtksourceview-5-dev libspelling-1-dev
```

#### Compiling the Silk Binary

Download, clone the **Silk** repository, and compile the application:

```text
git clone https://github.com/richbl/rust-silk.git
cd rust-silk
cargo build --release
```

The resulting executable is located in `target/release/`:

```text
target/release/
└── silk-markdown-editor
```

Once the **Silk** binary is built, you can optionally run the test suite and/or Rust linter (`clippy`):

```text
cargo test --all-features
cargo clippy --all-features
```

#### Building the Flatpak

A Flatpak can also be built and installed from a clone of the repository. It's compiled inside the [Flatpak GNOME SDK](https://developer.gnome.org/documentation/introduction/flatpak.html), so the Rust toolchain and development libraries listed above are **not required**.

Instead, building the **Silk** Flatpak requires:

* `flatpak` (see the [Flatpak setup guide](https://flatpak.org/setup/) for your distribution)
* `pipx` and `curl` (to download and run the crate-list generator below, which requires network access)

First, enable Flathub and install [Flatpak Builder](https://docs.flatpak.org/en/latest/flatpak-builder.html) (one-time setup):

```text
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak install --user flathub org.flatpak.Builder
```

Then, from the root of the repository, generate the list of Rust crates necessary, and then build and install the Flatpak:

```text
build-aux/flatpak/generate-cargo-sources.sh
flatpak run org.flatpak.Builder --user --install --install-deps-from=flathub --force-clean \
  build-dir build-aux/flatpak/io.github.richbl.rust-silk.yml
flatpak run io.github.richbl.rust-silk
```

> **Notes:**
>
> * `build-aux/flatpak/cargo-sources.json` is generated from `Cargo.lock` and is intentionally not part of the repository. Regenerate it whenever `Cargo.lock` gets updated (otherwise it will generate an error)
> * `generate-cargo-sources.sh` downloads `flatpak-cargo-generator.py` from the [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools) project at a pinned commit and verifies its SHA-256 checksum before running it. The same script is used by the CI workflow. To update the generator, review the upstream changes and then update `TOOLS_REF` and `GENERATOR_SHA256` in the script
> * The build creates the `build-dir/` and `.flatpak-builder/` folders. They can be deleted at any time once the Flatpak has been successfully built
> * An `Unknown bus method ReloadConfig` warning may appear during installation. [This is a known Flatpak issue](https://github.com/flatpak/flatpak/issues/3342), and can be ignored

## Silk Usage

**Silk** runs as a stand-alone GTK4/libadwaita application:

```text
silk-markdown-editor
```

If you're running the **Silk** Flatpak, run:

```text
flatpak run io.github.richbl.rust-silk
```

Or... just launch **Silk** from your desktop environment's application launcher.

When run from a terminal, these options are also available:

| Option | Description |
| --- | --- |
| `-h`, `--help` | Print command-line help |
| `-i`, `--install` | Install Silk for the current user (not available for Flatpak) |
| `-u`, `--uninstall` | Remove Silk for the current user (not available for Flatpak) |

The GUI provides graphical controls for file management, a live view of the Markdown editor and preview windows, and automatic saving of configuration preferences.

### The Header Bar

| Control | What it does |
| --- | --- |
| **New** | Start a new, empty document |
| **Open** | Open a Markdown file (`.md` or `.markdown`; other files can be shown with the "All Files" filter) |
| **Save** | Save the document. The drop-arrow beside it offers **Save As…** |
| **View Options** | Choose the window display layout (`Editor Only`, `Preview Only`, or `Editor and Preview`), the color scheme (`Light`, `Dark`, or `Follow System`), or custom background colors |
| **Main Menu** | Open **Preferences** or the **About** dialog |

### Unsaved File Changes

A `•` before the file name in the title bar means the document has unsaved changes. `Save` is available when there are changes to save, or when the document has never been saved. `Save As...` is always available. If you create a new document, open another file or close the window with unsaved changes, Silk asks whether to **Save**, **Discard** or **Cancel**.

### Preferences Dialog

* **Visible Panes**
  * `Editor Only`, `Preview Only`, or `Editor and Preview`
* **Synchronized Scrolling**
  * A toggle option to scroll the editor and preview windows together
* **Color Scheme**
  * `Light`, `Dark`, or `Follow System`
* **Editor Background** and **Preview Background**
  * Switch to a custom background color for each display window
* **Custom Fonts**
  * Switch to a custom font for each display window
* **Line Numbering**
  * A toggle option to hide/display line numbers in the editor window
* **Formatting Toolbar**
  * A toggle option to hide/display the formatting toolbar below the editor (off by default)
* **Insert Spaces Instead of Tabs** and **Indent Width**
  * Whether `Tab` types spaces (the default) or a tab character, and how wide an indent is (2, 4 or 8)
* **Display Remote Images**
  * A toggle option to hide/display remote images

### Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl`+`N` | New document |
| `Ctrl`+`O` | Open a file |
| `Ctrl`+`S` | Save |
| `Ctrl`+`Shift`+`S` | Save As |
| `Ctrl`+`,` | **Preferences** dialog |
| `Ctrl`+`B` / `Ctrl`+`I` | Bold / italic the editor selection |
| `Ctrl`+`Shift`+`X` | Strikethrough the editor selection |
| `Ctrl`+`E` | Mark the editor selection as inline code |
| `Ctrl`+`K` | Turn the editor selection into a link |
| `Ctrl`+`]` / `Ctrl`+`[` | Indent / unindent the current line or selected lines |
| `Ctrl`+`F` | Find in the editor |
| `Ctrl`+`H` | Find and replace in the editor |
| `F3` / `Shift`+`F3` (or `Ctrl`+`G` / `Ctrl`+`Shift`+`G`) | Next / previous match |
| `Enter` | Continue the current list item or block quote (or end it, if empty) |
| `Shift`+`Enter` | Insert a plain newline, without continuing a list or quote |
| `Ctrl`+`P` | Display the **Print Dialog** so you can print your Markdown document |
| `Ctrl`+`W` or `Ctrl`+`Q` | Close the application |

## Configuration

Everything in the **Preferences** dialog and the **View** menu is stored in a TOML file at:

```text
$XDG_CONFIG_HOME/silk/config.toml
```

which is normally `~/.config/silk/config.toml` (or `~/.var/app/io.github.richbl.rust-silk/config/silk/config.toml` for the Flatpak). **Silk** creates this configuration file the first time an application setting changes.

| Key | Values | Description |
| --- | --- | --- |
| `view_mode` | `"both"` (default), `"editor-only"`, `"preview-only"` | Which panes are visible |
| `color_scheme` | `"system"` (default), `"light"`, `"dark"` | Overall light or dark style based on the desktop environment |
| `sync_scroll` | `true` or `false` | Keep the editor and preview scrolled together |
| `line_numbers` | `true` or `false` | Display line numbers in the editor |
| `format_toolbar` | `true` or `false` | Show the Markdown formatting toolbar in the editor |
| `indent_spaces` | `true` (default) or `false` | Type spaces instead of a tab character when pressing `Tab` |
| `indent_width` | `2`, `4` (default) or `8` | Indent width in spaces. Other values are reset to `4` |
| `spell_check` | `true` or `false` | Enable the use of a multi-language spell checker |
| `remote_images` | `true` or `false` | Enable the display of remote images in the preview window |
| `editor_background` | a color string | Custom editor background color |
| `preview_background` | a color string | Custom preview background color |
| `[font]` custom | `true` or `false` | Enable the use of a custom font |
| `[font]` name | a font name string | Custom font name |
| `[window]` `width`, `height` | integers (pixels) | Window size. Defaults to 1200 × 800 |
| `[window]` `maximized`, `fullscreened` | `true` or `false` | Window state |

### Background Colors

Colors can be any color string GTK understands, such as `"#1e1e2e"`, `"rgb(30,30,46)"` or a CSS color name like `"tomato"`. The **Preferences** dialog writes colors in the `rgb(r,g,b)` form.

### Configuration File Example

```toml
# Silk Configuration (TOML)
# v0.12.2

view_mode = "both"
color_scheme = "system"
sync_scroll = true
line_numbers = true
format_toolbar = true
indent_spaces = true
indent_width = 4
spell_check = true
remote_images = true

[editor_background]
enabled = true
color = "rgb(163,170,189)"

[preview_background]
enabled = true
color = "rgb(235,202,174)"

[font]
custom = true
name = "Liberation Serif 14"

[window]
width = 1412
height = 960
maximized = true
fullscreened = false

```

## How Silk Works

### It's a Minimal Markdown Editor

**Silk** is simple. It's an editor window and a preview window for managing Markdown documents, and various options to customize the application and Markdown editing/viewing experience.

### Under the Covers

**Silk** is a [Relm4](https://relm4.org/) application, which follows the [Elm-style (TEA) architecture](https://guide.elm-lang.org/architecture/):

``` text
The UI sends messages, a single `update` function changes the application state, and the view is derived from that state.
```

The diagram below shows how this Elm-style architecture is used in **Silk**:

```mermaid
flowchart LR
    A[Editor<br/>GTKSourceView] -- text changed --> B[App.update]
    B -- Markdown --> C[pulldown-cmark]
    C -- HTML --> D[Preview<br/>WebKitGTK]
    E[Preferences<br/>dialog] <-- settings --> B
    B <-- load / save --> F[(config.toml)]
```

## Roadmap

While the intent of the project is to remain minimal, here are some ideas about possible additional features:

* Flatpak packaging?
  * A local Flatpak is available in v0.10.0+
  * Future releases of **Silk** will likely also be made available directly through [FlatHub](https://flathub.org/)
* Export to HTML and PDF?
  * Document printing (i.e., PDF export) available in v0.7.0+

What else should **Silk** do?

## Contributing

Feature requests and bug reports are welcome on the [issue tracker](https://github.com/richbl/rust-silk/issues/new?template=issue-report.md).

## License

**Silk** is open-source software distributed under the [MIT License](LICENSE).
