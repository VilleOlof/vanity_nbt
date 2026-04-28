use std::num::{ParseFloatError, ParseIntError};

use crate::snbt::{
    MAX_DEPTH,
    num::{DS, DV},
};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum VanityError {
    #[error(transparent)]
    NumError(#[from] NumError),
    #[error(transparent)]
    StringError(#[from] StringError),
    #[error(transparent)]
    ParseError(#[from] ParseError),
    #[error(transparent)]
    UuidError(#[from] uuid::Error),
    #[error(transparent)]
    ReaderError(#[from] slectern::ReaderError),
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum NumError {
    #[error("Hexadecimal number that end on 'byte' type char must have a sign char before it")]
    InvalidHexByte,
    #[error(transparent)]
    ParseIntError(#[from] ParseIntError),
    #[error(transparent)]
    ParseFloatError(#[from] ParseFloatError),
    #[error("{2} doesn't fit in the type constraints of {0:?}{1:?}")]
    InvalidNum(DS, DV, i128),
    #[error("Can't have a blank ('_') symbol at the end")]
    InvalidBlankPlacement,
    #[error("A sign char must have a type char following it")]
    FoundSignWithNoType(String),
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum StringError {
    #[error("Found an unquoted string that was invalid")]
    InvalidUnquotedString,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ParseError {
    #[error("Max depth reached: {}", MAX_DEPTH)]
    MaxDepthReached,
    #[error("")]
    UnexpectedTypeInTypedArray,
}
