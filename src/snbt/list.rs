use crate::{
    VanityError,
    error::ParseError,
    snbt::{
        SnbtParser, Value, format_value,
        num::{format_num, parse_num},
    },
};

impl SnbtParser {
    pub(crate) fn parse_list_or_array(&mut self) -> Result<Value, VanityError> {
        self.r.expect(Self::BRACKET_START)?;
        self.r.skip_whitespace();

        let pre_typed_pos = self.r.pos();
        // see if first is a type array
        match self.r.read() {
            n @ Self::TYPED_BYTE | n @ Self::TYPED_INT | n @ Self::TYPED_LONG => {
                self.r.skip_whitespace();
                if self.r.read() == Self::SEMICOLON {
                    return self.match_typed_array(n);
                }
            }
            _ => {}
        }
        self.r.set_pos(pre_typed_pos);

        let mut list = Vec::new();
        while self.r.can_read(1) && self.r.peek(0) != Self::BRACKET_END {
            self.r.skip_whitespace();
            list.push(self.parse_value()?);
            self.r.skip_whitespace();
            if self.r.peek(0) == Self::COMMA {
                self.r.expect(Self::COMMA)?;
            }
        }
        self.r.expect(Self::BRACKET_END)?;

        Ok(Value::List(list))
    }

    fn match_typed_array(&mut self, n: char) -> Result<Value, VanityError> {
        match n {
            Self::TYPED_BYTE => {
                return self.parse_typed_array(
                    |v| match v {
                        Value::Byte(b) => Ok(b),
                        _ => Err(ParseError::UnexpectedTypeInTypedArray.into()),
                    },
                    |arr| Value::Bytearray(arr),
                );
            }
            Self::TYPED_INT => {
                return self.parse_typed_array(
                    |v| match v {
                        Value::Byte(b) => Ok(b as i32),
                        Value::Short(s) => Ok(s as i32),
                        Value::Int(i) => Ok(i),
                        _ => Err(ParseError::UnexpectedTypeInTypedArray.into()),
                    },
                    |arr| Value::IntArray(arr),
                );
            }
            Self::TYPED_LONG => {
                return self.parse_typed_array(
                    |v| match v {
                        Value::Byte(b) => Ok(b as i64),
                        Value::Short(s) => Ok(s as i64),
                        Value::Int(i) => Ok(i as i64),
                        Value::Long(l) => Ok(l),
                        _ => Err(ParseError::UnexpectedTypeInTypedArray.into()),
                    },
                    |arr| Value::LongArray(arr),
                );
            }
            _ => unreachable!(),
        }
    }

    fn parse_typed_array<T, F, V>(&mut self, parse: F, value: V) -> Result<Value, VanityError>
    where
        F: Fn(Value) -> Result<T, VanityError>,
        V: Fn(Vec<T>) -> Value,
    {
        let mut values: Vec<T> = Vec::with_capacity(4);

        while self.r.can_read(1) && self.r.peek(0) != Self::BRACKET_END {
            self.r.skip_whitespace();

            // unlike value lists, we have no strings or anything else that can contain a comma other than a delimiter
            let val = self
                .r
                .read_string_until_vec(&[Self::COMMA, Self::BRACKET_END])?;
            let num = parse_num(&val)?.expect("todo: error if none");
            values.push(parse(num)?);

            if self.r.peek(0) == Self::COMMA {
                self.r.expect(Self::COMMA)?;
            }
        }
        self.r.expect(Self::BRACKET_END)?;

        Ok(value(values))
    }
}

pub fn format_typed_array(out: &mut String, value: &Value) {
    if !value.is_typed_array() {
        return;
    }

    fn a<T, F>(out: &mut String, data: &Vec<T>, form: F)
    where
        F: Fn(&T) -> Value,
    {
        let len = data.len() - 1;
        for (i, e) in data.into_iter().enumerate() {
            format_num(out, &form(e));
            if i != len {
                out.push(SnbtParser::COMMA);
                out.push(SnbtParser::SPACE);
            }
        }
    }

    out.push(SnbtParser::BRACKET_START);

    match value {
        Value::Bytearray(d) => {
            out.push('B');
            out.push(SnbtParser::SEMICOLON);
            out.push(SnbtParser::SPACE);
            a(out, d, |b| Value::Byte(*b));
        }
        Value::IntArray(d) => {
            out.push('I');
            out.push(SnbtParser::SEMICOLON);
            out.push(SnbtParser::SPACE);
            a(out, d, |b| Value::Int(*b));
        }
        Value::LongArray(d) => {
            out.push('L');
            out.push(SnbtParser::SEMICOLON);
            out.push(SnbtParser::SPACE);
            a(out, d, |b| Value::Long(*b));
        }
        _ => unreachable!(),
    }

    out.push(SnbtParser::BRACKET_END);
}

pub fn format_list(out: &mut String, value: &Value) {
    match value {
        Value::List(l) => {
            out.push(SnbtParser::BRACKET_START);

            if !l.is_empty() {
                let len = l.len() - 1;
                for (i, e) in l.into_iter().enumerate() {
                    format_value(out, e);

                    if i != len {
                        out.push(SnbtParser::COMMA);
                        out.push(SnbtParser::SPACE);
                    }
                }
            }

            out.push(SnbtParser::BRACKET_END);
        }
        _ => (),
    }
}
