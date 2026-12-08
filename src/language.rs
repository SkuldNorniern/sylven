use sylven_text::TextSnapshot;

use crate::ParseResult;

/// A language's identity within a [`LanguageRegistry`](crate::LanguageRegistry).
///
/// Backed by a `&'static str` (e.g. `"mini-oxygen"`) rather than an enum so
/// new languages — including ones defined entirely by `sylven-dsl` — never
/// require a change to this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LanguageId(pub &'static str);

/// How a language writes comments, for toggling them in an editor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommentTokens {
    /// Line comment opener, e.g. `//`.
    pub line: Option<String>,
    /// Block comment open and close, e.g. `/*` and `*/`.
    pub block: Option<(String, String)>,
}

/// A language plugin: given a [`TextSnapshot`], produce a [`ParseResult`].
///
/// Hand-written plugins (like `mini_oxygen`) are recursive-descent parsers
/// built on [`sylven_parse::Parser`]. Plugins compiled from `.sylven` specs
/// by `sylven-runtime` implement the same trait.
pub trait LanguagePlugin: Send + Sync {
    fn id(&self) -> LanguageId;

    /// Parse `snapshot.text()` from scratch. Every plugin supports this;
    /// regional reparse is done by [`SyntaxSession`](crate::SyntaxSession).
    fn parse(&self, snapshot: &TextSnapshot) -> ParseResult;

    /// Whether one top-level child can be reparsed alone. A language whose
    /// features reach across the whole file from any edit (markdown heading
    /// folds run to the next heading) says no and always gets a full parse.
    fn regional(&self) -> bool {
        true
    }

    /// The comment syntax of the language; empty when it has none.
    fn comment_tokens(&self) -> CommentTokens {
        CommentTokens::default()
    }
}
