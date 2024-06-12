use std::path::Path;

use image::{open, DynamicImage};

use crate::result;


pub fn read_image<P: AsRef<Path>>(path:P) -> result!(DynamicImage) {
    let img = open(path)?;

    Ok(img)
}

#[cfg(test)]
mod test {
    use std::fs;

    use crate::ops::{image_ops::resize_for_ascii, Dim};

    use super::read_image;

    #[test]
    fn read_write_image() {
        let mut img = read_image("tiger_wallpaper.png").unwrap();

        resize_for_ascii(&mut img, Dim(20, 20)).unwrap();

        img.save("test_result.png").unwrap();
        fs::remove_file("test_result.png").unwrap();
    }
}
