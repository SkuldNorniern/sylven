//! Bundled language plugins.
//!
//! Hand-written plugins: [`mini_oxygen`] is a recursive-descent parser that
//! shows the lex → parse → tree pipeline end to end; the others are lexer
//! backed. The bundled `.sylven` specs live in `sylven-runtime`.

pub mod json;
pub mod markdown;
pub mod mini_oxygen;
pub mod rust;
pub mod toml;
pub mod yaml;
