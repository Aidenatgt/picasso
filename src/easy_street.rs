use image::{Rgb, Rgba};

pub type RGB = Rgb<u8>;
pub type RGBA = Rgba<u8>;

///`result!($type:ty) -> Result<$type, Box<dyn std::error::Error>>`
///`result!() -> Result<(), Box<dyn std::error::Error>>`
#[macro_export]
macro_rules! result {
    ($type:ty) => {Result<$type, Box<dyn std::error::Error>>};
    () => {Result<(), Box<dyn std::error::Error>>};
}

#[macro_export]
macro_rules! str {
    ($string:expr) => {$string.to_string()};
}

#[cfg(test)]
mod tests {
    #[test]
    fn str_test() {
        let string_a = "Hello there";

        assert_eq!(str!(string_a), String::from(string_a));
    }
}
