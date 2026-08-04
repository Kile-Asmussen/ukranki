mod client;
mod lookup;
pub(crate) mod schema;

#[cfg(test)]
#[path = "test.rs"]
mod test;

pub use client::DOMAIN;
pub use lookup::{LookupResult, lookup};
