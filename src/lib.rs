//! Sylven: a recovery-first, lossless syntax engine for native editors.
//!
//! This crate is the public façade over [`sylven_text`], [`sylven_lex`],
//! [`sylven_tree`], and [`sylven_parse`]:
//!
//! - [`LanguagePlugin`] is the contract a language implements: parse a
//!   [`sylven_text::TextSnapshot`] into a [`ParseResult`].
//! - [`LanguageRegistry`] looks plugins up by [`LanguageId`].
//! - [`SyntaxEngine`] owns a registry (with built-ins, see [`lang`],
//!   pre-registered) and runs a plugin's parse.
//! - [`SyntaxSession`] is the per-document handle: it remembers the last
//!   snapshot and [`ParseResult`] for one open file.
//!
//! [`lang::mini_oxygen`] is a hand-written parser for a small Oxygen-like
//! language. Most languages are `.sylven` specs run by `sylven-runtime`,
//! behind these same types.

mod engine;
mod language;
mod registry;
mod result;
mod selection;
mod session;

pub mod lang;
pub mod prelude;

pub use engine::SyntaxEngine;
pub use language::{CommentTokens, LanguageId, LanguagePlugin};
pub use registry::LanguageRegistry;
pub use result::{
    Highlight, HighlightKind, Injection, ParseResult, SymbolInfo, SymbolKind, SyntaxFeatures,
};
pub use selection::expand_selection;
pub use session::SyntaxSession;
pub use sylven_text::{DocumentId, RevisionId, TextSnapshot};
