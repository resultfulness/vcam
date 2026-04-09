use nalgebra::Vector2;
use nalgebra::Vector3;

use crate::constants::{WINDOW_H, WINDOW_W};

pub struct State {
    pub vertices: Vec<Vector3<f32>>,
    pub edges: Vec<(usize, usize)>,
    pub projected_vertices: Vec<Vector2<f32>>,
}

impl State {
    pub fn new(vertices: Vec<Vector3<f32>>, edges: Vec<(usize, usize)>) -> Self {
        Self {
            projected_vertices: vec![Vector2::zeros(); vertices.len()],
            vertices,
            edges,
        }
    }
}
