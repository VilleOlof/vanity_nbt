use std::borrow::Borrow;

use slectern::Reader;

use crate::{
    VanityError,
    path::parse::parse,
    snbt::{Compound, Value, partial::partially_match_compound},
};

mod parse;

#[derive(Debug, Clone, PartialEq)]
pub struct NbtPath {
    nodes: Vec<PathNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PathNode {
    // {} | {Field: 1b} | {Child: {Sub: 10ss}} | {Child: {Sub:{}}} -> {Child: Sub:{}}
    // selects the entire root if the partial match matches
    Root(Compound),
    // .key | ."key" | .'key' | ."{}.\n."
    // selects children tag if key matches (parent must be compound)
    NamedTag(String),
    // .data{} | ."data"{value: 10I} | .data{values: []} -> {values: []}
    // returns the child compound if the tags partial matches
    NamedCompound(String, Compound),
    // [] | .[] -> {val: "d"}, 1, false (like could just return the inner vec in list)
    // Selects all elements if its a list or array
    // dot can be omitted
    AllElementsInList,
    // .[0] | [85] | [-1] | [-32]
    // Select nth element in list or array
    // dot can be omitted
    ElementInListOrArray(isize),
    // list[{}] .[{a:1}] -> {a: 1}
    // Selects the matching list elements(compounds) that partial matches
    // dot can be omitted
    CompoundElementsInList(Compound),
}

// parsing:
// trim()
// if start with {, must be root but we can also check last if its }
//  so wen root, we can just capture it all and parse it into a snbt > compound
//
//

pub fn from_nbt_path(path: &str) -> Result<NbtPath, VanityError> {
    let mut r = Reader::new(path);
    let nodes = parse(&mut r)?;
    Ok(NbtPath { nodes })
}

pub fn to_nbt_path<T: Borrow<NbtPath>>(path: T) -> String {
    todo!()
}

impl NbtPath {
    /// Uses the [`NbtPath`] on a [`Value`] to select values within.  
    pub fn select<'a>(&self, value: &'a Value) -> Result<Vec<&'a Value>, VanityError> {
        let mut tags = Vec::new();
        for node in &self.nodes {
            Self::inner_select(&mut tags, &node, value)?;
        }

        Ok(tags)
    }

    pub(crate) fn inner_select<'a>(
        tags: &mut Vec<&'a Value>,
        node: &PathNode,
        value: &'a Value,
    ) -> Result<(), VanityError> {
        // NEED TO LIKE RETURN THE SELECTED(S) VALUES
        match node {
            PathNode::Root(c) => {
                // when matching root, source(root)
                if let Value::Compound(source) = value {
                    if partially_match_compound(source, c) {
                        tags.push(value);
                    }
                }
            }
            PathNode::NamedTag(n) => todo!(),
            PathNode::NamedCompound(n, c) => todo!(),
            PathNode::AllElementsInList => match value.list() {
                Some(l) => tags.extend(l),
                None => (),
            },
            PathNode::ElementInListOrArray(i) => todo!(),
            PathNode::CompoundElementsInList(c) => todo!(),
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {

    use indexmap::{IndexMap, indexmap};

    use crate::snbt::from_snbt;

    use super::*;

    #[test]
    fn example() -> Result<(), VanityError> {
        // println!("{:?}", from_nbt_path("{Invisible:1b}")?);

        let path = NbtPath {
            nodes: vec![PathNode::Root(
                indexmap! { "sub".to_string() => Value::Compound(IndexMap::new()) },
            )],
        };
        let s = from_snbt("{sub: {num: -481}, floats: [41.f, 84.14f]}")?;
        println!("{:?}", path.select(&s));

        Ok(())
    }

    #[test]
    fn partial() -> Result<(), VanityError> {
        let s = from_snbt("{sub: {num: -481}, floats: [41.f, 84.14f]}")?;
        let p = from_snbt("{sub: {}, floats: []}")?;

        assert_eq!(s.partial_match(&p), true);
        Ok(())
    }
}
