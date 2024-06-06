#utility
This is a package that exists simply to make life easier. It just contains macros and functions to streamline the process of working with this program.

# Macros
## result
`result!($type:ty) -> Result<$type, Box<dyn std::error::Error>>`
`result!() -> Result<(), Box<dyn std::error::Error>>`

## str
`str($string:expr) -> $string.to_string()`