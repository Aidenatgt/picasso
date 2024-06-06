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
