use std::fmt::Debug;
use std::{
    fmt::Display,
    ops::{Add, Div, Mul, Neg, Sub},
};

use crate::{Scalar, VecConvertError};

#[derive(Hash, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Vec3<T: Scalar> {
    pub x: T,
    pub y: T,
    pub z: T,
}

pub type Vec3i = Vec3<isize>;
pub type Vec3u = Vec3<usize>;
pub type Vec3f = Vec3<f64>;

impl Vec3<isize> {
    // TODO: add direction units here
}

impl TryFrom<Vec3i> for Vec3u {
    type Error = VecConvertError;
    fn try_from(value: Vec3i) -> Result<Self, Self::Error> {
        if value.x < 0 || value.y < 0 || value.z < 0 {
            Err(VecConvertError::Negative)
        } else {
            Ok(Vec3u::new(
                value.x as usize,
                value.y as usize,
                value.z as usize,
            ))
        }
    }
}

impl TryFrom<Vec3u> for Vec3i {
    type Error = VecConvertError;
    fn try_from(value: Vec3u) -> Result<Self, Self::Error> {
        if value.x > isize::MAX as usize
            || value.y > isize::MAX as usize
            || value.z > isize::MAX as usize
        {
            Err(VecConvertError::TooLarge)
        } else {
            Ok(Vec3i::new(
                value.x as isize,
                value.y as isize,
                value.z as isize,
            ))
        }
    }
}

impl<T: Scalar> Vec3<T> {
    pub const fn new(x: T, y: T, z: T) -> Self {
        Vec3 { x, y, z }
    }

    pub const fn splat(v: T) -> Self {
        Vec3 { x: v, y: v, z: v }
    }

    // to get true distance, sqrt it
    pub fn squared_distance(&self, rhs: Self) -> T {
        let side1 = (self.x - rhs.x) * (self.x - rhs.x);
        let side2 = (self.y - rhs.y) * (self.y - rhs.y);
        let side3 = (self.z - rhs.z) * (self.z - rhs.z);
        side1 + side2 + side3
    }

    pub fn with_x(&self, x: T) -> Self {
        Self {
            x,
            y: self.y,
            z: self.z,
        }
    }

    pub fn with_y(&self, y: T) -> Self {
        Self {
            x: self.x,
            y,
            z: self.z,
        }
    }

    pub fn with_z(&self, z: T) -> Self {
        Self {
            x: self.x,
            y: self.y,
            z,
        }
    }
}

impl<T: Scalar> From<(T, T, T)> for Vec3<T> {
    fn from((x, y, z): (T, T, T)) -> Self {
        Self { x, y, z }
    }
}

impl<T: Scalar> Display for Vec3<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

impl<T: Scalar> Debug for Vec3<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec3{{{}, {}, {}}}", self.x, self.y, self.z)
    }
}

impl<T: Scalar> Add for Vec3<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl<T: Scalar> Sub for Vec3<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl<T: Scalar> Mul for Vec3<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
            z: self.z * rhs.z,
        }
    }
}

impl<T: Scalar> Div for Vec3<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
            z: self.z / rhs.z,
        }
    }
}

impl<T: Scalar + Neg<Output = T>> Neg for Vec3<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::Output {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}
