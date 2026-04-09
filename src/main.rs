use std::collections::HashSet;
use std::env;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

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
use crate::constants::{CAM_ROT_SPEED, CAM_SPEED, WINDOW_H, WINDOW_W};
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
        Vector2::new(WINDOW_W as f32 / 2., WINDOW_H as f32 / 2.),
        Vector3::new(0., 0., 0.),
        Vector3::new(0., 0., -2.),
    );

    let (mut canvas, mut event_pump) = init_window()?;

    let fps = 60;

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

        let s = CAM_SPEED / fps as f32;
        let rs = CAM_ROT_SPEED / fps as f32;

        for key in &keys {
            match *key {
                Keycode::W => camera.translation.z += s,
                Keycode::S => camera.translation.z -= s,
                Keycode::A => camera.translation.x -= s,
                Keycode::D => camera.translation.x += s,
                Keycode::PAGEDOWN => camera.translation.y += s,
                Keycode::PAGEUP => camera.translation.y -= s,
                Keycode::UP => camera.angles.x -= rs,
                Keycode::DOWN => camera.angles.x += rs,
                Keycode::LEFT => camera.angles.y += rs,
                Keycode::RIGHT => camera.angles.y -= rs,
                Keycode::Q => camera.angles.z += rs,
                Keycode::E => camera.angles.z -= rs,
                _ => {}
            }
        }

        for (i, v) in state.vertices.iter().enumerate() {
            let xyw: Vector3<f32> = camera.transform_matrix() * v.push(1.);
            let (x, y, w) = (xyw.x, xyw.y, xyw.z);
            state.projected_vertices[i] = Vector2::new(x / w, y / w);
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

        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / fps));
    }

    Ok(())
}
