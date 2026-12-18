//! The emblem as a real image, on terminals that implement a graphics
//! protocol.
//!
//! Which protocol a terminal speaks is read out of the environment rather than
//! asked of the terminal. The usual way to find out is to write a capability
//! query and read the answer back, but a terminal that does not recognize the
//! query simply never answers, so the cost of asking is a timeout on every
//! program that asks — and an answer that arrives after the program has
//! exited is left in the shell's input buffer as a line of escape bytes the
//! shell then tries to run. Nothing here writes to the terminal or reads from
//! it until the whole image is built, and nothing reads from stdin at all.
//!
//! Three protocols are drawn: kitty's, iTerm2's, and sixel. Sixel is only
//! assumed of terminals that always have it and say who they are in the
//! environment (foot, mlterm, contour); xterm, which has it only when built
//! and started a particular way, and Konsole, whose implementation is buggy,
//! are left to the text fallback.
//!
//! The trade is that a terminal which supports a protocol without saying so in
//! the environment gets `■` blocks instead, and that `TERM=xterm-kitty`
//! exported across an `ssh` into a host whose terminal is not kitty will draw
//! escape bytes as garbage. The first is invisible; the second is loud, but it
//! requires the user to have lied about their terminal.

use crate::emblem::Emblem;
use ratatui::buffer::{Buffer, CellDiffOption};
use ratatui::layout::{Rect, Size};
use ratatui::style::Color;
use ratatui::widgets::Widget;
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, FontSize, Image, Resize};
use std::fmt::Write;

/// Rasterize the emblem's SVG at `scale`.
///
/// `background` of `None` keeps the SVG's own transparency, which is what the
/// emblem needs when it sits directly on the user's terminal background; an
/// opaque RGB is for where it sits on a background the program drew itself,
/// since the alpha the SVG's antialiased edges carry has to be composited onto
/// something.
pub fn rasterize(
    emblem: &Emblem,
    scale: f32,
    background: Option<(u8, u8, u8)>,
) -> Option<image::DynamicImage> {
    render(&svg_tree(emblem)?, scale, background)
}

/// The emblem's SVG, parsed.
fn svg_tree(emblem: &Emblem) -> Option<resvg::usvg::Tree> {
    let svg = emblem.to_svg_string(None);
    resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).ok()
}

/// [`rasterize`] over an already parsed SVG.
fn render(
    tree: &resvg::usvg::Tree,
    scale: f32,
    background: Option<(u8, u8, u8)>,
) -> Option<image::DynamicImage> {
    let width = (tree.size().width() * scale).ceil() as u32;
    let height = (tree.size().height() * scale).ceil() as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    if let Some((r, g, b)) = background {
        pixmap.fill(resvg::tiny_skia::Color::from_rgba8(r, g, b, 255));
    }
    resvg::render(
        tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );

    // tiny-skia pixels are premultiplied RGBA
    Some(image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(
        width,
        height,
        pixmap.take_demultiplied(),
    )?))
}

/// The emblem as the bytes that draw it, fitted into `max_cols` by `max_rows`
/// cells, or `None` wherever anything at all is unknown, unsupported, or
/// fails.
///
/// The result ends on a fresh line, having moved the cursor only relative to
/// where it already was.
pub fn image_banner(emblem: &Emblem, max_cols: u16, max_rows: u16) -> Option<String> {
    if max_cols == 0 || max_rows == 0 {
        return None;
    }
    let picker = picker()?;
    let protocol = fitted(emblem, &picker, max_cols, max_rows)?;

    // The `Image` widget renders nothing at all, and says nothing about it,
    // when the protocol is larger than the area it is given, so the area comes
    // from the protocol rather than from what was asked for.
    let size = protocol.size();
    if size.width == 0 || size.height == 0 || size.width > max_cols || size.height > max_rows {
        return None;
    }

    let area = Rect::new(0, 0, size.width, size.height);
    let mut buffer = Buffer::empty(area);
    Image::new(&protocol).render(area, &mut buffer);

    emit(&buffer, size, picker.protocol_type() == ProtocolType::Sixel)
}

/// The emblem as `picker`'s protocol, as large as fits in `max_cols` by
/// `max_rows` cells.
fn fitted(emblem: &Emblem, picker: &Picker, max_cols: u16, max_rows: u16) -> Option<Protocol> {
    let tree = svg_tree(emblem)?;

    // `Resize::Fit` only ever shrinks, so the raster has to be at least as
    // large as the box it is fitted into: at a fixed scale, the larger the
    // cells, the fewer of them the emblem covers. Never less than three times
    // the SVG's size, though, so that on ordinary cells fitting it is a
    // downscale.
    let font = picker.font_size();
    let box_width = f32::from(max_cols) * f32::from(font.width);
    let box_height = f32::from(max_rows) * f32::from(font.height);
    let scale = (box_width / tree.size().width())
        .min(box_height / tree.size().height())
        .max(3.0);

    picker
        .new_protocol(
            render(&tree, scale, None)?,
            Size::new(max_cols, max_rows),
            // The default filter is nearest, which drops and doubles rows of
            // the block letters unevenly on the way down
            Resize::Fit(Some(FilterType::Lanczos3)),
        )
        .ok()
}

/// The protocol this terminal has said it speaks, if any.
fn picker() -> Option<Picker> {
    // Ruled out before a `Picker` exists, because every one of its
    // constructors runs ratatui-image's own tmux detection, which on finding
    // tmux spawns `tmux set -p allow-passthrough on` — a child process and a
    // change to the user's pane options, neither of which printing a banner
    // gets to do.
    if in_multiplexer() {
        return None;
    }

    let kitty = kitty_from_env();
    let font_size = measured_font_size().unwrap_or(FontSize::new(10, 20));
    // The only public constructor that takes a real cell size; the alternative
    // hardcodes one.
    #[allow(deprecated)]
    let mut picker = Picker::from_fontsize(font_size);
    // `from_fontsize` detects the iTerm2 family from the environment itself,
    // but declines to guess kitty, whose marker variables go stale inside a
    // multiplexer — the case just ruled out, which is what makes the guess
    // safe to make here.
    if let Some(kitty) = kitty {
        picker.set_protocol_type(kitty);
    }
    // Sixel last, as the protocol with the least fidelity: only where neither
    // of the others was found, which `from_fontsize` reports as halfblocks.
    if picker.protocol_type() == ProtocolType::Halfblocks {
        if let Some(sixel) = sixel_from_env() {
            picker.set_protocol_type(sixel);
        }
    }

    matches!(
        picker.protocol_type(),
        ProtocolType::Kitty | ProtocolType::Iterm2 | ProtocolType::Sixel
    )
    .then_some(picker)
}

/// Whether a terminal multiplexer is in the way.
///
/// A multiplexer redraws everything it is handed, so a graphics escape sent
/// through one is dropped or mangled unless it is wrapped for a passthrough
/// that only a query could confirm is enabled.
fn in_multiplexer() -> bool {
    let term = std::env::var("TERM").unwrap_or_default();
    if term.starts_with("tmux") || term.starts_with("screen") {
        return true;
    }
    if std::env::var("TERM_PROGRAM").is_ok_and(|program| program == "tmux") {
        return true;
    }
    ["TMUX", "STY", "ZELLIJ"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

/// Whether this is a terminal that draws kitty's protocol.
fn kitty_from_env() -> Option<ProtocolType> {
    let nonempty = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());

    let term = std::env::var("TERM").unwrap_or_default();
    (term == "xterm-kitty"
        || term == "xterm-ghostty"
        || term == "ghostty"
        || nonempty("KITTY_WINDOW_ID")
        || nonempty("GHOSTTY_RESOURCES_DIR")
        || std::env::var("TERM_PROGRAM").is_ok_and(|program| program == "ghostty"))
    .then_some(ProtocolType::Kitty)
}

/// Whether this is a terminal that always draws sixel.
fn sixel_from_env() -> Option<ProtocolType> {
    sixel_from(|name| std::env::var(name).ok())
}

/// [`sixel_from_env`] over any source of environment variables.
fn sixel_from(var: impl Fn(&str) -> Option<String>) -> Option<ProtocolType> {
    let term = var("TERM").unwrap_or_default();
    let family = |name: &str| term == name || term.starts_with(&format!("{name}-"));

    // foot's terminfo entries are foot, foot-direct, and foot-extra; mlterm's
    // are mlterm and mlterm-256color, and it exports its version as MLTERM
    // whatever TERM is. contour exports TERMINAL_NAME for the same reason.
    (family("foot")
        || family("mlterm")
        || var("MLTERM").is_some_and(|value| !value.is_empty())
        || term == "contour"
        || var("TERMINAL_NAME").is_some_and(|name| name == "contour"))
    .then_some(ProtocolType::Sixel)
}

/// The terminal's cell size in pixels, from the window-size ioctl.
///
/// Only a preference: a terminal that reports no pixel geometry — kitty over
/// a plain `ssh`, for one — still draws the image perfectly well at a guessed
/// cell size, just at a slightly wrong aspect, which beats no image.
fn measured_font_size() -> Option<FontSize> {
    let size = crossterm::terminal::window_size().ok()?;
    if size.columns == 0 || size.rows == 0 || size.width == 0 || size.height == 0 {
        return None;
    }
    let (width, height) = (size.width / size.columns, size.height / size.rows);
    // A cell outside these bounds means the report is nonsense, not a font
    ((4..=40).contains(&width) && (8..=80).contains(&height)).then(|| FontSize::new(width, height))
}

/// Serialize what the image protocol drew into `buffer` as the bytes that put
/// it on the screen, using no absolute cursor motion.
///
/// Every protocol draws by writing into a ratatui `Buffer` and nothing else:
/// kitty fills each cell with a placeholder character whose foreground carries
/// the image id, and the first cell with the one-time transmit sequence, while
/// iTerm2 and sixel put one self-contained escape in the first cell and mark
/// the rest skipped. So a row's unskipped symbols in order, then a newline, is
/// what a ratatui terminal would have written — without needing to know which
/// row of the screen it is on, which is the only thing a cursor-position query
/// would have bought.
///
/// `save_cursor` brackets every symbol in a save and restore of the cursor
/// (DECSC and DECRC, both relative to nothing), for sixel: terminals disagree
/// about where a sixel image leaves the cursor — on its last row, below it,
/// at its right edge — and the rows that follow assume it was not moved.
fn emit(buffer: &Buffer, size: Size, save_cursor: bool) -> Option<String> {
    let mut out = String::new();

    // Reserve the rows, then come back up. A newline per row is what ratatui's
    // own inline viewport does: it scrolls the screen when the cursor is near
    // the bottom, so the rows the image lands on are certain to exist and it
    // can never spill past the last one.
    for _ in 0..size.height {
        out.push('\n');
    }
    // Guarded against zero by the caller; `ESC[0A` means one row on some
    // terminals rather than none.
    write!(out, "\x1b[{}A", size.height).ok()?;

    for y in 0..size.height {
        // Each row starts from column 0 of its own accord, so a disagreement
        // about how wide the placeholder character is cannot accumulate across
        // rows.
        out.push('\r');
        let mut foreground = None;
        for x in 0..size.width {
            let cell = buffer.cell((x, y))?;
            if cell.diff_option == CellDiffOption::Skip {
                continue;
            }
            if foreground != Some(cell.fg) {
                match cell.fg {
                    Color::Rgb(r, g, b) => write!(out, "\x1b[38;2;{r};{g};{b}m").ok()?,
                    Color::Reset => {}
                    // Only kitty sets a foreground here, and only ever an
                    // image id as an RGB triple. Anything else means this is
                    // not the buffer this was written for.
                    _ => return None,
                }
                foreground = Some(cell.fg);
            }
            if save_cursor {
                write!(out, "\x1b7{}\x1b8", cell.symbol()).ok()?;
            } else {
                out.push_str(cell.symbol());
            }
        }
        if matches!(foreground, Some(Color::Rgb(..))) {
            out.push_str("\x1b[39m");
        }
        out.push_str("\r\n");
    }

    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sixel_with(vars: &[(&str, &str)]) -> Option<ProtocolType> {
        sixel_from(|name| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn sixel_terminals_are_recognized() {
        for vars in [
            &[("TERM", "foot")][..],
            &[("TERM", "foot-extra")],
            &[("TERM", "mlterm")],
            &[("TERM", "mlterm-256color")],
            &[("TERM", "xterm-256color"), ("MLTERM", "3.9.3")],
            &[("TERM", "contour")],
            &[("TERM", "xterm-256color"), ("TERMINAL_NAME", "contour")],
        ] {
            assert_eq!(sixel_with(vars), Some(ProtocolType::Sixel), "{vars:?}");
        }
    }

    #[test]
    fn other_terminals_are_not_assumed_sixel() {
        for vars in [
            &[][..],
            &[("TERM", "xterm-256color")],
            &[("TERM", "footloose")],
            &[("TERM", "xterm-256color"), ("MLTERM", "")],
            &[("TERM", "xterm-256color"), ("KONSOLE_VERSION", "240202")],
        ] {
            assert_eq!(sixel_with(vars), None, "{vars:?}");
        }
    }

    #[test]
    fn image_fills_its_box_whatever_the_cell_size() {
        // Ordinary cells, and the larger ones of a HiDPI display or big font
        for (width, height) in [(10, 20), (24, 48)] {
            #[allow(deprecated)]
            let mut picker = Picker::from_fontsize(FontSize::new(width, height));
            picker.set_protocol_type(ProtocolType::Kitty);
            for emblem in crate::emblem::ALL {
                let size = fitted(emblem, &picker, 56, 7).unwrap().size();
                assert!(
                    size.width <= 56 && size.height <= 7,
                    "{} at {width}x{height}: {size:?}",
                    emblem.name
                );
                assert!(
                    size.width == 56 || size.height == 7,
                    "{} at {width}x{height}: {size:?}",
                    emblem.name
                );
            }
        }
    }

    /// A buffer as iTerm2 and sixel leave it: the whole image as one escape
    /// in the first cell, and every other cell skipped.
    fn escape_buffer(escape: &str, area: Rect) -> Buffer {
        let mut buffer = Buffer::empty(area);
        for position in area.positions() {
            buffer[position].set_diff_option(CellDiffOption::Skip);
        }
        buffer[(0, 0)]
            .set_symbol(escape)
            .set_diff_option(CellDiffOption::None);
        buffer
    }

    /// A buffer as kitty leaves it: a placeholder in every cell with the image
    /// id as its foreground, the first behind the sequence that transmits the
    /// image.
    fn placeholder_buffer(area: Rect) -> Buffer {
        let mut buffer = Buffer::empty(area);
        for position in area.positions() {
            buffer[position]
                .set_symbol("\u{10EEEE}")
                .set_fg(Color::Rgb(1, 2, 3));
        }
        buffer[(0, 0)].set_symbol("\x1b_Gi=66051,a=T,U=1,f=32,s=1,v=1;AAAAAA==\x1b\\\u{10EEEE}");
        buffer
    }

    #[test]
    fn emit_saves_cursor_around_sixel_payload() {
        let buffer = escape_buffer("\x1bPqSIXEL\x1b\\", Rect::new(0, 0, 3, 2));

        let out = emit(&buffer, Size::new(3, 2), true).unwrap();
        assert_eq!(out, "\n\n\x1b[2A\r\x1b7\x1bPqSIXEL\x1b\\\x1b8\r\n\r\r\n");
    }

    #[test]
    fn before_help_reaches_the_screen_as_the_image() {
        use super::super::tests::through_clap;
        use super::super::{for_clap, NO_OP};

        let size = Size::new(6, 3);
        let area = Rect::new(0, 0, size.width, size.height);
        for banner in [
            // Sixel, with the three pixel columns that clap reads as a newline
            emit(&escape_buffer("\x1bPq#0~~{n}~\x1b\\", area), size, true),
            // iTerm2
            emit(
                &escape_buffer("\x1b]1337;File=inline=1:AAAA\x07", area),
                size,
                false,
            ),
            emit(&placeholder_buffer(area), size, false),
        ] {
            let banner = banner.unwrap();
            let before_help = for_clap(crate::emblem::ALL[0], &banner);

            // Nothing about it changes on the way through clap
            assert_eq!(through_clap(&before_help, 80), before_help);

            // And it is the banner, but for the newline clap adds back
            let banner = banner.strip_suffix('\n').unwrap().replace("{n}", "{!1n}");
            assert_eq!(before_help, format!("{NO_OP}{banner}{NO_OP}"));
        }
    }
}
