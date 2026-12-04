use std::{
    fmt::{Debug, Display},
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign},
};

use crate::Scalar;

#[derive(Hash, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Vec2<T: Scalar> {
    pub x: T,
    pub y: T,
}

impl<T: Scalar> Vec2<T> {
    pub const fn new(x: T, y: T) -> Self {
        Vec2 { x, y }
    }

    pub const fn splat(v: T) -> Self {
        Vec2 { x: v, y: v }
    }

    // to get true distance, sqrt it
    pub fn squared_distance(&self, rhs: Self) -> T {
        let side1 = (self.x - rhs.x) * (self.x - rhs.x);
        let side2 = (self.y - rhs.y) * (self.y - rhs.y);
        side1 + side2
    }

    pub fn with_x(&self, x: T) -> Self {
        Self { x, y: self.y }
    }

    pub fn with_y(&self, y: T) -> Self {
        Self { x: self.x, y }
    }
}

pub type Vec2i = Vec2<isize>;
pub type Vec2u = Vec2<usize>;
pub type Vec2f = Vec2<f64>;

impl Vec2<isize> {
    pub const ZERO: Vec2<isize> = Vec2 { x: 0, y: 0 };

    pub const UP: Vec2<isize> = Vec2 { x: 0, y: -1 };
    pub const DOWN: Vec2<isize> = Vec2 { x: 0, y: 1 };
    pub const LEFT: Vec2<isize> = Vec2 { x: -1, y: 0 };
    pub const RIGHT: Vec2<isize> = Vec2 { x: 1, y: 0 };

    pub const DIRECTIONS: [Vec2<isize>; 4] = [Vec2::UP, Vec2::DOWN, Vec2::LEFT, Vec2::RIGHT];
    pub const DIAGONALS: [Vec2<isize>; 4] = [
        Vec2i { x: -1, y: -1 },
        Vec2i { x: 1, y: -1 },
        Vec2i { x: -1, y: 1 },
        Vec2i { x: 1, y: 1 },
    ];

    pub fn neighbors4(self) -> impl Iterator<Item = Vec2<isize>> {
        Self::DIRECTIONS.into_iter().map(move |d| self + d)
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Vec2<isize>> {
        Self::DIRECTIONS
            .into_iter()
            .chain(Self::DIAGONALS)
            .map(move |d| self + d)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum VecConvertError {
    #[error("negative coordinate")]
    Negative,
    #[error("coordinate larger than isize::MAX")]
    TooLarge,
}

impl TryFrom<Vec2i> for Vec2u {
    type Error = VecConvertError;
    fn try_from(value: Vec2i) -> Result<Self, Self::Error> {
        if value.x < 0 || value.y < 0 {
            Err(VecConvertError::Negative)
        } else {
            Ok(Vec2u::new(value.x as usize, value.y as usize))
        }
    }
}

impl TryFrom<Vec2u> for Vec2i {
    type Error = VecConvertError;
    fn try_from(value: Vec2u) -> Result<Self, Self::Error> {
        if value.x > isize::MAX as usize || value.y > isize::MAX as usize {
            Err(VecConvertError::TooLarge)
        } else {
            Ok(Vec2i::new(value.x as isize, value.y as isize))
        }
    }
}

impl<T: Scalar> Debug for Vec2<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec2{{{}, {}}}", self.x, self.y)
    }
}

impl<T: Scalar> From<(T, T)> for Vec2<T> {
    fn from((x, y): (T, T)) -> Self {
        Self { x, y }
    }
}

impl<T: Scalar> Display for Vec2<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<T: Scalar> SubAssign for Vec2<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl<T: Scalar> Mul for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl<T: Scalar> Mul<T> for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

impl<T: Scalar> MulAssign for Vec2<T> {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl<T: Scalar> MulAssign<T> for Vec2<T> {
    fn mul_assign(&mut self, rhs: T) {
        *self = *self * rhs;
    }
}

impl<T: Scalar> Div for Vec2<T> {
    type Output = Self;

    fn div(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x / rhs.x,
            y: self.y / rhs.y,
        }
    }
}

impl<T: Scalar> Div<T> for Vec2<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl<T: Scalar> DivAssign for Vec2<T> {
    fn div_assign(&mut self, rhs: Self) {
        *self = *self / rhs;
    }
}

impl<T: Scalar> DivAssign<T> for Vec2<T> {
    fn div_assign(&mut self, rhs: T) {
        *self = *self / rhs;
    }
}

impl<T: Scalar + Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::Output {
            x: -self.x,
            y: -self.y,
        }
    }
}
