use std::f32::consts::PI;

use nalgebra::{Matrix3x4, Matrix4, RowVector4, Vector2, Vector3};

use crate::{
    algebra::*,
    constants::{FPS, WINDOW_H, WINDOW_W},
};

pub const CAM_SPEED: f32 = 5. / FPS as f32;
pub const CAM_ROT_SPEED: f32 = PI / 2. / FPS as f32;
const ZOOM_SPEED: f32 = 0.5 / FPS as f32;

pub struct Camera {
    pub fov: f32,
    pub zoom: f32,
    pub origin: Vector2<f32>,
    pub transform_matrix: Matrix4<f32>,
}

impl Camera {
    pub fn new(
        fov: f32,
        zoom: f32,
        origin: Vector2<f32>,
        angles: Vector3<f32>,
        translation: Vector3<f32>,
    ) -> Self {
        Self {
            fov,
            zoom,
            origin,
            transform_matrix: rotation_z(angles.z)
                * rotation_x(angles.x)
                * rotation_y(angles.y)
                * translation_matrix(translation),
        }
    }

    pub fn camera_matrix(&self) -> Matrix3x4<f32> {
        let a = WINDOW_W as f32 * self.zoom / ((self.fov / 2.).tan() * 2.);

        Matrix3x4::from_rows(&[
            RowVector4::new(a, 0., self.origin.x, 0.),
            RowVector4::new(0., a, self.origin.y, 0.),
            RowVector4::new(0., 0., 1., 0.),
        ])
    }

    pub fn project_3d_point(&self, point: &Vector3<f32>) -> Vector2<f32> {
        let xyw: Vector3<f32> =
            self.camera_matrix() * self.transform_matrix * point.push(1.);
        let (x, y, w) = (xyw.x, xyw.y, xyw.z);
        Vector2::new(x / w, WINDOW_H as f32 - y / w)
    }

    fn apply_translate(&mut self, translation: Vector3<f32>) {
        self.transform_matrix =
            translation_matrix(translation * CAM_SPEED) * self.transform_matrix;
    }

    pub fn move_forward(&mut self) {
        self.apply_translate(Vector3::new(0., 0., 1.));
    }
    pub fn move_backward(&mut self) {
        self.apply_translate(Vector3::new(0., 0., -1.));
    }
    pub fn move_left(&mut self) {
        self.apply_translate(Vector3::new(-1., 0., 0.));
    }
    pub fn move_right(&mut self) {
        self.apply_translate(Vector3::new(1., 0., 0.));
    }
    pub fn move_up(&mut self) {
        self.apply_translate(Vector3::new(0., 1., 0.));
    }
    pub fn move_down(&mut self) {
        self.apply_translate(Vector3::new(0., -1., 0.));
    }

    pub fn look_up(&mut self) {
        self.transform_matrix =
            rotation_x(CAM_ROT_SPEED) * self.transform_matrix;
    }
    pub fn look_down(&mut self) {
        self.transform_matrix =
            rotation_x(-CAM_ROT_SPEED) * self.transform_matrix;
    }
    pub fn look_left(&mut self) {
        self.transform_matrix =
            rotation_y(CAM_ROT_SPEED) * self.transform_matrix;
    }
    pub fn look_right(&mut self) {
        self.transform_matrix =
            rotation_y(-CAM_ROT_SPEED) * self.transform_matrix;
    }
    pub fn lean_left(&mut self) {
        self.transform_matrix =
            rotation_z(-CAM_ROT_SPEED) * self.transform_matrix;
    }
    pub fn lean_right(&mut self) {
        self.transform_matrix =
            rotation_z(CAM_ROT_SPEED) * self.transform_matrix;
    }

    pub fn zoom_in(&mut self) {
        self.zoom += ZOOM_SPEED;
    }
    pub fn zoom_out(&mut self) {
        self.zoom -= ZOOM_SPEED;
    }
}
