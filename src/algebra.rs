use nalgebra::{Matrix3x4, Matrix4, Vector2, Vector3};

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

pub fn translation(translation: Vector3<f32>) -> Matrix4<f32> {
    Matrix4::new(
        1., 0., 0., -translation.x,
        0., 1., 0., -translation.y,
        0., 0., 1., -translation.z,
        0., 0., 0., 1.,
    )
}

pub fn camera(a: f32, origin: Vector2<f32>) -> Matrix3x4<f32> {
    Matrix3x4::new(
        a, 0., origin.x, 0.,
        0., a, origin.y, 0.,
        0., 0., 1., 0.,
    )
}
