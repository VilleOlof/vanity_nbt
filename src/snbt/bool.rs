use crate::{VanityError, snbt::Value};

#[inline]
pub fn parse_bool(val: &str) -> Result<Option<Value>, VanityError> {
    let b = if val.starts_with("false") {
        Some(0)
    } else if val.starts_with("true") {
        Some(1)
    } else {
        None
    };

    Ok(b.map(|b| Value::Byte(b)))
}

#[cfg(test)]
mod test {
    use crate::{
        VanityError,
        snbt::{Value, bool::parse_bool},
    };

    #[test]
    fn bool() -> Result<(), VanityError> {
        assert_eq!(parse_bool("false")?, Some(Value::Byte(0)));
        assert_eq!(parse_bool("true")?, Some(Value::Byte(1)));
        assert!(parse_bool("meow")?.is_none());
        Ok(())
    }
}
