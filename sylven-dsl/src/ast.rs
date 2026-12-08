/// Parsed contents of a `.sylven` language specification file.
#[derive(Debug, Clone, Default)]
pub struct SylvenSpec {
    pub language: LanguageMeta,
    pub tokens: Vec<TokenDecl>,
    pub grammar: Vec<NodeDecl>,
    pub pratt: Vec<PrattSpec>,
    pub recovery: Vec<RecoveryRule>,
    pub highlight: Vec<HighlightRule>,
    pub fold: Vec<FoldRule>,
    pub symbols: Vec<SymbolRule>,
    pub token_symbols: Vec<TokenSymbolRule>,
}

/// Language metadata: identity and comment syntax.
#[derive(Debug, Clone, Default)]
pub struct LanguageMeta {
    /// `LanguageId` string, e.g. `"mini-oxygen"`.
    pub id: String,
    /// File extensions with leading dot, e.g. `[".oxy"]`.
    pub extensions: Vec<String>,
    /// Line comment opener, e.g. `"//"`.
    pub comment_line: Option<String>,
    /// Block comment delimiters, e.g. `("/*", "*/")`.
    pub comment_block: Option<(String, String)>,
}

/// One token declared in the `tokens {}` block.
#[derive(Debug, Clone)]
pub struct TokenDecl {
    pub name: String,
    pub kind: TokenKind,
    /// True for whitespace/comment tokens that are attached as trivia.
    pub is_trivia: bool,
}

/// How a token is matched.
#[derive(Debug, Clone)]
pub enum TokenKind {
    /// A set of literal keywords: `keyword ["fn", "let"]`.
    KeywordSet(Vec<String>),
    /// A regex pattern: `ident /[a-zA-Z_]\w*/`.
    Regex(String),
    /// A single literal string for an operator or delimiter: `"(" lparen`.
    Literal(String),
    /// A line comment that runs to end-of-line: `line.comment "//" to newline`.
    LineComment(String),
    /// A block comment with open and close: `block.comment "/*" to "*/"`.
    BlockComment(String, String),
}

/// A node declared in the `grammar {}` block.
#[derive(Debug, Clone, Default)]
pub struct NodeDecl {
    pub name: String,
    /// Grammar items that make up this node's body.
    pub items: Vec<GrammarItem>,
}

/// One item in the body of a grammar node declaration.
#[derive(Debug, Clone)]
pub enum GrammarItem {
    /// Anonymous inline literal consumed from input: `"fn"`, `"("`, `";"`.
    Literal(String),
    /// Named child field: `name:Ident`, `body:Block`.
    Field { label: String, ty: String },
    /// Anonymous type reference (no label): bare `Block`, `Ident`.
    Ref(String),
    /// Alternatives: `FnDecl | LetStmt | ExprStmt`.
    Choice(Vec<String>),
    /// Optional item: `X?`.
    Optional(Box<GrammarItem>),
    /// Zero-or-more: `X*`.
    Repeat(Box<GrammarItem>),
}

/// A Pratt expression table declared as `pratt Name { ... }`.
#[derive(Debug, Clone)]
pub struct PrattSpec {
    pub name: String,
    pub atoms: Vec<String>,
    pub prefix: Vec<PrattPrefix>,
    pub infix: Vec<PrattInfix>,
}

#[derive(Debug, Clone)]
pub struct PrattPrefix {
    pub op: String,
    pub node: String,
}

#[derive(Debug, Clone)]
pub struct PrattInfix {
    pub assoc: Assoc,
    pub op: String,
    pub prec: u8,
    pub node: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assoc {
    Left,
    Right,
}

/// One rule in the `recovery {}` block.
#[derive(Debug, Clone)]
pub struct RecoveryRule {
    pub node: String,
    pub strategy: RecoveryStrategy,
}

#[derive(Debug, Clone)]
pub enum RecoveryStrategy {
    SkipUntil(Vec<String>),
}

/// One rule in the `highlight {}` block.
#[derive(Debug, Clone)]
pub struct HighlightRule {
    pub source: HighlightSource,
    /// Theme scope name, e.g. `"keyword"`, `"function.definition"`.
    pub scope: String,
    /// Conditions on the token's neighbours; all must hold. Empty for a
    /// plain `token name -> scope` rule.
    pub when: Vec<HighlightCond>,
}

/// When a `token` highlight rule applies, from what is around the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HighlightCond {
    /// `before "("`: the next token that isn't trivia has this text.
    Before(String),
    /// `after "fn"`: the token before, trivia skipped, has this text.
    After(String),
    /// `capitalized`: the token's text starts with an ASCII capital.
    Capitalized,
    /// `upper`: two or more chars, all capitals, digits or `_`, one capital
    /// at least: `MAX_LEN`.
    Upper,
}

#[derive(Debug, Clone)]
pub enum HighlightSource {
    /// `token name` — highlights all tokens of a declared token type.
    Token(String),
    /// `Node.field` — highlights the field's span with a semantic scope.
    NodeField { node: String, field: String },
}

/// One rule in the `fold {}` block.
#[derive(Debug, Clone)]
pub struct FoldRule {
    pub node: String,
    pub condition: FoldCondition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldCondition {
    Multiline,
    Always,
}

/// A `token ident after "fn" -> function` rule in the `symbols {}` block:
/// a token that names a symbol when its neighbours say so.
#[derive(Debug, Clone)]
pub struct TokenSymbolRule {
    pub token: String,
    pub when: Vec<HighlightCond>,
    pub kind: String,
}

/// One rule in the `symbols {}` block.
#[derive(Debug, Clone)]
pub struct SymbolRule {
    pub node: String,
    pub field: String,
    pub kind: String,
}
