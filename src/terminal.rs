use crate::easy_street::RGB;

///Represents a colored character.
pub struct TermChar {
    chr: char,
    color: RGB,
    bg: Option<RGB>,
}

impl TermChar {
    ///Create a new `Character`
    ///`color` is the color of the character itself
    ///`bg` is the background color when it is a `Some` value,
    ///and transparent when it is a `None` value.
    pub fn new(chr: char, color: RGB, bg: Option<RGB>) -> Self {
        Self { chr, color, bg }
    }

    pub fn get_char(&self) -> char {
        self.chr
    }

    pub fn get_color(&self) -> RGB {
        self.color
    }

    pub fn get_bg(&self) -> Option<RGB> {
        self.bg
    }
}

#[cfg(test)]
mod test {}
