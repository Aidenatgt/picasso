use std::{fs, str::Chars};

use crate::result;
use font_kit::{family_name, properties::Properties, source::SystemSource};
use lazy_static::lazy_static;
use rusttype::{point, Font, Glyph, PositionedGlyph, Scale, ScaledGlyph};

lazy_static! {
    static ref CHARACTERS: Vec<char> = {
        let characters: Vec<char> = (32..126)
            .filter_map(|s| char::from_u32(s as u32))
            .collect::<Vec<char>>();

        characters
    };
}

pub fn get_font() -> result!(Vec<u8>) {
    let handle = SystemSource::new().select_best_match(
        &[
            family_name::FamilyName::Title("FiraCodeNerdFontMono".into()),
            family_name::FamilyName::Monospace,
        ],
        &Properties::new(),
    )?;

    let path = match handle {
        font_kit::handle::Handle::Path { path, .. } => path,
        font_kit::handle::Handle::Memory { bytes, .. } => {
            return Ok(bytes.to_vec());
        }
    };
    println!("{:?}", path);
    Ok(fs::read(path)?)
}

fn get_font_densities(
    font_bytes: &[u8],
    characters: &[char],
    pixel_size: f32,
) -> result!((Vec<DenseChar>, f32)) {
    let mut result: Vec<DenseChar> = Vec::with_capacity(characters.len());

    let font = Font::try_from_bytes(font_bytes).ok_or("Font unable to be extracted from bytes")?;
    let scale = Scale::uniform(pixel_size);
    let v_metrics = font.v_metrics(scale);
    let em_height_px = (v_metrics.ascent - v_metrics.descent).max(1.0);

    'outer: for character in characters {
        let scaled: ScaledGlyph = font.glyph(character.clone()).scaled(scale);

        let advance_px = scaled.h_metrics().advance_width.max(1.0);

        let glyph = scaled.positioned(point(0.0, v_metrics.ascent));

        let bb = match glyph.pixel_bounding_box() {
            Some(r) => r,
            None => {
                result.push(DenseChar {
                    character: character.clone(),
                    density: 0.0,
                });
                continue 'outer;
            }
        };

        let width: usize = (bb.max.x - bb.min.x) as usize;
        let height: usize = (bb.max.y - bb.min.y) as usize;

        let mut coverage = vec![0f32; height * width];

        glyph.draw(|gx, gy, v| {
            let bx = (gx as usize);
            let by = (gy as usize);
            if bx >= 0 && by >= 0 && (bx as usize) < width && (by as usize) < height {
                let idx = (by as usize) * width + (bx as usize);
                coverage[idx] += v as f32;
            }
        });

        let sum_cov: f32 = coverage.into_iter().sum();
        let density = sum_cov / ((advance_px * em_height_px) as f32);

        result.push(DenseChar {
            character: character.clone(),
            density,
        });
    }
    let scaled: ScaledGlyph = font.glyph(' ').scaled(scale);

    let advance_px = scaled.h_metrics().advance_width.max(1.0);
    Ok((result, advance_px as f32 / em_height_px as f32))
}

#[derive(Debug, Clone)]
pub struct DenseChar {
    pub character: char,
    pub density: f32,
}

#[derive(Debug, Clone)]
pub struct AsciiTable {
    characters: Vec<DenseChar>,
    glyph_aspect_ratio: f32,
}

impl AsciiTable {
    fn add(&mut self, character: DenseChar) {
        for i in (0..self.characters.len()) {
            if self.characters.get(i).unwrap().density > character.density {
                self.characters.insert(i - 1, character.clone());
                return ();
            }

            self.characters.push(character.clone());
        }
    }

    pub fn lookup(&self, density: f32) -> Option<char> {
        fn recursive_step(
            table: &AsciiTable,
            target: f32,
            lower: usize,
            upper: usize,
        ) -> Option<char> {
            let lower_density: f32 = table.characters.get(lower)?.density;
            let upper_density: f32 = table.characters.get(upper)?.density;

            let range: usize = upper - lower;
            let density_range: f32 = upper_density - lower_density;

            let i: usize = (lower as f32 + range as f32 * (target * density_range)) as usize;

            let density_i: f32 = table.characters.get(i)?.density;

            if range > 2 {
                if density_i > target {
                    recursive_step(&table, target, lower, i)
                } else if density_i < target {
                    recursive_step(&table, target, i + 1, upper)
                } else {
                    Some(table.characters.get(i)?.character)
                }
            } else {
                if (lower_density - target).abs() > (upper_density - target).abs() {
                    Some(table.characters.get(upper)?.character)
                } else {
                    Some(table.characters.get(lower)?.character)
                }
            }
        }

        recursive_step(&self, density, 0, self.characters.len() - 1)
    }

    pub fn max(&self) -> f32 {
        self.characters.last().unwrap().density
    }

    pub fn min(&self) -> f32 {
        self.characters.first().unwrap().density
    }

    pub fn new(characters: Option<&[char]>, pixel_size: f32) -> AsciiTable {
        let mut dense_chars = get_font_densities(
            &get_font().unwrap(),
            characters.unwrap_or(&CHARACTERS),
            pixel_size,
        )
        .unwrap();

        dense_chars
            .0
            .sort_by(|a, b| a.density.partial_cmp(&b.density).unwrap());
        AsciiTable {
            characters: dense_chars.0,
            glyph_aspect_ratio: dense_chars.1,
        }
    }

    pub fn get_ar(&self) -> f32 {
        self.glyph_aspect_ratio
    }
}
