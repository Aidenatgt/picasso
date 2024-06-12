use image::{DynamicImage, GenericImageView};

use crate::result;

use super::Dim;

pub fn resize_for_ascii(img:&mut DynamicImage, dimensions: Dim) -> result!() {
    let cur_dim = img.dimensions();
    *img = dbg!(img.resize(dimensions.0, dimensions.1, image::imageops::FilterType::Nearest))
        .resize_exact(cur_dim.0 * 2, cur_dim.1, image::imageops::FilterType::Nearest);

    Ok(())
}

#[cfg(test)]
mod test {
    use image::{DynamicImage, GenericImageView, RgbImage};

    use super::resize_for_ascii;


    #[test]
    fn image_resize() {
        let og_img = DynamicImage::new(2, 2, image::ColorType::Rgb8);
        let mut new_img = og_img.clone();

        let _ = resize_for_ascii(&mut new_img, crate::ops::Dim(3, 2));

        assert_eq!(new_img.dimensions(), (4, 2));
    }
}
