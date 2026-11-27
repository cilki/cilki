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

#[cfg(feature = "build-graphics")]
fn build_graphics() -> Result<(), Box<dyn Error>> {
    use resvg::tiny_skia::{Pixmap, Transform};

    println!("\n╭─────────────────────────────────────╮");
    println!("│  Building Graphics Assets           │");
    println!("╰─────────────────────────────────────╯\n");

    for bg_style in [true, false] {
        for emblem in [
            #[cfg(feature = "project-goldboot")]
            &cilki::emblem::GOLDBOOT,
            #[cfg(feature = "project-attest")]
            &cilki::emblem::ATTEST,
            #[cfg(feature = "project-solder")]
            &cilki::emblem::SOLDER,
            #[cfg(feature = "project-sandpolis")]
            &cilki::emblem::SANDPOLIS,
            #[cfg(feature = "project-turbine")]
            &cilki::emblem::TURBINE,
            #[cfg(feature = "project-outpost")]
            &cilki::emblem::OUTPOST,
            #[cfg(feature = "project-workset")]
            &cilki::emblem::WORKSET,
            #[cfg(feature = "project-cibox")]
            &cilki::emblem::CIBOX,
            #[cfg(feature = "project-fossdb")]
            &cilki::emblem::FOSSDB,
            #[cfg(feature = "project-codemine")]
            &cilki::emblem::CODEMINE,
        ] {
            let svg = emblem.to_svg_string(bg_style.then_some("fill:#333333"));
            let bg_suffix = if bg_style { "-bg" } else { "" };
            let path = format!("emblems/{}{}.svg", emblem.name, bg_suffix);

            if write_if_changed(&path, svg.as_bytes())? {
                println!("  ✓ Generated {}", path);
            }

            // Write emblem rasters in varying sizes
            let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())?;
            for (width, height) in [(256, 64), (512, 128), (1024, 256), (2048, 512)] {
                let mut pixmap = Pixmap::new(width, height).expect("invalid size");
                // Fit the emblem into the raster, keeping its aspect
                let size = tree.size();
                let scale = (width as f32 / size.width()).min(height as f32 / size.height());
                resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());

                let path = format!("emblems/{}{}-{width}.png", emblem.name, bg_suffix);
                if write_if_changed(&path, &pixmap.encode_png()?)? {
                    println!("  ✓ Generated {} ({}x{})", path, width, height);
                }
            }
        }
    }

    Ok(())
}
