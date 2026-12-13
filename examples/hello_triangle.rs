use opal_fw::prelude::*;

struct App;

impl ApplicationHandler for App {
    fn init(&mut self, ctx: &mut ApplicationContext) {
        ctx.window.set_title("Hello, Triangle!");
        ctx.window.set_resizable(false);
        let _ = ctx.resize_window(Vector2I::new(128 * 5, 128 * 5));
    }
    
    fn update(&mut self, _ctx: &mut ApplicationContext) {}
            
    fn draw(&mut self, ctx: &mut ApplicationContext) {
        ctx.resize_surface(128, 128);
        let size = ctx.surface_size();
        let (w, h) = (size.x as f32, size.y as f32);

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