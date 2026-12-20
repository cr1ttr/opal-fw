/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - graphics.rs                                             \*/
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

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::fmt::Debug;
use std::sync::Arc;

use log::warn;
use crate::math::{sample_cubic_curve, sample_quadratic_curve};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use wgpu::{
    Adapter, 
    BufferUsages, 
    ColorWrites, 
    Device, 
    FrontFace, 
    Instance, 
    PolygonMode, 
    PresentMode, 
    PrimitiveState, 
    PrimitiveTopology, 
    RenderPass, 
    RenderPipeline, 
    Surface, 
    SurfaceColorSpace, 
    SurfaceConfiguration, 
    TextureUsages
};

use winit::dpi::PhysicalSize;
use winit::window::Window;
use crate::types::vector::{Vector2, Vector2I};
use crate::types::vertex::Vertex;
use crate::vtx;
use crate::types::color::Color;


#[derive(Debug, Clone)]

pub(crate) enum DrawCommand {
    Clear(Color),
    QuadraticCurve { 
        points: [Vector2<f32>; 3],
        resolution: usize,
        color: Color
    },
    CubicCurve { 
        points: [Vector2<f32>; 4],
        resolution: usize,
        color: Color
    },
    Primitive {
        kind: PrimitiveTopology,
        vertex_buffer: Vec<Vertex>,
        index_buffer: Vec<u32>
    },
    Circle {
        position: Vector2<f32>,
        radius: usize, 
        color: Color,
        resolution: usize
    },
    Rect {
        position: Vector2<f32>,
        size: Vector2I<usize>,
        color: Color
    }
}

impl DrawCommand {
    pub(crate) fn dispatch_cmd (
        &self, 
        gfx: &mut GraphicsSubsytem, 
        render_pass: &mut RenderPass
    ) {
        match self {
            DrawCommand::CubicCurve { points, resolution, color } => {
                gfx.render_cubic_curve(
                    points,
                    render_pass, 
                    *color,
                    *resolution
                )
            }

            DrawCommand::Primitive { 
                kind, 
                vertex_buffer, 
                index_buffer 
            } => {
                gfx.render_primitive (
                    render_pass, 
                    *kind, 
                    vertex_buffer, 
                    index_buffer
                );
            }

            DrawCommand::Circle {
                position,
                radius,
                resolution,
                color,
            } => { 
                gfx.render_circle(render_pass, *position, *radius, *resolution, *color); 
            },

            DrawCommand::QuadraticCurve { 
                points, 
                resolution, 
                color 
            } => {
                gfx.render_quadratic_curve(render_pass, points, *color, *resolution);
            }
            
            DrawCommand::Rect {
                position,
                size,
                color,
            } => {
                gfx.render_rect(render_pass, *position, *size, *color);
            }
            
            _ => warn!("Trying to draw with an unimplemented command...")
        }
    }
}

pub struct SurfaceInfo {
    pub surface: Surface<'static>,
    pub config: SurfaceConfiguration
}

impl SurfaceInfo {
    pub(crate) fn new(
        instance: &Instance, 
        window: Arc<Window>,
        adapter: &Adapter,
    ) -> Self {
        let surface = instance.create_surface(window.clone())
            .expect("unable to create the surface")
        ;

        let config = Self::create_surface_configuration(
            &surface, 
            adapter, 
            window.inner_size()
        );

        Self { surface, config }
    }

    pub(crate) fn create_surface_configuration (
        surface: &Surface<'static>,
        adapter: &Adapter,
        size: PhysicalSize<u32>
    ) -> SurfaceConfiguration {
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats[0];
        let alpha_mode = caps.alpha_modes[0];

        SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: SurfaceColorSpace::Auto,
            width: size.width,
            height: size.height,
            present_mode: PresentMode::Fifo,
            desired_maximum_frame_latency: 2,
            alpha_mode: alpha_mode,
            view_formats: vec![],
        }
    }
}


pub struct GraphicsSubsytem {
    pub device: Arc<Device>,
    pub(crate) draw_commands: Vec<DrawCommand>,
    pub primitive_pipeline: PrimitivePipeline,
    pub surface_size: Vector2I<u32>
}

impl GraphicsSubsytem {
    pub(crate) fn new (
        device: Arc<Device>, 
        surface_config: &SurfaceConfiguration
    ) -> Self {
        Self { 
            device: device.clone(),
            draw_commands: vec![], 
            primitive_pipeline: PrimitivePipeline::new(&device.clone(), &surface_config),
            surface_size: Vector2I::new(surface_config.width, surface_config.height)
        }
    }

    pub fn cls(&mut self, color: Color) {
        // don't bother handling any other draws because clear screen will just overwrite
        self.draw_commands.clear();
        self.draw_commands.push(DrawCommand::Clear(color));
    }

    pub(crate) fn render_primitive (
        &mut self, 
        render_pass: &mut RenderPass,
        kind: PrimitiveTopology,
        vertices: &Vec<Vertex>,
        indices: &Vec<u32>
    ) {
        let Some(pipeline) = self.primitive_pipeline.get(kind) else { return };
        render_pass.set_pipeline(pipeline);

        let vertex_buffer = self.device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: &bytemuck::cast_slice(vertices),
            usage: BufferUsages::VERTEX,
        });

        render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));

        if indices.len() > 0 {
            let index_buffer = self.device.create_buffer_init(&BufferInitDescriptor {
                label: None,
                contents: &bytemuck::cast_slice(indices),
                usage: BufferUsages::INDEX,
            });

            render_pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            render_pass.draw_indexed(0..indices.len() as u32, 0, 0..1);
        }

        render_pass.draw(0..vertices.len() as u32, 0..1);
    }

    pub(crate) fn render_rect (
        &mut self,
        render_pass: &mut RenderPass,
        position: Vector2<f32>,
        size: Vector2I<usize>,
        color: Color
    ) {
        let tl = position;
        let tr = position + Vector2::new(1.0, 0.0) * size.x as f32; 
        let bl = position + Vector2::new(0.0, 1.0) * size.y as f32; 
        let br = position + Vector2::new(size.x as f32, size.y as f32); 

        let vertices: Vec<Vertex> = vec![tl, tr, bl, br]
            .into_iter()
            .map(|p| p.to_vertex(self.surface_size, color))
            .collect()    
        ;
        
        let indices = vec![
            0, 1, 2,
            1, 2, 3
        ];

        self.render_primitive(render_pass, PrimitiveTopology::TriangleList, &vertices, &indices);
    }

    pub(crate) fn render_circle (
        &mut self,
        render_pass: &mut RenderPass,
        position: Vector2<f32>,
        radius: usize,
        resolution: usize,
        color: Color
    ) {
        let step_v: f32 = TAU / resolution as f32;

        let mut vertices: Vec<Vertex> = vec![];
        let mut indices: Vec<u32> = vec![];

        vertices.push(position.to_vertex(self.surface_size, color));

        for i in 0..resolution {
            let theta = step_v * i as f32;
            let pos: Vector2<f32> = theta.sin_cos().into();
            let pos = pos * radius as f32 + position;
            vertices.push(pos.to_vertex(self.surface_size, color));
        }

        for i in 0..resolution {
            let current = i + 1;
            let next = ((i + 1) % resolution) + 1;
            indices.extend_from_slice(&[0, current as u32, next as u32]);
        }

        self.render_primitive(
            render_pass, 
            PrimitiveTopology::TriangleList, 
            &vertices, 
            &indices
        );
    }

    pub(crate) fn render_quadratic_curve (
        &mut self,
        render_pass: &mut RenderPass,
        points: &[Vector2<f32>; 3],
        color: Color,
        segments: usize
    ) {
        let (p0, p1, p2) = (
            points[0],
            points[1],
            points[2]
        );

        let n = segments;
        let mut point_list = vec![];

        for i in 0..n {
            let t0: f32 = i as f32 / n as f32;
            let t1: f32 = (i as f32 + 1 as f32) / n as f32;

            let vec1 = sample_quadratic_curve(p0, p1, p2, t0);
            let vec2 = sample_quadratic_curve(p0, p1, p2, t1);
            point_list.push(vec1);
            point_list.push(vec2);
        }

        let v = point_list.iter().map(|v| v.to_vertex(self.surface_size, color)).collect::<Vec<Vertex>>();
        self.render_primitive(render_pass, PrimitiveTopology::LineList, &v, &vec![]);
    }

    pub(crate) fn render_cubic_curve (
        &mut self, 
        points: &[Vector2<f32>; 4],
        render_pass: &mut RenderPass,
        color: Color,
        segments: usize
    ) {
        let (p0, p1, p2, p3) = (
            points[0],
            points[1],
            points[2],
            points[3]
        );

        let n = segments;
        let mut point_list = vec![];

        for i in 0..n {
            let t0: f32 = i as f32 / n as f32;
            let t1: f32 = (i as f32 + 1 as f32) / n as f32;

            let vec1 = sample_cubic_curve(p0, p1, p2, p3, t0);
            let vec2 = sample_cubic_curve(p0, p1, p2, p3, t1);
            point_list.push(vec1);
            point_list.push(vec2);
        }

        let v = point_list.iter().map(|v| v.to_vertex(self.surface_size, color)).collect::<Vec<Vertex>>();
        self.render_primitive(render_pass, PrimitiveTopology::LineList, &v, &vec![]);
    }
}

pub struct PrimitivePipeline {
    pipelines: HashMap<PrimitiveTopology, RenderPipeline>,
}

impl PrimitivePipeline {
    pub(crate) fn new(device: &Device, surface_config: &SurfaceConfiguration) -> Self {
        let mut pipelines = HashMap::<PrimitiveTopology, RenderPipeline>::new();

        let topology_list = [ 
            PrimitiveTopology::LineList,
            PrimitiveTopology::LineStrip,
            PrimitiveTopology::PointList,
            PrimitiveTopology::TriangleStrip,
            PrimitiveTopology::TriangleList,
        ];

        for topology in topology_list {
            pipelines.insert(
                topology, 
                create_topology_pipeline(
                    device, 
                    &surface_config, 
                    topology,
                )
            );
        }
        
        Self {
            pipelines,
        }
    }

    pub fn get(&self, topology: PrimitiveTopology) -> Option<&RenderPipeline> {
        if let Some(pipeline) = self.pipelines.get(&topology) {
            Some(pipeline)
        } else {
            eprintln!("Trying to use a pipeline that doesn't exist yet. Create it.");
            None
        }
    }
}


pub(crate) fn create_topology_pipeline (
    device: &Device, 
    surface_config: &SurfaceConfiguration,
    topology: PrimitiveTopology,
) -> RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { 
        label: None,
        source: wgpu::ShaderSource::Wgsl(include_str!("shaders/unlit.wgsl").into()) 
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { 
        label: None, 
        layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor::default())), 
        vertex: wgpu::VertexState { 
            module: &shader, 
            entry_point: Some("vs_main"), 
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(Vertex::desc())]
        }, 
        primitive: PrimitiveState {
            topology,
            strip_index_format: None,
            front_face: FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: PolygonMode::Fill,
            conservative: false,
        }, 
        depth_stencil: None,
        multisample: wgpu::MultisampleState { 
            count: 1, 
            mask: !0, 
            alpha_to_coverage_enabled: false
        }, 
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: surface_config.format,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: ColorWrites::ALL
            })],
        }), 
        multiview_mask: None,
        cache: None
    })
}



