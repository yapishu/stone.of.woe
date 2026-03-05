use cst816s::CST816S;
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use esp_hal::{
    delay::Delay,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    i2c::master::{Config as I2cConfig, I2c},
    peripherals::{
        GPIO10, GPIO11, GPIO13, GPIO14, GPIO2, GPIO5, GPIO6, GPIO7, GPIO8, GPIO9, I2C0, SPI2,
    },
    spi::{
        master::{Config as SpiConfig, Spi},
        Mode,
    },
    time::Rate,
    Blocking,
};
use gc9a01::{
    prelude::{DisplayConfiguration, DisplayResolution240x240, DisplayRotation},
    Gc9a01, SPIDisplayInterface,
};

use crate::framebuffer;

pub type DisplaySpi<'d> = ExclusiveDevice<Spi<'d, Blocking>, Output<'d>, NoDelay>;
pub type DisplayInterface<'d> = gc9a01::prelude::SPIInterface<DisplaySpi<'d>, Output<'d>>;
pub type Display<'d> =
    Gc9a01<DisplayInterface<'d>, DisplayResolution240x240, gc9a01::mode::BasicMode>;
pub type Touch<'d> = CST816S<I2c<'d, Blocking>, Input<'d>, Output<'d>>;

pub struct Board<'d> {
    display: Display<'d>,
    touch: Touch<'d>,
    _backlight: Output<'d>,
}

impl<'d> Board<'d> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        spi: SPI2<'d>,
        sclk: GPIO10<'d>,
        mosi: GPIO11<'d>,
        dc: GPIO8<'d>,
        cs: GPIO9<'d>,
        rst: GPIO14<'d>,
        backlight: GPIO2<'d>,
        i2c: I2C0<'d>,
        touch_sda: GPIO6<'d>,
        touch_scl: GPIO7<'d>,
        touch_reset: GPIO13<'d>,
        touch_int: GPIO5<'d>,
        delay: &mut Delay,
    ) -> Self {
        let spi_cfg = SpiConfig::default()
            .with_frequency(Rate::from_mhz(40))
            .with_mode(Mode::_0);
        let spi = Spi::new(spi, spi_cfg)
            .expect("display spi")
            .with_sck(sclk)
            .with_mosi(mosi);

        let dc = Output::new(dc, Level::Low, OutputConfig::default());
        let cs = Output::new(cs, Level::High, OutputConfig::default());
        let mut rst = Output::new(rst, Level::High, OutputConfig::default());
        let mut backlight = Output::new(backlight, Level::Low, OutputConfig::default());

        let spi_device = ExclusiveDevice::new_no_delay(spi, cs);
        let interface = SPIDisplayInterface::new(spi_device, dc);
        let mut display = Gc9a01::new(
            interface,
            DisplayResolution240x240,
            DisplayRotation::Rotate180,
        );
        display.reset(&mut rst, delay).expect("display reset");
        display.init(delay).expect("display init");
        backlight.set_high();

        let i2c_cfg = I2cConfig::default().with_frequency(Rate::from_khz(400));
        let i2c = I2c::new(i2c, i2c_cfg)
            .expect("touch i2c")
            .with_scl(touch_scl)
            .with_sda(touch_sda);

        let touch_int_cfg = InputConfig::default().with_pull(Pull::Up);
        let touch_int = Input::new(touch_int, touch_int_cfg);
        let touch_reset = Output::new(touch_reset, Level::High, OutputConfig::default());

        let mut touch = CST816S::new(i2c, touch_int, touch_reset);
        touch.setup(delay).expect("touch setup");

        Self {
            display,
            touch,
            _backlight: backlight,
        }
    }

    pub fn display_mut(&mut self) -> &mut Display<'d> {
        &mut self.display
    }

    pub fn present(&mut self, frame: &[u16; framebuffer::PIXELS]) {
        let _ = self.display.set_draw_area((0, 0), (239, 239));
        let _ = self.display.set_write_mode();
        let _ = self.display.draw_buffer(frame);
    }

    pub fn poll_touch(&mut self) -> bool {
        self.touch
            .read_one_touch_event(true)
            .map(|event| {
                event.action != 1
                    && (0..framebuffer::WIDTH as i32).contains(&event.x)
                    && (0..framebuffer::HEIGHT as i32).contains(&event.y)
            })
            .unwrap_or(false)
    }
}
