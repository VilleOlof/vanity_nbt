use slectern::{Reader, ReaderError};

use crate::{
    VanityError,
    error::StringError,
    snbt::{SnbtParser, Value},
};

#[inline]
pub fn parse_string(val: &str) -> Result<Value, VanityError> {
    let val = val.trim();
    inner_parse(val, |unquoted| {
        if unquoted.is_empty() {
            return true;
        }

        let start = unquoted.chars().nth(0).unwrap();
        if invalid_unquote_string_start(start) {
            return false;
        }

        for c in unquoted.chars() {
            if !Reader::is_allowed_in_unquoted_string(c) {
                return false;
            }
        }
        true
    })
}

pub fn format_string(out: &mut String, value: &Value) {
    match value {
        Value::String(s) => {
            let double_pos = s.chars().position(|c| c == '"');
            let single_pos = s.chars().position(|c| c == '\'');

            let selected = match (double_pos, single_pos) {
                (None, None) | (None, Some(_)) => '"',
                (Some(_), None) => '\'',
                (Some(dp), Some(sp)) => {
                    if dp < sp {
                        '\''
                    } else {
                        '"'
                    }
                }
            };

            out.push(selected);
            out.push_str(&s);
            out.push(selected);
        }
        _ => (),
    }
}

#[inline]
fn inner_parse<F>(val: &str, unquote_check: F) -> Result<Value, VanityError>
where
    F: Fn(&str) -> bool,
{
    // we just do some basic validation since the input is a string
    // the bigger work here is before in the parser
    // in gathering where the end and stop is for the data
    // and then trying everything else and doing strings last
    // so like in quoted scenarios we already have the boundary so we can just trim quotes
    if is_string_quote(val.chars().nth(0).unwrap()) {
        // handle quuotes
        // the most important is to handle escape and match until the actual closing quote
        for (i, c) in val.chars().enumerate() {
            if c != '\\' {
                continue;
            }

            let rest = &val[i..];
            if !valid_escape(&mut Reader::new(rest))? {
                panic!("invalid escape")
            }
        }

        let str = &val[1..val.len() - 1];
        Ok(Value::String(str.to_owned()))
    } else {
        // unquote, check if valid
        // string contains only 0-9, A-Z, a-z, _, -, ., and + characters,
        // and if the string does not begin with 0-9, -, ., or +.
        if !unquote_check(val) {
            return Err(StringError::InvalidUnquotedString.into());
        }

        Ok(Value::String(val.to_owned()))
    }
}

#[inline]
pub(crate) const fn is_string_quote(c: char) -> bool {
    c == '\'' || c == '"'
}

#[inline]
const fn invalid_unquote_string_start(c: char) -> bool {
    c >= '0' && c <= '9' || c == '-' || c == '.' || c == '+'
}

#[inline]
pub(crate) fn is_prev_char(r: &mut Reader, char: char) -> bool {
    match r.prev_c(1) {
        Some(c) => c == char,
        None => false,
    }
}

impl SnbtParser {
    pub(crate) fn read_until_delimiter(&mut self) -> Result<&str, VanityError> {
        self.r.skip_whitespace();
        let str_start = self.r.pos();

        let mut quote_count = 0;
        while self.r.can_read(1) {
            let c = self.r.read();
            if is_string_quote(c) {
                // c % 2 == 1 means were in a quoted, and if the current is a quoted char
                // and has a previous escaping char we ignore it

                // were outside a quote and its escaped, nuh uh
                if quote_count % 2 == 0 && is_prev_char(&mut self.r, '\\') {
                    panic!()
                }

                if !is_prev_char(&mut self.r, '\\') {
                    quote_count += 1;
                }
            }

            if quote_count % 2 == 0 && Self::DELIMITERS.contains(&c) {
                self.r.set_pos(self.r.pos() - 1);
                break;
            }
        }

        Ok(unsafe { self.r.get_n_range(str_start..self.r.pos()) })
    }

    pub(crate) fn read_string(&mut self) -> Result<&str, VanityError> {
        if is_string_quote(self.r.peek(0)) {
            // quoted

            if !is_string_quote(self.r.read()) {
                return Err(ReaderError::ExpectedChar.into());
            }

            let str_start = self.r.pos();
            while self.r.can_read(1) && !is_string_quote(self.r.peek(0)) {
                if !valid_escape(&mut self.r)? {
                    let _ = self.r.read();
                }
            }

            if !is_string_quote(self.r.read()) {
                return Err(ReaderError::ExpectedChar.into());
            }

            return Ok(unsafe { self.r.get_n_range(str_start..self.r.pos() - 1) });
        } else {
            // unquoted, simple :D
            return Ok(self.r.read_unquoted_str()?);
        }
    }
}

#[inline]
fn valid_escape(r: &mut Reader) -> Result<bool, ReaderError> {
    match r.peek(0) {
        '\\' => r.skip(),
        _ => return Ok(false),
    }

    match r.read() {
        'b' | 'f' | 'n' | 'r' | 's' | 't' | '\\' | '\'' | '"' => return Ok(true),
        // i dont really get this
        n @ 'x' | n @ 'u' | n @ 'U' => {
            let len = match n {
                'x' => 2,
                'u' => 4,
                'U' => 8,
                _ => unreachable!(),
            };

            let n = r.get_n_ref(len)?;
            let hex = u32::from_str_radix(n, 16);
            r.set_pos(r.pos() + len);
            match hex {
                Ok(_) => return Ok(true),
                _ => return Ok(false),
            }
        }
        'N' => {
            r.expect(SnbtParser::CURLY_START)?;
            let _ = r.read_string_until(SnbtParser::CURLY_END)?;
            Ok(true)
        }
        _ => todo!("invalid escape!! error"),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn check_escape(r: &mut Reader) -> Result<&str, ReaderError> {
        let start = r.pos();
        valid_escape(r)?;
        Ok(unsafe { r.get_n_range(start..r.pos()) })
    }

    #[test]
    fn until_delimiter() -> Result<(), VanityError> {
        let mut s = SnbtParser::new(Reader::new(r#"5818.19, 1758, \"a looong\", true, {}"#));

        // text,
        // text}
        // text]
        // text
        // text{}]
        // text,],]
        // text}}}}}}

        println!("{:?}", s.read_until_delimiter());
        println!("{:?}", s.read_until_delimiter());
        println!("{:?}", s.read_until_delimiter());
        println!("{:?}", s.read_until_delimiter());

        Ok(())
    }

    #[test]
    fn unquoted() -> Result<(), VanityError> {
        let mut s = SnbtParser::new(Reader::new("unquoted  "));
        assert_eq!(s.read_string()?, "unquoted");
        assert_eq!(s.r.next(), "  ");
        Ok(())
    }

    #[test]
    fn simple_quoted() -> Result<(), VanityError> {
        let mut s = SnbtParser::new(Reader::new("\"a bit of text\""));
        assert_eq!(s.read_string()?, "a bit of text");
        assert_eq!(s.r.remaining_len(), 0);
        Ok(())
    }

    #[test]
    fn escape_newline() {
        let mut r = Reader::new(r#"\n"#);
        assert_eq!(check_escape(&mut r), Ok(r#"\n"#));
        assert_eq!(r.remaining_len(), 0);
    }

    #[test]
    fn escape_hex() {
        let mut r = Reader::new(r#"\x8F"#);
        assert_eq!(check_escape(&mut r), Ok(r#"\x8F"#));
        assert_eq!(r.remaining_len(), 0);
    }

    #[test]
    fn escape_name() {
        let mut r = Reader::new(r#"\N{Snowman}"#);
        assert_eq!(check_escape(&mut r), Ok(r#"\N{Snowman}"#));
        assert_eq!(r.remaining_len(), 0);
    }

    #[test]
    fn escape_middle() {
        let mut r = Reader::new(r#"textbefore\tafter"#);
        while r.peek(0) != '\\' {
            r.skip();
        }
        assert_eq!(check_escape(&mut r), Ok(r#"\t"#));
        assert_eq!(r.remaining_len(), 5);
    }

    #[test]
    fn escape_hex_middle() {
        let mut r = Reader::new(r#"meowmeow\u2604100451"#);
        while r.peek(0) != '\\' {
            r.skip();
        }
        assert_eq!(check_escape(&mut r), Ok(r#"\u2604"#));
        assert_eq!(r.remaining_len(), 6);
    }
}
