//! The emblem, or any other image, on terminals that implement a graphics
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
//! A program started from one terminal's shell inherits that terminal's
//! variables, another terminal included, so `KITTY_WINDOW_ID` alone does not
//! mean kitty is what is drawing. `TERM` is set anew by every terminal and is
//! believed first; see [`protocol_from`].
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
    let tree = svg_tree(emblem)?;
    let width = (tree.size().width() * scale).ceil() as u32;
    let height = (tree.size().height() * scale).ceil() as u32;
    render(&tree, scale, width, height, background)
}

/// The emblem's SVG, parsed.
fn svg_tree(emblem: &Emblem) -> Option<resvg::usvg::Tree> {
    let svg = emblem.to_svg_string(None);
    resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).ok()
}

/// [`rasterize`] over an already parsed SVG, in the top left of a `width` by
/// `height` image.
fn render(
    tree: &resvg::usvg::Tree,
    scale: f32,
    width: u32,
    height: u32,
    background: Option<(u8, u8, u8)>,
) -> Option<image::DynamicImage> {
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
    draw(&picker, &protocol, max_cols, max_rows)
}

/// Whether the terminal has said it can draw images, which is when
/// [`draw_image`] does.
///
/// This says nothing about whether stdout is a terminal; see
/// [`supported`](super::supported) for that.
pub fn draws_images() -> bool {
    picker().is_some()
}

/// Any image as the bytes that draw it, shrunk to fit in `max_cols` by
/// `max_rows` cells if it's larger, or `None` wherever anything at all is
/// unknown, unsupported, or fails.
///
/// The result ends on a fresh line, like that of [`image_banner`]. The image
/// should be opaque: resampling darkens the edges of transparent areas.
pub fn draw_image(image: image::DynamicImage, max_cols: u16, max_rows: u16) -> Option<String> {
    draw_image_with(&picker()?, image, max_cols, max_rows)
}

/// [`draw_image`] with any `picker`'s protocol.
fn draw_image_with(
    picker: &Picker,
    image: image::DynamicImage,
    max_cols: u16,
    max_rows: u16,
) -> Option<String> {
    if max_cols == 0 || max_rows == 0 {
        return None;
    }
    // The default filter is nearest, which leaves text unreadable
    let resize = Resize::Fit(Some(FilterType::Lanczos3));
    let protocol = picker
        .new_protocol(image, Size::new(max_cols, max_rows), resize)
        .ok()?;
    draw(picker, &protocol, max_cols, max_rows)
}

/// The bytes that draw what `picker` made of an image.
fn draw(picker: &Picker, protocol: &Protocol, max_cols: u16, max_rows: u16) -> Option<String> {
    // The `Image` widget renders nothing at all, and says nothing about it,
    // when the protocol is larger than the area it is given, so the area comes
    // from the protocol rather than from what was asked for.
    let size = protocol.size();
    if size.width == 0 || size.height == 0 || size.width > max_cols || size.height > max_rows {
        return None;
    }

    let area = Rect::new(0, 0, size.width, size.height);
    let mut buffer = Buffer::empty(area);
    Image::new(protocol).render(area, &mut buffer);

    emit(&buffer, size, picker.protocol_type() == ProtocolType::Sixel)
}

/// The emblem as `picker`'s protocol, as large as fits in `max_cols` by
/// `max_rows` cells.
fn fitted(emblem: &Emblem, picker: &Picker, max_cols: u16, max_rows: u16) -> Option<Protocol> {
    let tree = svg_tree(emblem)?;

    let font = picker.font_size();
    let (cell_width, cell_height) = (f32::from(font.width), f32::from(font.height));
    let scale = (f32::from(max_cols) * cell_width / tree.size().width())
        .min(f32::from(max_rows) * cell_height / tree.size().height());

    // Drawn at its final size and padded to whole cells, so that nothing has
    // to resample it: ratatui-image's filters blend the color of transparent
    // pixels, which is black, into the emblem's edges.
    let cols = ((tree.size().width() * scale / cell_width).ceil() as u16).min(max_cols);
    let rows = ((tree.size().height() * scale / cell_height).ceil() as u16).min(max_rows);
    let raster = render(
        &tree,
        scale,
        u32::from(cols) * u32::from(font.width),
        u32::from(rows) * u32::from(font.height),
        None,
    )?;

    picker
        .new_protocol(raster, Size::new(cols, rows), Resize::Fit(None))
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

    let font_size = measured_font_size().unwrap_or(FontSize::new(10, 20));
    // The only public constructor that takes a real cell size; the alternative
    // hardcodes one.
    #[allow(deprecated)]
    let mut picker = Picker::from_fontsize(font_size);
    // `from_fontsize` detects the iTerm2 family from the environment itself,
    // and reports anything else as halfblocks.
    let iterm2 = picker.protocol_type() == ProtocolType::Iterm2;
    picker.set_protocol_type(protocol_from(|name| std::env::var(name).ok(), iterm2)?);
    Some(picker)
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

/// The protocol of the terminal that the environment variables in `var`
/// describe, where `iterm2` is whether they include a marker of the iTerm2
/// family.
///
/// The variables may describe several terminals, when one was started from
/// another's shell, so they are taken in the order of how likely they are to
/// be the innermost terminal's own.
fn protocol_from(var: impl Fn(&str) -> Option<String>, iterm2: bool) -> Option<ProtocolType> {
    let var = |name: &str| var(name).filter(|value| !value.is_empty());
    let term = var("TERM").unwrap_or_default();
    let family = |name: &&str| {
        term.strip_prefix(name)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    };

    // Every terminal sets TERM, so one that names a terminal settles it
    if ["xterm-kitty", "xterm-ghostty", "ghostty"].contains(&term.as_str()) {
        return Some(ProtocolType::Kitty);
    }
    // foot's terminfo entries are foot, foot-direct, and foot-extra; mlterm's
    // are mlterm and mlterm-256color
    if ["foot", "mlterm", "contour"].iter().any(family) {
        return Some(ProtocolType::Sixel);
    }
    // Any other name (alacritty, linux, ...) is a terminal not known to draw
    // any of the protocols, whatever it inherited. Left are the xterm entries,
    // which most terminals claim, the names that the iTerm2 family goes by,
    // and Windows, which has no TERM.
    if !term.is_empty() && !["xterm", "wezterm", "rio", "mintty"].iter().any(family) {
        return None;
    }

    // Many terminals set TERM_PROGRAM, but kitty, mlterm, and contour do not
    let program = var("TERM_PROGRAM");
    if program.as_deref() == Some("ghostty") {
        return Some(ProtocolType::Kitty);
    }
    if iterm2 {
        return Some(ProtocolType::Iterm2);
    }
    // mlterm and contour export these whatever TERM is
    if var("MLTERM").is_some() || var("TERMINAL_NAME").as_deref() == Some("contour") {
        return Some(ProtocolType::Sixel);
    }
    // kitty with its TERM overridden, unless another program has since said
    // that it is the terminal
    (program.is_none()
        && (var("KITTY_WINDOW_ID").is_some() || var("GHOSTTY_RESOURCES_DIR").is_some()))
    .then_some(ProtocolType::Kitty)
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

    #[test]
    fn protocol_is_the_innermost_terminals() {
        const KITTY: (&str, &str) = ("KITTY_WINDOW_ID", "1");
        const GHOSTTY: (&str, &str) = ("GHOSTTY_RESOURCES_DIR", "/usr/share/ghostty");
        const XTERM: (&str, &str) = ("TERM", "xterm-256color");
        let kitty = Some(ProtocolType::Kitty);
        let iterm2 = Some(ProtocolType::Iterm2);
        let sixel = Some(ProtocolType::Sixel);

        // Whether ratatui-image finds an iTerm2 marker, the variables, and
        // what to draw
        for (marker, vars, expected) in [
            // Each on its own
            (false, &[("TERM", "xterm-kitty"), KITTY][..], kitty),
            (false, &[XTERM, KITTY], kitty),
            (false, &[("TERM", "xterm-ghostty")], kitty),
            (false, &[XTERM, ("TERM_PROGRAM", "ghostty"), GHOSTTY], kitty),
            (true, &[XTERM, ("TERM_PROGRAM", "WezTerm")], iterm2),
            (
                true,
                &[("TERM", "wezterm"), ("TERM_PROGRAM", "WezTerm")],
                iterm2,
            ),
            (true, &[("TERM_PROGRAM", "WezTerm")], iterm2),
            (false, &[("TERM", "foot")], sixel),
            (false, &[("TERM", "foot-extra")], sixel),
            (false, &[("TERM", "mlterm-256color")], sixel),
            (false, &[XTERM, ("MLTERM", "3.9.3")], sixel),
            (false, &[("TERM", "contour")], sixel),
            (false, &[XTERM, ("TERMINAL_NAME", "contour")], sixel),
            (false, &[], None),
            (false, &[XTERM], None),
            (false, &[("TERM", "footloose")], None),
            (
                false,
                &[XTERM, ("MLTERM", ""), ("KITTY_WINDOW_ID", "")],
                None,
            ),
            (false, &[XTERM, ("KONSOLE_VERSION", "240202")], None),
            // Started from the shell of another
            (false, &[("TERM", "foot"), KITTY], sixel),
            (false, &[XTERM, ("MLTERM", "3.9.3"), KITTY], sixel),
            (false, &[("TERM", "alacritty"), KITTY], None),
            (
                false,
                &[("TERM", "alacritty"), ("TERM_PROGRAM", "ghostty")],
                None,
            ),
            (
                true,
                &[("TERM", "alacritty"), ("TERM_PROGRAM", "WezTerm")],
                None,
            ),
            (
                true,
                &[("TERM", "foot"), ("TERM_PROGRAM", "WezTerm")],
                sixel,
            ),
            (
                true,
                &[("TERM", "xterm-kitty"), ("TERM_PROGRAM", "WezTerm")],
                kitty,
            ),
            (true, &[XTERM, ("TERM_PROGRAM", "vscode"), KITTY], iterm2),
            (true, &[XTERM, ("TERM_PROGRAM", "vscode"), GHOSTTY], iterm2),
            (
                false,
                &[XTERM, ("TERM_PROGRAM", "Apple_Terminal"), KITTY],
                None,
            ),
        ] {
            let var = |name: &str| {
                vars.iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.to_string())
            };
            assert_eq!(protocol_from(var, marker), expected, "{vars:?}");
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

    #[test]
    fn edges_are_no_darker_than_the_emblem() {
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize(FontSize::new(8, 17));
        picker.set_protocol_type(ProtocolType::Sixel);
        for emblem in crate::emblem::ALL {
            let Some(Protocol::Sixel(sixel)) = fitted(emblem, &picker, 56, 7) else {
                panic!("{}: not a sixel image", emblem.name);
            };
            // Sixel declares each color it uses as `#n;2;r;g;b`, in percent,
            // with black for the transparent pixels
            let brightest: Vec<u32> = sixel
                .data
                .split('#')
                .filter_map(|part| part.split_once(";2;"))
                .map(|(_, rgb)| {
                    rgb.split(|c: char| !c.is_ascii_digit())
                        .take(3)
                        .map(|channel| channel.parse().unwrap())
                        .max()
                        .unwrap()
                })
                .filter(|&channel| channel > 0)
                .collect();
            assert!(!brightest.is_empty(), "{}: no colors", emblem.name);

            // Some slack, because the nearly transparent pixels have few bits
            // left to say their color in
            let (r, g, b) = emblem.rgb();
            let expected = u32::from(r.max(g).max(b)) * 100 / 255;
            assert!(
                brightest.iter().all(|&channel| channel * 4 >= expected * 3),
                "{}: {brightest:?} against {expected}",
                emblem.name
            );
        }
    }

    #[test]
    fn images_fit_the_cells_they_are_given() {
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize(FontSize::new(10, 20));
        picker.set_protocol_type(ProtocolType::Kitty);
        let image = |width, height| image::DynamicImage::new_rgb8(width, height);

        // One that fits exactly, larger ones, and one that isn't enlarged
        for (width, height, rows) in [
            (720, 400, 20),
            (1024, 768, 20),
            (2560, 800, 12),
            (100, 60, 3),
        ] {
            let out = draw_image_with(&picker, image(width, height), 72, 20).unwrap();
            let reserved = "\n".repeat(rows);
            assert!(
                out.starts_with(&format!("{reserved}\x1b[{rows}A\r")),
                "{width}x{height}"
            );
            assert_eq!(out.matches("\r\n").count(), rows, "{width}x{height}");
        }

        assert_eq!(draw_image_with(&picker, image(720, 400), 0, 20), None);
        assert_eq!(draw_image_with(&picker, image(720, 400), 72, 0), None);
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
            let before_help = for_clap(&banner);

            // Nothing about it changes on the way through clap
            assert_eq!(through_clap(&before_help, 80), before_help);

            // And it is the banner, but for the newline clap adds back
            let banner = banner.strip_suffix('\n').unwrap().replace("{n}", "{!1n}");
            assert_eq!(before_help, format!("{NO_OP}{banner}{NO_OP}"));
        }
    }
}
