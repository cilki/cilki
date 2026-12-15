use clap::{Parser, Subcommand};
use std::error::Error;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create cryptographic signature for artifact
    #[cfg(feature = "verify")]
    Sign {
        /// File path of the artifact to sign
        artifact: String,

        /// File path of signing (private!) key
        key: String,
    },

    /// Verify cryptographic signature for artifact
    #[cfg(feature = "verify")]
    Verify {
        /// File path of the artifact to verify
        artifact: String,
    },

    /// Generate emblem graphics (SVG and PNG)
    #[cfg(feature = "build-graphics")]
    BuildGraphics,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    match &args.command {
        #[cfg(feature = "verify")]
        Commands::Sign {
            artifact: _,
            key: _,
        } => todo!(),
        #[cfg(feature = "verify")]
        Commands::Verify { artifact } => cilki::signing::verify(artifact)?,
        #[cfg(feature = "build-graphics")]
        Commands::BuildGraphics => build_graphics()?,
        _ => panic!("No commands available"),
    };
    Ok(())
}

/// Write `contents` to `path` unless it already holds exactly that, returning
/// whether it was written.
#[cfg(feature = "build-graphics")]
fn write_if_changed(path: &str, contents: &[u8]) -> std::io::Result<bool> {
    if std::fs::read(path).is_ok_and(|existing| existing == contents) {
        return Ok(false);
    }
    std::fs::write(path, contents)?;
    Ok(true)
}

/// Write `pixmap` to `path` as a PNG unless the file already holds the same
/// picture, returning whether it was written.
///
/// Compared as pixels rather than bytes, because the same pixels do not always
/// encode to the same bytes: `png` deflates with whichever flate2 backend the
/// build ended up with, and `pgp` switches that to zlib-rs for the whole
/// build. Compared as bytes, every PNG counts as changed whenever `verify` is
/// not enabled the way it was when the files were generated.
#[cfg(feature = "build-graphics")]
fn write_png_if_changed(
    path: &str,
    pixmap: &resvg::tiny_skia::Pixmap,
) -> Result<bool, Box<dyn Error>> {
    if resvg::tiny_skia::Pixmap::load_png(path).is_ok_and(|existing| existing == *pixmap) {
        return Ok(false);
    }
    pixmap.save_png(path)?;
    Ok(true)
}

#[cfg(feature = "build-graphics")]
fn build_graphics() -> Result<(), Box<dyn Error>> {
    use resvg::tiny_skia::{Pixmap, Transform};

    println!("\n╭─────────────────────────────────────╮");
    println!("│  Building Graphics Assets           │");
    println!("╰─────────────────────────────────────╯\n");

    for bg_style in [true, false] {
        for emblem in cilki::emblem::ALL {
            let svg = emblem.to_svg_string(bg_style.then_some("fill:#333333"));
            let bg_suffix = if bg_style { "-bg" } else { "" };
            let path = format!("emblems/{}{}.svg", emblem.name, bg_suffix);

            if write_if_changed(&path, svg.as_bytes())? {
                println!("  ✓ Generated {}", path);
            }

            // Write emblem rasters in varying sizes. Each size fixes the
            // height and takes the width from the emblem's own aspect, so the
            // raster is exactly the emblem with no padding, and blocks are the
            // same size across emblems. The size in the file name is nominal:
            // four times the height.
            let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())?;
            for (nominal, height) in [(256, 64), (512, 128), (1024, 256), (2048, 512)] {
                let size = tree.size();
                let scale = height as f32 / size.height();
                let width = (size.width() * scale).round() as u32;
                let mut pixmap = Pixmap::new(width, height).expect("invalid size");
                resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());

                let path = format!("emblems/{}{}-{nominal}.png", emblem.name, bg_suffix);
                if write_png_if_changed(&path, &pixmap)? {
                    println!("  ✓ Generated {} ({}x{})", path, width, height);
                }
            }
        }
    }

    Ok(())
}

#[cfg(all(test, feature = "build-graphics"))]
mod tests {
    use super::*;
    use resvg::tiny_skia::{Pixmap, Transform};

    /// An emblem drawn small, so that its edges are antialiased into the
    /// partially transparent pixels a PNG stores differently than a pixmap.
    fn render(emblem: &cilki::emblem::Emblem) -> Pixmap {
        let svg = emblem.to_svg_string(None);
        let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).unwrap();
        let mut pixmap = Pixmap::new(96, 24).unwrap();
        resvg::render(
            &tree,
            Transform::from_scale(0.37, 0.37),
            &mut pixmap.as_mut(),
        );
        pixmap
    }

    #[test]
    fn png_is_rewritten_only_when_its_pixels_change() {
        let path = std::env::temp_dir().join(format!("cilki-test-{}.png", std::process::id()));
        let path = path.to_str().unwrap();
        let [first, second] = [0, 1].map(|index| render(cilki::emblem::ALL[index]));
        assert!(first != second);
        assert!(first
            .pixels()
            .iter()
            .any(|pixel| (1..255).contains(&pixel.alpha())));

        assert!(write_png_if_changed(path, &first).unwrap());

        // The same picture in different bytes, as another deflate backend
        // would have left it: a decoder reads nothing past the end chunk.
        let mut reencoded = std::fs::read(path).unwrap();
        reencoded.extend_from_slice(b"not the bytes this build would write");
        std::fs::write(path, &reencoded).unwrap();

        assert!(!write_png_if_changed(path, &first).unwrap());
        assert_eq!(std::fs::read(path).unwrap(), reencoded);

        assert!(write_png_if_changed(path, &second).unwrap());
        assert!(Pixmap::load_png(path).unwrap() == second);

        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn icons_clear_the_word() {
        for emblem in cilki::emblem::ALL {
            let svg = emblem.to_svg_string(None);
            let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).unwrap();
            // With no background, the icon's group and then the word's
            let [icon, word] = tree.root().children() else {
                panic!("{}: expected an icon and a word", emblem.name);
            };
            let icon_right = icon.abs_stroke_bounding_box().right();
            let word_left = word.abs_bounding_box().left();
            assert!(
                word_left - icon_right >= 3.0,
                "{}: the icon reaches x={icon_right:.1}, the word starts at x={word_left:.1}",
                emblem.name
            );
        }
    }
}
