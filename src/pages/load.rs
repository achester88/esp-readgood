use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Alignment, Text},
};

use crate::Buttons;
use crate::pages::{Pages, Fonts};

pub struct LoadPage {
    selected: usize,
    cooldown: u16,
    options: [String; 3],
}

impl LoadPage {

    pub fn new () -> Self {
        LoadPage {
            selected: 0,
            cooldown: 0,
            options: [
                String::from("Shakersphere"),
                String::from("A tale of two citys"),
                String::from("More..."),
            ],
        }
    }

    pub fn setup (&mut self) {
        self.selected = 0;
        self.cooldown = 0;
    }

    pub fn run<D>(&mut self, display: &mut D, buttons: &mut Buttons, fonts: &Fonts) -> (Pages, u64) 
    where 
        D: DrawTarget<Color = BinaryColor>,
    {

       let _ = display.clear(BinaryColor::Off);
        
        for (i, text) in self.options.iter().enumerate() {

            let _ = Text::with_alignment(
            text,
            display.bounding_box().center() + Point::new(0, (12 * i as i32) - 5),
            if i == self.selected { fonts.highlighted } else {fonts.normal},
            Alignment::Center,
            )
            .draw(display);

        }

        if buttons.down && self.cooldown == 0 && self.selected < self.options.len()-1 {
            self.selected += 1;
            self.cooldown = 4;
        }

        if buttons.up && self.cooldown == 0 && self.selected > 0 {
            self.selected -= 1;
            self.cooldown = 4;
        }

        if buttons.right && self.cooldown == 0 {
            return (Pages::Load, 0);
        }

            if self.cooldown > 0 {
                self.cooldown -= 1;
            }

        
        (Pages::Load, 1000/65)
    }
}
