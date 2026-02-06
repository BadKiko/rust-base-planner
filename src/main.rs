mod types;
mod camera;
mod building;
mod render;
mod app;

use macroquad::prelude::*;
use app::App;

fn window_conf() -> Conf {
    Conf {
        window_title: "Rust Base Planner 3D".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new().await;

    loop {
        app.update();
        app.draw();
        next_frame().await;
    }
}
