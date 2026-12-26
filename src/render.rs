//! Markdown → HTML, and the static shell page the preview `WebView` hosts
//!
//! The shell is loaded once (and again only when appearance settings change).
//! Subsequent edits only replace `#content`'s innerHTML, which avoids the flash
//! and scroll reset caused by calling `load_html` on every keystroke.

use pulldown_cmark::{Options, Parser, html};

use crate::settings::{ColorScheme, is_light, parse_color};

/// Converts a markdown string into an HTML string with common extensions enabled
pub fn markdown_to_html(markdown: &str) -> String {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;

    let mut out = String::with_capacity(markdown.len() * 2);
    html::push_html(&mut out, Parser::new_ext(markdown, options));
    out
}

// The CSP blocks scripts, remote styles, frames and network access inside the previewed document.
// Raw HTML in Markdown is passed through by the pulldown-cmark crate logic. Image sources allowed
// by the shell's CSP, with and without the network
const ALL_IMAGES: &str = "img-src https: data: file:;";
const LOCAL_IMAGES: &str = "img-src data: file:;";

/// Restricts a shell page to local and embedded images (unless remote links are enabled)
pub fn with_image_policy(shell: String, remote_images: bool) -> String {
    if remote_images {
        shell
    } else {
        shell.replacen(ALL_IMAGES, LOCAL_IMAGES, 1)
    }
}

const SHELL: &str = r#"<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src https: data: file:; style-src 'unsafe-inline'; form-action 'none'">
  <style>
    :root {
      color-scheme: __SCHEME__;
    }
    body {
      __THEME__ font-family: system-ui, sans-serif;
      font-size: 16px;
      line-height: 1.4;
      margin: 0;
      padding: 24px;
    }
    main {
      max-width: none;
      margin: 0;
    }
    img {
      max-width: 100%;
      height: auto;
    }
    pre,
    code {
      font-family: ui-monospace, monospace;
      background: rgba(127, 127, 127, .15);
      border-radius: 4px;
    }
    pre {
      padding: 12px;
      overflow-x: auto;
    }
    code {
      padding: 2px 4px;
    }
    pre code {
      padding: 0;
      background: none;
    }
    blockquote {
      border-left: 4px solid rgba(127, 127, 127, .4);
      margin-left: 0;
      padding-left: 16px;
    }
    table {
      border-collapse: collapse;
    }
    th,td {
      border: 1px solid rgba(127, 127, 127, .4);
      padding: 4px 10px;
    }
    hr {
      border: 0;
      border-top: 1px solid rgba(127, 127, 127, .4);
    }
      h1,
      h2,
      h3,
      h4,
      h5,
      h6 {
        line-height: 1.0;
        margin-block-start: 0.8em;
        margin-block-end: 0.4em;
      }
      h1 { font-size: 2em; }
      h2 { font-size: 1.8em; }
      h3 { font-size: 1.6em; }
      h4 { font-size: 1.4em; }
      h5 { font-size: 1.2em; }
      h6 { font-size: 1.0em; }    

    /* Printing styles */

    @media print {
      :root {
        color-scheme: light;
      }
      body {
        font-size: 10pt;
        background: #ffffff !important;
        color: #000000 !important;
        padding: 0;
        margin: 0;
      }
      pre {
        max-width: 100%;
        font-size: 8pt;
        white-space: pre-wrap !important;
        overflow-wrap: anywhere;
        overflow: visible !important;
        background: #f2f2f2 !important;
        color: #000000 !important;
      }
      pre code,
      pre code * {
        white-space: inherit !important;
        overflow-wrap: inherit;
        color: inherit !important;
      }
      code {
        background: #f2f2f2 !important;
        color: #000000 !important;
      }
      a {
        color: #000000 !important;
        text-decoration: underline;
      }
      blockquote {
        border-left-color: #999999;
      }
      th,
      td {
        border-color: #999999;
      }
      hr {
        border-top-color: #999999;
      }
      h1,
      h2,
      h3,
      h4,
      h5,
      h6 {
        break-after: avoid;
        page-break-after: avoid;
      }
    }
  </style>
</head>
<body>
  <main id="content"></main>
</body>
</html>"#;

/// Generates the full HTML shell for the markdown previewer, injecting color schemes and background
/// styles. Note that `background == None` follows the system style (or the forced light/dark scheme)
pub fn shell_html(scheme: ColorScheme, background: Option<&str>) -> String {
    let custom = background.and_then(|css| parse_color(css).map(|rgba| (css, rgba)));

    let (color_scheme, theme) = match custom {
        Some((css, rgba)) => {
            let light = is_light(&rgba);
            (
                if light { "light" } else { "dark" },
                format!(
                    "background: {css}; color: {};",
                    if light { "#241f31" } else { "#ffffff" }
                ),
            )
        }
        None => (
            match scheme {
                ColorScheme::System => "light dark",
                ColorScheme::Light => "light",
                ColorScheme::Dark => "dark",
            },
            "background: Canvas; color: CanvasText;".to_owned(),
        ),
    };

    SHELL
        .replace("__SCHEME__", color_scheme)
        .replace("__THEME__", &theme)
}

/// Add the custom font to a shell page, for screen and print; printed code blocks scale with it
pub fn with_font(shell: String, declarations: Option<&str>) -> String {
    let Some(declarations) = declarations else {
        return shell;
    };
    let style = format!(
        "<style>body {{ {declarations} }} @media print {{ pre {{ font-size: 0.8em; }} }}</style>"
    );

    shell.replacen("</head>", &format!("{style}\n</head>"), 1)
}

#[cfg(test)]
mod tests;
