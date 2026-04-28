use indexmap::IndexMap;

use crate::{
    VanityError,
    snbt::{SnbtParser, Value, format_value, string::format_string},
};

impl SnbtParser {
    pub(crate) fn parse_compound(&mut self) -> Result<Value, VanityError> {
        let mut map = IndexMap::with_capacity(4);

        self.r.expect(Self::CURLY_START)?;

        // {KEY:VALUE, KEY:VALUE}
        while self.r.can_read(1) && self.r.peek(0) != Self::CURLY_END {
            self.r.skip_whitespace();
            // if like empty compound
            if self.r.peek(0) == Self::CURLY_END {
                break;
            }

            // KEY
            let key = self.read_string()?.to_owned();

            self.r.skip_whitespace();
            self.r.expect(Self::COLON)?;

            // VALUE
            map.insert(key, self.parse_value()?);

            self.r.skip_whitespace();

            if self.r.peek(0) == Self::COMMA {
                self.r.expect(Self::COMMA)?;
            }
        }
        self.r.expect(Self::CURLY_END)?;

        Ok(Value::Compound(map))
    }
}

pub fn format_compound(out: &mut String, value: &Value) {
    match value {
        Value::Compound(map) => {
            out.push(SnbtParser::CURLY_START);

            if !map.is_empty() {
                let len = map.len() - 1;
                for (i, (k, v)) in map.into_iter().enumerate() {
                    // yuck
                    format_string(out, &Value::String(k.to_string()));
                    out.push(SnbtParser::COLON);
                    out.push(SnbtParser::SPACE);
                    format_value(out, v);

                    if i != len {
                        out.push(SnbtParser::COMMA);
                        out.push(SnbtParser::SPACE);
                    }
                }
            }

            out.push(SnbtParser::CURLY_END);
        }
        _ => (),
    }
}
