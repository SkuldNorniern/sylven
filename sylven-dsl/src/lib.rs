//! `sylven-dsl` — parser for `.sylven` language specification files.
//!
//! a DSL that describes a language's tokens, grammar nodes, Pratt expression
//! table, recovery rules, highlight rules, fold rules, and document-symbol
//! rules in one `.sylven` file. `sylven-runtime` compiles a [`SylvenSpec`]
//! into a [`sylven::LanguagePlugin`].
//!
//! # Quick start
//!
//! ```
//! let src = r#"
//! language { id "toy" extensions [".toy"] }
//! tokens  { kw ["let"] ident /[a-z]+/ }
//! grammar { node LetStmt { name:Ident } }
//! "#;
//! let spec = sylven_dsl::parse_spec(src).unwrap();
//! assert_eq!(spec.language.id, "toy");
//! ```

mod ast;
mod lexer;
mod parser;

pub use ast::{
    Assoc, FoldCondition, FoldRule, GrammarItem, HighlightCond, HighlightRule, HighlightSource,
    LanguageMeta, NodeDecl, PrattInfix, PrattPrefix, PrattSpec, RecoveryRule, RecoveryStrategy,
    SylvenSpec, SymbolRule, TokenDecl, TokenKind, TokenSymbolRule,
};
pub use parser::{DslError, parse_spec};
