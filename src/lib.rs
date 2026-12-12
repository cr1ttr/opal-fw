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
//! 
//! # Basic Example
//! 
//! ```
//! use opal_fw::app::{ApplicationHandler, ApplicationContext};
//! use opal_fw::Color;
//! 
//! struct App;
//! 
//! impl ApplicationHandler for App {
//!     fn init(&mut self, ctx: &mut ApplicationContext) {
//!         ctx.window.set_title("Hello, Triangle!");
//!         ctx.window.set_resizable(false);
//!     }
//! 
//!     fn update(&mut self, ctx: &mut ApplicationContext) {}
//!     
//!     fn draw(&mut self, ctx: &mut ApplicationContext) {
//!         ctx.cls(Color { r: 0.01, g: 0.01, b: 0.01, a: 1.0 });
//! 
//!     }
//! }
//! 
//! fn main() {
//!     let mut app = App;
//!     opal_fw::app::run(&mut app);
//! }
//! ```

pub mod util;
pub mod graphics;
pub mod app;
pub mod vertex;
pub mod vector;
pub mod color;

#[macro_export]
macro_rules! vtx {
    ($x:expr, $y:expr, $color:expr) => {       
        $crate::vertex::Vertex::new(
            [$x, $y, 0.0], 
            $color.into()
        )
    };
}




