use std::fmt::Display;

use indexmap::IndexMap;

use crate::snbt::to_snbt;

pub type Compound = IndexMap<String, Value>;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
#[repr(u8)]
pub enum Value {
    Byte(i8) = 0,
    Short(i16) = 1,
    Int(i32) = 2,
    Long(i64) = 3,
    Float(f32) = 4,
    Double(f64) = 5,
    String(String) = 6,
    List(Vec<Value>) = 7,
    Compound(Compound) = 8,
    Bytearray(Vec<i8>) = 9,
    IntArray(Vec<i32>) = 10,
    LongArray(Vec<i64>) = 11,
}

impl Value {
    /// Returns a [`bool`] casted from a [`i8`], if the underlying [`Value`] is [`Value::Byte`].  
    #[inline]
    pub fn bool(&self) -> Option<bool> {
        match self {
            Self::Byte(b) => Some(*b != 0),
            _ => None,
        }
    }

    #[inline]
    pub(crate) fn is_num(&self) -> bool {
        // could technically do a .as_tag_u8 and range check between 0..=3, idk if its faster or worth it
        // same range check for floats and typed arrays
        match self {
            Self::Byte(_) | Self::Short(_) | Self::Int(_) | Self::Long(_) => true,
            _ => false,
        }
    }

    #[inline]
    pub(crate) fn is_float(&self) -> bool {
        match self {
            Self::Float(_) | Self::Double(_) => true,
            _ => false,
        }
    }

    #[inline]
    pub(crate) fn is_typed_array(&self) -> bool {
        match self {
            Self::Bytearray(_) | Self::IntArray(_) | Self::LongArray(_) => true,
            _ => false,
        }
    }

    #[inline]
    pub(crate) fn is_list_or_array(&self) -> bool {
        match self {
            Self::List(_) => true,
            _ => self.is_typed_array(),
        }
    }

    #[inline]
    pub(crate) const unsafe fn as_tag_u8(&self) -> u8 {
        unsafe { *(self as *const Self as *const u8) }
    }

    #[inline]
    pub(crate) fn as_i128(&self) -> Option<i128> {
        match *self {
            Value::Byte(v) => Some(v as i128),
            Value::Short(v) => Some(v as i128),
            Value::Int(v) => Some(v as i128),
            Value::Long(v) => Some(v as i128),
            _ => None,
        }
    }

    #[inline]
    pub fn as_f64(&self) -> Option<f64> {
        match *self {
            Value::Float(v) => Some(v as f64),
            Value::Double(v) => Some(v as f64),
            _ => None,
        }
    }
}

impl Value {
    pub fn byte(&self) -> Option<i8> {
        match self {
            Self::Byte(v) => Some(*v),
            _ => None,
        }
    }
    pub fn byte_mut(&mut self) -> Option<&mut i8> {
        match self {
            Self::Byte(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_byte(self) -> Option<i8> {
        match self {
            Self::Byte(v) => Some(v),
            _ => None,
        }
    }

    pub fn short(&self) -> Option<i16> {
        match self {
            Self::Short(v) => Some(*v),
            _ => None,
        }
    }
    pub fn short_mut(&mut self) -> Option<&mut i16> {
        match self {
            Self::Short(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_short(self) -> Option<i16> {
        match self {
            Self::Short(v) => Some(v),
            _ => None,
        }
    }

    pub fn int(&self) -> Option<i32> {
        match self {
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn int_mut(&mut self) -> Option<&mut i32> {
        match self {
            Self::Int(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_int(self) -> Option<i32> {
        match self {
            Self::Int(v) => Some(v),
            _ => None,
        }
    }

    pub fn long(&self) -> Option<i64> {
        match self {
            Self::Long(v) => Some(*v),
            _ => None,
        }
    }
    pub fn long_mut(&mut self) -> Option<&mut i64> {
        match self {
            Self::Long(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_long(self) -> Option<i64> {
        match self {
            Self::Long(v) => Some(v),
            _ => None,
        }
    }

    pub fn float(&self) -> Option<f32> {
        match self {
            Self::Float(v) => Some(*v),
            _ => None,
        }
    }
    pub fn float_mut(&mut self) -> Option<&mut f32> {
        match self {
            Self::Float(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_float(self) -> Option<f32> {
        match self {
            Self::Float(v) => Some(v),
            _ => None,
        }
    }

    pub fn double(&self) -> Option<f64> {
        match self {
            Self::Double(v) => Some(*v),
            _ => None,
        }
    }
    pub fn double_mut(&mut self) -> Option<&mut f64> {
        match self {
            Self::Double(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_double(self) -> Option<f64> {
        match self {
            Self::Double(v) => Some(v),
            _ => None,
        }
    }

    pub fn string(&self) -> Option<&str> {
        match self {
            Self::String(v) => Some(v),
            _ => None,
        }
    }
    pub fn string_mut(&mut self) -> Option<&mut String> {
        match self {
            Self::String(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(v) => Some(v),
            _ => None,
        }
    }

    pub fn list(&self) -> Option<&Vec<Self>> {
        match self {
            Self::List(v) => Some(v),
            _ => None,
        }
    }
    pub fn list_mut(&mut self) -> Option<&mut Vec<Self>> {
        match self {
            Self::List(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_list(self) -> Option<Vec<Self>> {
        match self {
            Self::List(v) => Some(v),
            _ => None,
        }
    }

    pub fn compound(&self) -> Option<&Compound> {
        match self {
            Self::Compound(v) => Some(v),
            _ => None,
        }
    }
    pub fn compound_mut(&mut self) -> Option<&mut Compound> {
        match self {
            Self::Compound(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_compound(self) -> Option<Compound> {
        match self {
            Self::Compound(v) => Some(v),
            _ => None,
        }
    }

    pub fn byte_array(&self) -> Option<&Vec<i8>> {
        match self {
            Self::Bytearray(v) => Some(v),
            _ => None,
        }
    }
    pub fn byte_array_mut(&mut self) -> Option<&mut Vec<i8>> {
        match self {
            Self::Bytearray(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_byte_array(self) -> Option<Vec<i8>> {
        match self {
            Self::Bytearray(v) => Some(v),
            _ => None,
        }
    }

    pub fn int_array(&self) -> Option<&Vec<i32>> {
        match self {
            Self::IntArray(v) => Some(v),
            _ => None,
        }
    }
    pub fn int_array_mut(&mut self) -> Option<&mut Vec<i32>> {
        match self {
            Self::IntArray(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_int_array(self) -> Option<Vec<i32>> {
        match self {
            Self::IntArray(v) => Some(v),
            _ => None,
        }
    }

    pub fn long_array(&self) -> Option<&Vec<i64>> {
        match self {
            Self::LongArray(v) => Some(v),
            _ => None,
        }
    }
    pub fn long_array_mut(&mut self) -> Option<&mut Vec<i64>> {
        match self {
            Self::LongArray(v) => Some(v),
            _ => None,
        }
    }
    pub fn into_long_array(self) -> Option<Vec<i64>> {
        match self {
            Self::LongArray(v) => Some(v),
            _ => None,
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", to_snbt(self))
    }
}
