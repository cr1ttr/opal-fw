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

//! A module for working with colors; creation, storage, and conversion. 
 
use std::num::ParseIntError;

use bytemuck::{Pod, Zeroable};
use thiserror::Error;

use crate::math::inv_lerp;


/// A struct for representing color - normalized RGB (0.0 - 1.0). 
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Color {
    /// The red field.
    pub r: f32,
    /// The green field.
    pub g: f32,
    /// The blue field.
    pub b: f32
}

impl Color {
    /// ALICE_BLUE - From standardized x11 color names. 
    pub const ALICE_BLUE          : Self = Self { r: 0.94, g: 0.97, b: 1.00 };
    /// ANTIQUE_WHITE - From standardized x11 color names. 
    pub const ANTIQUE_WHITE       : Self = Self { r: 0.98, g: 0.92, b: 0.84 };
    /// AQUA - From standardized x11 color names. 
    pub const AQUA                : Self = Self { r: 0.00, g: 1.00, b: 1.00 };
    /// AZURE - From standardized x11 color names. 
    pub const AZURE               : Self = Self { r: 0.94, g: 1.00, b: 1.00 };
    /// BEIGE - From standardized x11 color names. 
    pub const BEIGE               : Self = Self { r: 0.96, g: 0.96, b: 0.86 };
    /// BLACK - From standardized x11 color names. 
    pub const BLACK               : Self = Self { r: 0.00, g: 0.00, b: 0.00 };
    /// BLANCHED_ALMOND - From standardized x11 color names.
    pub const BLANCHED_ALMOND     : Self = Self { r: 1.00, g: 0.92, b: 0.80 }; 
    /// BLUE - From standardized x11 color names. 
    pub const BLUE                : Self = Self { r: 0.00, g: 0.00, b: 1.00 };
    /// BLUE_VIOLET - From standardized x11 color names. 
    pub const BLUE_VIOLET         : Self = Self { r: 0.54, g: 0.17, b: 0.89 };
    /// BROWN - From standardized x11 color names. 
    pub const BROWN               : Self = Self { r: 0.65, g: 0.16, b: 0.16 };
    /// BURLYWOOD - From standardized x11 color names. 
    pub const BURLYWOOD           : Self = Self { r: 0.87, g: 0.72, b: 0.53 };
    /// CADET_BLUE - From standardized x11 color names. 
    pub const CADET_BLUE          : Self = Self { r: 0.37, g: 0.62, b: 0.63 };
    /// CHARTREUSE - From standardized x11 color names. 
    pub const CHARTREUSE          : Self = Self { r: 0.50, g: 1.00, b: 0.00 };
    /// CHOCOLATE - From standardized x11 color names. 
    pub const CHOCOLATE           : Self = Self { r: 0.82, g: 0.41, b: 0.12 };
    /// CORAL - From standardized x11 color names. 
    pub const CORAL               : Self = Self { r: 1.00, g: 0.50, b: 0.31 };
    /// CORNFLOWER_BLUE - From standardized x11 color names. 
    pub const CORNFLOWER_BLUE     : Self = Self { r: 0.39, g: 0.58, b: 0.93 };
    /// CORNSILK - From standardized x11 color names. 
    pub const CORNSILK            : Self = Self { r: 1.00, g: 0.97, b: 0.86 };
    /// CRIMSON - From standardized x11 color names. 
    pub const CRIMSON             : Self = Self { r: 0.86, g: 0.08, b: 0.24 };
    /// CYAN - From standardized x11 color names. 
    pub const CYAN                : Self = Self { r: 0.00, g: 1.00, b: 1.00 };
    /// DARK_BLUE - From standardized x11 color names. 
    pub const DARK_BLUE           : Self = Self { r: 0.00, g: 0.00, b: 0.55 };
    /// DARK_CYAN - From standardized x11 color names. 
    pub const DARK_CYAN           : Self = Self { r: 0.00, g: 0.55, b: 0.55 };
    /// DARK_GOLDENROD - From standardized x11 color names. 
    pub const DARK_GOLDENROD      : Self = Self { r: 0.72, g: 0.53, b: 0.04 };
    /// DARK_GRAY - From standardized x11 color names. 
    pub const DARK_GRAY           : Self = Self { r: 0.66, g: 0.66, b: 0.66 };
    /// DARK_GREY - From standardized x11 color names. 
    pub const DARK_GREY           : Self = Self { r: 0.66, g: 0.66, b: 0.66 };
    /// DARK_GREEN - From standardized x11 color names. 
    pub const DARK_GREEN          : Self = Self { r: 0.00, g: 0.39, b: 0.00 };
    /// DARK_KHAKI - From standardized x11 color names. 
    pub const DARK_KHAKI          : Self = Self { r: 0.74, g: 0.72, b: 0.42 };
    /// DARK_MAGENTA - From standardized x11 color names. 
    pub const DARK_MAGENTA        : Self = Self { r: 0.55, g: 0.00, b: 0.55 };
    /// DARK_OLIVE_GREEN - From standardized x11 color names. 
    pub const DARK_OLIVE_GREEN    : Self = Self { r: 0.33, g: 0.42, b: 0.18 };
    /// DARK_ORANGE - From standardized x11 color names. 
    pub const DARK_ORANGE         : Self = Self { r: 1.00, g: 0.55, b: 0.00 };
    /// DARK_ORCHID - From standardized x11 color names. 
    pub const DARK_ORCHID         : Self = Self { r: 0.60, g: 0.20, b: 0.80 };
    /// DARK_RED - From standardized x11 color names. 
    pub const DARK_RED            : Self = Self { r: 0.55, g: 0.00, b: 0.00 };
    /// DARK_SALMON - From standardized x11 color names. 
    pub const DARK_SALMON         : Self = Self { r: 0.91, g: 0.59, b: 0.48 };
    /// DARK_SEA_GREEN - From standardized x11 color names. 
    pub const DARK_SEA_GREEN      : Self = Self { r: 0.56, g: 0.74, b: 0.56 };
    /// DARK_SLATE_BLUE - From standardized x11 color names. 
    pub const DARK_SLATE_BLUE     : Self = Self { r: 0.28, g: 0.24, b: 0.55 };
    /// DARK_SLATE_GRAY - From standardized x11 color names. 
    pub const DARK_SLATE_GRAY     : Self = Self { r: 0.18, g: 0.31, b: 0.31 };
    /// DARK_SLATE_GREY - From standardized x11 color names. 
    pub const DARK_SLATE_GREY     : Self = Self { r: 0.18, g: 0.31, b: 0.31 };
    /// DARK_TURQUOISE - From standardized x11 color names. 
    pub const DARK_TURQUOISE      : Self = Self { r: 0.00, g: 0.81, b: 0.82 };
    /// DARK_VIOLET - From standardized x11 color names. 
    pub const DARK_VIOLET         : Self = Self { r: 0.58, g: 0.00, b: 0.83 };
    /// DEEP_PINK - From standardized x11 color names. 
    pub const DEEP_PINK           : Self = Self { r: 1.00, g: 0.08, b: 0.58 };
    /// DEEP_SKY_BLUE - From standardized x11 color names. 
    pub const DEEP_SKY_BLUE       : Self = Self { r: 0.00, g: 0.75, b: 1.00 };
    /// DIM_GRAY - From standardized x11 color names. 
    pub const DIM_GRAY            : Self = Self { r: 0.41, g: 0.41, b: 0.41 };
    /// DIM_GREY - From standardized x11 color names. 
    pub const DIM_GREY            : Self = Self { r: 0.41, g: 0.41, b: 0.41 };
    /// DODGER_BLUE - From standardized x11 color names. 
    pub const DODGER_BLUE         : Self = Self { r: 0.12, g: 0.56, b: 1.00 };
    /// FIREBRICK - From standardized x11 color names. 
    pub const FIREBRICK           : Self = Self { r: 0.70, g: 0.13, b: 0.13 };
    /// FLORAL_WHITE - From standardized x11 color names. 
    pub const FLORAL_WHITE        : Self = Self { r: 1.00, g: 0.98, b: 0.94 };
    /// FOREST_GREEN - From standardized x11 color names. 
    pub const FOREST_GREEN        : Self = Self { r: 0.13, g: 0.55, b: 0.13 };
    /// FUCHSIA - From standardized x11 color names. 
    pub const FUCHSIA             : Self = Self { r: 1.00, g: 0.00, b: 1.00 };
    /// GAINSBORO - From standardized x11 color names. 
    pub const GAINSBORO           : Self = Self { r: 0.86, g: 0.86, b: 0.86 };
    /// GHOST_WHITE - From standardized x11 color names. 
    pub const GHOST_WHITE         : Self = Self { r: 0.97, g: 0.97, b: 1.00 };
    /// GOLD - From standardized x11 color names. 
    pub const GOLD                : Self = Self { r: 1.00, g: 0.84, b: 0.00 };
    /// GOLDENROD - From standardized x11 color names. 
    pub const GOLDENROD           : Self = Self { r: 0.85, g: 0.65, b: 0.13 };
    /// GRAY - From standardized x11 color names. 
    pub const GRAY                : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    /// GREY - From standardized x11 color names. 
    pub const GREY                : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    /// GREEN - From standardized x11 color names. 
    pub const GREEN               : Self = Self { r: 0.00, g: 1.00, b: 0.00 };
    /// GREEN_YELLOW - From standardized x11 color names. 
    pub const GREEN_YELLOW        : Self = Self { r: 0.68, g: 1.00, b: 0.18 };
    /// HONEYDEW - From standardized x11 color names. 
    pub const HONEYDEW            : Self = Self { r: 0.94, g: 1.00, b: 0.94 };
    /// HOT_PINK - From standardized x11 color names. 
    pub const HOT_PINK            : Self = Self { r: 1.00, g: 0.41, b: 0.61 };
    /// INDIAN_RED - From standardized x11 color names. 
    pub const INDIAN_RED          : Self = Self { r: 0.80, g: 0.36, b: 0.36 };
    /// INDIGO - From standardized x11 color names. 
    pub const INDIGO              : Self = Self { r: 0.29, g: 0.00, b: 0.51 };
    /// IVORY - From standardized x11 color names. 
    pub const IVORY               : Self = Self { r: 1.00, g: 1.00, b: 0.94 };
    /// KHAKI - From standardized x11 color names. 
    pub const KHAKI               : Self = Self { r: 0.94, g: 0.90, b: 0.55 };
    /// LAVENDER - From standardized x11 color names. 
    pub const LAVENDER            : Self = Self { r: 0.90, g: 0.90, b: 0.98 };
    /// LAVENDER_BLUSH - From standardized x11 color names. 
    pub const LAVENDER_BLUSH      : Self = Self { r: 1.00, g: 0.94, b: 0.96 };
    /// LAWN_GREEN - From standardized x11 color names. 
    pub const LAWN_GREEN          : Self = Self { r: 0.49, g: 0.99, b: 0.00 };
    /// LEMON_CHIFFON - From standardized x11 color names. 
    pub const LEMON_CHIFFON       : Self = Self { r: 1.00, g: 0.98, b: 0.80 };
    /// LIGHT_BLUE - From standardized x11 color names. 
    pub const LIGHT_BLUE          : Self = Self { r: 0.68, g: 0.85, b: 0.90 };
    /// LIGHT_CORAL - From standardized x11 color names. 
    pub const LIGHT_CORAL         : Self = Self { r: 0.94, g: 0.50, b: 0.50 };
    /// LIGHT_CYAN - From standardized x11 color names. 
    pub const LIGHT_CYAN          : Self = Self { r: 0.88, g: 1.00, b: 1.00 };
    /// LIGHT_GOLDENROD - From standardized x11 color names. 
    pub const LIGHT_GOLDENROD     : Self = Self { r: 0.98, g: 0.98, b: 0.82 };
    /// LIGHT_GRAY - From standardized x11 color names. 
    pub const LIGHT_GRAY          : Self = Self { r: 0.83, g: 0.83, b: 0.83 };
    /// LIGHT_GREY - From standardized x11 color names. 
    pub const LIGHT_GREY          : Self = Self { r: 0.83, g: 0.83, b: 0.83 };
    /// LIGHT_GREEN - From standardized x11 color names. 
    pub const LIGHT_GREEN         : Self = Self { r: 0.56, g: 0.93, b: 0.56 };
    /// LIGHT_PINK - From standardized x11 color names. 
    pub const LIGHT_PINK          : Self = Self { r: 1.00, g: 0.71, b: 0.76 };
    /// LIGHT_SALMON - From standardized x11 color names. 
    pub const LIGHT_SALMON        : Self = Self { r: 1.00, g: 0.63, b: 0.48 };
    /// LIGHT_SEA_GREEN - From standardized x11 color names. 
    pub const LIGHT_SEA_GREEN     : Self = Self { r: 0.13, g: 0.70, b: 0.67 };
    /// LIGHT_SKY_BLUE - From standardized x11 color names. 
    pub const LIGHT_SKY_BLUE      : Self = Self { r: 0.53, g: 0.81, b: 0.98 };
    /// LIGHT_SLATE_GRAY - From standardized x11 color names. 
    pub const LIGHT_SLATE_GRAY    : Self = Self { r: 0.47, g: 0.53, b: 0.60 };
    /// LIGHT_SLATE_GREY - From standardized x11 color names. 
    pub const LIGHT_SLATE_GREY    : Self = Self { r: 0.47, g: 0.53, b: 0.60 };
    /// LIGHT_STEEL_BLUE - From standardized x11 color names. 
    pub const LIGHT_STEEL_BLUE    : Self = Self { r: 0.69, g: 0.77, b: 0.87 };
    /// LIGHT_YELLOW - From standardized x11 color names. 
    pub const LIGHT_YELLOW        : Self = Self { r: 1.00, g: 1.00, b: 0.94 };
    /// LIME - From standardized x11 color names. 
    pub const LIME                : Self = Self { r: 0.00, g: 1.00, b: 0.00 };
    /// LIME_GREEN - From standardized x11 color names. 
    pub const LIME_GREEN          : Self = Self { r: 0.20, g: 0.80, b: 0.20 };
    /// LINEN - From standardized x11 color names. 
    pub const LINEN               : Self = Self { r: 0.98, g: 0.94, b: 0.90 };
    /// MAGENTA - From standardized x11 color names. 
    pub const MAGENTA             : Self = Self { r: 1.00, g: 0.00, b: 1.00 };
    /// MAROON - From standardized x11 color names. 
    pub const MAROON              : Self = Self { r: 0.69, g: 0.19, b: 0.38 };
    /// MEDIUM_AQUAMARINE - From standardized x11 color names. 
    pub const MEDIUM_AQUAMARINE   : Self = Self { r: 0.40, g: 0.80, b: 0.67 };
    /// MEDIUM_BLUE - From standardized x11 color names. 
    pub const MEDIUM_BLUE         : Self = Self { r: 0.00, g: 0.00, b: 0.80 };
    /// MEDIUM_ORCHID - From standardized x11 color names. 
    pub const MEDIUM_ORCHID       : Self = Self { r: 0.73, g: 0.33, b: 0.83 };
    /// MEDIUM_PURPLE - From standardized x11 color names. 
    pub const MEDIUM_PURPLE       : Self = Self { r: 0.58, g: 0.44, b: 0.86 };
    /// MEDIUM_SEA_GREEN - From standardized x11 color names. 
    pub const MEDIUM_SEA_GREEN    : Self = Self { r: 0.24, g: 0.70, b: 0.44 };
    /// MEDIUM_SLATE_BLUE - From standardized x11 color names. 
    pub const MEDIUM_SLATE_BLUE   : Self = Self { r: 0.48, g: 0.41, b: 0.93 };
    /// MEDIUM_SPRING_GREEN - From standardized x11 color names. 
    pub const MEDIUM_SPRING_GREEN : Self = Self { r: 0.00, g: 0.98, b: 0.60 };
    /// MEDIUM_TURQUOISE - From standardized x11 color names. 
    pub const MEDIUM_TURQUOISE    : Self = Self { r: 0.28, g: 0.82, b: 0.80 };
    /// MEDIUM_VIOLET_RED - From standardized x11 color names. 
    pub const MEDIUM_VIOLET_RED   : Self = Self { r: 0.78, g: 0.08, b: 0.52 };
    /// MIDNIGHT_BLUE - From standardized x11 color names. 
    pub const MIDNIGHT_BLUE       : Self = Self { r: 0.10, g: 0.10, b: 0.44 };
    /// MINT_CREAM - From standardized x11 color names. 
    pub const MINT_CREAM          : Self = Self { r: 0.96, g: 1.00, b: 0.98 };
    /// MISTY_ROSE - From standardized x11 color names. 
    pub const MISTY_ROSE          : Self = Self { r: 1.00, g: 0.89, b: 0.88 };
    /// MOCCASIN - From standardized x11 color names. 
    pub const MOCCASIN            : Self = Self { r: 1.00, g: 0.89, b: 0.71 };
    /// NAVAJO_WHITE - From standardized x11 color names. 
    pub const NAVAJO_WHITE        : Self = Self { r: 1.00, g: 0.87, b: 0.68 };
    /// NAVY - From standardized x11 color names. 
    pub const NAVY                : Self = Self { r: 0.00, g: 0.00, b: 0.50 };
    /// NAVY_BLUE - From standardized x11 color names. 
    pub const NAVY_BLUE           : Self = Self { r: 0.00, g: 0.00, b: 0.50 };
    /// OLD_LACE - From standardized x11 color names. 
    pub const OLD_LACE            : Self = Self { r: 0.99, g: 0.96, b: 0.90 };
    /// OLIVE - From standardized x11 color names. 
    pub const OLIVE               : Self = Self { r: 0.50, g: 0.50, b: 0.00 };
    /// OLIVE_DRAB - From standardized x11 color names. 
    pub const OLIVE_DRAB          : Self = Self { r: 0.42, g: 0.56, b: 0.14 };
    /// ORANGE - From standardized x11 color names. 
    pub const ORANGE              : Self = Self { r: 1.00, g: 0.65, b: 0.00 };
    /// ORANGE_RED - From standardized x11 color names. 
    pub const ORANGE_RED          : Self = Self { r: 1.00, g: 0.27, b: 0.00 };
    /// ORCHID - From standardized x11 color names. 
    pub const ORCHID              : Self = Self { r: 0.85, g: 0.44, b: 0.84 };
    /// PALE_GOLDENROD - From standardized x11 color names. 
    pub const PALE_GOLDENROD      : Self = Self { r: 0.93, g: 0.91, b: 0.67 };
    /// PALE_GREEN - From standardized x11 color names. 
    pub const PALE_GREEN          : Self = Self { r: 0.60, g: 0.98, b: 0.60 };
    /// PALE_TURQUOISE - From standardized x11 color names. 
    pub const PALE_TURQUOISE      : Self = Self { r: 0.69, g: 0.93, b: 0.93 };
    /// PALE_VIOLET_RED - From standardized x11 color names. 
    pub const PALE_VIOLET_RED     : Self = Self { r: 0.86, g: 0.44, b: 0.58 };
    /// PAPAYA_WHIP - From standardized x11 color names. 
    pub const PAPAYA_WHIP         : Self = Self { r: 1.00, g: 0.94, b: 0.84 };
    /// PEACH_PUFF - From standardized x11 color names. 
    pub const PEACH_PUFF          : Self = Self { r: 1.00, g: 0.85, b: 0.73 };
    /// PERU - From standardized x11 color names. 
    pub const PERU                : Self = Self { r: 0.80, g: 0.52, b: 0.25 };
    /// PINK - From standardized x11 color names. 
    pub const PINK                : Self = Self { r: 1.00, g: 0.75, b: 0.80 };
    /// PLUM - From standardized x11 color names. 
    pub const PLUM                : Self = Self { r: 0.87, g: 0.63, b: 0.87 };
    /// POWDER_BLUE - From standardized x11 color names. 
    pub const POWDER_BLUE         : Self = Self { r: 0.69, g: 0.88, b: 0.90 };
    /// PURPLE - From standardized x11 color names. 
    pub const PURPLE              : Self = Self { r: 0.63, g: 0.13, b: 0.94 };
    /// REBECCA_PURPLE - From standardized x11 color names. 
    pub const REBECCA_PURPLE      : Self = Self { r: 0.40, g: 0.20, b: 0.60 };
    /// RED - From standardized x11 color names. 
    pub const RED                 : Self = Self { r: 1.00, g: 0.00, b: 0.00 };
    /// ROSY_BROWN - From standardized x11 color names. 
    pub const ROSY_BROWN          : Self = Self { r: 0.74, g: 0.56, b: 0.56 };
    /// ROYAL_BLUE - From standardized x11 color names. 
    pub const ROYAL_BLUE          : Self = Self { r: 0.25, g: 0.41, b: 0.88 };
    /// SADDLE_BROWN - From standardized x11 color names. 
    pub const SADDLE_BROWN        : Self = Self { r: 0.55, g: 0.27, b: 0.07 };
    /// SALMON - From standardized x11 color names. 
    pub const SALMON              : Self = Self { r: 0.98, g: 0.50, b: 0.45 };
    /// SANDY_BROWN - From standardized x11 color names. 
    pub const SANDY_BROWN         : Self = Self { r: 0.96, g: 0.64, b: 0.38 };
    /// SEA_GREEN - From standardized x11 color names. 
    pub const SEA_GREEN           : Self = Self { r: 0.18, g: 0.55, b: 0.34 };
    /// SEASHELL - From standardized x11 color names. 
    pub const SEASHELL            : Self = Self { r: 1.00, g: 0.96, b: 0.93 };
    /// SIENNA - From standardized x11 color names. 
    pub const SIENNA              : Self = Self { r: 0.63, g: 0.32, b: 0.18 };
    /// SILVER - From standardized x11 color names. 
    pub const SILVER              : Self = Self { r: 0.75, g: 0.75, b: 0.75 };
    /// SKY_BLUE - From standardized x11 color names. 
    pub const SKY_BLUE            : Self = Self { r: 0.53, g: 0.81, b: 0.92 };
    /// SLATE_BLUE - From standardized x11 color names. 
    pub const SLATE_BLUE          : Self = Self { r: 0.42, g: 0.35, b: 0.80 };
    /// SLATE_GRAY - From standardized x11 color names. 
    pub const SLATE_GRAY          : Self = Self { r: 0.44, g: 0.50, b: 0.56 };
    /// SLATE_GREY - From standardized x11 color names. 
    pub const SLATE_GREY          : Self = Self { r: 0.44, g: 0.50, b: 0.56 };
    /// SNOW - From standardized x11 color names. 
    pub const SNOW                : Self = Self { r: 1.00, g: 0.98, b: 0.98 };
    /// SPRING_GREEN - From standardized x11 color names. 
    pub const SPRING_GREEN        : Self = Self { r: 0.00, g: 1.00, b: 0.50 };
    /// STEEL_BLUE - From standardized x11 color names. 
    pub const STEEL_BLUE          : Self = Self { r: 0.27, g: 0.51, b: 0.71 };
    /// TAN - From standardized x11 color names. 
    pub const TAN                 : Self = Self { r: 0.82, g: 0.71, b: 0.55 };
    /// TEAL - From standardized x11 color names. 
    pub const TEAL                : Self = Self { r: 0.00, g: 0.50, b: 0.50 };
    /// THISTLE - From standardized x11 color names. 
    pub const THISTLE             : Self = Self { r: 0.85, g: 0.75, b: 0.85 };
    /// TOMATO - From standardized x11 color names. 
    pub const TOMATO              : Self = Self { r: 1.00, g: 0.39, b: 0.28 };
    /// TURQUOISE - From standardized x11 color names. 
    pub const TURQUOISE           : Self = Self { r: 0.25, g: 0.88, b: 0.82 };
    /// VIOLET - From standardized x11 color names. 
    pub const VIOLET              : Self = Self { r: 0.93, g: 0.51, b: 0.93 };
    /// WHEAT - From standardized x11 color names. 
    pub const WHEAT               : Self = Self { r: 0.96, g: 0.87, b: 0.70 };
    /// WHITE - From standardized x11 color names. 
    pub const WHITE               : Self = Self { r: 1.00, g: 1.00, b: 1.00 };
    /// WHITE_SMOKE - From standardized x11 color names. 
    pub const WHITE_SMOKE         : Self = Self { r: 0.96, g: 0.96, b: 0.96 };
    /// YELLOW - From standardized x11 color names. 
    pub const YELLOW              : Self = Self { r: 1.00, g: 1.00, b: 0.00 };
    /// YELLOW_GREEN - From standardized x11 color names.
    pub const YELLOW_GREEN        : Self = Self { r: 0.60, g: 0.80, b: 0.20 };

    /// Creates a new [`Color`] from normalized rgb range (0.0 - 1.0) components. 
    pub fn from_rgb32(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    /// Creates a new [`Color`] from the rgb8 range (0-255) components.
    /// 
    /// # Notes
    /// This is infallible because of type restrictions.
    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self { 
            r: inv_lerp(0.0, 255.0, r as f32), 
            g: inv_lerp(0.0, 255.0, g as f32), 
            b: inv_lerp(0.0, 255.0, b as f32), 
        }
    }

    /// Creates a new [`Color`] from a hexadecimal string, such as `#6495ed`.
    /// 
    /// Allows an optional `#` prefix. `0x` prefix is unsupported.
    /// 
    /// # Errors 
    /// 
    /// This method fails if the string does not match against the following pattern: `#?[0-9A-Fa-f]{6}`
    pub fn from_hex(hex: &str) -> Result<Self, ColorParseError> {
        let hex_iter: Vec<_> = hex.trim()
            .strip_prefix("#")
            .unwrap_or(hex)
            .chars()
            .collect()
        ;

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

/// An error encountered while parsing a [`Color`].
#[derive(Debug, Error)]
pub enum ColorParseError {
    /// An error that occurs when an unexpected arg count is passed.
    #[error("bad arg count, expected 3, got {0}")]
    BadArgCount(usize),
    /// An error that occurs when int parsing fails.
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
