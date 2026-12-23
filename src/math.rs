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

///! An extended math module for operations not supported by the standard library.

use crate::{types::generic::Float, types::vector::Vector2};

/// Maps a point from screen space into clip space.
/// Since screen space is arbitrary, this requires the screen dimensions to be passed in.
/// Useful for converting screen positions into normalized device coordinates.
/// 
/// # Notes
/// This uses a non-clamped [`remap`].
pub fn screen_to_clip(w: u32, h: u32, x: i32, y: i32) -> (f32, f32) {
    let clip_x = remap(0.0, w as f32, -1.0, 1.0, x as f32);
    let clip_y = remap(0.0, h as f32, -1.0, 1.0, y as f32);
    (clip_x, clip_y)
}

/// Maps a point from clip space into screen space.
/// Since screen space is arbitrary, this requires the screen dimensions to be passed in.
/// Useful for converting normalized device coordinates to screen position.
/// 
/// # Notes
/// 
/// This uses a non-clamped [`remap`].
pub fn clip_to_screen(w: u32, h: u32, cx: f32, cy: f32) -> (i32, i32) {
    let screen_x = remap(-1.0, 1.0, 0.0, w as f32, cx);
    let screen_y = remap(-1.0, 1.0, 0.0, h as f32, cy);
    (screen_x as i32, screen_y as i32)
}

/// Returns a linear interpolation of a value between `a` and `b` based on a blend-factor / amount of interpolation (`0.0` - `1.0`).
/// 
/// # Notes
/// 
/// This is not-clamped.
/// 
/// Accepts a generic [`Float`].
/// 
/// # Examples 
/// 
/// ```
/// lerp::<f32>(0.0, 10.0, 0.5) // 5.0
/// lerp::<f32>(0.0, 10.0, 1.5) // 15.0
/// ```
pub fn lerp<T: Float>(a: T, b: T, t: T) -> T {
    (T::one() - t) * a + t * b
}

/// Returns the blend-factor / amount of interpolation (`0.0` - `1.0`) between range `a` and `b` based on a value.
/// 
/// # Notes
///
/// Accepts a generic [`Float`].
/// 
/// This is not clamped.
/// 
/// This is the opposite of [`lerp`]
/// 
/// Example: 
/// 
/// ```
/// inv_lerp::<f32>(0.0, 10.0, 5.0) // 0.5
/// inv_lerp::<f32>(0.0, 10.0, 15) // 1.5
/// ```
pub fn inv_lerp<T: Float>(a: T, b: T, value: T) -> T {
    (value - a) / (b - a)
}

/// Maps an input range [i_min, i_max] to an output range [o_min, o_max] from a value.
/// 
/// # Notes
/// This is unclamped.
/// 
/// Accepts any generic [`Float`].
pub fn remap<T: Float> (
    i_min: T, 
    i_max: T, 
    o_min: T, 
    o_max: T, 
    value: T
) -> T {
    lerp(o_min, o_max, inv_lerp(i_min, i_max, value))
}


/// Converts from radians to degrees.
/// 
/// # Notes
/// 
/// Accepts a generic [`Float`].
/// 
/// # Examples
/// ```
/// let rad_f32: f32 = 0.12345678;
/// let rad_f64: f64 = 0.1234567890123456;
/// 
/// let deg_f32: f32 = rad_to_deg::<f32>(rad_f32); // 7.07355245
/// let deg_f64: f64 = rad_to_deg::<f64>(rad_f64); // 7.0735529626444773
/// ```
pub fn rad_to_deg<T: Float>(rad: T) -> T {
    (T::from_f64(180.0) / T::pi()) * rad
}

/// Converts from degrees to radians.
/// 
/// # Notes
/// 
/// Accepts a generic [`Float`].
/// 
/// # Examples
/// 
/// ```
/// let deg_f32: f32 = 37.123456;
/// let deg_f64: f64 = 37.12345678901234;
/// 
/// let rad_f32: f32 = deg_to_rad::<f32>(deg_f32); // 0.64792653
/// let rad_f64: f64 = deg_to_rad::<f64>(deg_f64); // 0.6479265506901072
/// ```
pub fn deg_to_rad<T: Float>(deg: T) -> T {
    (T::pi() / T::from_f64(180.0)) * deg
}

/// Samples a point on a cubic curve.
/// 
/// Accepts a generic [`Float`].
/// 
/// - p0: starting
/// - p1: control point 1
/// - p2: control point 2
/// - p3: end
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


/// Samples a point on a quadratic curve.
/// 
/// Accepts a generic [`Float`].
/// 
/// - p0: starting
/// - p1: control point
/// - p3: end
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