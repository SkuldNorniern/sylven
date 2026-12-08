# sylven

syntax engine for native editors. lossless trees, keeps going on broken
code, reparses after edits. no tree-sitter, no c.

- `sylven-text` snapshots, ranges, line index
- `sylven-lex` hand written lexers (rust, json, toml, yaml, markdown)
- `sylven-tree` green and red trees
- `sylven-parse` event parser and tree builder
- `sylven-dsl` the `.sylven` spec language
- `sylven-runtime` specs compiled to tables at run time

languages from specs: c, c++, c#, go, java, kotlin, swift, zig, rust,
python, ruby, lua, php, javascript, typescript, shell, powershell, sql,
html, xml, css, ini, verilog, systemverilog, vhdl, bsv, bh, sdc, oxygen.

```rust
use sylven::{SyntaxEngine, SyntaxSession};
```

`SyntaxEngine` holds the languages, `SyntaxSession` is one open file: give it
a snapshot, get the tree and highlights back.

## license

Apache-2.0
