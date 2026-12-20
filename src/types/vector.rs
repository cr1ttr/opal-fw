/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - vector.rs                                               \*/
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

use std::ops::{Add, Mul, Sub};
use crate::types::color::Color;
use crate::types::generic::{Float, Integer};
use crate::math::{lerp, screen_to_clip};
use crate::types::vertex::Vertex;
use crate::vtx;

macro_rules! vector2_impl {
    ($name:ident, $constraint:ident) => {
        #[derive(Debug, Clone, Copy)]
        pub struct $name<T: $constraint> {
            pub x: T,
            pub y: T   
        }


        impl<T: $constraint> $name<T> {    
            pub fn new(x: T, y: T) -> Self {
                Self { x, y }
            }
        }

        impl<T: $constraint> Add for $name<T> {
            type Output = Self;

            fn add(self, rhs: Self) -> Self::Output {
                Self { x: self.x + rhs.x, y: self.y + rhs.y }
            }
        }

        impl<T: $constraint> Sub for $name<T> {
            type Output = Self;

            fn sub(self, rhs: Self) -> Self::Output {
                Self { x: self.x - rhs.x, y: self.y - rhs.y }
            }
        }

        impl<T: $constraint> Mul<T> for $name<T> {
            type Output = Self;

            fn mul(self, rhs: T) -> Self::Output {
                Self { x: self.x * rhs, y: self.y * rhs }
            }
        }
    };
}

vector2_impl!(Vector2, Float);
vector2_impl!(Vector2I, Integer);


impl<T: Float> Vector2<T> {
    pub fn lerp(&self, rhs: Self, t: T) -> Self {
        Self { 
            x: lerp(self.x, rhs.x, t), 
            y: lerp(self.y, rhs.y, t) 
        }
    }
}


impl<F: Float> From<(F, F)> for Vector2<F> {
    fn from(value: (F, F)) -> Self {
        Vector2::new(value.0, value.1)
    }
} 

impl Vector2<f32> {
    pub fn to_vertex(&self, screen_size: Vector2I<u32>, color: Color) -> Vertex {
        let (x, y) = screen_to_clip(screen_size.x, screen_size.y, self.x as i32, self.y as i32);
        vtx!(x, y, color)
    }
}