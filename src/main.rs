use std::time::{Duration, Instant};

use nalgebra::Matrix2x3;
use nalgebra::Matrix3;
use nalgebra::Vector2;
use nalgebra::Vector3;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::FPoint;

const WINDOW_W: u32 = 800;
const WINDOW_H: u32 = 600;

fn rotation_z(angle: f32) -> Matrix3<f32> {
    Matrix3::new(
        angle.cos(),
        -angle.sin(),
        0.,
        angle.sin(),
        angle.cos(),
        0.,
        0.,
        0.,
        1.,
    )
}

fn rotation_x(angle: f32) -> Matrix3<f32> {
    Matrix3::new(
        1.,
        0.,
        0.,
        0.,
        angle.cos(),
        -angle.sin(),
        0.,
        angle.sin(),
        angle.cos(),
    )
}

fn rotation_y(angle: f32) -> Matrix3<f32> {
    Matrix3::new(
        angle.cos(),
        0.,
        angle.sin(),
        0.,
        1.,
        0.,
        -angle.sin(),
        0.,
        angle.cos(),
    )
}

pub fn main() -> Result<(), String> {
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

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let mut event_pump = sdl_context.event_pump()?;

    let vertices: Vec<Vector3<f32>> = vec![
        Vector3::new(-0.5, -0.5, -0.5),
        Vector3::new(0.5, -0.5, -0.5),
        Vector3::new(0.5, 0.5, -0.5),
        Vector3::new(-0.5, 0.5, -0.5),
        Vector3::new(-0.5, -0.5, 0.5),
        Vector3::new(0.5, -0.5, 0.5),
        Vector3::new(0.5, 0.5, 0.5),
        Vector3::new(-0.5, 0.5, 0.5),
    ];

    let edges: Vec<(usize, usize)> = vec![
        (0, 1),
        (4, 5),
        (0, 4),
        (1, 2),
        (5, 6),
        (1, 5),
        (2, 3),
        (6, 7),
        (2, 6),
        (3, 0),
        (7, 4),
        (3, 7),
    ];

    let mut projected_vertices: Vec<Vector2<f32>> =
        vec![Vector2::zeros(); vertices.len()];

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

        canvas.set_draw_color(Color::WHITE);
        canvas.clear();

        projected_vertices = projected_vertices
            .iter()
            .map(|p| {
                *p + Vector2::new(WINDOW_W as f32 / 2., WINDOW_H as f32 / 2.)
            })
            .collect();

        canvas.set_draw_color(Color::BLACK);
        for p in &projected_vertices {
            canvas.draw_fpoint(FPoint::new(p.x, p.y))?;
        }

        canvas.set_draw_color(Color::BLACK);
        for (f, t) in &edges {
            canvas.draw_fline(
                FPoint::new(projected_vertices[*f].x, projected_vertices[*f].y),
                FPoint::new(projected_vertices[*t].x, projected_vertices[*t].y),
            )?;
        }

        canvas.present();

        for (i, v) in vertices.iter().enumerate() {
            let rot = rotation_y(angle) * v;
            let rot = rotation_x(angle) * rot;
            let rot = rotation_z(angle) * rot;
            let d = 2.;
            let z = 1. / (d - rot.z);
            let project = Matrix2x3::new(z, 0., 0., 0., z, 0.);
            let project2d = project * rot;
            let project2d = project2d * 300.;
            projected_vertices[i] = project2d;
        }

        angle += 0.5 * delta_time.as_secs_f32();

        delta_time = now.elapsed();
    }

    Ok(())
}
