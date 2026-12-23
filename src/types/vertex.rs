/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - vertex.rs                                               \*/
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

//! A module for describing and creating vertices meant to be used with the GPU.

use bytemuck::{Pod, Zeroable};
use wgpu::VertexFormat;

use crate::types::vector::Vector2;

/// A light vertex struct for describing vertices to be used on the GPU.
/// 
/// All positions and colors must be in normalized device coordinates (-1.0, 1.0).
/// Values outside of this range will likely not render, or render incorrectly.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, Default)]
pub struct Vertex {
    /// Describes the position of the vertex in normalized device coordinates.
    pub position: [f32; 3],
    /// Describes the color of the vertex in normalized rgb.
    pub color: [f32; 3],
}

impl Vertex {
    /// Constructs a new vertex from a position and color.
    pub fn new(position: [f32; 3], color: [f32; 3]) -> Self {        
        Self {
            position,
            color,
        }
    }

    pub(crate) fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: VertexFormat::Float32x3
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: VertexFormat::Float32x3
                },
            ]

        }
    }
}

impl From<Vector2<f32>> for Vertex {
    fn from(value: Vector2<f32>) -> Self {
        Vertex { 
            position: [value.x, value.y, 0.0], 
            color: crate::types::color::Color::WHITE.into() }
    }
}