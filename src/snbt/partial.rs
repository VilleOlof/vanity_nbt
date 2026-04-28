use crate::snbt::{Compound, Value};

pub fn partially_match_compound(source: &Compound, partial: &Compound) -> bool {
    for (k, v) in partial {
        let s_v = match source.get(k) {
            None => return false,
            Some(v) => v,
        };

        if !partially_match_value(s_v, v) {
            return false;
        }
    }

    true
}

pub fn partially_match_list(source: &Vec<Value>, partial: &Vec<Value>) -> bool {
    for i in 0..partial.len() {
        let (p_v, s_v) = match (partial.get(i), source.get(i)) {
            (Some(p_v), Some(s_v)) => (p_v, s_v),
            _ => return false,
        };

        if !partially_match_value(s_v, p_v) {
            return false;
        }
    }

    true
}

fn partially_match_value(source: &Value, partial: &Value) -> bool {
    // tag types must be the same for any further checking to exist
    unsafe {
        if source.as_tag_u8() != partial.as_tag_u8() {
            return false;
        }
    }

    // primitive comparison, these must match
    match (source, partial) {
        (Value::Byte(s), Value::Byte(p)) => return s == p,
        (Value::Short(s), Value::Short(p)) => return s == p,
        (Value::Int(s), Value::Int(p)) => return s == p,
        (Value::Long(s), Value::Long(p)) => return s == p,
        (Value::Float(s), Value::Float(p)) => return s == p,
        (Value::Double(s), Value::Double(p)) => return s == p,
        (Value::String(s), Value::String(p)) => return s == p,
        (Value::Bytearray(s), Value::Bytearray(p)) => return s == p,
        (Value::IntArray(s), Value::IntArray(p)) => return s == p,
        (Value::LongArray(s), Value::LongArray(p)) => return s == p,
        _ => (),
    }

    if let Value::Compound(p) = partial {
        let s = source.compound().expect("must be the same type");
        return partially_match_compound(s, p);
    } else if let Value::List(p) = partial {
        let s = source.list().expect("must be same type");
        return partially_match_list(s, p);
    } else {
        unreachable!()
    }
}

impl Value {
    /// Uses `other` to partially match against `self`.  
    ///
    /// All fields and or values specified in `other` must exist in `self`.  
    /// But `self` can have other fields not specified in `other`, hence "partial".  
    pub fn partial_match(&self, other: &Value) -> bool {
        partially_match_value(self, other)
    }
}
