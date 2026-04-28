use std::str::FromStr;

use uuid::Uuid;

use crate::{
    VanityError,
    snbt::{Value, num::parse_num, string::parse_string},
};

pub fn parse_operation(val: &str) -> Result<Option<Value>, VanityError> {
    if val.len() > 4 && &val[..4] == "bool" {
        let arg = extract_arg(val, 4);
        let num = parse_num(arg)?; // num also converts bool since its also a num
        match num {
            Some(Value::Byte(n)) => return Ok(Some(Value::Byte((n != 0) as i8))),
            Some(Value::Short(n)) => return Ok(Some(Value::Byte((n != 0) as i8))),
            Some(Value::Int(n)) => return Ok(Some(Value::Byte((n != 0) as i8))),
            Some(Value::Long(n)) => return Ok(Some(Value::Byte((n != 0) as i8))),
            _ => todo!("invalid type for arg"),
        }
    }

    if val.len() > 4 && &val[..4] == "uuid" {
        let arg = extract_arg(val, 4);
        let str_uuid = parse_string(arg)?;
        match str_uuid {
            Value::String(s) => {
                let uuid = uuid::Uuid::from_str(&s)?;
                let array = uuid_to_int_array(&uuid);
                return Ok(Some(Value::IntArray(array)));
            }
            _ => unreachable!("?"),
        }
    }

    Ok(None)
}

fn extract_arg(val: &str, pre: usize) -> &str {
    let sub = &val[pre..];
    &sub[1..sub.len() - 1]
}

fn uuid_to_int_array(uuid: &Uuid) -> Vec<i32> {
    let bytes = uuid.as_bytes();

    let _1 = i32::from_be_bytes(bytes[0..4].try_into().unwrap());
    let _2 = i32::from_be_bytes(bytes[4..8].try_into().unwrap());
    let _3 = i32::from_be_bytes(bytes[8..12].try_into().unwrap());
    let _4 = i32::from_be_bytes(bytes[12..16].try_into().unwrap());

    vec![_1, _2, _3, _4]
}

#[cfg(test)]
mod test {
    use super::*;
    use std::str::FromStr;
    use uuid::Uuid;

    #[test]
    fn uuid_int_array() {
        let uuid = Uuid::from_str("853c80ef-3c37-49fd-aa49-938b674adae6").unwrap();
        assert_eq!(
            uuid_to_int_array(&uuid),
            vec![-2059632401, 1010256381, -1438018677, 1732958950]
        );
    }

    #[test]
    fn extract_arg_from_op() {
        assert_eq!(extract_arg("bool(81)", 4), "81");
        assert_eq!(extract_arg("bool(false)", 4), "false");
        assert_eq!(
            extract_arg("uuid(\"853c80ef-3c37-49fd-aa49-938b674adae6\")", 4),
            "\"853c80ef-3c37-49fd-aa49-938b674adae6\""
        );
    }
}
