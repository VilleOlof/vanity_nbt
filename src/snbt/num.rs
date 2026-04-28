use std::fmt::Debug;

use crate::{
    VanityError,
    error::NumError,
    snbt::{Value, bool::parse_bool},
};

const BLANK: char = '_';

pub fn parse_num(val: &str) -> Result<Option<Value>, VanityError> {
    // a "number" must have something inside, start with a valid number char and not end on a BLANK
    if val.is_empty() {
        return Ok(None);
    }
    // for now? dont really wanna iter over it again but eh
    let val = val.trim();

    // if we can parse it as a boolean amazing
    // since byte arrays also accept a bool along side i8, its easiest to place this here
    // before number requirements
    if let Some(b) = parse_bool(val)? {
        return Ok(Some(b));
    }

    if !is_num_start(val.chars().nth(0).expect("cant be empty")) {
        return Ok(None);
    }

    if val.chars().last().unwrap() == BLANK {
        return Err(NumError::InvalidBlankPlacement.into());
    }

    // strip all '_'
    // while we iter over all chars to check for blanks we might as well check if it contains a dot(.) for float/double
    let mut is_float = false;
    let val = val
        .chars()
        .filter(|s| {
            // only floats can have a dot or e inside it
            if *s == '.' || *s == 'e' || *s == 'E' {
                is_float = true
            };
            *s != BLANK
        })
        .collect::<String>();
    // TODO: note about whitespace (should check in all places for parity sakes but)
    // there cant be whitespace in the number, but there can be any amount of whitespace between the number
    // and signedness char & type char, like "81 u     S" is a valid unsigned short number (81)
    // any whitespace at the end should also get cleared

    if is_float {
        return parse_float(&val).map_err(|e| e.into());
    }

    // we store it for later since we need this to fully parse the size suffix
    // if val starts with 0x its hex, 0b for binary
    let d_type = if val.len() < 2 {
        DecimalType::Decimal
    } else {
        match &val[0..=1] {
            "0x" => DecimalType::Hex,
            // binary must be "0b" with at least one valid number after its indication
            "0b" if val.len() > 3 && val.chars().nth(2).unwrap().is_ascii_digit() => {
                DecimalType::Binary
            }
            _ => DecimalType::Decimal,
        }
    };

    let info = if val.len() < 2 {
        DecimalData::default()
    } else {
        DecimalData::new(&val[val.len() - 2..], &d_type)?
    };

    // floats can use E notation
    // the whole OR fraction can be missing in floats

    // strip away the ending special chars
    let val = &val[..val.len() - info.len as usize];
    Ok(Some(info.parse(val, d_type)?))
}

pub fn format_num(out: &mut String, value: &Value) {
    if value.is_num() {
        out.push_str(&value.as_i128().unwrap().to_string());

        match value {
            Value::Byte(_) => out.push('b'),
            Value::Short(_) => out.push('s'),
            Value::Int(_) => (),
            Value::Long(_) => out.push('L'),
            _ => unreachable!(),
        }
    } else if value.is_float() {
        out.push_str(&value.as_f64().unwrap().to_string());

        match value {
            Value::Float(_) => out.push('f'),
            Value::Double(_) => out.push('d'),
            _ => unreachable!(),
        }
    }
}

#[inline]
pub const fn is_num_start(c: char) -> bool {
    c.is_ascii_digit() || c == '-' || c == '+' || c == '.'
}

#[inline]
pub fn parse_float(val: &str) -> Result<Option<Value>, NumError> {
    assert!(val.len() > 1);

    let mut type_char = true;
    let f_type = match &val.chars().last().unwrap() {
        'f' | 'F' => FloatType::Float,
        'd' | 'D' => FloatType::Double,
        _ => {
            type_char = false;
            FloatType::Double
        }
    };
    let val = match type_char {
        true => &val[..val.len() - 1],
        false => val,
    };

    let value = match f_type {
        FloatType::Float => Value::Float(val.parse::<f32>()?),
        FloatType::Double => Value::Double(val.parse::<f64>()?),
    };

    Ok(Some(value))
}

impl DecimalData {
    pub fn new(val: &str, d_type: &DecimalType) -> Result<Self, NumError> {
        // start by assuming we have a ending data type char & sign char
        let mut special_end_count = 2;

        // since 'b' is a valid hex char we have edge case where a sign char must be before it
        if *d_type == DecimalType::Hex && (val.ends_with('b') || val.ends_with('B')) {
            match &val[0..=0] {
                "u" | "U" | "s" | "S" => (),
                _ => return Err(NumError::InvalidHexByte),
            };
        }

        let mut valid_sign_in_single = false;
        let sign = if val.len() == 2 {
            match DS::cmp(&val[0..=0]) {
                Some(s) => s,
                None => {
                    match DS::cmp(&val[1..=1]) {
                        Some(_) => valid_sign_in_single = true,
                        None => (),
                    };
                    special_end_count -= 1;
                    DS::default()
                }
            }
        } else {
            special_end_count -= 1;
            DS::default()
        };

        let variant_char = if val.len() == 2 {
            &val[1..=1]
        } else {
            &val[0..=0]
        };

        let variant = match variant_char {
            "b" | "B" => DV::Byte,
            "s" | "S" => DV::Short,
            "l" | "L" => DV::Long,
            "i" | "I" => DV::Int,
            _ => {
                special_end_count -= 1;
                DV::Int
            }
        };

        if valid_sign_in_single && special_end_count == 0 {
            return Err(NumError::FoundSignWithNoType(val.to_owned()));
        }

        Ok(Self {
            sign,
            variant,
            len: special_end_count,
        })
    }

    #[inline]
    pub fn parse(self, val: &str, d_type: DecimalType) -> Result<Value, NumError> {
        // first we can parse the value into a number in general
        let num = match d_type {
            DecimalType::Binary => i128::from_str_radix(&val[2..], 2)?,
            DecimalType::Hex => i128::from_str_radix(&val[2..], 16)?,
            DecimalType::Decimal => val.parse::<i128>()?,
        };

        macro_rules! ch {
            ($num_type:ty, $num:expr) => {
                $num >= (<$num_type>::MIN as i128) && $num <= (<$num_type>::MAX as i128)
            };
        }

        // we can do these "as" casts since we check its within the range of those types
        // cast unsigned to signed depending on u/s signedness char
        let value = match (self.sign, self.variant) {
            (DS::Unsigned, DV::Byte) if ch!(u8, num) => Value::Byte(num as i8),
            (DS::Signed, DV::Byte) if ch!(i8, num) => Value::Byte(num as i8),
            (DS::Unsigned, DV::Short) if ch!(u16, num) => Value::Short(num as i16),
            (DS::Signed, DV::Short) if ch!(i16, num) => Value::Short(num as i16),
            (DS::Unsigned, DV::Int) if ch!(u32, num) => Value::Int(num as i32),
            (DS::Signed, DV::Int) if ch!(i32, num) => Value::Int(num as i32),
            (DS::Unsigned, DV::Long) if ch!(u64, num) => Value::Long(num as i64),
            (DS::Signed, DV::Long) if ch!(i64, num) => Value::Long(num as i64),
            (s, v) => return Err(NumError::InvalidNum(s, v, num)),
        };

        Ok(value)
    }
}

#[derive(Debug, PartialEq)]
pub struct DecimalData {
    pub sign: DS,
    pub variant: DV,
    pub len: u8,
}

impl Default for DecimalData {
    fn default() -> Self {
        Self {
            sign: DS::Signed,
            variant: DV::Int,
            len: 0,
        }
    }
}

/// DecimalVariant
#[derive(PartialEq)]
pub enum DV {
    Byte,
    Short,
    Int,
    Long,
}

/// DecimalSign
#[derive(PartialEq, Default)]
pub enum DS {
    #[default]
    Signed,
    Unsigned,
}

impl DS {
    #[inline]
    fn cmp(val: &str) -> Option<Self> {
        match val {
            "u" | "U" => Some(DS::Unsigned),
            "s" | "S" => Some(DS::Signed),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum DecimalType {
    Hex,
    Binary,
    Decimal,
}

#[derive(Debug, PartialEq)]
pub enum FloatType {
    Float,
    Double,
}

impl Debug for DV {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Byte => write!(f, "b"),
            Self::Short => write!(f, "s"),
            Self::Int => write!(f, "i"),
            Self::Long => write!(f, "l"),
        }
    }
}

impl Debug for DS {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Signed => write!(f, "s"),
            Self::Unsigned => write!(f, "u"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::VanityError;

    #[test]
    fn default() -> Result<(), VanityError> {
        assert_eq!(parse_num("59173")?, Some(Value::Int(59173)));
        assert_eq!(parse_num("-481")?, Some(Value::Int(-481)));
        Ok(())
    }

    #[test]
    fn byte() -> Result<(), VanityError> {
        assert_eq!(parse_num("5b")?, Some(Value::Byte(5)));
        assert_eq!(parse_num("-109b")?, Some(Value::Byte(-109)));
        assert_eq!(parse_num("240ub")?, Some(Value::Byte(-16)));
        Ok(())
    }

    #[test]
    fn short() -> Result<(), VanityError> {
        assert_eq!(parse_num("4811s")?, Some(Value::Short(4811)));
        assert_eq!(parse_num("-1S")?, Some(Value::Short(-1)));
        assert_eq!(parse_num("53811us")?, Some(Value::Short(-11725)));
        Ok(())
    }

    #[test]
    fn int() -> Result<(), VanityError> {
        assert_eq!(parse_num("9471I")?, Some(Value::Int(9471)));
        assert_eq!(parse_num("-048111")?, Some(Value::Int(-48111)));
        assert_eq!(parse_num("2581815810ui")?, Some(Value::Int(-1713151486)));
        Ok(())
    }

    #[test]
    fn long() -> Result<(), VanityError> {
        assert_eq!(parse_num("1957199L")?, Some(Value::Long(1957199)));
        assert_eq!(
            parse_num("-582711711051l")?,
            Some(Value::Long(-582711711051))
        );
        assert_eq!(
            parse_num("18139514842581815810ul")?,
            Some(Value::Long(-307229231127735806))
        );
        Ok(())
    }

    #[test]
    fn binary() -> Result<(), VanityError> {
        assert_eq!(parse_num("0b010110")?, Some(Value::Int(22)));
        assert_eq!(parse_num("0b010110ub")?, Some(Value::Byte(22)));
        assert_eq!(parse_num("0b1001010011010110sl")?, Some(Value::Long(38102)));
        Ok(())
    }

    #[test]
    fn hexadecimal() -> Result<(), VanityError> {
        assert_eq!(parse_num("0x8b1ac")?, Some(Value::Int(569772)));
        assert_eq!(parse_num("0x8b1acul")?, Some(Value::Long(569772)));
        assert_eq!(
            parse_num("0x015b").err(),
            Some(VanityError::NumError(NumError::InvalidHexByte))
        );
        assert_eq!(parse_num("0x015sb")?, Some(Value::Byte(21)));
        Ok(())
    }

    #[test]
    fn blank() -> Result<(), VanityError> {
        assert_eq!(parse_num("581_5991_i")?, Some(Value::Int(5815991)));
        assert_eq!(parse_num("1________L")?, Some(Value::Long(1)));
        Ok(())
    }

    #[test]
    fn only_sign() -> Result<(), VanityError> {
        assert_eq!(
            parse_num("581u").err(),
            Some(VanityError::NumError(NumError::FoundSignWithNoType(
                "1u".to_owned()
            )))
        );
        Ok(())
    }

    #[test]
    fn float() -> Result<(), VanityError> {
        assert_eq!(parse_num(".15f")?, Some(Value::Float(0.15)));
        assert_eq!(parse_num("91.f")?, Some(Value::Float(91.)));
        assert_eq!(parse_num("1.2e3F")?, Some(Value::Float(1200.0)));
        Ok(())
    }

    #[test]
    fn double() -> Result<(), VanityError> {
        assert_eq!(parse_num(".581757105d")?, Some(Value::Double(0.581757105)));
        assert_eq!(parse_num("51.")?, Some(Value::Double(51.)));
        assert_eq!(parse_num("87E48d")?, Some(Value::Double(8.7e49)));
        Ok(())
    }

    #[test]
    fn bool_byte() -> Result<(), VanityError> {
        assert_eq!(parse_num("true")?, Some(Value::Byte(1)));
        Ok(())
    }

    #[test]
    fn prefixed_num() -> Result<(), VanityError> {
        assert_eq!(parse_num("-581")?, Some(Value::Int(-581)));
        assert_eq!(parse_num("+186")?, Some(Value::Int(186)));
        Ok(())
    }

    #[test]
    fn is_num() -> Result<(), VanityError> {
        assert!(is_num_start('8'));
        assert!(is_num_start('-'));
        assert!(is_num_start('.'));
        assert!(!is_num_start('a'));
        assert!(!is_num_start('\n'));
        assert!(!is_num_start('['));
        assert!(!is_num_start(','));

        Ok(())
    }
}

#[cfg(test)]
mod decimal_info_test {
    use super::*;
    use crate::VanityError;

    #[test]
    fn double() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("uI", &DecimalType::Decimal)?,
            DecimalData {
                sign: DS::Unsigned,
                variant: DV::Int,
                len: 2
            }
        );
        Ok(())
    }

    #[test]
    fn single() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("s", &DecimalType::Decimal)?,
            DecimalData {
                sign: DS::Signed,
                variant: DV::Short,
                len: 1
            }
        );
        Ok(())
    }

    #[test]
    fn binary() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("sL", &DecimalType::Binary)?,
            DecimalData {
                sign: DS::Signed,
                variant: DV::Long,
                len: 2
            }
        );
        Ok(())
    }

    #[test]
    fn invalid_hex() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("b", &DecimalType::Hex).err(),
            Some(NumError::InvalidHexByte)
        );
        Ok(())
    }

    #[test]
    fn num_single() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("4b", &DecimalType::Decimal)?,
            DecimalData {
                sign: DS::Signed,
                variant: DV::Byte,
                len: 1
            }
        );
        Ok(())
    }

    #[test]
    fn only_two_num() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("48", &DecimalType::Decimal)?,
            DecimalData::default()
        );
        Ok(())
    }

    #[test]
    fn only_one_num() -> Result<(), VanityError> {
        assert_eq!(
            DecimalData::new("1", &DecimalType::Decimal)?,
            DecimalData::default()
        );
        Ok(())
    }
}
