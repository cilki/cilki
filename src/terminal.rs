//! Drawing a project's emblem on a terminal.
//!
//! Two renderings, because terminals differ in what they can draw:
//!
//! - The word grid as separate `■` blocks in the project color, which every
//!   terminal can show. The grid is the same data the emblem assets are
//!   generated from, so this is the wordmark exactly, not an approximation of
//!   a picture of it. Behind the `terminal` feature.
//! - The emblem itself — icon and all — as a real image, on the terminals that
//!   implement a graphics protocol (kitty, iTerm2, or sixel). Behind the
//!   `terminal-graphics` feature.
//!
//! [`banner`] picks between them and is what a program should call.

use crate::emblem::Emblem;
use std::io::IsTerminal;

#[cfg(feature = "terminal-graphics")]
mod graphics;

#[cfg(feature = "terminal-graphics")]
pub use graphics::{image_banner, rasterize};

/// Whether anything should be drawn on stdout at all.
///
/// False when stdout is not a terminal — a pipe or a file wants the program's
/// text and not a picture of its name — and when the user has asked for no
/// color, since an emblem is decoration of exactly the kind `NO_COLOR` is
/// about.
pub fn supported() -> bool {
    if !std::io::stdout().is_terminal() {
        return false;
    }
    // https://no-color.org and the CLICOLOR convention
    if std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
        return false;
    }
    if std::env::var("CLICOLOR").is_ok_and(|value| value == "0") {
        return false;
    }
    !matches!(std::env::var("TERM").as_deref(), Ok("dumb") | Ok(""))
}

/// The emblem's word as `■` blocks in the project color, one per lit cell of
/// the grid with a gap between neighbors, wrapped to end with a newline, or
/// `None` if it will not fit in `cols` columns.
///
/// `■` is an East Asian "ambiguous width" character, so a terminal set up to
/// draw those two columns wide will draw this twice as wide as intended.
///
/// This renders unconditionally; see [`supported`] for whether it should be
/// called, or [`banner`] to have that decided.
pub fn text_banner(emblem: &Emblem, cols: u16) -> Option<String> {
    // A block and a space per grid cell keeps the grid square, since a
    // terminal cell is about twice as tall as it is wide. Where the word is
    // too long for that, one column per grid cell; the block does not fill its
    // cell, so the gaps survive the squeeze.
    let lines = ["■ ", "■"].into_iter().find_map(|fill| {
        let lines = emblem.word_lines(fill);
        let widest = lines.iter().map(|line| line.chars().count()).max()?;
        (widest <= cols as usize).then_some(lines)
    })?;

    let (r, g, b) = emblem.rgb();
    let mut out = String::new();
    for line in lines {
        out.push_str(&format!("\x1b[38;2;{r};{g};{b}m{line}\x1b[39m\n"));
    }
    Some(out)
}

/// The emblem as terminal output: a real image where the terminal has said it
/// can draw one, the word in `■` blocks otherwise (see [`text_banner`]), and
/// `None` where nothing should be drawn.
///
/// The result ends with a newline and no blank line, so a caller that wants
/// the emblem set apart from what follows adds that itself.
///
/// `max_cols` and `max_rows` bound the image; the blocks are bounded by the
/// terminal's width alone, being a single line of text per row.
pub fn banner(emblem: &Emblem, max_cols: u16, max_rows: u16) -> Option<String> {
    if !supported() {
        return None;
    }
    let cols = terminal_size().map_or(80, |(cols, _)| cols);

    #[cfg(feature = "terminal-graphics")]
    if let Some(image) = image_banner(emblem, max_cols.min(cols), max_rows) {
        return Some(image);
    }
    #[cfg(not(feature = "terminal-graphics"))]
    let (_, _) = (max_cols, max_rows);

    text_banner(emblem, cols)
}

/// The emblem for clap's `before_help`.
///
/// What [`banner`] returns, respelled so that clap prints it as it stands,
/// which is not what clap does with `before_help` in general:
///
/// - clap puts a blank line after `before_help`, so the banner's final
///   newline is dropped; two would leave the emblem floating.
/// - clap drops the first line of the help when it is blank, and an image's
///   is: it opens by reserving its rows with newlines and climbing back up
///   them. One newline short, it climbs a row too far and draws over the
///   command line that asked for help.
/// - clap turns every `{n}` into a newline, and to a sixel image those three
///   characters are pixels.
/// - With its `wrap_help` feature, clap wraps the text to the terminal's
///   width, measuring lines that each carry their own color as one long line,
///   which breaks the block letters mid-row. It also trims the whitespace off
///   the end, which is what takes the cursor below an iTerm2 or sixel image,
///   leaving the help text to be written across the image.
///
/// One case is not covered: under `wrap_help`, kitty's image is still wrapped
/// when it comes within four columns of the terminal's full width.
pub fn before_help(emblem: &Emblem, max_cols: u16, max_rows: u16) -> Option<String> {
    Some(for_clap(emblem, &banner(emblem, max_cols, max_rows)?))
}

/// A sequence that changes nothing where [`for_clap`] puts it, since the
/// default foreground it selects is already selected there, but that clap
/// takes for content.
const NO_OP: &str = "\x1b[39m";

/// [`before_help`] over any banner.
fn for_clap(emblem: &Emblem, banner: &str) -> String {
    let banner = banner.strip_suffix('\n').unwrap_or(banner);

    // Only a sixel image can hold `{n}`, and there `!1n` is `n` repeated
    // once: the same pixels, spelled differently.
    let mut out = banner.replace("{n}", "{!1n}");

    // clap's wrapper starts measuring a line afresh only at a newline that
    // the next line's text follows directly, so the block letters take their
    // color once for all their lines rather than once for each.
    let (r, g, b) = emblem.rgb();
    out = out.replace(&format!("\x1b[39m\n\x1b[38;2;{r};{g};{b}m"), "\n");

    if out.starts_with('\n') {
        out.insert_str(0, NO_OP);
    }
    if out.ends_with(char::is_whitespace) {
        out.push_str(NO_OP);
    }
    out
}

/// The terminal's size in cells, from an ioctl rather than a query, so that
/// nothing is written to the terminal and nothing is read back from it.
fn terminal_size() -> Option<(u16, u16)> {
    let (cols, rows) = crossterm::terminal::size().ok()?;
    (cols > 0 && rows > 0).then_some((cols, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST: Emblem = Emblem {
        name: "test",
        word: [
            "       ",
            "◼ ◼   ◼",
            "◼◼◼  ◼◼",
            "       ",
            "       ",
            "       ",
            "       ",
        ],
        margin_px: 7,
        rect_side_px: 7,
        rect_gap_px: 1,
        color: "#c89437",
        icon: "",
        icon_width: None,
        year: 2026,
    };

    const COLOR: &str = "\x1b[38;2;200;148;55m";
    const RESET: &str = "\x1b[39m";

    #[test]
    fn text_banner_spaces_blocks_apart() {
        // Widest line: 7 grid cells at 2 columns, less the trailing gap
        let banner = text_banner(&TEST, 13).unwrap();
        assert_eq!(
            banner,
            format!(
                "{COLOR}■   ■       ■{RESET}\n\
                 {COLOR}■ ■ ■     ■ ■{RESET}\n"
            )
        );
    }

    #[test]
    fn text_banner_narrows_when_wide_does_not_fit() {
        let banner = text_banner(&TEST, 12).unwrap();
        assert_eq!(
            banner,
            format!(
                "{COLOR}■ ■   ■{RESET}\n\
                 {COLOR}■■■  ■■{RESET}\n"
            )
        );
    }

    #[test]
    fn text_banner_none_when_nothing_fits() {
        assert_eq!(text_banner(&TEST, 6), None);
    }

    /// What clap prints above its help text when handed `before_help`, on a
    /// terminal `cols` wide.
    pub(super) fn through_clap(before_help: &str, cols: u16) -> String {
        let help = clap::Command::new("demo")
            .about("About")
            .term_width(cols as usize)
            .before_help(before_help.to_string())
            .render_help()
            .ansi()
            .to_string();
        // clap sets `before_help` off from what follows with a blank line
        let (before, _) = help.split_once("\n\nAbout\n").expect("the about line");
        before.to_string()
    }

    /// `text` less the sequences that color it: what it puts on the screen.
    fn uncolored(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(start) = rest.find("\x1b[") {
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            rest = &rest[rest.find('m').map_or(rest.len(), |end| end + 1)..];
        }
        out + rest
    }

    #[test]
    fn before_help_reaches_the_screen_as_the_text_banner() {
        for emblem in crate::emblem::ALL {
            let (r, g, b) = emblem.rgb();
            let widest = emblem
                .word_lines("■ ")
                .iter()
                .map(|line| line.chars().count() as u16)
                .max()
                .unwrap();
            // Room to spare, none to spare, and only enough for a column a cell
            for cols in [80, widest, widest - 1] {
                let banner = text_banner(emblem, cols).unwrap();
                let printed = through_clap(&for_clap(emblem, &banner), cols);
                assert_eq!(
                    uncolored(&printed),
                    uncolored(&banner).strip_suffix('\n').unwrap(),
                    "{} in {cols} columns",
                    emblem.name
                );
                assert!(printed.starts_with(&format!("\x1b[38;2;{r};{g};{b}m")));
                assert!(printed.ends_with("\x1b[39m"));
            }
        }
    }
}
