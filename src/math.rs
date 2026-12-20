/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - util.rs                                                 \*/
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


use crate::{types::generic::Float, types::vector::Vector2};

pub fn screen_to_clip(w: u32, h: u32, x: i32, y: i32) -> (f32, f32) {
    let clip_x = remap(0.0, w as f32, -1.0, 1.0, x as f32);
    let clip_y = remap(0.0, h as f32, -1.0, 1.0, y as f32);
    (clip_x, clip_y)
}

pub fn clip_to_screen(w: u32, h: u32, cx: f32, cy: f32) -> (i32, i32) {
    let screen_x = remap(-1.0, 1.0, 0.0, w as f32, cx);
    let screen_y = remap(-1.0, 1.0, 0.0, h as f32, cy);
    (screen_x as i32, screen_y as i32)
}

pub fn lerp<T: Float>(a: T, b: T, t: T) -> T {
    (T::one() - t) * a + t * b
}

pub fn inv_lerp<T: Float>(a: T, b: T, value: T) -> T {
    (value - a) / (b - a)
}

pub fn remap<T: Float>(
    i_min: T, 
    i_max: T, 
    o_min: T, 
    o_max: T, 
    value: T
) -> T {
    lerp(o_min, o_max, inv_lerp(i_min, i_max, value))
}

pub fn rad_to_deg<T: Float>(rad: T) -> T {
    (T::from_f64(180.0) / T::pi()) * rad
}

pub fn deg_to_rad<T: Float>(deg: T) -> T {
    (T::pi() / T::from_f64(180.0)) * deg
}

pub fn sample_cubic_curve<T: Float> (
    p0: Vector2<T>, 
    p1: Vector2<T>,
    p2: Vector2<T>,
    p3: Vector2<T>,        
    t: T
) -> Vector2<T> {
    let a = p0.lerp(p1, t);
    let b = p1.lerp(p2, t);
    let c = p2.lerp(p3, t);
    let d = a.lerp(b, t);
    let e = b.lerp(c, t);
    d.lerp(e, t)
}

pub fn sample_quadratic_curve<T: Float> (
    p0: Vector2<T>, 
    p1: Vector2<T>,
    p2: Vector2<T>,
    t: T
) -> Vector2<T> {
    let a = p0.lerp(p1, t);
    let b = p1.lerp(p2, t);
    a.lerp(b, t)
}