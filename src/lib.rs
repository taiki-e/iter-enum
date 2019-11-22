//! This crate renamed to `iter-enum` - use `iter-enum` crate (https://crates.io/crates/iter-enum)

#![doc(html_root_url = "https://docs.rs/iterator-enum/0.2.3")]
#![doc(test(
    no_crate_inject,
    attr(deny(warnings, rust_2018_idioms, single_use_lifetimes), allow(dead_code))
))]
#![forbid(unsafe_code)]
#![warn(rust_2018_idioms, single_use_lifetimes, unreachable_pub)]
#![warn(clippy::all)]
#![deprecated(
    since = "0.2.3",
    note = "This crate renamed to `iter-enum` - use `iter-enum` crate (https://crates.io/crates/iter-enum)"
)]

#[doc(inline)]
pub use iter_enum::*;
