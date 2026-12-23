/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - lib.rs                                                  \*/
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

//! # The Opal Framework
//! 
//! A unified multimedia framework.
//! 
//! <div class="warning">
//!
//! This crate is still very experimental. Expect constantly breaking changes and an unstable API.
//!
//! </div>

#![warn(missing_docs)]

pub mod asset;
pub mod math;
pub mod graphics;
pub mod app;
pub mod prelude;
pub mod types;
pub mod utils;

/// A simple helper macro for constructing a vertex.
/// 
/// # Note
/// 
/// This expects normalized device coordinates (-1.0 - 1.0) for it's positions and normalized rgb for color.
/// 
/// Values that fall outside this range may not render correctly.
/// 
/// # Example
/// 
/// ```
/// vtx!(0.0, 0.0, Color::WHITE); // creates a white vertex with no depth in the center of the screen.
/// vtx!(0.0, 0.0, 1.0, [1.0, 1.0, 1.0]); // creates a white vertex with depth in the center of the screen.
/// ```
#[macro_export]
macro_rules! vtx {
    ($x:expr, $y:expr, $color:expr) => {       
        $crate::types::vertex::Vertex::new(
            [$x, $y, 0.0], 
            $color.into()
        )
    };

    ($x:expr, $y:expr, $z:expr, $color:expr) => {       
        $crate::types::vertex::Vertex::new(
            [$x, $y, $z], 
            $color.into()
        )
    };
}
