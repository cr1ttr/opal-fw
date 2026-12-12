use opal_fw::app::{ApplicationHandler, ApplicationContext};
use opal_fw::color::Color;
use opal_fw::vector::Vector2;
use opal_fw::vtx;
use winit::dpi::LogicalSize;

struct App;

impl ApplicationHandler for App {
    fn init(&mut self, ctx: &mut ApplicationContext) {
        ctx.window.set_title("Hello, Triangle!");
        ctx.window.set_resizable(false);
        let _ = ctx.window.request_inner_size(LogicalSize::new(128.0 * 5.0, 128.0 * 5.0));
    }
    
    fn update(&mut self, ctx: &mut ApplicationContext) {}
            
    fn draw(&mut self, ctx: &mut ApplicationContext) {
        ctx.resize_surface(128, 128);
        let size: LogicalSize<f32> = ctx.surface_size().to_logical(1.0);
        let (w, h) = (size.width, size.height);

        let points = [
            vtx!(0.50 * w, 0.75 * h, Color::RED),
            vtx!(0.25 * w, 0.40 * h, Color::BLUE),
            vtx!(0.75 * w, 0.40 * h, Color::GREEN)
        ];
        
        ctx.draw_triangle(points);

        ctx.window.request_redraw();
    }
}

fn main() {
    let mut app = App;
    opal_fw::app::run(&mut app);
}