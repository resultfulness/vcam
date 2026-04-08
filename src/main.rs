use std::env;
use std::time::{Duration, Instant};

use nalgebra::Matrix2x3;
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::FPoint;
use sdl2::render::Canvas;
use sdl2::video::Window;

mod algebra;
mod constants;
mod parser;
mod state;

use crate::algebra::{rotation_x, rotation_y, rotation_z};
use crate::constants::{WINDOW_H, WINDOW_W};
use crate::state::State;

fn init_window() -> Result<(Canvas<Window>, EventPump), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let gl_attr = video_subsystem.gl_attr();
    gl_attr.set_multisample_samples(8);

    let window = video_subsystem
        .window("vcam", WINDOW_W, WINDOW_H)
        .position_centered()
        .opengl()
        .build()
        .map_err(|e| e.to_string())?;

    let canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let event_pump = sdl_context.event_pump()?;

    return Ok((canvas, event_pump));
}

pub fn main() -> Result<(), String> {
    let filename = env::args()
        .skip(1)
        .next()
        .ok_or("provide solid definitions file")?;
    let mut state = State::from_file(&filename)?;

    let (mut canvas, mut event_pump) = init_window()?;

    let mut angle: f32 = 0.;
    let mut delta_time = Duration::default();

    'running: loop {
        let now = Instant::now();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                _ => {}
            }
        }

        angle += 0.5 * delta_time.as_secs_f32();

        for (i, v) in state.vertices.iter().enumerate() {
            let rot = rotation_y(angle) * v;
            let rot = rotation_x(angle) * rot;
            let rot = rotation_z(angle) * rot;
            let d = 5.;
            let z = 1. / (d - rot.z);
            let project = Matrix2x3::new(z, 0., 0., 0., z, 0.);
            let project2d = project * rot;
            let project2d = project2d * 200.;
            state.projected_vertices[i] = project2d;
        }

        state.translate();

        canvas.set_draw_color(Color::WHITE);
        canvas.clear();

        canvas.set_draw_color(Color::BLACK);
        for p in &state.projected_vertices {
            canvas.draw_fpoint(FPoint::new(p.x, p.y))?;
        }

        canvas.set_draw_color(Color::BLACK);
        for (f, t) in &state.edges {
            canvas.draw_fline(
                FPoint::new(
                    state.projected_vertices[*f].x,
                    state.projected_vertices[*f].y,
                ),
                FPoint::new(
                    state.projected_vertices[*t].x,
                    state.projected_vertices[*t].y,
                ),
            )?;
        }

        canvas.present();

        delta_time = now.elapsed();
    }

    Ok(())
}
