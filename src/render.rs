use embedded_graphics::{
    mono_font::{
        ascii::{FONT_6X10, FONT_7X14_BOLD},
        MonoFont, MonoTextStyle,
    },
    pixelcolor::{raw::RawU16, Rgb565},
    prelude::*,
    text::{Alignment, Baseline, Text, TextStyleBuilder},
};
use micromath::F32Ext;

use crate::{
    app::View,
    facts::{FactFont, WrappedFact},
    framebuffer::{self, Canvas},
};

const SCREEN_SIZE: i32 = framebuffer::WIDTH as i32;
const CENTER: i32 = SCREEN_SIZE / 2;
const SAFE_TEXT_TOP: i32 = 42;
const SAFE_TEXT_HEIGHT: i32 = 156;
const IDLE_EXTENT: i32 = 26;
const DITHER_4X4: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

pub fn draw(framebuffer: &mut [u16; framebuffer::PIXELS], view: &View<'_>) {
    let mut canvas = Canvas::new(framebuffer);
    canvas.clear();
    draw_idle_blob(&mut canvas, view.tick, view.orbit_intensity);

    if let Some(fact) = view.fact {
        if view.focus > 0 {
            draw_focus_halo(&mut canvas, view.ring_radius, view.focus);
            draw_focus_ring(&mut canvas, view.ring_radius, view.focus);
            let _ = draw_fact(&mut canvas, fact, view.focus, view.text_sink);
        }
    }
}

fn draw_focus_halo(canvas: &mut Canvas<'_>, radius: i32, focus: u8) {
    let halo_radius = (radius - 12).max(16);
    let halo = gray_raw(6 + (focus / 12));
    canvas.fill_circle(CENTER, CENTER, halo_radius, halo);
}

fn draw_focus_ring(canvas: &mut Canvas<'_>, radius: i32, focus: u8) {
    let thickness = if focus > 180 { 3 } else { 2 };
    let ring = gray_raw(48 + (focus / 2));
    canvas.stroke_circle(CENTER, CENTER, radius, thickness, ring);
}

fn draw_idle_blob(canvas: &mut Canvas<'_>, tick: u32, intensity: u8) {
    let time = tick as f32 * 0.043;
    let pulse = 0.5 + (0.5 * (time * 0.7).sin());
    let edge_threshold = 1.34 - (pulse * 0.10);
    let core_threshold = edge_threshold + 0.38;
    let edge_color = gray_raw(8 + ((u16::from(intensity) * 22) / 255) as u8);
    let core_color = gray_raw(22 + ((u16::from(intensity) * 46) / 255) as u8);

    let blobs = [
        (
            (time * 0.9).cos() * 6.0,
            (time * 1.2).sin() * 5.0,
            14.0 + (pulse * 2.0),
        ),
        (
            (time * 1.3 + 1.1).sin() * 8.0,
            (time * 0.8 + 0.4).cos() * 6.0,
            11.5 + (pulse * 2.5),
        ),
        (
            (time * 0.6 + 2.3).cos() * 5.0,
            (time * 1.5 + 1.8).sin() * 7.0,
            9.5 + (pulse * 1.5),
        ),
    ];

    for y in -IDLE_EXTENT..=IDLE_EXTENT {
        for x in -IDLE_EXTENT..=IDLE_EXTENT {
            let xf = x as f32;
            let yf = y as f32;
            let mut field = 0.0;

            for (cx, cy, radius) in blobs {
                let dx = xf - cx;
                let dy = yf - cy;
                field += (radius * radius) / ((dx * dx) + (dy * dy) + 18.0);
            }

            let radial_falloff = ((x * x + y * y) as f32) / ((IDLE_EXTENT * IDLE_EXTENT) as f32);
            field -= radial_falloff * 0.42;

            let dither = DITHER_4X4[(y as usize) & 0x03][(x as usize) & 0x03] as f32 / 16.0;

            if field > core_threshold {
                canvas.set_pixel_raw(CENTER + x, CENTER + y, core_color);
            } else if field > edge_threshold + ((dither - 0.5) * 0.16) {
                canvas.set_pixel_raw(CENTER + x, CENTER + y, edge_color);
            }
        }
    }

    canvas.stroke_circle(CENTER, CENTER, 113, 1, gray_raw(14));
}

fn draw_fact(
    canvas: &mut Canvas<'_>,
    fact: &WrappedFact,
    focus: u8,
    sink: i32,
) -> Result<(), core::convert::Infallible> {
    match fact.font {
        FactFont::Regular => draw_lines(canvas, fact, &FONT_7X14_BOLD, 16, focus, sink),
        FactFont::Small => draw_lines(canvas, fact, &FONT_6X10, 12, focus, sink),
    }
}

fn draw_lines(
    canvas: &mut Canvas<'_>,
    fact: &WrappedFact,
    font: &MonoFont<'_>,
    line_height: i32,
    focus: u8,
    sink: i32,
) -> Result<(), core::convert::Infallible> {
    let shadow_offset = if focus > 210 { 1 } else { 2 };
    let shadow = gray(20 + (focus / 16));
    let main = gray(64 + ((u16::from(focus) * 191) / 255) as u8);
    let text_style = MonoTextStyle::new(font, main);
    let shadow_style = MonoTextStyle::new(font, shadow);
    let line_count = fact.lines.len() as i32;
    let total_height = line_count * line_height;
    let mut y = SAFE_TEXT_TOP + ((SAFE_TEXT_HEIGHT - total_height) / 2) + sink;

    for line in fact.lines.iter() {
        let center = Point::new(CENTER, y);
        Text::with_text_style(
            line,
            center + Point::new(0, shadow_offset),
            shadow_style,
            text_layout(),
        )
        .draw(canvas)?;
        Text::with_text_style(line, center, text_style, text_layout()).draw(canvas)?;
        y += line_height;
    }

    Ok(())
}

fn gray(level: u8) -> Rgb565 {
    let r = (u16::from(level) * 31 / 255) as u8;
    let g = (u16::from(level) * 63 / 255) as u8;
    let b = r;
    Rgb565::new(r, g, b)
}

fn gray_raw(level: u8) -> u16 {
    RawU16::from(gray(level)).into_inner()
}

fn text_layout() -> embedded_graphics::text::TextStyle {
    TextStyleBuilder::new()
        .alignment(Alignment::Center)
        .baseline(Baseline::Top)
        .build()
}
