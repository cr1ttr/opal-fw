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
use std::fmt::Debug;
use std::num::{NonZero, NonZeroUsize};
use std::sync::Arc;

use log::warn;
use num_traits::Float;
use wgpu::PolygonMode::{Fill, Line, Point};
use wgpu::PrimitiveTopology::{LineList, PointList, TriangleList, TriangleStrip};
use wgpu::util::{BufferInitDescriptor, DeviceExt};

use wgpu::{
    Adapter, 
    Buffer, 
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

use wgpu::Color;
use winit::dpi::PhysicalSize;
use winit::window::Window;
use crate::vector::Vector2;
use crate::vertex::Vertex;
use crate::vtx;

#[derive(Debug, Clone)]
pub(crate) enum DrawCommand {
    Clear(Color),
    Triangle([Vertex; 3]),
    Line([Vertex; 2]),
    Point(Vertex),
    PointList(Vec<Vertex>),
    TriangleList(Vec<[Vertex; 3]>),
    #[allow(unused)]
    Quad([Vertex; 4]),
    TriangleListWireFrame(Vec<Vertex>),
    LineList(Vec<Vertex>),
    CubicCurve([Vector2<f32>; 4])
}

impl DrawCommand {
    pub(crate) fn dispatch_cmd(&self, gfx: &mut GraphicsSubsytem, render_pass: &mut RenderPass) {
        match self {
            DrawCommand::Triangle(v)              => gfx.render_primitive(render_pass, &v.to_vec(), TriangleList, Fill),
            DrawCommand::Line(v)                  => gfx.render_primitive(render_pass, &v.to_vec(), LineList, Fill),
            DrawCommand::Point(v)                 => gfx.render_primitive(render_pass, &vec![*v], PointList, Fill),
            DrawCommand::PointList(v)             => gfx.render_primitive(render_pass, v, PointList, Fill),
            DrawCommand::TriangleList(v)          => gfx.render_primitive(render_pass, &v.into_iter().cloned().flatten().collect(), TriangleList, Fill),
            DrawCommand::TriangleListWireFrame(v) => gfx.render_primitive(render_pass, v, TriangleList, Line),
            DrawCommand::Quad(v)                  => gfx.render_primitive(render_pass, &v.to_vec(), TriangleStrip, Fill),
            DrawCommand::LineList(v)              => gfx.render_primitive(render_pass, v, LineList, Fill),
            DrawCommand::CubicCurve(v)            => gfx.render_cubic_curve(v[0], v[1], v[2], v[3], render_pass, NonZeroUsize::new(16).unwrap()),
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
    pub vertex_buffer: Option<Buffer>
}

impl GraphicsSubsytem {
    pub(crate) fn new(device: Arc<Device>, surface_config: &SurfaceConfiguration) -> Self {
        Self { 
            device: device.clone(),
            draw_commands: vec![], 
            primitive_pipeline: PrimitivePipeline::new(&device.clone(), surface_config),
            vertex_buffer: None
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
        vertices: &Vec<Vertex>,
        primitive: PrimitiveTopology,
        mode: PolygonMode
    ) {
        let Some(pipeline) = self.primitive_pipeline.get(primitive, mode) else { return };
        render_pass.set_pipeline(pipeline);

        self.vertex_buffer = Some(self.device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: &bytemuck::cast_slice(vertices),
            usage: BufferUsages::VERTEX,
        }));

        render_pass.set_vertex_buffer(0, self.vertex_buffer.as_ref().unwrap().slice(..));
        render_pass.draw(0..vertices.len() as u32, 0..1);
    }

    pub fn sample_cubic_curve<T: Float> (
        &mut self, 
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

    pub(crate) fn render_cubic_curve<T: Float + Debug>(
        &mut self, 
        p0: Vector2<T>, 
        p1: Vector2<T>,
        p2: Vector2<T>,
        p3: Vector2<T>,
        render_pass: &mut RenderPass,
        segments: NonZero<usize>
    ) {
        let n = segments.get();
        let mut point_list = vec![];

        for i in 0..segments.get() {
            let t0: T = num_traits::cast(i as f64 / n as f64).unwrap();
            let t1: T = num_traits::cast((i + 1) as f64 / n as f64).unwrap();

            let vec1 = self.sample_cubic_curve(p0, p1, p2, p3, t0);
            let vec2 = self.sample_cubic_curve(p0, p1, p2, p3, t1);
            point_list.push(vec1);
            point_list.push(vec2);
        }

        let v = point_list.iter().map(|v| {
            vtx!(
                num_traits::cast(v.x).unwrap(), 
                num_traits::cast(v.y).unwrap(), 
                crate::color::Color::WHITE
            )
        }).collect::<Vec<Vertex>>();

        self.render_primitive(render_pass, &v, PrimitiveTopology::LineList, PolygonMode::Fill);
    }
}

pub struct PrimitivePipeline {
    pipelines: HashMap<(PrimitiveTopology, PolygonMode), RenderPipeline>,
}

impl PrimitivePipeline {
    pub(crate) fn new(device: &Device, surface_config: &SurfaceConfiguration) -> Self {
        let mut pipelines = HashMap::<(PrimitiveTopology, PolygonMode), RenderPipeline>::new();

        let topology_list = [ 
            PrimitiveTopology::LineList,
            PrimitiveTopology::LineStrip,
            PrimitiveTopology::PointList,
            PrimitiveTopology::TriangleStrip,
            PrimitiveTopology::TriangleList,
        ];

        for topology in topology_list {
            pipelines.insert(
                (topology, PolygonMode::Fill), 
                create_topology_pipeline(
                    device, 
                    surface_config, 
                    topology,
                    PolygonMode::Fill
                )
            );

            pipelines.insert(
                (topology, PolygonMode::Line), 
                create_topology_pipeline(
                    device, 
                    surface_config, 
                    topology,
                    PolygonMode::Line
                )
            );

            pipelines.insert(
                (topology, PolygonMode::Line), 
                create_topology_pipeline(
                    device, 
                    surface_config, 
                    topology,
                    PolygonMode::Point
                )
            );
        }
        
        Self {
            pipelines,
        }
    }

    pub fn get(&self, topology: PrimitiveTopology, polygon_mode: PolygonMode) -> Option<&RenderPipeline> {
        if let Some(pipeline) = self.pipelines.get(&(topology, polygon_mode)) {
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
    polygon_mode: PolygonMode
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
            polygon_mode,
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



