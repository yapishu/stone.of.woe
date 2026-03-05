use core::{cell::UnsafeCell, convert::Infallible};

use embedded_graphics::{
    draw_target::DrawTarget,
    geometry::{OriginDimensions, Size},
    pixelcolor::{raw::RawU16, Rgb565},
    prelude::RawData,
    Pixel,
};

pub const WIDTH: usize = 240;
pub const HEIGHT: usize = 240;
pub const PIXELS: usize = WIDTH * HEIGHT;

type FrameBuffer = [u16; PIXELS];

struct FrameStorage(UnsafeCell<FrameBuffer>);

unsafe impl Sync for FrameStorage {}

static FRAMEBUFFER: FrameStorage = FrameStorage(UnsafeCell::new([0; PIXELS]));

pub fn take() -> &'static mut FrameBuffer {
    unsafe { &mut *FRAMEBUFFER.0.get() }
}

pub struct Canvas<'a> {
    pixels: &'a mut FrameBuffer,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut FrameBuffer) -> Self {
        Self { pixels }
    }

    pub fn clear(&mut self) {
        self.pixels.fill(0);
    }

    pub fn set_pixel_raw(&mut self, x: i32, y: i32, color: u16) {
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return;
        }

        let index = (y as usize * WIDTH) + x as usize;
        self.pixels[index] = color;
    }

    pub fn fill_circle(&mut self, cx: i32, cy: i32, radius: i32, color: u16) {
        if radius <= 0 {
            return;
        }

        let radius_sq = radius * radius;
        for y in -radius..=radius {
            let yy = y * y;
            for x in -radius..=radius {
                if (x * x) + yy <= radius_sq {
                    self.set_pixel_raw(cx + x, cy + y, color);
                }
            }
        }
    }

    pub fn stroke_circle(&mut self, cx: i32, cy: i32, radius: i32, thickness: i32, color: u16) {
        if radius <= 0 || thickness <= 0 {
            return;
        }

        let outer = radius;
        let inner = (radius - thickness).max(0);
        let outer_sq = outer * outer;
        let inner_sq = inner * inner;

        for y in -outer..=outer {
            let yy = y * y;
            for x in -outer..=outer {
                let dist_sq = (x * x) + yy;
                if dist_sq <= outer_sq && dist_sq >= inner_sq {
                    self.set_pixel_raw(cx + x, cy + y, color);
                }
            }
        }
    }
}

impl DrawTarget for Canvas<'_> {
    type Color = Rgb565;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(point, color) in pixels {
            let raw = RawU16::from(color).into_inner();
            self.set_pixel_raw(point.x, point.y, raw);
        }

        Ok(())
    }
}

impl OriginDimensions for Canvas<'_> {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}
