pub(crate) mod bool;
pub(crate) mod compound;
pub(crate) mod list;
pub(crate) mod num;
pub(crate) mod operation;
pub(crate) mod string;
pub(crate) mod value;

use std::borrow::Borrow;

use slectern::Reader;

pub mod partial;
pub use value::{Compound, Value};

use crate::{
    VanityError,
    error::ParseError,
    snbt::{
        bool::parse_bool,
        compound::format_compound,
        list::{format_list, format_typed_array},
        num::{format_num, parse_num},
        operation::parse_operation,
        string::{format_string, parse_string},
    },
};

pub(crate) const MAX_DEPTH: usize = 512;

/// Parses a string of [`SNBT`](https://minecraft.wiki/w/NBT_format#SNBT_format) into a single [`Value`]
///
/// Has full* vanilla parity with features and the different ways to parse everything.  
///
/// ## Example
/// ```rust
/// # use vanity_nbt::{snbt::from_snbt, VanityError};
/// let snbt = r#"{key: bool(9), "data": [75.f, 99L, 'unique'], bytes: [B; true, 0b]}"#;
/// let value = from_snbt(snbt)?;
///
/// for (k, v) in value.into_compound().unwrap() {
///     println!("[{k}]: {v:?}");
/// }
///
/// # Ok::<(), VanityError>(())
/// ```
pub fn from_snbt(string: impl Into<String>) -> Result<Value, VanityError> {
    SnbtParser::new(Reader::new(string)).parse_value()
}

#[derive(Debug)]
struct SnbtParser {
    r: Reader,
    depth: usize,
}

impl SnbtParser {
    pub fn new(r: Reader) -> Self {
        Self { r, depth: 0 }
    }

    pub fn parse_value(&mut self) -> Result<Value, VanityError> {
        self.depth += 1;
        if self.depth >= MAX_DEPTH {
            return Err(ParseError::MaxDepthReached.into());
        }

        self.r.skip_whitespace();

        if self.r.remaining_len() == 0 {
            // might not always want this since the below match arm dictates when a snbt string actually ends
            // like if root is compound we only want to get it n nothing more
            todo!("exit (?)")
        }

        match self.r.peek(0) {
            Self::BRACKET_START => return self.parse_list_or_array(),
            Self::CURLY_START => return self.parse_compound(),
            _ => {
                let val = self.read_until_delimiter()?;
                return Self::parse_primitive(val);
            }
        };
    }

    /// To check what type a value is (that is not a structural one).
    /// we try to parse them in: `operation` > `boolean` > `numbers` > `string`.
    /// first trying to parse it to the most specific type and if all fails,
    /// we just return back the input string but processed/verified
    fn parse_primitive(val: &str) -> Result<Value, VanityError> {
        if let Some(o) = parse_operation(val)? {
            return Ok(o);
        }

        if let Some(b) = parse_bool(val)? {
            return Ok(b);
        }

        if num::is_num_start(val.chars().nth(0).unwrap()) {
            if let Some(n) = parse_num(val)? {
                return Ok(n);
            } else {
                todo!("error, since it had to be a num here")
            }
        }

        parse_string(val)
    }

    const COMMA: char = ',';
    const SPACE: char = ' ';
    const SEMICOLON: char = ';';
    const COLON: char = ':';

    const BRACKET_START: char = '[';
    const BRACKET_END: char = ']';
    const CURLY_START: char = '{';
    const CURLY_END: char = '}';

    // we cant really reuse them from num since these must be uppercase
    const TYPED_BYTE: char = 'B';
    const TYPED_INT: char = 'I';
    const TYPED_LONG: char = 'L';

    const DELIMITERS: [char; 3] = [Self::COMMA, Self::BRACKET_END, Self::CURLY_END];
}

/// Formats a [`SNBT`](https://minecraft.wiki/w/NBT_format#SNBT_format) [`Value`] into it's string variant.  
///
/// Also available via the [`Display`](std::fmt::Display) trait impl
///
/// ```
/// # use vanity_nbt::snbt::{Value, to_snbt};
/// # use indexmap::indexmap;
/// let snbt = to_snbt(Value::List(vec![
///     Value::Byte(81),
///     Value::IntArray(vec![-41, 19]),
///     Value::Compound(indexmap! {
///         "data".into() => Value::Double(18.41),
///         "type".into() => Value::String("meow".into())
///     })
/// ]));
///
/// println!("{snbt}");
/// // [81b, [I; -41, 19], {"data": 18.41d, "type": "meow"}]
/// ```
pub fn to_snbt<'a, T: Borrow<Value>>(value: T) -> String {
    let mut out = String::new();
    format_value(&mut out, value.borrow());
    out
}

pub(crate) fn format_value(out: &mut String, value: &Value) {
    // each of these have a check inside of them to only process its own type
    format_num(out, value);
    format_string(out, value);
    format_compound(out, value);
    format_list(out, value);
    format_typed_array(out, value);
}

#[cfg(test)]
mod test {
    use indexmap::IndexMap;

    use super::*;

    // TODO: basic tests just to get it working, more detailed & extensive ones for all different scenarios & error paths
    #[test]
    fn only_value() -> Result<(), VanityError> {
        assert_eq!(from_snbt("619s")?, Value::Short(619));
        assert_eq!(from_snbt(".6F")?, Value::Float(0.6));
        assert_eq!(from_snbt("false")?.bool(), Some(false));
        assert_eq!(
            from_snbt("'some words'")?,
            Value::String("some words".to_string())
        );
        Ok(())
    }

    #[test]
    fn list() -> Result<(), VanityError> {
        assert_eq!(
            from_snbt("[81L, 45b, 'meoow']")?,
            Value::List(vec![
                Value::Long(81),
                Value::Byte(45),
                Value::String("meoow".to_string())
            ])
        );
        Ok(())
    }

    #[test]
    fn array() -> Result<(), VanityError> {
        assert_eq!(
            from_snbt("[ B; true, 1b, 0b, 83b  , false,]")?,
            Value::Bytearray(vec![1, 1, 0, 83, 0])
        );
        assert_eq!(
            from_snbt("[L  ; 57185,-5817i, 5818, -1Ss]")?,
            Value::LongArray(vec![57185, -5817, 5818, -1])
        );
        Ok(())
    }

    #[test]
    fn compound() -> Result<(), VanityError> {
        let mut map = IndexMap::new();
        map.insert("key".to_string(), Value::Int(77));
        map.insert("b".to_string(), Value::Double(0.189));

        let mut nested = IndexMap::new();
        nested.insert("field".to_string(), Value::Byte(1));
        nested.insert(
            "some".to_string(),
            Value::List(vec![Value::Byte(1), Value::Byte(9)]),
        );
        map.insert("values".to_string(), Value::Compound(nested));

        assert_eq!(
            from_snbt("{key: 77, 'b': .189, \"values\": {field: true, some: [1ub, 9ub]}}")?,
            Value::Compound(map)
        );
        Ok(())
    }

    #[test]
    fn complex() -> Result<(), VanityError> {
        let raw = r#"{key: "data" , s :[ 841ul, false, true, wek ], enabled: bool(18ss), nested:[[[]]], cm: {key: stuff,  againnn: {cs:rt, 14:15,fl: 47.1484f}}, within:   "\n and then \t and dont forget \N{Snowman}",  escapes: "][{}]}[{,"}"#;
        // let raw = r#"{within:   "\n and then \t and dont forget \N{Snowman}"}"#;
        let snbt = from_snbt(raw)?;
        println!("{snbt:?}");
        Ok(())
    }
}
