/*\==============================================================[-  o  x]===\*/
/*\  OpalFramework - app.rs                                                  \*/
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

use std::{fmt::Debug, sync::Arc};

use wgpu::{
    Adapter, 
    Device, 
    DeviceDescriptor, 
    FeaturesWGPU, 
    Instance, 
    InstanceDescriptor, 
    LoadOp, 
    Operations, 
    Queue, 
    RenderPassColorAttachment, 
    RequestAdapterOptions, 
    StoreOp, 
    Surface, 
    SurfaceConfiguration, 
    SurfaceTexture, 
    TextureViewDescriptor
};

use winit::{
    dpi::PhysicalSize, event::{ElementState, MouseButton, WindowEvent}, event_loop::EventLoop, window::{
        Window, 
        WindowAttributes
    }
};

use crate::{
    color::Color, generic::Float, graphics::{
        DrawCommand, 
        GraphicsSubsytem, 
        SurfaceInfo
    }, math::remap, vector::{Vector2, Vector2I}, vertex::Vertex
};

/// The entry point for all things `opal_fw`.
pub trait ApplicationHandler {
    fn init(&mut self, ctx: &mut ApplicationContext);
    fn update(&mut self, ctx: &mut ApplicationContext);
    fn draw(&mut self, ctx: &mut ApplicationContext);
    
    #[allow(unused)]
    fn input(&mut self, ctx: &mut ApplicationContext) {}
}


/// Runs an application that implements [`self::ApplicationHandler`]
pub fn run<T: ApplicationHandler>(app: &mut T) {
    let event_loop = EventLoop::new().expect("couldn't create event loop");
    let mut app_adapter = ApplicationAdapter { app, ctx: None }; 
    event_loop.run_app(&mut app_adapter).expect("couldn't run app");
}

// An application adapter for interfacing with `winit`.
struct ApplicationAdapter<'a, T: ApplicationHandler> {
    app: &'a mut T,
    ctx: Option<ApplicationContext>
}

impl<'a, T: ApplicationHandler> winit::application::ApplicationHandler for ApplicationAdapter<'a, T> {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        
        if self.ctx.is_some() { return; }
        event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);

        let attrs = WindowAttributes::default();
        let window = event_loop.create_window(attrs).expect("couldn't create window");
        let window = Arc::new(window);

        self.ctx = Some(pollster::block_on(ApplicationContext::new(window)));

        self.app.init(self.ctx.as_mut().unwrap());
    }

    fn window_event (
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        let Some(ctx) = self.ctx.as_mut() else { return; };

        ctx.mouse.button = None;
        ctx.mouse.pressed = false;
        ctx.mouse.released = false;

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::CursorMoved { device_id: _, position } => {
                ctx.mouse.position = Vector2 { x: position.x, y: position.y };

                let s_size = ctx.surface_size();
                let w_size = ctx.window_size();

                ctx.mouse.position.x = remap(0.0, w_size.x as f64, 0.0, s_size.y as f64, ctx.mouse.position.x);
                ctx.mouse.position.y = remap(0.0, w_size.x as f64, s_size.y as f64, 0.0, ctx.mouse.position.y);
            },
            WindowEvent::MouseInput { device_id: _, state, button } => {
                ctx.mouse.button = Some(button);
                ctx.mouse.pressed = state == ElementState::Pressed;
                ctx.mouse.released = state == ElementState::Released;
                
            }
            WindowEvent::RedrawRequested => {
                ctx.gfx.vertex_buffer = None;
                ctx.gfx.draw_commands.clear();
                self.app.update(ctx);
                self.app.draw(ctx);
                ctx.finish_frame();
                ctx.frame_count += 1;
            },
            WindowEvent::Resized(size) => ctx.resize_surface(size.width, size.height),
            _ => ()
        }
    }
}

/// Contains everything necessary to create applications with Opal.
pub struct ApplicationContext {
    pub window: Arc<Window>,
    pub(crate) device: Arc<Device>,
    pub(crate) queue: Queue,
    pub gfx: GraphicsSubsytem,
    pub(crate) surface_info: SurfaceInfo,
    pub frame_count: u128,
    pub mouse: Mouse
}

pub struct Mouse {
    pub position: Vector2<f64>,
    pub pressed: bool,
    pub released: bool,
    pub button: Option<MouseButton>
}

impl ApplicationContext {
    async fn get_device_and_queue(adapter: &Adapter) -> (Device, Queue) {
        adapter.request_device(&DeviceDescriptor {
            required_features: wgpu::Features { 
                features_wgpu: FeaturesWGPU::POLYGON_MODE_LINE | FeaturesWGPU::POLYGON_MODE_POINT, 
                ..Default::default()
            },
            ..Default::default()
        })
            .await.expect("unable to request the device")
    }

    async fn get_adapter(instance: &Instance) -> Adapter {
        let opts = RequestAdapterOptions::default();
        instance.request_adapter(&opts)
            .await.expect("unable to request adapter")
    }

    fn create_instance() -> Instance {
        let desc = InstanceDescriptor::new_without_display_handle();
        Instance::new(desc)
    }

    pub async fn new(window: Arc<Window>) -> Self {
        let instance = Self::create_instance();
        let adapter = Self::get_adapter(&instance).await;
        let surface_info = SurfaceInfo::new(&instance, window.clone(), &adapter);
        let (device, queue) = Self::get_device_and_queue(&adapter).await;
        let device = Arc::new(device);
        let gfx = GraphicsSubsytem::new(device.clone(), &surface_info.config);

        Self {
            window,
            device: device.clone(),
            queue,
            surface_info,
            gfx,
            frame_count: 0,
            mouse: Mouse { position: Vector2 { x: 0.0, y: 0.0 }, pressed: false, released: false, button: None }
        }
    } 

    pub fn resize_window(&mut self, size: Vector2I<u32>) {
        let _ = self.window.request_inner_size(PhysicalSize::new(size.x, size.y));
    }

    pub fn get_surface(&self) -> &Surface<'static> {
        &self.surface_info.surface
    }

    pub fn get_surface_config(&self) -> &SurfaceConfiguration {
        &self.surface_info.config
    }

    pub fn resize_surface(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_info.config.width = width;
            self.surface_info.config.height = height;
            self.surface_info.surface.configure(&self.device, &self.surface_info.config);
        }
    }

    pub fn set_title(&mut self, title: &str) {
        self.window.set_title(title);
    }

    pub fn set_resizeable(&mut self, resizable: bool) {
        self.window.set_resizable(resizable);
    }


    fn finish_frame(&mut self) {
        let Some(output) = self.create_surface_texture() else { return };
        let view = output.texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let clear_color = match self.gfx.draw_commands.first() {
            Some(DrawCommand::Clear(color)) => *color,
            _ => Color::BLACK,
        };

        let color_attachments = &[Some(RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load: LoadOp::Clear(wgpu::Color { 
                    r: clear_color.r as f64, 
                    g: clear_color.g as f64, 
                    b: clear_color.b as f64, 
                    a: 1.0
                }),
                store: StoreOp::Store,
            },
        })];

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { 
                label: Some("Render Pass"), 
                color_attachments,
                depth_stencil_attachment: None, 
                timestamp_writes: None, 
                occlusion_query_set: None, 
                multiview_mask: None 
            });
            
            for command in self.gfx.draw_commands.clone() {
                command.dispatch_cmd(&mut self.gfx, &mut render_pass);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
    }

    pub fn draw_wireframe(&mut self, mut vertices: Vec<Vertex>) {
        vertices.iter_mut().for_each(|v| self.vert_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::TriangleListWireFrame(vertices));
    }

    pub fn draw_triangle_list(&mut self, mut vertices: Vec<[Vertex; 3]>) {
        vertices.iter_mut().for_each(|v| v.iter_mut().for_each(|v| self.vert_to_clip_space(v)));
        self.gfx.draw_commands.push(DrawCommand::TriangleList(vertices));
    }

    pub fn draw_point(&mut self, mut vertex: Vertex) {
        self.vert_to_clip_space(&mut vertex);
        self.gfx.draw_commands.push(DrawCommand::Point(vertex));
    }

    pub fn draw_point_list(&mut self, mut vertices: Vec<Vertex>) {
        vertices.iter_mut().for_each(|v| self.vert_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::PointList(vertices));
    }

    pub fn draw_triangle(&mut self, mut vertices: [Vertex; 3]) {
        vertices.iter_mut().for_each(|v| self.vert_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::Triangle(vertices));
    }

    pub fn draw_line(&mut self, mut vertices: [Vertex; 2]) {
        vertices.iter_mut().for_each(|v| self.vert_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::Line(vertices));
    }

    pub fn draw_line_list(&mut self, mut vertices: Vec<Vertex>) {
        vertices.iter_mut().for_each(|v| self.vert_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::LineList(vertices));
    }

    pub fn draw_cubic_curve(&mut self, mut points: [Vector2<f32>; 4]) {
        points.iter_mut().for_each(|v| self.vec_to_clip_space(v));
        self.gfx.draw_commands.push(DrawCommand::CubicCurve(points));
    }

    // pub fn draw_quad(&mut self, mut vertices: [Vertex; 4]) {

    // }

    pub fn window_size(&self) -> Vector2I<u32> {
        let size = self.window.inner_size();
        Vector2I::new(size.width, size.height)
    }

    pub fn surface_size(&self) -> Vector2I<u32> {
        let w = self.surface_info.config.width;
        let h = self.surface_info.config.height;
        Vector2I::new(w, h)
    } 

    // NOTE: could potentially be a copy-on-write in the event that a vertex is already in clip space.
    fn vert_to_clip_space(&self, vertex: &mut Vertex) {
        let w = self.get_surface_config().width;
        let h = self.get_surface_config().height;

        vertex.position[0] = remap(0.0, w as f32, -1.0, 1.0, vertex.position[0]);
        vertex.position[1] = remap(0.0, h as f32, -1.0, 1.0, vertex.position[1]);
    }

    fn vec_to_clip_space<T: Float + Debug>(&self, vertex: &mut Vector2<T>) {
        let w = self.get_surface_config().width;
        let h = self.get_surface_config().height;

        vertex.x = remap(T::zero(), T::from_f64(w.into()), T::from_f64(-1.0), T::from_f64(1.0), vertex.x);
        vertex.y = remap(T::zero(), T::from_f64(h.into()), T::from_f64(-1.0), T::from_f64(1.0), vertex.y);
    }

    fn create_surface_texture(&self) -> Option<SurfaceTexture> {
        match self.surface_info.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => Some(surface_texture),
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => Some(surface_texture),
            _ => None
        }
    }
}
