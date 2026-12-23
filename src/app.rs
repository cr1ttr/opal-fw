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

//! This module defines the application life cycle.

use std::sync::Arc;

use wgpu::{
    Adapter, 
    Device, 
    DeviceDescriptor, 
    FeaturesWGPU, 
    Instance, 
    InstanceDescriptor, 
    LoadOp, 
    Operations, 
    PrimitiveTopology, 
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
    dpi::PhysicalSize, 
    event::{
        ElementState, 
        MouseButton, 
        WindowEvent
    }, 
    event_loop::EventLoop, 
    window::{
        Window, 
        WindowAttributes
    }
};

use crate::{
    types::color::Color, graphics::{
        DrawCommand::{self, CubicCurve}, 
        GraphicsSubsytem, 
        SurfaceInfo
    }, 
    math::remap, 
    types::vector::{Vector2, Vector2I}, 
};

/// The entry point and application life-cycle hooks for opal.
/// 
/// Passes a mutable [`ApplicationContext`] through each of its functions.
/// This is what gives you easy access to the opal API.
/// 
/// Your app data is accessed through `self`, while working with opal is accessed through the [`ApplicationContext`].
/// 
/// # Examples 
/// 
/// ```
/// struct App {
///     player_velocity: Vector2
/// }
/// 
/// impl ApplicationHandler for App {
///     fn init(&mut self, ctx: &mut ApplicationContext) {
///         self.player_velocity = Vector2::new(10.0, 0.0) // initially sets the player velocity to move right
///         ctx.set_title("Infinite Runner") // sets the window title
///     }
///     
///     fn update(&mut self, ctx: &mut ApplicationContext) {}
///     fn draw(&mut self, ctx: &mut ApplicationContext) {}
/// }
/// ```
pub trait ApplicationHandler {
    /// The initialization callback, this is called when the application is initialized.
    /// 
    /// Initialize application data or opal behavior here.
    /// 
    /// # Note
    /// Due to current application lifecycle quirks, some things may not properly work in this function.
    fn init(&mut self, ctx: &mut ApplicationContext);
    
    /// The update callback, currently this is called whenever a redraw is requested.
    /// Currently there is no way to set fps, it is set to poll and tied to your monitor's refresh rate.
    /// 
    /// In the future, this will likely operate in a different manner.
    fn update(&mut self, ctx: &mut ApplicationContext);

    /// The update callback, whenever a redraw is request.
    /// Currently there is no way to set fps, it is set to poll and tied to your monitor's refresh rate.
    /// 
    /// In the future this will likely operate in a diferent manner.
    fn draw(&mut self, ctx: &mut ApplicationContext);
    
    /// An input callback, this is planned to be called whenever an input event is received.
    /// 
    /// # Note
    /// 
    /// This callback is currently unimplemented and never actually called in the application lifecycle.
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
                ctx.mouse.position.y = remap(0.0, w_size.y as f64, s_size.y as f64, 0.0, ctx.mouse.position.y);
            },
            WindowEvent::MouseInput { device_id: _, state, button } => {
                ctx.mouse.button = Some(button);
                ctx.mouse.pressed = state == ElementState::Pressed;
                ctx.mouse.released = state == ElementState::Released;
                
            }
            WindowEvent::RedrawRequested => {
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

/// Contains everything necessary to create applications with opal.
pub struct ApplicationContext {
    /// Gives you the handle to the window, currently only useful if opal doesn't allow you to do something that you know `wgpu` supports.
    pub window: Arc<Window>,
    pub(crate) device: Arc<Device>,
    pub(crate) queue: Queue,
    pub(crate) gfx: GraphicsSubsytem,
    pub(crate) surface_info: SurfaceInfo,
    /// This is the amount of drawn frames since the start of the application.
    /// A very primitive timer, useful in combination with interpolation functions in [`crate::math`] and modulo.
    pub frame_count: u128,
    /// Access to mouse state. 
    pub mouse: Mouse
}

/// A struct that defines the last mouse state this frame.
/// 
/// Unfortunately the way opal has this set up currently, you may not be able to receive seperate or multiple mouse events within the same frame.
pub struct Mouse {
    /// The position of the mouse.
    pub position: Vector2<f64>,
    /// If a mouse button was pressed on this frame.
    pub pressed: bool,
    /// If a mouse button was released on this frame.
    pub released: bool,
    /// Which button emit the event.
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

    pub(crate) async fn new(window: Arc<Window>) -> Self {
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

    /// Requests the window to be resized, this is the inner size of the window (excluding the title and borders).
    pub fn resize_window(&mut self, size: Vector2I<u32>) {
        let _ = self.window.request_inner_size(PhysicalSize::new(size.x, size.y));
    }

    pub(crate) fn get_surface(&self) -> &Surface<'static> {
        &self.surface_info.surface
    }

    pub(crate) fn get_surface_config(&self) -> &SurfaceConfiguration {
        &self.surface_info.config
    }

    /// Resizes the inner surface, not to be confused with window size.
    /// In other applications this is called the 'viewport'.
    pub fn resize_surface(&mut self, width: u32, height: u32) {
        self.surface_info.config.width = width;
        self.surface_info.config.height = height;
        self.surface_info.surface.configure(&self.device, &self.surface_info.config);
        self.gfx.surface_size = Vector2I::new(width, height);
    }

    /// Sets the title of the window.
    pub fn set_title(&mut self, title: &str) {
        self.window.set_title(title);
    }

    /// Allows/Disallows window resizability.
    pub fn set_resizeable(&mut self, resizable: bool) {
        self.window.set_resizable(resizable);
    }

    fn finish_frame(&mut self) {

        let Some(output) = self.create_surface_texture() else { return };
        let view = output.texture.create_view(&TextureViewDescriptor::default());
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        let clear_color = match self.gfx.draw_commands.first() {
            Some(DrawCommand::Clear(color)) => *color,
            _ => Color { r: 0.0125, g: 0.0125, b: 0.0125 },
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

            let gfx = &mut self.gfx;

            for command in gfx.draw_commands.clone() {
                command.dispatch_cmd(gfx, &mut render_pass);
            }            
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
    }

    // Pixel Draw Operations

    /// Draws a singular pixel at a point with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to draw multiple pixels, use [`ApplicationContext::draw_pixel_list`] instead.
    pub fn draw_pixel(&mut self, point: Vector2<f32>, color: Color) {
        self.draw_primitive(PrimitiveTopology::PointList, &vec![point], &vec![], color);
    }

    /// Draws a pixel at each point in the collection with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    pub fn draw_pixel_list(&mut self, points: &Vec<Vector2<f32>>, color: Color) {
        self.draw_primitive(PrimitiveTopology::PointList, points, &vec![], color);
    }

    // Line Draw Operations

    /// Draws a line with a start and end point with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to draw multiple lines, use: 
    /// - [`ApplicationContext::draw_line_list`] 
    /// - [`ApplicationContext::draw_line_list_indexed`] 
    /// - [`ApplicationContext::draw_line_strip`] 
    pub fn draw_line(&mut self, points: &[Vector2<f32>; 2], color: Color) {
        self.draw_primitive(PrimitiveTopology::LineList, &points.to_vec(), &vec![], color);
    }

    /// Draws a list of lines with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    ///
    /// If you want to control indices, use [`ApplicationContext::draw_line_list_indexed`]
    pub fn draw_line_list(&mut self, points: &Vec<Vector2<f32>>, color: Color) {
        self.draw_primitive(PrimitiveTopology::LineList, &points.to_vec(), &vec![], color);
    }

    /// Draws a strip of lines with a given color.
    /// 
    /// # Notes
    /// 
    /// Vertices `[0, 1, 2]` will be drawn into lines `[0, 1]` and `[0, 2]`
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to control indices, use [`ApplicationContext::draw_line_list_indexed`]
    pub fn draw_line_strip(&mut self, points: &Vec<Vector2<f32>>, color: Color) {
        self.draw_primitive(PrimitiveTopology::LineStrip, &points.to_vec(), &vec![], color);
    }

    /// Draws a line list with indices with a given color, to instruct the GPU on which vertices to connect.
    /// 
    /// # Notes
    /// 
    /// Vertices `[0, 1, 2, 3]` with indices `[0, 1, 0, 2, 0, 3]` results in the following lines:
    /// `[0, 1]`, `[0, 2]`, `[0, 3]`.
    /// 
    /// Points are expected to be in screen space.
    pub fn draw_line_list_indexed(&mut self, points: &Vec<Vector2<f32>>, indices: &Vec<[u32; 2]>, color: Color) {
        self.draw_primitive(PrimitiveTopology::LineList, &points.to_vec(), &indices.concat(), color);
    }

    
    // Triangle Draw Operations

    /// Draws a triangle with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to draw multiple triangles, use: 
    /// - [`ApplicationContext::draw_triangle_list`] 
    /// - [`ApplicationContext::draw_triangle_list_indexed`] 
    /// - [`ApplicationContext::draw_triangle_strip`] 
    pub fn draw_triangle(&mut self, points: &[Vector2<f32>; 3], color: Color) {
        self.draw_primitive(PrimitiveTopology::TriangleList, &points.to_vec(), &vec![], color);
    }

    /// Draws a strip of triangles with a given color.
    /// 
    /// # Notes
    /// 
    /// This is also known as a 'triangle fan'.
    /// 
    /// Vertices `[0, 1, 2, 3]` will be drawn into triangles `[0, 1, 2]` and `[1, 2, 3]`
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to control indices, use [`ApplicationContext::draw_line_list_indexed`]
    pub fn draw_triangle_strip(&mut self, points: &Vec<Vector2<f32>>, color: Color) {
        self.draw_primitive(PrimitiveTopology::TriangleStrip, &points, &vec![], color);
    }

    /// Draws a list of triangles with a given color.
    /// 
    /// # Notes
    /// 
    /// Points are expected to be in screen space.
    /// 
    /// If you want to control indices, use [`ApplicationContext::draw_line_list_indexed`]
    pub fn draw_triangle_list(&mut self, points: &Vec<[Vector2<f32>; 3]>, color: Color) {
        self.draw_primitive(PrimitiveTopology::LineList, &points.concat(), &vec![], color);
    }

    /// Draws a triangle list with indices with a given color, to instruct the GPU on which vertices to connect.
    /// 
    /// # Notes
    /// 
    /// Vertices `[0, 1, 2, 3]` with indices `[0, 1, 2, 3, 0, 1]` results in the following triangles:
    /// `[0, 1, 2]`, `[3, 0, 1]`.
    /// 
    /// Points are expected to be in screen space.
    pub fn draw_triangle_list_indexed(&mut self, points: &Vec<Vector2<f32>>, indices: &Vec<[u32; 3]>, color: Color) {
        self.draw_primitive(PrimitiveTopology::TriangleStrip, &points, &indices.concat(), color);
    }

    /// Draws a filled circle at a point with a given radius, resolution and color.
    /// 
    /// The resolution defines how many outer points are used to create the circle.
    /// 
    /// By consequence of rotational symmetry, this function can be used to create various n-gons:
    ///
    /// - Triangles (Resolution: 3) 
    /// - Diamonds  (Resolution: 4)
    /// - Pentagons (Resolution: 5)
    /// - Hexagons  (Resolution: 6)
    /// - Heptagons (Resolution: 7)
    /// - Octagons  (Resolution: 8)
    /// 
    /// The higher the resolution, the more clean the edges become, if you don't know what resolution to use, I recommend `16-32`.
    /// This size will depend on your viewport resolution and how big the circle is.
    /// 
    /// # Note
    /// Currently there is no way to draw an unfilled circle.
    pub fn draw_circle (
        &mut self, 
        position: Vector2<f32>, 
        radius: usize, 
        resolution: usize,
        color: Color
    ) {
        self.gfx.draw_commands.push(DrawCommand::Circle { position, radius, color, resolution: resolution } );
    }

    /// Draws a rectangle at a position, to a current size from the rectangle's bottom corner. 
    /// 
    /// # Notes
    /// 
    /// Currently there is no way to draw an unfilled rect.
    /// 
    /// Position is expected to be in screen coordinates.
    pub fn draw_rect (
        &mut self,
        position: Vector2<f32>,
        size: Vector2I<usize>,
        color: Color
    ) {
        self.gfx.draw_commands.push(DrawCommand::Rect { position, size, color })
    }

    /// Sends a draw command to the graphics subsystem to draw a cubic curve.
    ///
    /// - `p0` (start)
    /// - `p1` (control point)
    /// - `p2` (control point)
    /// - `p3` (end)
    /// 
    /// `resolution` specifies how many line segments are used to drawn the curve.
    /// 
    /// If the `resolution` is 0, the function returns early.
    /// 
    /// This expects screen coordinates for it's points.
    pub fn draw_cubic_curve (
        &mut self,  
        p0: Vector2<f32>,
        p1: Vector2<f32>,
        p2: Vector2<f32>,
        p3: Vector2<f32>,
        resolution: usize,
        color: Color
    ) {
        if resolution == 0 { return; }

        self.gfx.draw_commands.push(CubicCurve { 
            points: [p0, p1, p2, p3], 
            color,
            resolution 
        });
    }

    /// Sends a draw command to the graphics subsystem to draw a quadratic curve.
    ///
    /// - `p0` (start)
    /// - `p1` (control point)
    /// - `p2` (end)
    /// 
    /// `resolution` specifies how many line segments are used to drawn the curve.
    /// 
    /// if the `resolution` is 0, the function returns early.
    /// 
    /// Expects screen position for it's points.
    pub fn draw_quadratic_curve (
        &mut self,
        p0: Vector2<f32>,
        p1: Vector2<f32>,
        p2: Vector2<f32>,
        resolution: usize,
        color: Color
    ) {
        if resolution == 0 { return; }
        self.gfx.draw_commands.push(DrawCommand::QuadraticCurve { 
            points: [p0, p1, p2], 
            resolution, 
            color 
        });
    }

    /// Sends a draw command to the graphics subsystem to draw an arbitrary primitive.
    /// 
    /// Requires a type of topology to use, the vertices, the indices, and the color to supply to the vertices.
    /// 
    /// If points has a length of 0, the function returns early.
    /// If indices has a length of 0, the function continues as normal and simply does not use the index buffer.
    /// 
    /// Expects screen coordinates for it's points.
    pub fn draw_primitive (
        &mut self, 
        kind: PrimitiveTopology,
        points: &Vec<Vector2<f32>>, 
        indices: &Vec<u32>,
        color: Color
    ) {
        if points.len() == 0 { return; }

        let points = points.iter().map(|v| v.to_vertex(self.surface_size(), color));

        self.gfx.draw_commands.push(DrawCommand::Primitive { 
            kind, 
            vertex_buffer: points.collect(), 
            index_buffer: indices.to_vec()
        });
    }

    /// Returns the inner window size (excluding borders and title).
    pub fn window_size(&self) -> Vector2I<u32> {
        let size = self.window.inner_size();
        Vector2I::new(size.width, size.height)
    }
    
    /// Returns the inner surface size, not to be confused with [`ApplicationContext::window_size`].
    /// This is also sometimes referred to as the viewport.
    pub fn surface_size(&self) -> Vector2I<u32> {
        let w = self.surface_info.config.width;
        let h = self.surface_info.config.height;
        Vector2I::new(w, h)
    } 

    /// Clears the screen with a given color.
    pub fn cls(&mut self, color: Color) {
        // don't bother handling any other draws because clear screen will just overwrite
        self.gfx.draw_commands.clear();
        self.gfx.draw_commands.push(DrawCommand::Clear(color));
    }

    fn create_surface_texture(&self) -> Option<SurfaceTexture> {
        match self.surface_info.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => Some(surface_texture),
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => Some(surface_texture),
            _ => None
        }
    }
}
