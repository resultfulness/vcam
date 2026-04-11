use nalgebra::{Matrix4, Vector3};

pub fn rotation_z(angle: f32) -> Matrix4<f32> {
    Matrix4::new(
        angle.cos(), -angle.sin(), 0., 0.,
        angle.sin(), angle.cos(), 0., 0.,
        0., 0., 1., 0.,
        0., 0., 0., 1.,
    )
}

pub fn rotation_x(angle: f32) -> Matrix4<f32> {
    Matrix4::new(
        1., 0., 0., 0.,
        0., angle.cos(), -angle.sin(), 0.,
        0., angle.sin(), angle.cos(), 0.,
        0., 0., 0., 1.,
    )
}

pub fn rotation_y(angle: f32) -> Matrix4<f32> {
    Matrix4::new(
        angle.cos(), 0., angle.sin(), 0.,
        0., 1., 0., 0.,
        -angle.sin(), 0., angle.cos(), 0.,
        0., 0., 0., 1.,
    )
}

pub fn translation_matrix(translation: Vector3<f32>) -> Matrix4<f32> {
    Matrix4::new(
        1., 0., 0., -translation.x,
        0., 1., 0., -translation.y,
        0., 0., 1., -translation.z,
        0., 0., 0., 1.,
    )
}

