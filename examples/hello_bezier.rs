use opal_fw::prelude::*;

struct App;

impl ApplicationHandler for App {
    fn init(&mut self, ctx: &mut ApplicationContext) {
        ctx.set_title("Hello, Bezier!");
        ctx.set_resizeable(false);
        let _ = ctx.resize_window(Vector2I::new(128 * 5, 128 * 5));
    }
    
    fn update(&mut self, _ctx: &mut ApplicationContext) {}
            
    fn draw(&mut self, ctx: &mut ApplicationContext) {
        ctx.resize_surface(128, 128);
        let size = ctx.surface_size();
        let (w, h) = (size.x as f32, size.y as f32);

        let mx = ctx.mouse.position.x as f32;
        let my = ctx.mouse.position.y as f32;

        let points = [
            Vector2::new(0.25 * w, 0.25 * h), 
            Vector2::new(mx, my), 
            Vector2::new(0.25 * w, 0.75 * h), 
            Vector2::new(0.75 * w, 0.75 * h),     
        ];

        ctx.draw_cubic_curve (
            points[0], 
            points[1], 
            points[2], 
            points[3], 
            16,
            Color::WHITE
        );

        ctx.draw_circle(Vector2::new(mx, my), 1, 16, Color::RED);
        
        ctx.window.request_redraw();
    }
}

fn main() {
    let mut app = App;
    opal_fw::app::run(&mut app);
}