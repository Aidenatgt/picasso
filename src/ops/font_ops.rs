//TODO:
// * read font -static
// * get the density of each character -static
// * lookup character using density as key (finds closest) -pub fn

// Define types:
// * Character with density
// * Lookup structure to find a character

pub struct DenseChar {
    character:char,
    density:f32,
}

// static block (lazy_static)
// ASCII_TABLE: the lookup structure

// lookup fn (uses static table)
