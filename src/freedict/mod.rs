mod client;
pub(crate) mod grouping;
pub(crate) mod inflection;
mod lookup;
pub(crate) mod note;
pub(crate) mod schema;
pub(crate) mod tags;
pub(crate) mod word_class;

#[cfg(test)]
#[path = "test.rs"]
mod test;

pub use client::DOMAIN;
pub use lookup::{LookupResult, lookup};
