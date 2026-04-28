#![doc = include_str!("../readme.md")]

// TODO: path is an ongoing feature
mod path;

pub mod snbt;

pub mod error;

pub use error::VanityError;
pub use indexmap;
