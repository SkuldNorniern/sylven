//! Token kinds, lexer infrastructure, and trivia handling for the Sylven
//! syntax engine.
//!
//! [`SyntaxKind`], [`Token`], and [`TokenStream`] are generic and make no
//! assumptions about any particular language. [`mini_oxygen`] is a
//! hand-written lexer for a small proof-of-concept language; the rest are
//! lexed by `sylven-runtime` from `.sylven` specs.

mod incremental;
mod kind;
mod token;

pub mod json;
pub mod markdown;
pub mod mini_oxygen;
pub mod rust;
pub mod toml;
pub mod yaml;

pub use incremental::IncrementalLexer;
pub use kind::SyntaxKind;
pub use token::{Token, TokenStream};
