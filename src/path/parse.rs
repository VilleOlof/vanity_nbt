use slectern::Reader;

use crate::{
    VanityError,
    path::PathNode,
    snbt::{
        from_snbt,
        string::{is_prev_char, is_string_quote},
    },
};

pub(crate) fn parse(r: &mut Reader) -> Result<Vec<PathNode>, VanityError> {
    let mut nodes = Vec::new();

    r.skip_whitespace();
    while r.can_read(1) {
        let slice = read_until_delimiter(r)?;
        // TODO: technically we never modify the buf inside a reader
        // so we could use unsafe to have both a mut and immmut ref to the reader as it would be "safe"
        let slice = slice.to_owned();
        let node = process_slice(r, &slice)?;
        nodes.push(node);
    }

    Ok(nodes)
}

fn process_slice(r: &mut Reader, slice: &str) -> Result<PathNode, VanityError> {
    if slice.starts_with('{') {
        // root
        let snbt = from_snbt(slice)?;
        match snbt.into_compound() {
            Some(c) => return Ok(PathNode::Root(c)),
            None => todo!("error"),
        }
    }
    // if slice.ends_with('}') {
    //     todo!("named compound?")
    // }
    // if slice.ends_with("[]") {
    //     todo!("all elements in current")
    // }

    todo!()
}

const DELIMITERS: [char; 2] = ['.', '['];
pub(crate) fn read_until_delimiter(r: &mut Reader) -> Result<&str, VanityError> {
    r.skip_whitespace();
    let str_start = r.pos();

    let mut quote_count = 0;
    while r.can_read(1) {
        let c = r.read();
        if is_string_quote(c) {
            if quote_count % 2 == 0 && is_prev_char(r, '\\') {
                panic!()
            }

            if !is_prev_char(r, '\\') {
                quote_count += 1;
            }
        }

        if quote_count % 2 == 0 && DELIMITERS.contains(&c) {
            r.set_pos(r.pos() - 1);
            break;
        }
    }

    Ok(unsafe { r.get_n_range(str_start..r.pos()) })
}
