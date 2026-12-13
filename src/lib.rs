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
//! ```rs
//! use opal_fw::prelude::*;
//! 
//! struct App;
//! 
//! impl ApplicationHandler for App {
//!     fn init(&mut self, ctx: &mut ApplicationContext) {
//!         ctx.set_title("Hello, Bezier!");
//!         ctx.set_resizeable(false);
//!         let _ = ctx.resize_window(Vector2I::new(128 * 5, 128 * 5));
//!     }
//!     
//!     fn update(&mut self, _ctx: &mut ApplicationContext) {}
//!             
//!     fn draw(&mut self, ctx: &mut ApplicationContext) {
//!         ctx.resize_surface(128, 128);
//!         let size = ctx.surface_size();
//!         let (w, h) = (size.x as f32, size.y as f32);
//! 
//!         let points = [
//!             Vector2::new(0.25 * w, 0.25 * h), 
//!             Vector2::new(ctx.mouse.position.x as f32, ctx.mouse.position.y as f32), 
//!             Vector2::new(0.25 * w, 0.75 * h), 
//!             Vector2::new(0.75 * w, 0.75 * h),     
//!         ];
//! 
//!         ctx.draw_cubic_curve(points);
//!         ctx.window.request_redraw();
//!     }
//! }
//! 
//! fn main() {
//!     let mut app = App;
//!     opal_fw::app::run(&mut app);
//! }

pub mod math;
pub mod graphics;
pub mod app;
pub mod vertex;
pub mod vector;
pub mod color;
pub mod generic;
pub mod prelude;

#[macro_export]
macro_rules! vtx {
    ($x:expr, $y:expr, $color:expr) => {       
        $crate::vertex::Vertex::new(
            [$x, $y, 0.0], 
            $color.into()
        )
    };
}




