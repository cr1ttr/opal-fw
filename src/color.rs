/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - color.rs                                                \*/
/*\==========================================================================\*/
/*\                                                                          \*/
/*\  Copyright (c) 2026 Isabelle Hall                                        \*/
/*\                                                                          \*/
/*\  Permission is hereby granted, free of charge, to any person obtaining   \*/
/*\  a copy of this software and associated documentation files (the         \*/
/*\  "Software"), to deal in the Software without restriction, including     \*/
/*\  without limitation the rights to use, copy, modify, merge, publish,     \*/
/*\  distribute, sublicense, and/or sell copies of the Software, and to      \*/
/*\  permit persons to whom the Software is furnished to do so, subject to   \*/
/*\  the following conditions:                                               \*/
/*\                                                                          \*/
/*\  The above copyright notice and this permission notice shall be          \*/
/*\  included in all copies or substantial portions of the Software.         \*/
/*\                                                                          \*/
/*\  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,         \*/
/*\  EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF      \*/
/*\  MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  \*/
/*\  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY    \*/
/*\  CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,    \*/
/*\  TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE       \*/
/*\  SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                  \*/
/*\                                                                          \*/
/*\--------------------------------------------------------------------------\*/

use std::num::ParseIntError;

use bytemuck::{Pod, Zeroable};
use thiserror::Error;

use crate::math::inv_lerp;


/// A struct for representing color - normalized RGB. 
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32
}

impl Color {
    pub const ALICE_BLUE          : Self = Self { r: 0.94, g: 0.97, b: 1.00 };
    pub const ANTIQUE_WHITE       : Self = Self { r: 0.98, g: 0.92, b: 0.84 };
    pub const AQUA                : Self = Self { r: 0.00, g: 1.00, b: 1.00 };
    pub const AZURE               : Self = Self { r: 0.94, g: 1.00, b: 1.00 };
    pub const BEIGE               : Self = Self { r: 0.96, g: 0.96, b: 0.86 };
    pub const BLACK               : Self = Self { r: 0.00, g: 0.00, b: 0.00 };
    pub const BLANCHED_ALMOND     : Self = Self { r: 1.00, g: 0.92, b: 0.80 };
    pub const BLUE                : Self = Self { r: 0.00, g: 0.00, b: 1.00 };
    pub const BLUE_VIOLET         : Self = Self { r: 0.54, g: 0.17, b: 0.89 };
    pub const BROWN               : Self = Self { r: 0.65, g: 0.16, b: 0.16 };
    pub const BURLYWOOD           : Self = Self { r: 0.87, g: 0.72, b: 0.53 };
    pub const CADET_BLUE          : Self = Self { r: 0.37, g: 0.62, b: 0.63 };
    pub const CHARTREUSE          : Self = Self { r: 0.50, g: 1.00, b: 0.00 };
    pub const CHOCOLATE           : Self = Self { r: 0.82, g: 0.41, b: 0.12 };
    pub const CORAL               : Self = Self { r: 1.00, g: 0.50, b: 0.31 };
    pub const CORNFLOWER_BLUE     : Self = Self { r: 0.39, g: 0.58, b: 0.93 };
    pub const CORNSILK            : Self = Self { r: 1.00, g: 0.97, b: 0.86 };
    pub const CRIMSON             : Self = Self { r: 0.86, g: 0.08, b: 0.24 };
    pub const CYAN                : Self = Self { r: 0.00, g: 1.00, b: 1.00 };
    pub const DARK_BLUE           : Self = Self { r: 0.00, g: 0.00, b: 0.55 };
    pub const DARK_CYAN           : Self = Self { r: 0.00, g: 0.55, b: 0.55 };
    pub const DARK_GOLDENROD      : Self = Self { r: 0.72, g: 0.53, b: 0.04 };
    pub const DARK_GRAY           : Self = Self { r: 0.66, g: 0.66, b: 0.66 };
    pub const DARK_GREY           : Self = Self { r: 0.66, g: 0.66, b: 0.66 };
    pub const DARK_GREEN          : Self = Self { r: 0.00, g: 0.39, b: 0.00 };
    pub const DARK_KHAKI          : Self = Self { r: 0.74, g: 0.72, b: 0.42 };
    pub const DARK_MAGENTA        : Self = Self { r: 0.55, g: 0.00, b: 0.55 };
    pub const DARK_OLIVE_GREEN    : Self = Self { r: 0.33, g: 0.42, b: 0.18 };
    pub const DARK_ORANGE         : Self = Self { r: 1.00, g: 0.55, b: 0.00 };
    pub const DARK_ORCHID         : Self = Self { r: 0.60, g: 0.20, b: 0.80 };
    pub const DARK_RED            : Self = Self { r: 0.55, g: 0.00, b: 0.00 };
    pub const DARK_SALMON         : Self = Self { r: 0.91, g: 0.59, b: 0.48 };
    pub const DARK_SEA_GREEN      : Self = Self { r: 0.56, g: 0.74, b: 0.56 };
    pub const DARK_SLATE_BLUE     : Self = Self { r: 0.28, g: 0.24, b: 0.55 };
    pub const DARK_SLATE_GRAY     : Self = Self { r: 0.18, g: 0.31, b: 0.31 };
    pub const DARK_SLATE_GREY     : Self = Self { r: 0.18, g: 0.31, b: 0.31 };
    pub const DARK_TURQUOISE      : Self = Self { r: 0.00, g: 0.81, b: 0.82 };
    pub const DARK_VIOLET         : Self = Self { r: 0.58, g: 0.00, b: 0.83 };
    pub const DEEP_PINK           : Self = Self { r: 1.00, g: 0.08, b: 0.58 };
    pub const DEEP_SKY_BLUE       : Self = Self { r: 0.00, g: 0.75, b: 1.00 };
    pub const DIM_GRAY            : Self = Self { r: 0.41, g: 0.41, b: 0.41 };
    pub const DIM_GREY            : Self = Self { r: 0.41, g: 0.41, b: 0.41 };
    pub const DODGER_BLUE         : Self = Self { r: 0.12, g: 0.56, b: 1.00 };
    pub const FIREBRICK           : Self = Self { r: 0.70, g: 0.13, b: 0.13 };
    pub const FLORAL_WHITE        : Self = Self { r: 1.00, g: 0.98, b: 0.94 };
    pub const FOREST_GREEN        : Self = Self { r: 0.13, g: 0.55, b: 0.13 };
    pub const FUCHSIA             : Self = Self { r: 1.00, g: 0.00, b: 1.00 };
    pub const GAINSBORO           : Self = Self { r: 0.86, g: 0.86, b: 0.86 };
    pub const GHOST_WHITE         : Self = Self { r: 0.97, g: 0.97, b: 1.00 };
    pub const GOLD                : Self = Self { r: 1.00, g: 0.84, b: 0.00 };
    pub const GOLDENROD           : Self = Self { r: 0.85, g: 0.65, b: 0.13 };
    pub const GRAY                : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    pub const GREY                : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    pub const GREEN               : Self = Self { r: 0.00, g: 1.00, b: 0.00 };
    pub const GREEN_YELLOW        : Self = Self { r: 0.68, g: 1.00, b: 0.18 };
    pub const HONEYDEW            : Self = Self { r: 0.94, g: 1.00, b: 0.94 };
    pub const HOT_PINK            : Self = Self { r: 1.00, g: 0.41, b: 0.61 };
    pub const INDIAN_RED          : Self = Self { r: 0.80, g: 0.36, b: 0.36 };
    pub const INDIGO              : Self = Self { r: 0.29, g: 0.00, b: 0.51 };
    pub const IVORY               : Self = Self { r: 1.00, g: 1.00, b: 0.94 };
    pub const KHAKI               : Self = Self { r: 0.94, g: 0.90, b: 0.55 };
    pub const LAVENDER            : Self = Self { r: 0.90, g: 0.90, b: 0.98 };
    pub const LAVENDER_BLUSH      : Self = Self { r: 1.00, g: 0.94, b: 0.96 };
    pub const LAWN_GREEN          : Self = Self { r: 0.49, g: 0.99, b: 0.00 };
    pub const LEMON_CHIFFON       : Self = Self { r: 1.00, g: 0.98, b: 0.80 };
    pub const LIGHT_BLUE          : Self = Self { r: 0.68, g: 0.85, b: 0.90 };
    pub const LIGHT_CORAL         : Self = Self { r: 0.94, g: 0.50, b: 0.50 };
    pub const LIGHT_CYAN          : Self = Self { r: 0.88, g: 1.00, b: 1.00 };
    pub const LIGHT_GOLDENROD     : Self = Self { r: 0.98, g: 0.98, b: 0.82 };
    pub const LIGHT_GRAY          : Self = Self { r: 0.83, g: 0.83, b: 0.83 };
    pub const LIGHT_GREY          : Self = Self { r: 0.83, g: 0.83, b: 0.83 };
    pub const LIGHT_GREEN         : Self = Self { r: 0.56, g: 0.93, b: 0.56 };
    pub const LIGHT_PINK          : Self = Self { r: 1.00, g: 0.71, b: 0.76 };
    pub const LIGHT_SALMON        : Self = Self { r: 1.00, g: 0.63, b: 0.48 };
    pub const LIGHT_SEA_GREEN     : Self = Self { r: 0.13, g: 0.70, b: 0.67 };
    pub const LIGHT_SKY_BLUE      : Self = Self { r: 0.53, g: 0.81, b: 0.98 };
    pub const LIGHT_SLATE_GRAY    : Self = Self { r: 0.47, g: 0.53, b: 0.60 };
    pub const LIGHT_SLATE_GREY    : Self = Self { r: 0.47, g: 0.53, b: 0.60 };
    pub const LIGHT_STEEL_BLUE    : Self = Self { r: 0.69, g: 0.77, b: 0.87 };
    pub const LIGHT_YELLOW        : Self = Self { r: 1.00, g: 1.00, b: 0.94 };
    pub const LIME                : Self = Self { r: 0.00, g: 1.00, b: 0.00 };
    pub const LIME_GREEN          : Self = Self { r: 0.20, g: 0.80, b: 0.20 };
    pub const LINEN               : Self = Self { r: 0.98, g: 0.94, b: 0.90 };
    pub const MAGENTA             : Self = Self { r: 1.00, g: 0.00, b: 1.00 };
    pub const MAROON              : Self = Self { r: 0.69, g: 0.19, b: 0.38 };
    pub const MEDIUM_AQUAMARINE   : Self = Self { r: 0.40, g: 0.80, b: 0.67 };
    pub const MEDIUM_BLUE         : Self = Self { r: 0.00, g: 0.00, b: 0.80 };
    pub const MEDIUM_ORCHID       : Self = Self { r: 0.73, g: 0.33, b: 0.83 };
    pub const MEDIUM_PURPLE       : Self = Self { r: 0.58, g: 0.44, b: 0.86 };
    pub const MEDIUM_SEA_GREEN    : Self = Self { r: 0.24, g: 0.70, b: 0.44 };
    pub const MEDIUM_SLATE_BLUE   : Self = Self { r: 0.48, g: 0.41, b: 0.93 };
    pub const MEDIUM_SPRING_GREEN : Self = Self { r: 0.00, g: 0.98, b: 0.60 };
    pub const MEDIUM_TURQUOISE    : Self = Self { r: 0.28, g: 0.82, b: 0.80 };
    pub const MEDIUM_VIOLET_RED   : Self = Self { r: 0.78, g: 0.08, b: 0.52 };
    pub const MIDNIGHT_BLUE       : Self = Self { r: 0.10, g: 0.10, b: 0.44 };
    pub const MINT_CREAM          : Self = Self { r: 0.96, g: 1.00, b: 0.98 };
    pub const MISTY_ROSE          : Self = Self { r: 1.00, g: 0.89, b: 0.88 };
    pub const MOCCASIN            : Self = Self { r: 1.00, g: 0.89, b: 0.71 };
    pub const NAVAJO_WHITE        : Self = Self { r: 1.00, g: 0.87, b: 0.68 };
    pub const NAVY                : Self = Self { r: 0.00, g: 0.00, b: 0.50 };
    pub const NAVY_BLUE           : Self = Self { r: 0.00, g: 0.00, b: 0.50 };
    pub const OLD_LACE            : Self = Self { r: 0.99, g: 0.96, b: 0.90 };
    pub const OLIVE               : Self = Self { r: 0.50, g: 0.50, b: 0.00 };
    pub const OLIVE_DRAB          : Self = Self { r: 0.42, g: 0.56, b: 0.14 };
    pub const ORANGE              : Self = Self { r: 1.00, g: 0.65, b: 0.00 };
    pub const ORANGE_RED          : Self = Self { r: 1.00, g: 0.27, b: 0.00 };
    pub const ORCHID              : Self = Self { r: 0.85, g: 0.44, b: 0.84 };
    pub const PALE_GOLDENROD      : Self = Self { r: 0.93, g: 0.91, b: 0.67 };
    pub const PALE_GREEN          : Self = Self { r: 0.60, g: 0.98, b: 0.60 };
    pub const PALE_TURQUOISE      : Self = Self { r: 0.69, g: 0.93, b: 0.93 };
    pub const PALE_VIOLET_RED     : Self = Self { r: 0.86, g: 0.44, b: 0.58 };
    pub const PAPAYA_WHIP         : Self = Self { r: 1.00, g: 0.94, b: 0.84 };
    pub const PEACH_PUFF          : Self = Self { r: 1.00, g: 0.85, b: 0.73 };
    pub const PERU                : Self = Self { r: 0.80, g: 0.52, b: 0.25 };
    pub const PINK                : Self = Self { r: 1.00, g: 0.75, b: 0.80 };
    pub const PLUM                : Self = Self { r: 0.87, g: 0.63, b: 0.87 };
    pub const POWDER_BLUE         : Self = Self { r: 0.69, g: 0.88, b: 0.90 };
    pub const PURPLE              : Self = Self { r: 0.63, g: 0.13, b: 0.94 };
    pub const REBECCA_PURPLE      : Self = Self { r: 0.40, g: 0.20, b: 0.60 };
    pub const RED                 : Self = Self { r: 1.00, g: 0.00, b: 0.00 };
    pub const ROSY_BROWN          : Self = Self { r: 0.74, g: 0.56, b: 0.56 };
    pub const ROYAL_BLUE          : Self = Self { r: 0.25, g: 0.41, b: 0.88 };
    pub const SADDLE_BROWN        : Self = Self { r: 0.55, g: 0.27, b: 0.07 };
    pub const SALMON              : Self = Self { r: 0.98, g: 0.50, b: 0.45 };
    pub const SANDY_BROWN         : Self = Self { r: 0.96, g: 0.64, b: 0.38 };
    pub const SEA_GREEN           : Self = Self { r: 0.18, g: 0.55, b: 0.34 };
    pub const SEASHELL            : Self = Self { r: 1.00, g: 0.96, b: 0.93 };
    pub const SIENNA              : Self = Self { r: 0.63, g: 0.32, b: 0.18 };
    pub const SILVER              : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    pub const SKY_BLUE            : Self = Self { r: 0.53, g: 0.81, b: 0.92 };
    pub const SLATE_BLUE          : Self = Self { r: 0.42, g: 0.35, b: 0.80 };
    pub const SLATE_GRAY          : Self = Self { r: 0.44, g: 0.50, b: 0.56 };
    pub const SLATE_GREY          : Self = Self { r: 0.44, g: 0.50, b: 0.56 };
    pub const SNOW                : Self = Self { r: 1.00, g: 0.98, b: 0.98 };
    pub const SPRING_GREEN        : Self = Self { r: 0.00, g: 1.00, b: 0.50 };
    pub const STEEL_BLUE          : Self = Self { r: 0.27, g: 0.51, b: 0.71 };
    pub const TAN                 : Self = Self { r: 0.82, g: 0.71, b: 0.55 };
    pub const TEAL                : Self = Self { r: 0.00, g: 0.50, b: 0.50 };
    pub const THISTLE             : Self = Self { r: 0.85, g: 0.75, b: 0.85 };
    pub const TOMATO              : Self = Self { r: 1.00, g: 0.39, b: 0.28 };
    pub const TURQUOISE           : Self = Self { r: 0.25, g: 0.88, b: 0.82 };
    pub const VIOLET              : Self = Self { r: 0.93, g: 0.51, b: 0.93 };
    pub const WHEAT               : Self = Self { r: 0.96, g: 0.87, b: 0.70 };
    pub const WHITE               : Self = Self { r: 1.00, g: 1.00, b: 1.00 };
    pub const WHITE_SMOKE         : Self = Self { r: 0.96, g: 0.96, b: 0.96 };
    pub const YELLOW              : Self = Self { r: 1.00, g: 1.00, b: 0.00 };
    pub const YELLOW_GREEN        : Self = Self { r: 0.60, g: 0.80, b: 0.20 };

    pub fn from_rgb32(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self { 
            r: inv_lerp(0.0, 255.0, r as f32), 
            g: inv_lerp(0.0, 255.0, g as f32), 
            b: inv_lerp(0.0, 255.0, b as f32), 
        }
    }

    pub fn from_hex(hex: &str) -> Result<Self, ColorParseError> {
        let hex_iter: Vec<_> = hex.trim().strip_prefix("#").unwrap_or(hex).chars().collect();
        let mut windows = hex_iter.chunks(2);

        let arg_len = windows.len();
        dbg!(arg_len);
        if arg_len != 3 { return Err(ColorParseError::BadArgCount(arg_len)) }

        let r = u32::from_str_radix(&windows.next().unwrap().iter().collect::<String>(), 16)? as u8;
        let g = u32::from_str_radix(&windows.next().unwrap().iter().collect::<String>(), 16)? as u8;
        let b = u32::from_str_radix(&windows.next().unwrap().iter().collect::<String>(), 16)? as u8;

        Ok(Self::from_rgb8(r, g, b))
    }
}

#[derive(Debug, Error)]
pub enum ColorParseError {
    #[error("bad arg count, expected 3, got {0}")]
    BadArgCount(usize),
    #[error("parse error, {0}")]
    ParseIntError(#[from] ParseIntError)
}

impl From<Color> for [f32; 3] {
    fn from(value: Color) -> Self {
        [value.r, value.g, value.b]
    }
}

impl From<Color> for (f32, f32, f32) {
    fn from(value: Color) -> Self {
        (value.r, value.g, value.b)
    }
}

impl From<[f32; 3]> for Color {
    fn from(value: [f32; 3]) -> Self {
        Self {
            r: value[0],
            g: value[1],
            b: value[2],
        }
    }
}

impl From<(f32, f32, f32)> for Color {
    fn from(value: (f32, f32, f32)) -> Self {
        Self {
            r: value.0,
            g: value.1,
            b: value.2,
        }
    }
}