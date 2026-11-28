/// Each project has a unique emblem which is an icon plus block text.
pub struct Emblem {
    pub name: &'static str,
    pub word: [&'static str; 7],
    pub margin_px: usize,
    pub rect_side_px: usize,
    pub rect_gap_px: usize,
    pub color: &'static str,
    pub icon: &'static str,
    pub icon_width: Option<usize>,
    pub year: usize,
}

#[cfg(feature = "project-sandpolis")]
pub const SANDPOLIS: Emblem = Emblem {
    name: "sandpolis",
    word: [
        "              ◼         ◼      ",
        "              ◼         ◼      ",
        " ◼◼  ◼◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼ ◼  ◼◼",
        " ◼  ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼  ◼ ",
        "◼◼   ◼◼ ◼ ◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼ ◼ ◼◼ ",
        "                ◼              ",
        "                ◼              ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#c89437",
    icon: include_str!("../icons/sandpolis.svg"),
    icon_width: Some(50),
    year: 2018,
};

#[cfg(feature = "project-goldboot")]
pub const GOLDBOOT: Emblem = Emblem {
    name: "goldboot",
    word: [
        "        ◼   ◼ ◼           ◼ ",
        "        ◼   ◼ ◼           ◼◼",
        "◼◼◼ ◼◼◼ ◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼ ",
        "◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ◼ ",
        "◼◼◼ ◼◼◼ ◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼◼◼ ◼◼",
        "  ◼                         ",
        "◼◼◼                         ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#c8ab37",
    icon: include_str!("../icons/goldboot.svg"),
    icon_width: Some(50),
    year: 2022,
};

#[cfg(feature = "project-workset")]
pub const WORKSET: Emblem = Emblem {
    name: "workset",
    word: [
        "                         ◼ ",
        "                         ◼◼",
        "◼   ◼ ◼◼◼ ◼◼ ◼ ◼  ◼◼  ◼◼ ◼ ",
        "◼ ◼ ◼ ◼ ◼ ◼  ◼◼   ◼  ◼◼  ◼ ",
        "◼◼ ◼◼ ◼◼◼ ◼  ◼ ◼ ◼◼   ◼◼ ◼◼",
        "                           ",
        "                           ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#3776c8",
    icon: include_str!("../icons/workset.svg"),
    icon_width: Some(50),
    year: 2022,
};

#[cfg(feature = "project-turbine")]
pub const TURBINE: Emblem = Emblem {
    name: "turbine",
    word: [
        "◼         ◼            ",
        "◼◼        ◼            ",
        "◼  ◼ ◼ ◼◼ ◼◼◼ ◼ ◼◼◼  ◼◼",
        "◼  ◼ ◼ ◼  ◼ ◼ ◼ ◼ ◼ ◼◼ ",
        "◼◼ ◼◼◼ ◼  ◼◼◼ ◼ ◼ ◼  ◼◼",
        "                       ",
        "                       ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#378B2E",
    icon: include_str!("../icons/turbine.svg"),
    icon_width: Some(50),
    year: 2023,
};

#[cfg(feature = "project-outpost")]
pub const OUTPOST: Emblem = Emblem {
    name: "outpost",
    word: [
        "        ◼              ◼ ",
        "        ◼◼             ◼◼",
        "◼◼◼ ◼ ◼ ◼  ◼◼◼ ◼◼◼  ◼◼ ◼ ",
        "◼ ◼ ◼ ◼ ◼  ◼ ◼ ◼ ◼  ◼  ◼ ",
        "◼◼◼ ◼◼◼ ◼◼ ◼◼◼ ◼◼◼ ◼◼  ◼◼",
        "           ◼             ",
        "           ◼             ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#c85037",
    icon: include_str!("../icons/outpost.svg"),
    icon_width: Some(50),
    year: 2024,
};

#[cfg(feature = "project-cibox")]
pub const CIBOX: Emblem = Emblem {
    name: "cibox",
    word: [
        "      ◼          ",
        "      ◼          ",
        "◼◼◼ ◼ ◼◼◼ ◼◼◼ ◼ ◼",
        "◼   ◼ ◼ ◼ ◼ ◼  ◼ ",
        "◼◼◼ ◼ ◼◼◼ ◼◼◼ ◼ ◼",
        "                 ",
        "                 ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#37c88b",
    icon: include_str!("../icons/cibox.svg"),
    icon_width: Some(50),
    year: 2025,
};

#[cfg(feature = "project-fossdb")]
pub const FOSSDB: Emblem = Emblem {
    name: "fossdb",
    word: [
        " ◼◼              ◼ ◼  ",
        " ◼               ◼ ◼  ",
        "◼◼◼ ◼◼◼  ◼◼ ◼◼ ◼◼◼ ◼◼◼",
        " ◼  ◼ ◼  ◼  ◼  ◼ ◼ ◼ ◼",
        " ◼  ◼◼◼ ◼◼ ◼◼  ◼◼◼ ◼◼◼",
        "                      ",
        "                      ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#37c88b",
    icon: include_str!("../icons/fossdb.svg"),
    icon_width: Some(50),
    year: 2025,
};

#[cfg(feature = "project-solder")]
pub const SOLDER: Emblem = Emblem {
    name: "solder",
    word: [
        "        ◼   ◼       ",
        "        ◼   ◼       ",
        " ◼◼ ◼◼◼ ◼ ◼◼◼  ◼◼ ◼◼",
        " ◼  ◼ ◼ ◼ ◼ ◼ ◼◼  ◼ ",
        "◼◼  ◼◼◼ ◼ ◼◼◼  ◼◼ ◼ ",
        "                    ",
        "                    ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#37c88b",
    icon: include_str!("../icons/solder.svg"),
    icon_width: Some(50),
    year: 2026,
};

#[cfg(feature = "project-attest")]
pub const ATTEST: Emblem = Emblem {
    name: "attest",
    word: [
        "                    ",
        "    ◼  ◼          ◼ ",
        "    ◼◼ ◼◼         ◼◼",
        " ◼◼ ◼  ◼   ◼◼  ◼◼ ◼ ",
        "◼ ◼ ◼  ◼  ◼◼   ◼  ◼ ",
        " ◼◼ ◼◼ ◼◼  ◼◼ ◼◼  ◼◼",
        "                    ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#248467",
    icon: include_str!("../icons/attest.svg"),
    icon_width: Some(50),
    year: 2026,
};

#[cfg(feature = "project-codemine")]
pub const CODEMINE: Emblem = Emblem {
    name: "codemine",
    word: [
        "          ◼                    ",
        "          ◼                    ",
        "◼◼◼ ◼◼◼ ◼◼◼  ◼◼ ◼◼◼◼◼ ◼ ◼◼◼  ◼◼",
        "◼   ◼ ◼ ◼ ◼ ◼◼  ◼ ◼ ◼ ◼ ◼ ◼ ◼◼ ",
        "◼◼◼ ◼◼◼ ◼◼◼  ◼◼ ◼ ◼ ◼ ◼ ◼ ◼  ◼◼",
        "                               ",
        "                               ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#c87137",
    icon: include_str!("../icons/codemine.svg"),
    icon_width: Some(50),
    year: 2026,
};

#[cfg(feature = "project-gesso")]
pub const GESSO: Emblem = Emblem {
    name: "gesso",
    word: [
        "                  ",
        "                  ",
        "◼◼◼  ◼◼  ◼◼ ◼◼ ◼◼◼",
        "◼ ◼ ◼◼   ◼  ◼  ◼ ◼",
        "◼◼◼  ◼◼ ◼◼ ◼◼  ◼◼◼",
        "  ◼               ",
        "◼◼◼               ",
    ],
    margin_px: 7,
    rect_side_px: 7,
    rect_gap_px: 1,
    color: "#c8c2b4",
    icon: include_str!("../icons/gesso.svg"),
    icon_width: Some(50),
    year: 2026,
};

/// Every emblem whose project feature is enabled.
pub const ALL: &[&Emblem] = &[
    #[cfg(feature = "project-sandpolis")]
    &SANDPOLIS,
    #[cfg(feature = "project-goldboot")]
    &GOLDBOOT,
    #[cfg(feature = "project-workset")]
    &WORKSET,
    #[cfg(feature = "project-turbine")]
    &TURBINE,
    #[cfg(feature = "project-outpost")]
    &OUTPOST,
    #[cfg(feature = "project-cibox")]
    &CIBOX,
    #[cfg(feature = "project-fossdb")]
    &FOSSDB,
    #[cfg(feature = "project-solder")]
    &SOLDER,
    #[cfg(feature = "project-attest")]
    &ATTEST,
    #[cfg(feature = "project-codemine")]
    &CODEMINE,
    #[cfg(feature = "project-gesso")]
    &GESSO,
];

/// How much each empty column of the word grid is narrowed, in pixels. The
/// grid separates letters with one empty column, which at full width would
/// read as a gap far wider than the letters' own strokes.
const EMPTY_COLUMN_TIGHTEN_PX: usize = 3;

/// The closest that kerning may bring two letters' bounding boxes, in pixels.
/// It stays well above the gap between the blocks of one letter, so that
/// neighbouring letters never read as one.
const MIN_LETTER_GAP_PX: usize = 3;

impl Emblem {
    /// The horizontal position of each column of the word grid, in pixels
    /// from the left edge of the first column.
    ///
    /// Columns within a letter sit one block apart, and each empty column is
    /// narrowed. On top of that, each pair of neighbouring letters is kerned
    /// by their shapes: the empty cells that the letters' outlines leave
    /// between them, averaged over the rows where both letters have a block,
    /// are taken out of the gap (down to `MIN_LETTER_GAP_PX`). Letters with
    /// flat facing sides, such as `o` and `u`, keep the plain gap, while open
    /// shapes such as `r`, `t` and `s` are drawn in towards their neighbour
    /// instead of leaving a visible hole in the word.
    ///
    /// A letter is a run of columns with no empty column inside it, so two
    /// letters drawn interlocking (as in the `ss` of `fossdb`) are kept as
    /// they are.
    pub fn column_offsets(&self) -> Vec<usize> {
        let grid: Vec<Vec<bool>> = self
            .word
            .iter()
            .map(|row| row.chars().map(|cell| cell != ' ').collect())
            .collect();
        let filled = |r: usize, c: usize| grid[r].get(c).copied().unwrap_or(false);
        let columns = grid.iter().map(Vec::len).max().unwrap_or(0);
        let empty = |c: usize| (0..grid.len()).all(|r| !filled(r, c));

        let side = self.rect_side_px;
        let step = side + self.rect_gap_px;

        let mut offsets = Vec::with_capacity(columns);
        let mut x = 0;
        // The column range of the letter before the current one
        let mut previous: Option<(usize, usize)> = None;
        let mut c = 0;
        while c < columns {
            if empty(c) {
                offsets.push(x);
                x += step.saturating_sub(EMPTY_COLUMN_TIGHTEN_PX);
                c += 1;
                continue;
            }

            let start = c;
            let end = (start..columns).take_while(|&c| !empty(c)).last().unwrap();

            if let Some((prev_start, prev_end)) = previous {
                let prev_right = offsets[prev_end] + side;
                let gap = x - prev_right;

                // The empty cells between the two outlines, per shared row
                let clearances: Vec<usize> = (0..grid.len())
                    .filter_map(|r| {
                        let right = (prev_start..=prev_end).rev().find(|&c| filled(r, c))?;
                        let left = (start..=end).find(|&c| filled(r, c))?;
                        Some((prev_end - right) + (left - start))
                    })
                    .collect();

                if !clearances.is_empty() {
                    let total: usize = clearances.iter().sum::<usize>() * step;
                    let average = (total + clearances.len() / 2) / clearances.len();
                    x = prev_right + gap.saturating_sub(average).max(MIN_LETTER_GAP_PX.min(gap));
                }
            }

            for _ in start..=end {
                offsets.push(x);
                x += step;
            }
            previous = Some((start, end));
            c = end + 1;
        }

        offsets
    }

    /// The width of the word in pixels, from the left edge of its first
    /// column to the right edge of its last.
    pub fn word_width(&self) -> usize {
        self.column_offsets()
            .last()
            .map_or(0, |x| x + self.rect_side_px)
    }

    /// The project color as RGB components, parsed from its `#rrggbb` string.
    pub fn rgb(&self) -> (u8, u8, u8) {
        let hex = self.color.strip_prefix('#').unwrap_or(self.color);
        if hex.len() < 6 {
            return (0, 0, 0);
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0);
        (byte(0), byte(2), byte(4))
    }

    /// The word grid as lines of text, with each filled cell drawn as `fill`
    /// and each empty one as the same width in spaces.
    ///
    /// Rows that are entirely empty are dropped from the top and bottom, since
    /// the grid is a fixed seven rows that only the tallest words fill. The
    /// rows between are kept whatever they hold, so the letters keep their
    /// baseline.
    ///
    /// A terminal cell is about twice as tall as it is wide, so a two-column
    /// `fill` (such as `"■ "`, a block and its gap) is what keeps the grid
    /// square; a one-column fill renders it at half width, which is the only
    /// way a long word fits a narrow terminal.
    pub fn word_lines(&self, fill: &str) -> Vec<String> {
        let blank = |row: &&str| row.chars().all(|c| c == ' ');
        let Some(first) = self.word.iter().position(|row| !blank(row)) else {
            return Vec::new();
        };
        // `rposition` finds at least the row `position` just found
        let last = self.word.iter().rposition(|row| !blank(row)).unwrap();

        let gap = " ".repeat(fill.chars().count());
        self.word[first..=last]
            .iter()
            .map(|row| {
                let mut line = String::new();
                for cell in row.chars() {
                    line.push_str(if cell == ' ' { &gap } else { fill });
                }
                // The grid pads every row out to a common width; that padding
                // is invisible except for the trailing whitespace it leaves in
                // whatever the caller prints this into.
                line.truncate(line.trim_end().len());
                line
            })
            .collect()
    }

    /// The icon alone as an SVG document, recolored from the black it ships
    /// as to the project color, and with the XML declaration dropped so that
    /// it can be nested or served as-is.
    ///
    /// `None` for an emblem that carries no icon.
    pub fn icon_svg(&self) -> Option<String> {
        self.icon_width?;
        Some(self.icon[self.icon.find("<svg").unwrap_or(0)..].replace("#000000", self.color))
    }

    /// The emblem as a standalone SVG document: the icon, recolored from the
    /// black it ships as, beside the word in block letters, over an optional
    /// background plate (an SVG `style` attribute, e.g. `fill:#333333`).
    ///
    /// This is both what the terminal draws and what `cilki build-graphics`
    /// writes to `emblems/`. It is built as text so that it needs no
    /// dependencies.
    pub fn to_svg_string(&self, bg_style: Option<&str>) -> String {
        let side = self.rect_side_px;
        let step = side + self.rect_gap_px;
        let margin = self.margin_px;
        let icon_width = self.icon_width.unwrap_or(0);
        let offsets = self.column_offsets();

        // The block letters, column by column
        let mut rects = String::new();
        for (c, offset) in offsets.iter().enumerate() {
            for (r, row) in self.word.iter().enumerate() {
                if row.chars().nth(c).unwrap_or(' ') != ' ' {
                    let x = margin + icon_width + offset;
                    let y = margin + r * step;
                    rects.push_str(&format!(
                        r#"<rect style="fill:{}" id="{r}-{c}" width="{side}" height="{side}" x="{x}" y="{y}" rx="1"/>"#,
                        self.color
                    ));
                }
            }
        }

        let width = margin * 2 + icon_width + self.word_width();
        let height = margin * 2 + (self.word.len() - 1) * step + side;

        let background = bg_style.map_or(String::new(), |style| {
            format!(
                r#"<g><rect style="{style}" id="background" width="100%" height="100%" rx="3%"/></g>"#
            )
        });

        let icon = self.icon_svg().map_or(String::new(), |icon| {
            format!(
                r#"<g transform="translate({},{})">{icon}</g>"#,
                margin / 2,
                margin / 2
            )
        });

        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" fill="none">{background}{icon}<g>{rects}</g></svg>"#
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An emblem of the given rows, padded with empty rows, and with blocks
    /// 7px wide and 1px apart.
    fn emblem(rows: [&'static str; 3]) -> Emblem {
        let blank = "";
        Emblem {
            name: "test",
            word: [blank, blank, rows[0], rows[1], rows[2], blank, blank],
            margin_px: 7,
            rect_side_px: 7,
            rect_gap_px: 1,
            color: "#000000",
            icon: "",
            icon_width: None,
            year: 2026,
        }
    }

    /// The gap in pixels between the right edge of column `a` and the left
    /// edge of column `b`.
    fn gap(emblem: &Emblem, a: usize, b: usize) -> usize {
        let offsets = emblem.column_offsets();
        offsets[b] - (offsets[a] + emblem.rect_side_px)
    }

    #[test]
    fn flat_sides_keep_the_plain_gap() {
        // Two `o`s: their facing sides are solid, so nothing to take in
        let e = emblem(["◼◼◼ ◼◼◼", "◼ ◼ ◼ ◼", "◼◼◼ ◼◼◼"]);
        assert_eq!(gap(&e, 2, 4), 6);
        // Columns inside a letter stay one block apart
        assert_eq!(e.column_offsets()[..3], [0, 8, 16]);
    }

    #[test]
    fn open_sides_are_drawn_in() {
        // An `r` before an `o`: the `r` has a block in its right column on
        // the top row only, leaving a hole beside the `o` below it
        let e = emblem(["◼◼ ◼◼◼", "◼  ◼ ◼", "◼  ◼◼◼"]);
        assert_eq!(gap(&e, 1, 3), MIN_LETTER_GAP_PX);
    }

    #[test]
    fn small_clearance_is_taken_out_of_the_gap() {
        // Only one of the three shared rows has an empty cell between the
        // letters: an average of 8px / 3, which rounds to 3px
        let e = emblem(["◼◼ ◼◼", "◼◼ ◼◼", "◼  ◼◼"]);
        assert_eq!(gap(&e, 1, 3), 3);
        let e = emblem(["◼◼◼ ◼◼◼", "◼◼◼ ◼◼◼", "◼◼  ◼◼◼"]);
        assert_eq!(gap(&e, 2, 4), 3);
    }

    #[test]
    fn rows_with_only_one_letter_are_ignored() {
        // The ascender of the `d` has nothing beside it
        let e = emblem(["  ◼    ", "◼◼◼ ◼◼◼", "◼◼◼ ◼◼◼"]);
        assert_eq!(gap(&e, 2, 4), 6);
    }

    #[test]
    fn interlocking_letters_are_left_alone() {
        // No empty column between them, so they are one run of columns
        let e = emblem(["◼◼ ◼◼", "◼◼◼◼◼", " ◼◼ ◼"]);
        assert_eq!(e.column_offsets(), [0, 8, 16, 24, 32]);
    }

    /// The value of attribute `name` on the icon's root `<svg>` element.
    fn root_attr<'a>(svg: &'a str, name: &str) -> Option<&'a str> {
        let root = &svg[..svg.find('>')?];
        let start = root
            .match_indices(&format!("{name}=\""))
            // Not the tail of a longer attribute name, such as `stroke-width`
            .find(|(i, _)| root[..*i].ends_with(char::is_whitespace))?
            .0
            + name.len()
            + 2;
        Some(&root[start..start + root[start..].find('"')?])
    }

    #[test]
    fn icons_are_sized_in_their_own_user_units() {
        // `to_svg_string` nests the icon's root element whole and lays the
        // word out after `icon_width` user units, so the icon only fits when
        // the root's size is its viewBox in plain user units: `37mm` wide,
        // say, is about 143px, and blows the icon up to cover the word.
        for emblem in ALL {
            let svg = emblem.icon_svg().unwrap();
            let number = |name| {
                let value =
                    root_attr(&svg, name).unwrap_or_else(|| panic!("{}: no {name}", emblem.name));
                value.parse::<f64>().unwrap_or_else(|_| {
                    panic!("{}: {name}=\"{value}\" is not in user units", emblem.name)
                })
            };
            let view_box: Vec<f64> = root_attr(&svg, "viewBox")
                .unwrap_or_else(|| panic!("{}: no viewBox", emblem.name))
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            assert!(
                (number("width") - view_box[2]).abs() < 1e-3,
                "{}",
                emblem.name
            );
            assert!(
                (number("height") - view_box[3]).abs() < 1e-3,
                "{}",
                emblem.name
            );
        }
    }

    #[test]
    fn word_width_spans_the_kerned_columns() {
        let e = emblem(["◼◼ ◼◼◼", "◼  ◼ ◼", "◼  ◼◼◼"]);
        // `r` is 15px wide, then the 3px kerned gap, then a 23px `o`
        assert_eq!(e.word_width(), 15 + 3 + 23);
        assert!(e
            .to_svg_string(None)
            .contains(&format!(r#"width="{}""#, 7 * 2 + 15 + 3 + 23)));
    }
}
