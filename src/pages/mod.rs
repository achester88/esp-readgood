use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;

pub mod home;
pub mod load;
pub mod options;
pub mod read;
pub mod loader;

#[derive(PartialEq)]
pub enum Pages {
    Home,
    Read,
    Load,
    Options
}

pub struct Buttons {
   pub up:    bool,
   pub down:  bool,
   pub left:  bool,
   pub right: bool
}

pub struct Fonts<'a> {
    pub normal: MonoTextStyle<'a, BinaryColor>,
    pub highlighted: MonoTextStyle<'a, BinaryColor>,
    pub small_normal: MonoTextStyle<'a, BinaryColor>,
    pub small_highlighted: MonoTextStyle<'a, BinaryColor>,
}
