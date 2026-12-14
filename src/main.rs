use std::{
    io::{self, Write},
    path::PathBuf,
};

use clap::Parser;
use image::ImageReader;

use crate::ops::{
    font_ops::AsciiTable,
    image_ops::{export_ascii_image, img_to_ascii, resize_for_ascii, ColoredChar, Val},
    Dim,
};

mod easy_street;
mod ops;
mod terminal;

#[derive(Parser)]
#[command(version, about = "Convert an image to colored ASCII art")]
struct Cli {
    input: PathBuf,

    #[arg(short, long, default_value = "output.png")]
    output: PathBuf,

    #[arg(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..))]
    width: u32,

    #[arg(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..))]
    height: u32,

    #[arg(long)]
    intermediate: Option<PathBuf>,
}

fn main() -> result!() {
    let cli = Cli::parse();
    let table: AsciiTable = AsciiTable::new(None, 10.0);

    let image = ImageReader::open(&cli.input)?.decode()?;
    let image = resize_for_ascii(image, Dim(cli.width, cli.height), table.get_ar())?;

    if let Some(path) = cli.intermediate {
        image.save(path)?;
    }

    let colored_chars: Vec<Vec<ColoredChar>> = img_to_ascii::<Val>(&table, &image);

    for row in &colored_chars {
        for character in row {
            print!(
                "\x1b[38;2;{};{};{}m{}\x1b[0m",
                character.color.0[0] as u8,
                character.color.0[1] as u8,
                character.color.0[2] as u8,
                character.character
            );
            io::stdout().flush()?;
        }
        println!();
    }

    io::stdout().flush()?;

    export_ascii_image(colored_chars, 64.0, cli.output)?;

    Ok(())
}
