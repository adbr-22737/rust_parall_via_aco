

pub trait HasZeroValue {
    fn get_zero() -> Self;
    fn is_zero(&self) -> bool;
}

impl HasZeroValue for f32 {
    fn get_zero() -> Self {
        0.0
    }
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}
impl HasZeroValue for f64 {
    fn get_zero() -> Self {
        0.0
    }
    fn is_zero(&self) -> bool {
        *self == 0.0
    }
}
impl HasZeroValue for i8 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for i16 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for i32 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for i64 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for i128 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for isize {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for u8 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for u16 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for u32 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for u64 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for u128 {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
impl HasZeroValue for usize {
    fn get_zero() -> Self {
        0
    }
    fn is_zero(&self) -> bool {
        *self == 0
    }
}
