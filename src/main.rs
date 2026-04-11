use std::collections::HashSet;
use std::env;
use std::f32::consts::PI;
use std::time::Duration;

use nalgebra::{Vector2, Vector3};
use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::FPoint;
use sdl2::render::Canvas;
use sdl2::video::Window;

mod algebra;
mod camera;
mod constants;
mod parser;
mod state;

use crate::camera::Camera;
use crate::constants::{FPS, WINDOW_H, WINDOW_W};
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

    let mut camera = Camera::new(
        PI / 2.,
        1.,
        Vector2::new(WINDOW_W as f32 / 2., WINDOW_H as f32 / 2.),
        Vector3::new(0., 0., 0.),
        Vector3::new(0., 0., -2.),
    );

    let (mut canvas, mut event_pump) = init_window()?;

    let mut keys = HashSet::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    keys.insert(keycode);
                }
                Event::KeyUp {
                    keycode: Some(keycode),
                    ..
                } => {
                    keys.remove(&keycode);
                }
                _ => {}
            }
        }

        for key in &keys {
            match *key {
                Keycode::W => camera.move_forward(),
                Keycode::S => camera.move_backward(),
                Keycode::A => camera.move_left(),
                Keycode::D => camera.move_right(),
                Keycode::PAGEUP => camera.move_up(),
                Keycode::PAGEDOWN => camera.move_down(),
                Keycode::UP => camera.look_up(),
                Keycode::DOWN => camera.look_down(),
                Keycode::LEFT => camera.look_left(),
                Keycode::RIGHT => camera.look_right(),
                Keycode::Q => camera.lean_left(),
                Keycode::E => camera.lean_right(),
                Keycode::EQUALS => camera.zoom_in(),
                Keycode::MINUS => camera.zoom_out(),
                _ => {},
            };
        }

        for (i, v) in state.vertices.iter().enumerate() {
            state.projected_vertices[i] = camera.project_3d_point(v);
        }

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

        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / FPS));
    }

    Ok(())
}
