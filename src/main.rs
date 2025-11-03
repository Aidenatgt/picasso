use std::io::{self, Write};

use colored_text::Colorize;
use image::ImageReader;

use crate::ops::{
    font_ops::AsciiTable,
    image_ops::{img_to_ascii, resize_for_ascii, ColoredChar, SatVal, Val},
    Dim,
};

mod easy_street;
mod ops;
mod terminal;

fn main() -> result!() {
    let table: AsciiTable = AsciiTable::new(None, 10.0);

    let mut image = ImageReader::open("tiger_eyes.png")?.decode()?;

    let image = resize_for_ascii(image, Dim(150, 150), table.get_ar()).unwrap();

    image.save("intermediate.png")?;

    let colored_chars: Vec<Vec<ColoredChar>> = img_to_ascii::<Val>(&table, &image);

    println!("\x1b[38;2;255;127;0mHi\x1b[0m");

    for row in colored_chars {
        for character in row {
            print!(
                "{}",
                character.character.rgb(
                    character.color.0[0] as u8,
                    character.color.0[1] as u8,
                    character.color.0[2] as u8
                )
            );
            // print!(
            //     "\x1b[38;2;{};{};{}m{}\x1b[0m",
            //     character.color.0[0] as u8,
            //     character.color.0[1] as u8,
            //     character.color.0[2] as u8,
            //     character.character
            // );
            io::stdout().flush()?;
        }
        println!();
    }

    io::stdout().flush()?;

    Ok(())
}
