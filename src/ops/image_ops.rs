use image::{DynamicImage, GenericImageView, Pixel, Rgb};
use palette::{Hsv, IntoColor, Srgb};

use crate::{ops::font_ops::AsciiTable, result};

use super::Dim;

pub fn resize_for_ascii(
    img: DynamicImage,
    dimensions: Dim,
    glyph_ar: f32,
) -> result!(DynamicImage) {
    let cur_dim = img.dimensions();
    let resized = img.resize_exact(
        cur_dim.0,
        (cur_dim.1 as f32 * glyph_ar) as u32,
        image::imageops::FilterType::Nearest,
    );
    let resized = resized.resize(
        dimensions.0,
        dimensions.1,
        image::imageops::FilterType::Nearest,
    );

    let img = resized;

    println!("{}x{}", img.height(), img.width());

    Ok(img)
}

pub trait DensitySelection {
    fn calc(color: Rgb<u8>) -> (Rgb<u8>, f32);
}

pub struct Val {}

impl DensitySelection for Val {
    fn calc(color: Rgb<u8>) -> (Rgb<u8>, f32) {
        let hsv: Hsv = Srgb::new(
            color.0[0] as f32 / 255.0,
            color.0[1] as f32 / 255.0,
            color.0[2] as f32 / 255.0,
        )
        .into_color();

        let density = hsv.value * hsv.value;

        let color: Srgb = Hsv::new(hsv.hue, hsv.saturation.powi(2), 1.0).into_color();

        (
            Rgb([
                (color.red * 255.0) as u8,
                (color.green * 255.0) as u8,
                (color.blue * 255.0) as u8,
            ]),
            density,
        )
    }
}

pub struct SatVal {}

impl DensitySelection for SatVal {
    fn calc(color: Rgb<u8>) -> (Rgb<u8>, f32) {
        let hsv: Hsv = Srgb::new(
            color.0[0] as f32 / 255.0,
            color.0[1] as f32 / 255.0,
            color.0[2] as f32 / 255.0,
        )
        .into_color();

        let density = hsv.saturation * hsv.value;

        let color: Srgb = Hsv::new(hsv.hue, 0.0, 0.0).into_color();

        (
            Rgb([
                (color.red * 255.0) as u8,
                (color.green * 255.0) as u8,
                (color.blue * 255.0) as u8,
            ]),
            density,
        )
    }
}

#[derive(Debug, Clone)]
pub struct ColoredChar {
    pub character: char,
    pub color: Rgb<u8>,
}

pub fn img_to_ascii<D: DensitySelection>(
    table: &AsciiTable,
    img: &DynamicImage,
) -> Vec<Vec<ColoredChar>> {
    let mut result: Vec<Vec<ColoredChar>> = vec![
        vec![
            ColoredChar {
                character: ' ',
                color: Rgb([0, 0, 0])
            };
            img.width() as usize
        ];
        img.height() as usize
    ];

    for pixel in img.pixels() {
        let colored_char = D::calc(pixel.2.to_rgb());
        result[pixel.1 as usize][pixel.0 as usize] = ColoredChar {
            character: table.lookup(colored_char.1 * table.max()).unwrap(),
            color: colored_char.0.to_rgb(),
        };
    }

    result
}
