#![no_std]
#![no_main]

mod app;
mod board;
mod facts;
mod framebuffer;
mod render;

use app::App;
use board::Board;
use esp_hal::{clock::CpuClock, delay::Delay, main};
use panic_halt as _;

const FRAME_TIME_MS: u32 = 8;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let cfg = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let p = esp_hal::init(cfg);
    let mut delay = Delay::new();

    let mut board = Board::new(
        p.SPI2, p.GPIO10, p.GPIO11, p.GPIO8, p.GPIO9, p.GPIO14, p.GPIO2, p.I2C0, p.GPIO6, p.GPIO7,
        p.GPIO13, p.GPIO5, &mut delay,
    );
    let framebuffer = framebuffer::take();
    let _ = board.display_mut().clear_fit();
    board.present(framebuffer);

    let mut app = App::new();

    loop {
        let touched = board.poll_touch();
        app.update(touched);
        render::draw(framebuffer, &app.view());
        board.present(framebuffer);
        delay.delay_millis(FRAME_TIME_MS);
    }
}
