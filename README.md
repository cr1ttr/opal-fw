<hr>
<br>

<div style="display: flex; flex-direction: row; width: 100%; height: 30px; justify-content: center; gap: 1em;">
  <a href="https://crates.io/crates/opal-fw"><img src="https://img.shields.io/crates/v/opal-fw?style=for-the-badge"></a>
  <a href="https://docs.rs/opal-fw/latest/opal_fw/"><img src="https://img.shields.io/docsrs/opal-fw?style=for-the-badge"></a>
  <img src="https://img.shields.io/crates/d/opal-fw?style=for-the-badge">
  <img src="https://img.shields.io/crates/l/opal-fw?style=for-the-badge">
  <a href="https://ko-fi.com/cr1ttr"><img src="./docs/support_me_on_kofi_blue.png"></a>
</div>
<br>
<hr>

<p align="center">  
  <br>
  <img src="docs/opal.png"><br>
  <b>A multimedia framework powered by Rust</b>
</p>

---
<br>

> [!TIP] opal - ˈō-pəl  
> a precious stone whose colour changes when the position of the person looking at it changes  

<p align="center"><b>
Just like the precious gemstone, this framework aims to take many different shapes and colors.<br>
</b></p>  

> [!WARNING] 
> This crate does not have a stable API, expect things to change constantly.

# What Is Opal?

Opal is a unified framework made for creating multimedia applications.  
It's main goal is to give you the freedom to create what you want to create, intended to be a one-stop shop for multimedia applications.  

# Installation

```sh
cargo install opal-fw
```

# Hello, Bezier!

![](./docs/bezier.gif)

```rs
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

        let points = [
            Vector2::new(0.25 * w, 0.25 * h), 
            Vector2::new(ctx.mouse.position.x as f32, ctx.mouse.position.y as f32), 
            Vector2::new(0.25 * w, 0.75 * h), 
            Vector2::new(0.75 * w, 0.75 * h),     
        ];

        ctx.draw_cubic_curve(points);
        ctx.window.request_redraw();
    }
}

fn main() {
    let mut app = App;
    opal_fw::app::run(&mut app);
}
```

# Inspirations

Opal is inspired by many different existing libraries and frameworks, and aims to bring a similar sort of feel to Rust.
  
- `Pico8`
- `DearImGui`
- `SDL3`
- `Raylib`
- `Three.js`

# Feedback

If you have feedback on how to improve Opal, please go ahead and make an issue, pull request, or contact me directly.

# Contributions

Contributions to Opal are welcomed, however the focus currently is primarily on maintainability and API boundaries rather than cold hard efficiency.  
Agentic coding for the purpose of automating the writing and review process of code, commits, or documentation is strictly forbidding in this repository.  
Any found violations of this may lead to being banned from contributing in the future.  

# Support

If you like what you see, please consider donating, sharing or giving the project a star! ⭐  
It takes time, energy, and opportunity cost to develop big projects like this and I plan to keep it free and open source.      
Your support greatly helps the development of this project.  

# Author's Note

This framework came into existence to fill a need for myself, I am a tinkerer at heart.  
Pretty much every week I would have some new afternoon project I would want to create, and I'd usually do it in Rust, because I love Rust!  
What I haven't enjoyed as much about Rust is the lack of crates that I genuinely enjoy working with in the gui/game-dev space.  
This is my take on it, and I hope you enjoy.  
   
**`♡ - Isabelle 'cr1ttr' Hall`**