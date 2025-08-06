#![allow(unknown_lints)]
#![allow(unexpected_cfgs)]

#[cfg(esp32)]

use anyhow::anyhow;
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::prelude::*;

use std::fs::{read_dir, File};
use std::io::{Read, Seek, Write};

use esp_idf_svc::fs::fatfs::Fatfs;
use esp_idf_svc::hal::gpio::AnyIOPin;
use esp_idf_svc::hal::sd::{spi::SdSpiHostDriver, SdCardConfiguration, SdCardDriver};
use esp_idf_svc::hal::spi::{config::DriverConfig, Dma, SpiDriver};
use esp_idf_svc::io::vfs::MountedFatfs;

use log::info;

use embedded_graphics::{
    mono_font::{ascii::FONT_9X15_BOLD, ascii::FONT_6X10, MonoTextStyle, MonoTextStyleBuilder},
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Alignment, Text},
};
use ssd1306::{prelude::*, I2CDisplayInterface, Ssd1306};
use std::{thread, time::Duration}; // for .kHz()

use embedded_sdmmc::{TimeSource, Timestamp};

mod pages;
use pages::{Pages, Buttons, Fonts};
use pages::home::HomePage;
use pages::load::LoadPage;

//low to high for buttons

#[derive(Default)]
pub struct DummyTimesource();

impl TimeSource for DummyTimesource {
// In theory you could use the RTC of the rp2040 here, if you had
// any external time synchronizing device.
    fn get_timestamp(&self) -> Timestamp {
        Timestamp {
            year_since_1970: 0,
            zero_indexed_month: 0,
            zero_indexed_day: 0,
            hours: 0,
            minutes: 0,
            seconds: 0,
        }
    }
}

fn main() -> anyhow::Result<()> {
    let peripherals = Peripherals::take().unwrap();
    let i2c = peripherals.i2c0;
    let sda = peripherals.pins.gpio23;
    let scl = peripherals.pins.gpio22;

    
    let config = I2cConfig::new().baudrate(400u32.kHz().into());
    let i2c_driver = I2cDriver::new(i2c, sda, scl, &config).map_err(|e| anyhow!("I2C init error: {:?}", e))?;

    let interface = I2CDisplayInterface::new(i2c_driver);
    let mut display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate180).into_buffered_graphics_mode();

    display
        .init()
        .map_err(|e| anyhow!("Display init error: {:?}", e))?;
    display
        .flush()
        .map_err(|e| anyhow!("Flush error: {:?}", e))?;

    let style = MonoTextStyle::new(&FONT_9X15_BOLD, BinaryColor::On);

    let text = "Read Good 2.0";
    let _  = Text::with_alignment(
        text,
        display.bounding_box().center(),
        style,
        Alignment::Center,
    )
    .draw(&mut display);

    display
        .flush()
        .map_err(|e| anyhow!("Final flush error: {:?}", e))?;

    let mut down_button = PinDriver::input(peripherals.pins.gpio16)?;
    let mut right_button = PinDriver::input(peripherals.pins.gpio17)?;
    let mut up_button = PinDriver::input(peripherals.pins.gpio5)?;
    let mut left_button = PinDriver::input(peripherals.pins.gpio18)?;

    let _ = down_button.set_pull(Pull::Up);
    let _ = left_button.set_pull(Pull::Up);
    let _ = right_button.set_pull(Pull::Up);
    let _ = up_button.set_pull(Pull::Up);

    /*
    let spi_bus = Spi::new(
    peripherals.spi2,
    spi::master::Config::default()
        .with_frequency(Rate::from_khz(400))
        .with_mode(spi::Mode::_0),
    )
    .unwrap()
    .with_sck(peripherals.pins.gpio4)
    .with_mosi(peripherals.pins.gpio21)
    .with_miso(peripherals.pins.gpio2)
    .into_async();
    */


    let spi_driver = SpiDriver::new(
        peripherals.spi2,
        peripherals.pins.gpio4,//SCK
        peripherals.pins.gpio21,//MOSI
        Some(peripherals.pins.gpio2),//MISO
        &DriverConfig::default().dma(Dma::Auto(4096)),
    )?;

    let sd_card_driver = SdCardDriver::new_spi(
        SdSpiHostDriver::new(
            spi_driver,
            Some(peripherals.pins.gpio19),//CS
            AnyIOPin::none(),
            AnyIOPin::none(),
            AnyIOPin::none(),
            #[cfg(not(any(
                esp_idf_version_major = "4",
                all(esp_idf_version_major = "5", esp_idf_version_minor = "0"),
                all(esp_idf_version_major = "5", esp_idf_version_minor = "1"),
            )))] // For ESP-IDF v5.2 and later
            None,
        )?,
        &SdCardConfiguration::new(),
    )?;

    // Keep it around or else it will be dropped and unmounted
    let _mounted_fatfs = MountedFatfs::mount(Fatfs::new_sdcard(0, sd_card_driver)?, "/sdcard", 4)?;
   
    let content = b"Hello, world!";

    let mut file = File::create("/sdcard/test.txt")?;

        info!("File {file:?} created");

        file.write_all(content).expect("Write failed");

        info!("File {file:?} written with {content:?}");

        file.seek(std::io::SeekFrom::Start(0)).expect("Seek failed");

        info!("File {file:?} seeked");

    let fonts = Fonts {
        normal: MonoTextStyleBuilder::new()
                .font(&FONT_6X10)
                .text_color(BinaryColor::On)
                .build(),
        highlighted: MonoTextStyleBuilder::new()
                .font(&FONT_6X10)
                .background_color(BinaryColor::On)
                .text_color(BinaryColor::Off)
                .build()
    };

    //CS = 19, MOSI = 21, CLK = 4, MISC = 2

    thread::sleep(Duration::from_millis(3000));
 

    let mut buttons: Buttons; 

    let mut current = Pages::Home;

    let mut home_page = HomePage::new();

    let mut load_page = LoadPage::new();

    loop {

        buttons = Buttons {
            up:    up_button.is_high(),
            down:  down_button.is_high(),
            left:  left_button.is_high(),
            right: right_button.is_high(),
        };
        


        let (page, pause) = match current {
            Pages::Home => home_page.run(&mut display, &mut buttons, &fonts),
            //Read    => screen_read(),
            Pages::Load => load_page.run(&mut display, &mut buttons, &fonts),
            //Options => screen_options()
            _ => (Pages::Home, 1000/65)
        };

        let _ = display.flush();

        if page != current {
            current = page;
            match current { //setup fuction
                Pages::Home => home_page.setup(),
                Pages::Load => load_page.setup(),
                _ => {}
            }
        }

        thread::sleep(Duration::from_millis(pause)); 

    }
}
