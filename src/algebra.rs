use nalgebra::Matrix3;

pub fn rotation_z(angle: f32) -> Matrix3<f32> {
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

pub fn rotation_x(angle: f32) -> Matrix3<f32> {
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

pub fn rotation_y(angle: f32) -> Matrix3<f32> {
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
