use nalgebra::{Matrix2x4, Matrix3x4, Vector2, Vector3};

use crate::{algebra::*, constants::WINDOW_W};

pub struct Camera {
    pub fov: f32,
    pub origin: Vector2<f32>,
    pub angles: Vector3<f32>,
    pub translation: Vector3<f32>,
}

impl Camera {
    pub fn new(
        fov: f32,
        origin: Vector2<f32>,
        angles: Vector3<f32>,
        translation: Vector3<f32>,
    ) -> Self {
        Self {
            fov,
            origin,
            angles,
            translation,
        }
    }

    pub fn transform_matrix(&self) -> Matrix3x4<f32> {
        let a = WINDOW_W as f32 / ((self.fov / 2.).tan() * 2.);

        camera(a, self.origin)
            * rotation_z(self.angles.z)
            * rotation_x(self.angles.x)
            * rotation_y(self.angles.y)
            * translation(self.translation)
    }
}
