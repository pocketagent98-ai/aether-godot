//! Aether-owned geometry facade over the Apache-2.0 Manifold Rust kernel.
use manifold_rust::{linalg::Vec3, manifold::Manifold, types::Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError { InvalidDimensions, KernelRejected }

impl std::fmt::Display for GeometryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for GeometryError {}

pub fn cuboid_volume(x: f64, y: f64, z: f64) -> Result<f64, GeometryError> {
    if !x.is_finite() || !y.is_finite() || !z.is_finite() || x <= 0.0 || y <= 0.0 || z <= 0.0 {
        return Err(GeometryError::InvalidDimensions);
    }
    let solid = Manifold::cube(Vec3::new(x, y, z), true);
    if solid.status() != Error::NoError { return Err(GeometryError::KernelRejected); }
    Ok(solid.volume())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn computes_cuboid_volume() { assert!((cuboid_volume(1.0, 2.0, 3.0).unwrap() - 6.0).abs() < 1e-9); }
    #[test]
    fn rejects_invalid_dimensions() {
        assert_eq!(cuboid_volume(1.0, 0.0, 2.0), Err(GeometryError::InvalidDimensions));
        assert_eq!(cuboid_volume(f64::NAN, 1.0, 1.0), Err(GeometryError::InvalidDimensions));
    }
}
