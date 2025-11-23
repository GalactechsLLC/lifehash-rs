extern crate core;

use crate::colors::rgb::Color;
pub use crate::lifehash::{from_data, from_digest};
use png::ColorType;
use std::io;
use std::io::Error;

pub mod colors;
mod grids;
pub mod lifehash;
pub mod utils;

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dimensions {
    pub width: usize,
    pub height: usize,
}

#[derive(Copy, Clone, Eq, PartialEq)]
struct Point {
    pub x: usize,
    pub y: usize,
}

trait ColorValues<T> {
    fn color_for_value(value: &T) -> Color;
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Version {
    Version1, // DEPRECATED. Uses HSB gamut. Not CMYK-friendly. Has some minor gradient bugs.
    Version2, // CMYK-friendly gamut. Recommended for most purposes.
    Detailed, // Double resolution. CMYK-friendly gamut gamut.
    Fiducial, // Optimized for generating machine-vision fiducials. High-contrast. CMYK-friendly gamut.
    GrayscaleFiducial, // Optimized for generating machine-vision fiducials. High-contrast.
}
impl From<u8> for Version {
    fn from(version: u8) -> Self {
        match version {
            1 => Version::Version1,
            3 => Version::Detailed,
            4 => Version::Fiducial,
            5 => Version::GrayscaleFiducial,
            _ => Version::Version2,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum Pattern {
    Snowflake, // Mirror around central axes.
    Pinwheel,  // Rotate around center.
    Fiducial,  // Identity.
}

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub channels: usize,
    pub pixels: Vec<u8>,
}

pub fn encode_image<W: io::Write>(bitmap: &Image, writer: &mut W) -> Result<(), Error> {
    let mut png = png::Encoder::new(writer, bitmap.width as u32, bitmap.height as u32);
    if bitmap.channels == 4 {
        png.set_color(ColorType::Rgba);
    } else {
        //Default to RGB if no Alpha, Grayscale uses 3 Channels
        png.set_color(ColorType::Rgb);
    }
    let mut writer = png.write_header()?;
    writer.write_image_data(&bitmap.pixels)?;
    Ok(writer.finish()?)
}
