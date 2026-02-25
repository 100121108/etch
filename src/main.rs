mod codec;
mod dct;
mod watermark;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[clap(
    name = "etch",
    about = "Burn invisible watermarks into images using DCT-domain embedding",
    arg_required_else_help = true
)]
struct Opt {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Embed a hidden message into an image
    Encode {
        /// Input image path
        #[arg(short, long)]
        input: PathBuf,

        /// Output image path
        #[arg(short, long)]
        output: PathBuf,

        /// Message to embed
        #[arg(short, long)]
        message: String,

        /// Secret key for watermark placement
        #[arg(short, long, default_value = "etch")]
        key: String,

        /// Embedding strength (higher = more robust but more visible)
        #[arg(short, long, default_value_t = 25.0)]
        strength: f64,

        /// Redundancy — each bit is embedded this many times
        #[arg(short, long, default_value_t = 3)]
        redundancy: usize,
    },
    /// Extract a hidden message from a watermarked image
    Decode {
        /// Input watermarked image path
        #[arg(short, long)]
        input: PathBuf,

        /// Secret key used during encoding
        #[arg(short, long, default_value = "etch")]
        key: String,

        /// Embedding strength used during encoding
        #[arg(short, long, default_value_t = 25.0)]
        strength: f64,

        /// Redundancy used during encoding
        #[arg(short, long, default_value_t = 3)]
        redundancy: usize,
    },
}

fn main() -> Result<()> {
    let opt = Opt::parse();

    match opt.cmd {
        Cmd::Encode {
            input,
            output,
            message,
            key,
            strength,
            redundancy,
        } => {
            println!(
                "{} {}\n",
                "encoding".bold(),
                input.display().to_string().cyan()
            );

            let img = image::open(&input)
                .with_context(|| format!("failed to open {}", input.display()))?;
            let mut rgb = img.to_rgb8();
            let (w, h) = rgb.dimensions();

            let bits =
                watermark::encode(&mut rgb, &message, &key, strength, redundancy)?;

            rgb.save(&output)
                .with_context(|| format!("failed to save {}", output.display()))?;

            println!("{}", "---".dimmed());
            println!("  image    {}", format!("{w}x{h}").dimmed());
            println!(
                "  message  {}",
                format!("{} bytes", message.len()).cyan().bold()
            );
            println!(
                "  bits     {}",
                format!("{bits} embedded (x{redundancy} redundancy)").dimmed()
            );
            println!(
                "  output   {}",
                output.display().to_string().green().bold()
            );
        }
        Cmd::Decode {
            input,
            key,
            strength,
            redundancy,
        } => {
            println!(
                "{} {}\n",
                "decoding".bold(),
                input.display().to_string().cyan()
            );

            let img = image::open(&input)
                .with_context(|| format!("failed to open {}", input.display()))?;
            let rgb = img.to_rgb8();
            let msg = watermark::decode(&rgb, &key, strength, redundancy)?;

            println!("{}", "---".dimmed());
            println!("  message  {}", msg.green().bold());
        }
    }

    Ok(())
}
