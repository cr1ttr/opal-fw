/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - generic.rs                                              \*/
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

//! A module for generic types.
//! 
//! # Notes
//! 
//! This API does not make use of `num_traits`, despite it's similarities.
//! Opal may move to `num_traits` later if needed, however currently I wanted something simple, and to learn how crates like `num_traits` work. 

use std::ops::{Add, Div, Mul, Sub};

/// A generic float marker trait meant for describing the minimal functionality
/// of an float.
/// 
/// Can be used to create functions or store fields that allow different float precisions.
pub trait Float:
    Sized 
    + Copy
    + Add<Output = Self>
    + Mul<Output = Self>
    + Sub<Output = Self> 
    + Div<Output = Self>
{
    /// Provides the float representation of the numeric constant `1.0`.
    fn one() -> Self;
    /// Provides the float representation of the numeric constant `0.0`.
    fn zero() -> Self;
    /// Provides the float representation of the numeric constant of `PI`.
    fn pi() -> Self;
    /// Provides the float representation of the numeric constant of `TAU`.
    fn tau() -> Self;
    /// Creates an equivalent version of `T` from [`f64`], useful for infallible constants or conversion in math operations.
    fn from_f64(value: f64) -> Self;
}

/// A generic integer marker trait meant for describing the minimal functionality
/// of an integer.
///
/// Can be used to create functions or store fields that allow different integer sizes.
/// 
/// # Notes
/// 
/// Currently, since the API does not support [`Integer::from_i128`] for [`u128`], I would avoid generics that rely on 
/// converting or using [`u128`].
pub trait Integer:
    Sized
    + Copy
    + Add<Output = Self>
    + Mul<Output = Self>
    + Sub<Output = Self>
    + Div<Output = Self>
{   
    /// Provides the float representation of the numeric constant `1`.
    fn one() -> Self;
    /// Provides the float representation of the numeric constant `0`.
    fn zero() -> Self;
    /// Creates an equivalent version of `T` from [`i128`], useful for infallible constants or conversion in math operations.
    ///
    /// This type is not implemented for [`u128`] because [`i128`] cannot describe the upper half of it's values,
    /// which would introduce fallibility.
    fn from_i128(value: i128) -> Self;
}

macro_rules! impl_vector_float {
    ($($t:ident),*) => {
        $(
            impl Float for $t {
                fn one() -> Self { 1.0 }
                fn zero() -> Self { 0.0 }
                fn pi() -> Self { std::$t::consts::PI }
                fn tau() -> Self { std::$t::consts::TAU }
                fn from_f64(value: f64) -> Self { value as Self }
            }
        )*
    };
}

macro_rules! impl_vector_integer {
    ($($t:ident),*) => {
        $(
            impl Integer for $t {
                fn one() -> Self { 1 }
                fn zero() -> Self { 0 }
                fn from_i128(value: i128) -> Self { value as Self }
            }
        )*
    };
}

impl_vector_float!(f32, f64);
impl_vector_integer!(u8, u16, u32, u64, i8, i16, i32, i64, i128, usize, isize);
