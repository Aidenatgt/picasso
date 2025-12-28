use std::{fs, path::Path};

use image::{DynamicImage, GenericImageView, Pixel, Rgb, Rgba, RgbaImage};
use palette::{Hsv, IntoColor, Srgb};
use rusttype::{point, Font, PositionedGlyph, Scale};

use crate::{
    ops::font_ops::{get_font, AsciiTable},
    result,
};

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
    fn calc(color: Rgba<u8>) -> (Rgb<u8>, f32);
}

pub struct Val {}

impl DensitySelection for Val {
    fn calc(color: Rgba<u8>) -> (Rgb<u8>, f32) {
        let hsv: Hsv = Srgb::new(
            color.0[0] as f32 / 255.0,
            color.0[1] as f32 / 255.0,
            color.0[2] as f32 / 255.0,
        )
        .into_color();

        let density = hsv.value * (color.0[3] as f32 / 255.0);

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
    fn calc(color: Rgba<u8>) -> (Rgb<u8>, f32) {
        let hsv: Hsv = Srgb::new(
            color.0[0] as f32 / 255.0,
            color.0[1] as f32 / 255.0,
            color.0[2] as f32 / 255.0,
        )
        .into_color();

        let density = (hsv.saturation * hsv.value).powi(2);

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
        let colored_char = D::calc(pixel.2.to_rgba());
        result[pixel.1 as usize][pixel.0 as usize] = ColoredChar {
            character: table
                .lookup((colored_char.1 * table.max()).powf(1.5))
                .unwrap(),
            color: colored_char.0.to_rgb(),
        };
    }

    result
}

pub fn export_ascii_image<P: AsRef<Path>>(
    lines: Vec<Vec<ColoredChar>>,
    em_pixels: f32,
    out_path: P,
) -> Result<(), Box<dyn std::error::Error>> {
    let font_bytes = get_font()?;
    let font = Font::try_from_vec(font_bytes).ok_or("bad font")?;
    let scale = Scale::uniform(em_pixels);
    let v_metrics = font.v_metrics(scale);

    // Layout glyphs for all lines and collect PositionedGlyph + colors
    let mut glyphs_with_color: Vec<(PositionedGlyph<'_>, [u8; 3])> = Vec::new();

    let mut min_x: i32 = i32::MAX;
    let mut min_y: i32 = i32::MAX;
    let mut max_x: i32 = i32::MIN;
    let mut max_y: i32 = i32::MIN;

    let line_height = (v_metrics.ascent - v_metrics.descent).ceil();
    let mut y_cursor = 0.0f32;

    for line in &lines {
        let s: String = line.iter().map(|cc| cc.character).collect();
        let baseline_y = v_metrics.ascent + y_cursor;
        let positioned: Vec<PositionedGlyph> =
            font.layout(&s, scale, point(0.0, baseline_y)).collect();

        // zip positioned glyphs with colors in original order
        for (pg, cc) in positioned.into_iter().zip(line.iter()) {
            if let Some(bb) = pg.pixel_bounding_box() {
                min_x = min_x.min(bb.min.x);
                min_y = min_y.min(bb.min.y);
                max_x = max_x.max(bb.max.x);
                max_y = max_y.max(bb.max.y);
            }
            glyphs_with_color.push((pg, cc.color.0));
        }

        y_cursor += line_height;
    }

    if glyphs_with_color.is_empty() {
        // nothing: save a 1x1 transparent PNG
        let img = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 0]));
        img.save(out_path)?;
        return Ok(());
    }

    // padding
    let pad = 2i32;
    min_x -= pad;
    min_y -= pad;
    max_x += pad;
    max_y += pad;

    let width = (max_x - min_x) as u32;
    let height = (max_y - min_y) as u32;
    let mut image = RgbaImage::from_pixel(width, height, Rgba([0u8, 0u8, 0u8, 0u8]));

    // For each glyph: rasterize with draw and blend into `image`.
    for (pg, color) in glyphs_with_color {
        // pixel bounding box of this glyph
        let bb = match pg.pixel_bounding_box() {
            Some(b) => b,
            None => continue, // nothing to draw
        };

        // glyph.draw gives coverage v in [0..1]; map glyph-local (gx,gy) -> absolute pixel coords
        pg.draw(|gx, gy, v| {
            let abs_x = gx as i32 + bb.min.x;
            let abs_y = gy as i32 + bb.min.y;

            // convert to image coordinates by shifting by -min_x/-min_y
            let img_x = (abs_x - min_x) as i32;
            let img_y = (abs_y - min_y) as i32;

            if img_x < 0 || img_y < 0 {
                return;
            }
            let ux = img_x as u32;
            let uy = img_y as u32;
            if ux >= width || uy >= height {
                return;
            }

            let dst = image.get_pixel_mut(ux, uy);
            // src color (r,g,b) with alpha = v
            let sa = v as f32;
            let sr = (color[0] as f32) / 255.0;
            let sg = (color[1] as f32) / 255.0;
            let sb = (color[2] as f32) / 255.0;

            // Destination components (normalized)
            let da = (dst[3] as f32) / 255.0;
            let dr = (dst[0] as f32) / 255.0;
            let dg = (dst[1] as f32) / 255.0;
            let db = (dst[2] as f32) / 255.0;

            // alpha compositing: out = src + dst * (1-src.a)
            let out_a = sa + da * (1.0 - sa);
            // avoid divide-by-zero when blending premultiplied result
            let out_r = (sr * sa + dr * da * (1.0 - sa)) / out_a.max(1e-6);
            let out_g = (sg * sa + dg * da * (1.0 - sa)) / out_a.max(1e-6);
            let out_b = (sb * sa + db * da * (1.0 - sa)) / out_a.max(1e-6);

            dst[0] = (out_r.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[1] = (out_g.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[2] = (out_b.clamp(0.0, 1.0) * 255.0).round() as u8;
            dst[3] = (out_a.clamp(0.0, 1.0) * 255.0).round() as u8;
        });
    }

    // Save PNG with transparency
    image.save(out_path)?;
    Ok(())
}
