use std::sync::Arc;

use sylven::LanguageRegistry;

use crate::{RuntimePlugin, compile};

const RUST_SPEC: &str = include_str!("../specs/rust.sylven");
const C_SPEC: &str = include_str!("../specs/c.sylven");
const PYTHON_SPEC: &str = include_str!("../specs/python.sylven");
const OXYGEN_SPEC: &str = include_str!("../specs/oxygen.sylven");
const VERILOG_SPEC: &str = include_str!("../specs/verilog.sylven");
const SYSTEMVERILOG_SPEC: &str = include_str!("../specs/systemverilog.sylven");
const VHDL_SPEC: &str = include_str!("../specs/vhdl.sylven");
const BSV_SPEC: &str = include_str!("../specs/bsv.sylven");
const BH_SPEC: &str = include_str!("../specs/bh.sylven");
const SDC_SPEC: &str = include_str!("../specs/sdc.sylven");
const JAVASCRIPT_SPEC: &str = include_str!("../specs/javascript.sylven");
const TYPESCRIPT_SPEC: &str = include_str!("../specs/typescript.sylven");
const GO_SPEC: &str = include_str!("../specs/go.sylven");
const JAVA_SPEC: &str = include_str!("../specs/java.sylven");
const KOTLIN_SPEC: &str = include_str!("../specs/kotlin.sylven");
const CSHARP_SPEC: &str = include_str!("../specs/csharp.sylven");
const CPP_SPEC: &str = include_str!("../specs/cpp.sylven");
const SWIFT_SPEC: &str = include_str!("../specs/swift.sylven");
const LUA_SPEC: &str = include_str!("../specs/lua.sylven");
const RUBY_SPEC: &str = include_str!("../specs/ruby.sylven");
const PHP_SPEC: &str = include_str!("../specs/php.sylven");
const SHELL_SPEC: &str = include_str!("../specs/shell.sylven");
const POWERSHELL_SPEC: &str = include_str!("../specs/powershell.sylven");
const CSS_SPEC: &str = include_str!("../specs/css.sylven");
const HTML_SPEC: &str = include_str!("../specs/html.sylven");
const XML_SPEC: &str = include_str!("../specs/xml.sylven");
const SQL_SPEC: &str = include_str!("../specs/sql.sylven");
const INI_SPEC: &str = include_str!("../specs/ini.sylven");
const ZIG_SPEC: &str = include_str!("../specs/zig.sylven");
const DOCKERFILE_SPEC: &str = include_str!("../specs/dockerfile.sylven");
const MAKEFILE_SPEC: &str = include_str!("../specs/makefile.sylven");
const CMAKE_SPEC: &str = include_str!("../specs/cmake.sylven");
const GITIGNORE_SPEC: &str = include_str!("../specs/gitignore.sylven");
const HASKELL_SPEC: &str = include_str!("../specs/haskell.sylven");
const OCAML_SPEC: &str = include_str!("../specs/ocaml.sylven");
const ELIXIR_SPEC: &str = include_str!("../specs/elixir.sylven");
const ERLANG_SPEC: &str = include_str!("../specs/erlang.sylven");
const DART_SPEC: &str = include_str!("../specs/dart.sylven");
const SCALA_SPEC: &str = include_str!("../specs/scala.sylven");
const R_SPEC: &str = include_str!("../specs/r.sylven");
const JULIA_SPEC: &str = include_str!("../specs/julia.sylven");
const NIX_SPEC: &str = include_str!("../specs/nix.sylven");
const HCL_SPEC: &str = include_str!("../specs/hcl.sylven");
const PROTOBUF_SPEC: &str = include_str!("../specs/protobuf.sylven");
const GRAPHQL_SPEC: &str = include_str!("../specs/graphql.sylven");
const LATEX_SPEC: &str = include_str!("../specs/latex.sylven");
const PERL_SPEC: &str = include_str!("../specs/perl.sylven");
const FORTRAN_SPEC: &str = include_str!("../specs/fortran.sylven");
const OBJC_SPEC: &str = include_str!("../specs/objc.sylven");
const BATCH_SPEC: &str = include_str!("../specs/batch.sylven");
const ASM_SPEC: &str = include_str!("../specs/asm.sylven");

/// Register the bundled DSL-based language plugins (Rust, C, Python, Oxygen,
/// Verilog, SystemVerilog, VHDL, BSV, Bluespec Haskell, SDC/XDC, and the
/// common languages of the web, apps and systems) into
/// `registry`. Existing plugins with the same `LanguageId` are replaced.
pub fn register_bundled(registry: &mut LanguageRegistry) {
    for spec_src in [
        RUST_SPEC,
        C_SPEC,
        PYTHON_SPEC,
        OXYGEN_SPEC,
        VERILOG_SPEC,
        SYSTEMVERILOG_SPEC,
        VHDL_SPEC,
        BSV_SPEC,
        BH_SPEC,
        SDC_SPEC,
        JAVASCRIPT_SPEC,
        TYPESCRIPT_SPEC,
        GO_SPEC,
        JAVA_SPEC,
        KOTLIN_SPEC,
        CSHARP_SPEC,
        CPP_SPEC,
        SWIFT_SPEC,
        LUA_SPEC,
        RUBY_SPEC,
        PHP_SPEC,
        SHELL_SPEC,
        POWERSHELL_SPEC,
        CSS_SPEC,
        HTML_SPEC,
        XML_SPEC,
        SQL_SPEC,
        INI_SPEC,
        ZIG_SPEC,
        DOCKERFILE_SPEC,
        MAKEFILE_SPEC,
        CMAKE_SPEC,
        GITIGNORE_SPEC,
        HASKELL_SPEC,
        OCAML_SPEC,
        ELIXIR_SPEC,
        ERLANG_SPEC,
        DART_SPEC,
        SCALA_SPEC,
        R_SPEC,
        JULIA_SPEC,
        NIX_SPEC,
        HCL_SPEC,
        PROTOBUF_SPEC,
        GRAPHQL_SPEC,
        LATEX_SPEC,
        PERL_SPEC,
        FORTRAN_SPEC,
        OBJC_SPEC,
        BATCH_SPEC,
        ASM_SPEC,
    ] {
        match sylven_dsl::parse_spec(spec_src) {
            Ok(spec) => {
                let compiled = compile(&spec);
                registry.register(Arc::new(RuntimePlugin::new(compiled)));
            }
            Err(errs) => panic!("bundled spec parse error: {errs:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sylven::{HighlightKind, LanguageId, LanguagePlugin, ParseResult};
    use sylven_text::{DocumentId, RevisionId, TextRange, TextSnapshot};

    fn snap(text: &str) -> TextSnapshot {
        TextSnapshot::new(DocumentId(0), RevisionId(0), text)
    }

    fn reg() -> LanguageRegistry {
        let mut r = LanguageRegistry::new();
        register_bundled(&mut r);
        r
    }

    #[test]
    fn rust_spec_compiles() {
        let spec = sylven_dsl::parse_spec(RUST_SPEC).expect("rust.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "rust");
    }

    #[test]
    fn c_spec_compiles() {
        let spec = sylven_dsl::parse_spec(C_SPEC).expect("c.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "c");
    }

    #[test]
    fn python_spec_compiles() {
        let spec = sylven_dsl::parse_spec(PYTHON_SPEC).expect("python.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "python");
    }

    #[test]
    fn oxygen_spec_compiles() {
        let spec = sylven_dsl::parse_spec(OXYGEN_SPEC).expect("oxygen.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "oxygen");
    }

    #[test]
    fn verilog_spec_compiles() {
        let spec = sylven_dsl::parse_spec(VERILOG_SPEC).expect("verilog.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "verilog");
    }

    #[test]
    fn systemverilog_spec_compiles() {
        let spec =
            sylven_dsl::parse_spec(SYSTEMVERILOG_SPEC).expect("systemverilog.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "systemverilog");
    }

    #[test]
    fn vhdl_spec_compiles() {
        let spec = sylven_dsl::parse_spec(VHDL_SPEC).expect("vhdl.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "vhdl");
    }

    #[test]
    fn bsv_spec_compiles() {
        let spec = sylven_dsl::parse_spec(BSV_SPEC).expect("bsv.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "bsv");
    }

    #[test]
    fn bh_spec_compiles() {
        let spec = sylven_dsl::parse_spec(BH_SPEC).expect("bh.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "bh");
    }

    #[test]
    fn sdc_spec_compiles() {
        let spec = sylven_dsl::parse_spec(SDC_SPEC).expect("sdc.sylven parse error");
        let cs = compile(&spec);
        assert_eq!(cs.lang_id, "sdc");
    }

    #[test]
    fn all_langs_registered() {
        let r = reg();
        assert!(r.contains(LanguageId("rust")));
        assert!(r.contains(LanguageId("c")));
        assert!(r.contains(LanguageId("python")));
        assert!(r.contains(LanguageId("oxygen")));
        assert!(r.contains(LanguageId("verilog")));
        assert!(r.contains(LanguageId("systemverilog")));
        assert!(r.contains(LanguageId("vhdl")));
        assert!(r.contains(LanguageId("bsv")));
        assert!(r.contains(LanguageId("bh")));
        assert!(r.contains(LanguageId("sdc")));
        for id in NEW_LANGS {
            assert!(r.contains(LanguageId(id)), "{id}");
        }
    }

    /// the languages added with the table generator, a sample each, and a
    /// word in it with the kind it should have.
    const NEW_LANGS: [&str; 41] = [
        "javascript",
        "typescript",
        "go",
        "java",
        "kotlin",
        "csharp",
        "cpp",
        "swift",
        "lua",
        "ruby",
        "php",
        "shell",
        "powershell",
        "css",
        "html",
        "xml",
        "sql",
        "ini",
        "zig",
        "dockerfile",
        "makefile",
        "cmake",
        "gitignore",
        "haskell",
        "ocaml",
        "elixir",
        "erlang",
        "dart",
        "scala",
        "r",
        "julia",
        "nix",
        "hcl",
        "protobuf",
        "graphql",
        "latex",
        "perl",
        "fortran",
        "objc",
        "batch",
        "asm",
    ];

    fn sample(id: &str) -> (&'static str, &'static [(&'static str, HighlightKind)]) {
        use HighlightKind::{
            Attribute, Comment, Constant, Function, Keyword, KeywordControl, Macro, Namespace,
            Number, Operator, Property, SectionHeader, String, Type, Variable,
        };
        match id {
            "javascript" => (
                "// c\nclass Box extends Base {}\nfunction run(a) { return `t${a}` + 0x1f; }\n",
                &[
                    ("// c", Comment),
                    ("Box", Type),
                    ("run", Function),
                    ("return", KeywordControl),
                    ("`t${a}`", String),
                    ("0x1f", Number),
                    ("class", Keyword),
                ],
            ),
            "typescript" => (
                "interface Shape { area(): number }\nconst s: Shape = make();\n",
                &[
                    ("Shape", Type),
                    ("number", Type),
                    ("make", Function),
                    ("const", Keyword),
                ],
            ),
            "go" => (
                "package main\nfunc add(a int) int { return a }\ntype Point struct{}\n",
                &[
                    ("add", Function),
                    ("int", Type),
                    ("return", KeywordControl),
                    ("Point", Type),
                ],
            ),
            "java" => (
                "public class App { void run() { if (x) return; } }\n",
                &[
                    ("App", Type),
                    ("run", Function),
                    ("if", KeywordControl),
                    ("void", Type),
                ],
            ),
            "kotlin" => (
                "fun main() { val x: Int = 1 }\n",
                &[("main", Function), ("Int", Type), ("val", Keyword)],
            ),
            "csharp" => (
                "namespace A { class B { string C() { return \"d\"; } } }\n",
                &[
                    ("B", Type),
                    ("C", Function),
                    ("string", Type),
                    ("\"d\"", String),
                ],
            ),
            "cpp" => (
                "template <typename T> struct Vec { int size() const; };\n",
                &[
                    ("T", Type),
                    ("Vec", Type),
                    ("size", Function),
                    ("template", Keyword),
                ],
            ),
            "swift" => (
                "struct P { func go() -> Int { guard x else { return 1 } } }\n",
                &[("P", Type), ("go", Function), ("guard", KeywordControl)],
            ),
            "lua" => (
                "-- c\nlocal function f(a) if a then return nil end end\n",
                &[
                    ("-- c", Comment),
                    ("f", Function),
                    ("then", KeywordControl),
                    ("nil", Number),
                ],
            ),
            "ruby" => (
                "class Dog\n  def bark\n    @name\n  end\nend\n",
                &[("Dog", Type), ("bark", Function), ("@name", Variable)],
            ),
            "php" => (
                "<?php function f($a) { return $a; } # c\n",
                &[("f", Function), ("$a", Variable), ("# c", Comment)],
            ),
            "shell" => (
                "# c\nfunction go { echo \"$HOME\"; }\nif true; then x=$y; fi\n",
                &[
                    ("# c", Comment),
                    ("go", Function),
                    ("if", KeywordControl),
                    ("$y", Variable),
                ],
            ),
            "powershell" => (
                "function Get-It { param($Name) Write-Host $Name }\n",
                &[
                    ("Get-It", Function),
                    ("$Name", Variable),
                    ("Write-Host", Function),
                ],
            ),
            "css" => (
                "/* c */\n.box { font-size: 12px; }\n@media screen {}\n",
                &[
                    ("/* c */", Comment),
                    ("font-size", Attribute),
                    ("@media", Variable),
                ],
            ),
            "html" => (
                "<!-- c -->\n<div class=\"a\">x</div>\n",
                &[
                    ("<!-- c -->", Comment),
                    ("div", Keyword),
                    ("class", Attribute),
                    ("\"a\"", String),
                ],
            ),
            "xml" => (
                "<root id=\"1\"><item/></root>\n",
                &[("root", Keyword), ("id", Attribute), ("item", Keyword)],
            ),
            "sql" => (
                "SELECT name FROM users WHERE id = 1; -- c\n",
                &[
                    ("SELECT", Keyword),
                    ("FROM", Keyword),
                    ("-- c", Comment),
                    ("1", Number),
                ],
            ),
            "ini" => (
                "; c\n[core]\nname = value\n",
                &[
                    ("; c", Comment),
                    ("core", SectionHeader),
                    ("name", Attribute),
                ],
            ),
            "zig" => (
                "pub fn main() void { const x: u8 = @intCast(1); }\n",
                &[
                    ("main", Function),
                    ("void", Type),
                    ("@intCast", Variable),
                    ("pub", Keyword),
                ],
            ),
            "dockerfile" => (
                "# c\nFROM alpine:3.19 AS base\nENV PORT=8080\nRUN echo $HOME \"hi\"\nEXPOSE 8080\n",
                &[
                    ("# c", Comment),
                    ("FROM", Keyword),
                    ("AS", Keyword),
                    ("PORT", Variable),
                    ("\"hi\"", String),
                    ("8080", Number),
                    ("$HOME", Variable),
                ],
            ),
            "makefile" => (
                "# c\nCC := gcc\n.PHONY: all\nall: main.o\n\t$(CC) -o app 'x' $(wildcard *.c)\nifeq ($(OS),1)\nendif\n",
                &[
                    ("# c", Comment),
                    ("CC", Variable),
                    (".PHONY", Attribute),
                    ("all", Function),
                    ("wildcard", Function),
                    ("ifeq", KeywordControl),
                    ("endif", KeywordControl),
                    ("'x'", String),
                ],
            ),
            "cmake" => (
                "# c\ncmake_minimum_required(VERSION 3.10)\nproject(app)\nif(WIN32)\n  set(X \"a${B}\")\nendif()\n#[[ b\n]]\n",
                &[
                    ("# c", Comment),
                    ("cmake_minimum_required", Function),
                    ("if", KeywordControl),
                    ("endif", KeywordControl),
                    ("\"a${B}\"", String),
                    ("3.10", Number),
                    ("WIN32", Constant),
                    ("#[[ b\n]]", Comment),
                ],
            ),
            "gitignore" => (
                "# c\n*.log\n!keep.log\nbuild/\n**/tmp\n",
                &[
                    ("# c", Comment),
                    ("!", Operator),
                    ("*", Operator),
                    ("**", Operator),
                ],
            ),
            "haskell" => (
                "-- c\n{- b -}\nmodule Main where\nimport Data.List\nmain :: IO ()\nmain = putStrLn \"hi\" >> print (0x1f + 2.5) -- d\n",
                &[
                    ("-- c", Comment),
                    ("{- b -}", Comment),
                    ("module", Keyword),
                    ("where", Keyword),
                    ("main", Function),
                    ("IO", Type),
                    ("\"hi\"", String),
                    ("0x1f", Number),
                    ("2.5", Number),
                    ("Main", Namespace),
                ],
            ),
            "ocaml" => (
                "(* c *)\nlet rec fact n = if n <= 1 then 1 else n * fact (n - 1)\nlet s = \"hi\" and c = 'x'\ntype t = int list\n",
                &[
                    ("(* c *)", Comment),
                    ("let", Keyword),
                    ("rec", Keyword),
                    ("fact", Function),
                    ("if", KeywordControl),
                    ("then", KeywordControl),
                    ("\"hi\"", String),
                    ("'x'", String),
                    ("1", Number),
                    ("int", Type),
                ],
            ),
            "elixir" => (
                "# c\ndefmodule Greeter do\n  @moduledoc \"hi\"\n  def hello(name) do\n    IO.puts(\"hi #{name}\")\n    :ok\n  end\nend\n",
                &[
                    ("# c", Comment),
                    ("defmodule", Keyword),
                    ("Greeter", Type),
                    ("@moduledoc", Attribute),
                    ("def", Keyword),
                    ("hello", Function),
                    ("\"hi\"", String),
                    ("ok", Constant),
                    ("end", Keyword),
                ],
            ),
            "erlang" => (
                "% c\n-module(demo).\n-export([add/2]).\nadd(A, B) when A > 0 -> A + B;\nadd(_, B) -> io:format(\"~p~n\", [B]), 0.\n",
                &[
                    ("% c", Comment),
                    ("module", Attribute),
                    ("add", Function),
                    ("when", KeywordControl),
                    ("A", Variable),
                    ("\"~p~n\"", String),
                    ("0", Number),
                ],
            ),
            "dart" => (
                "// c\nimport 'dart:io';\nclass Box<T> extends Base {\n  final int n = 0x1f;\n  @override\n  String run(String a) => \"x$a\";\n}\n",
                &[
                    ("// c", Comment),
                    ("import", Keyword),
                    ("'dart:io'", String),
                    ("class", Keyword),
                    ("Box", Type),
                    ("final", Keyword),
                    ("int", Type),
                    ("0x1f", Number),
                    ("@override", Attribute),
                    ("run", Function),
                    ("\"x$a\"", String),
                ],
            ),
            "scala" => (
                "// c\nobject App extends Base {\n  val n: Int = 0x1f\n  def run(a: String): Unit = println(\"hi\")\n  @tailrec def f() = ()\n}\n",
                &[
                    ("// c", Comment),
                    ("object", Keyword),
                    ("App", Type),
                    ("val", Keyword),
                    ("Int", Type),
                    ("0x1f", Number),
                    ("run", Function),
                    ("\"hi\"", String),
                    ("@tailrec", Attribute),
                    ("def", Keyword),
                ],
            ),
            "r" => (
                "# c\nsquare <- function(x) {\n  if (x > 0) x^2 else NA\n}\nprint(\"hi\")\ny <- 1.5e3 + 2L\n",
                &[
                    ("# c", Comment),
                    ("function", Keyword),
                    ("if", KeywordControl),
                    ("else", KeywordControl),
                    ("NA", Number),
                    ("print", Function),
                    ("\"hi\"", String),
                    ("2L", Number),
                    ("1.5e3", Number),
                ],
            ),
            "julia" => (
                "# c\nfunction add(a::Int, b)\n    return a + b\nend\n#= b =#\nprintln(\"hi\", 0x1f, 2.5)\n@time sum([1, 2])\nstruct P end\n",
                &[
                    ("# c", Comment),
                    ("#= b =#", Comment),
                    ("function", Keyword),
                    ("add", Function),
                    ("Int", Type),
                    ("return", KeywordControl),
                    ("\"hi\"", String),
                    ("0x1f", Number),
                    ("2.5", Number),
                    ("@time", Macro),
                    ("struct", Keyword),
                ],
            ),
            "nix" => (
                "# c\n{ pkgs ? import <nixpkgs> {} }:\nlet\n  name = \"hi\";\n  n = 42;\nin pkgs.stdenv.mkDerivation { inherit name; /* b */ }\n",
                &[
                    ("# c", Comment),
                    ("let", Keyword),
                    ("in", Keyword),
                    ("inherit", Keyword),
                    ("\"hi\"", String),
                    ("42", Number),
                    ("/* b */", Comment),
                    ("name", Attribute),
                    ("import", Function),
                ],
            ),
            "hcl" => (
                "# c\nresource \"aws_instance\" \"web\" {\n  ami = \"abc\"\n  count = 2\n  tags = { Name = \"x\" } // d\n}\nvariable \"v\" { type = string }\n",
                &[
                    ("# c", Comment),
                    ("resource", Keyword),
                    ("\"aws_instance\"", String),
                    ("ami", Attribute),
                    ("2", Number),
                    ("string", Type),
                    ("// d", Comment),
                    ("variable", Keyword),
                ],
            ),
            "protobuf" => (
                "// c\nsyntax = \"proto3\";\nmessage Foo {\n  string name = 1;\n  repeated int32 ids = 2;\n}\nservice S { rpc Get (Foo) returns (Foo); }\n",
                &[
                    ("// c", Comment),
                    ("syntax", Keyword),
                    ("\"proto3\"", String),
                    ("message", Keyword),
                    ("Foo", Type),
                    ("string", Type),
                    ("1", Number),
                    ("repeated", Keyword),
                    ("int32", Type),
                    ("rpc", Keyword),
                    ("Get", Function),
                    ("returns", Keyword),
                ],
            ),
            "graphql" => (
                "# c\nquery Q($id: ID!, $n: Int = 5) {\n  user(id: $id) @include(if: true) { name }\n}\ntype User { name: String }\n",
                &[
                    ("# c", Comment),
                    ("query", Keyword),
                    ("Q", Function),
                    ("$id", Variable),
                    ("ID", Type),
                    ("Int", Type),
                    ("5", Number),
                    ("@include", Attribute),
                    ("type", Keyword),
                    ("User", Type),
                    ("name", Property),
                ],
            ),
            "latex" => (
                "% c\n\\documentclass{article}\n\\begin{document}\n\\section{Intro}\n50\\% of \\emph{x} $y$\n\\end{document}\n",
                &[
                    ("% c", Comment),
                    ("begin", KeywordControl),
                    ("end", KeywordControl),
                    ("documentclass", Keyword),
                    ("section", SectionHeader),
                    ("emph", Function),
                    ("50", Number),
                ],
            ),
            "perl" => (
                "# c\nuse strict;\nmy $x = 42;\nmy @a = (1, 2);\nsub greet { my ($n) = @_; print \"hi $n\\n\"; }\nif ($x > 0) { return 1 } else { die 'no' }\n=pod\n\nDoc\n\n=cut\n",
                &[
                    ("# c", Comment),
                    ("use", Keyword),
                    ("my", Keyword),
                    ("$x", Variable),
                    ("@a", Variable),
                    ("42", Number),
                    ("sub", Keyword),
                    ("greet", Function),
                    ("\"hi $n\\n\"", String),
                    ("if", KeywordControl),
                    ("else", KeywordControl),
                    ("'no'", String),
                    ("=pod\n\nDoc\n\n=cut", Comment),
                ],
            ),
            "fortran" => (
                "! c\nprogram demo\n  implicit none\n  integer :: i\n  real(8) :: x = 1.5d0\n  do i = 1, 10\n    print *, 'hi', i\n  end do\n  if (x > 0) then\n    stop\n  end if\nend program demo\n",
                &[
                    ("! c", Comment),
                    ("program", Keyword),
                    ("demo", Function),
                    ("implicit", Keyword),
                    ("integer", Type),
                    ("real", Type),
                    ("1.5d0", Number),
                    ("do", KeywordControl),
                    ("'hi'", String),
                    ("if", KeywordControl),
                    ("then", KeywordControl),
                    ("stop", KeywordControl),
                    ("10", Number),
                ],
            ),
            "objc" => (
                "// c\n#import <Foundation/Foundation.h>\n@interface Foo : NSObject\n@property NSString *name;\n@end\n@implementation Foo\n- (void)run { NSLog(@\"hi\"); int n = 0x1f; if (n) return; }\n@end\n",
                &[
                    ("// c", Comment),
                    ("import", Macro),
                    ("@interface", Keyword),
                    ("Foo", Type),
                    ("NSObject", Type),
                    ("@property", Keyword),
                    ("@end", Keyword),
                    ("@implementation", Keyword),
                    ("void", Type),
                    ("NSLog", Function),
                    ("\"hi\"", String),
                    ("0x1f", Number),
                    ("if", KeywordControl),
                    ("return", KeywordControl),
                ],
            ),
            "batch" => (
                "@echo off\nREM c\n:: d\nset NAME=world\nif exist \"a.txt\" goto end\necho Hello %NAME% 42\n:end\n",
                &[
                    ("REM c", Comment),
                    (":: d", Comment),
                    ("echo", Keyword),
                    ("set", Keyword),
                    ("if", KeywordControl),
                    ("goto", KeywordControl),
                    ("exist", Keyword),
                    ("\"a.txt\"", String),
                    ("42", Number),
                    ("NAME", Variable),
                    ("end", Function),
                ],
            ),
            "asm" => (
                "; c\nsection .text\nglobal _start\n_start:\n  mov eax, 0x1f ; d\n  add eax, 42\n  ldr r0, [r1]\n  msg db \"hi\", 0\n  .globl main\n  call printf\n  ret\n/* b */\n",
                &[
                    ("; c", Comment),
                    ("section", Attribute),
                    ("_start", Function),
                    ("mov", Keyword),
                    ("eax", Variable),
                    ("0x1f", Number),
                    ("42", Number),
                    ("ldr", Keyword),
                    ("r0", Variable),
                    ("\"hi\"", String),
                    (".globl", Attribute),
                    ("ret", Keyword),
                    ("call", Keyword),
                    ("/* b */", Comment),
                    ("; d", Comment),
                ],
            ),
            _ => ("", &[]),
        }
    }

    /// `word` (any whole match of it in `src`) is lit as `kind`.
    fn lit_as(lang: &'static str, src: &str, expect: &[(&str, HighlightKind)]) {
        let r = reg();
        let result = r.get(LanguageId(lang)).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src, "{lang} lossless");
        for (word, kind) in expect {
            let lit = src.match_indices(word).any(|(at, _)| {
                result.features.highlights.iter().any(|h| {
                    h.range.start().to_usize() == at
                        && h.range.end().to_usize() == at + word.len()
                        && h.kind == *kind
                })
            });
            assert!(lit, "{lang}: {word} as {kind:?}");
        }
    }

    #[test]
    fn rust_lights_attributes_lifetimes_constants_fields_and_paths() {
        use HighlightKind::*;
        lit_as(
            "rust",
            "#[derive(Debug)]\nstruct Foo<'a> { x: &'a str }\nconst MAX_LEN: u64 = 1_000u64;\nfn f(v: Foo) -> char { std::mem::drop(v.x); println!(\"{}\", 0xFF); 'c' }\n",
            &[
                ("#[", Attribute),
                ("derive", Attribute),
                ("'a", Lifetime),
                ("MAX_LEN", Constant),
                ("1_000u64", Number),
                ("0xFF", Number),
                ("std", Namespace),
                ("mem", Namespace),
                ("drop", Function),
                ("x", Property),
                ("println", Macro),
                ("'c'", String),
                ("Foo", Type),
            ],
        );
    }

    #[test]
    fn python_lights_decorators_self_and_constants() {
        use HighlightKind::*;
        lit_as(
            "python",
            "@cached\ndef run(self, n=1e3):\n    return self.items[MAX_SIZE]\n",
            &[
                ("cached", Attribute),
                ("run", Function),
                ("self", Variable),
                ("items", Property),
                ("MAX_SIZE", Constant),
                ("1e3", Number),
                ("return", KeywordControl),
            ],
        );
    }

    #[test]
    fn new_languages_are_lossless_and_lit() {
        let r = reg();
        for id in NEW_LANGS {
            let plugin = r.get(LanguageId(id)).unwrap();
            let (src, expect) = sample(id);
            let result = plugin.parse(&snap(src));
            assert_eq!(result.tree.text(), src, "{id} lossless");
            for (word, kind) in expect {
                // the word may show inside another; any whole match will do
                let lit = src.match_indices(word).any(|(at, _)| {
                    result.features.highlights.iter().any(|h| {
                        h.range.start().to_usize() == at
                            && h.range.end().to_usize() == at + word.len()
                            && h.kind == *kind
                    })
                });
                assert!(lit, "{id}: {word} as {kind:?}");
            }
        }
    }

    #[test]
    fn new_languages_survive_broken_text() {
        let r = reg();
        for id in NEW_LANGS {
            let plugin = r.get(LanguageId(id)).unwrap();
            let (src, _) = sample(id);
            // cut short at every char: never a panic, always the same text back
            for end in (0..=src.len()).filter(|&i| src.is_char_boundary(i)) {
                let part = &src[..end];
                assert_eq!(plugin.parse(&snap(part)).tree.text(), part, "{id} at {end}");
            }
        }
    }

    #[test]
    fn new_languages_survive_open_ended_text() {
        let r = reg();
        // a quote, comment opener or escape left open at the end, or stray text past ascii
        let tails = [
            "\"", "'", "`", "/*", "(*", "{-", "#[[", "#=", "=pod", "\\", "\"\\", "α", "\u{a0}",
        ];
        for id in NEW_LANGS {
            let plugin = r.get(LanguageId(id)).unwrap();
            let (src, _) = sample(id);
            for tail in tails {
                for cut in [0, src.len() / 2, src.len()] {
                    let cut = (0..=cut).rev().find(|&i| src.is_char_boundary(i)).unwrap();
                    let text = format!("{}{tail}", &src[..cut]);
                    assert_eq!(
                        plugin.parse(&snap(&text)).tree.text(),
                        text,
                        "{id} {text:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn rust_lossless_tree() {
        let r = reg();
        let plugin = r.get(LanguageId("rust")).unwrap();
        let src = "fn main() {}";
        assert_eq!(plugin.parse(&snap(src)).tree.text(), src);
    }

    #[test]
    fn rust_highlights_keyword() {
        let r = reg();
        let result = r
            .get(LanguageId("rust"))
            .unwrap()
            .parse(&snap("fn main() {}"));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
    }

    #[test]
    fn rust_highlights_type() {
        let r = reg();
        let result = r
            .get(LanguageId("rust"))
            .unwrap()
            .parse(&snap("let x: i32 = 0;"));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Type)
        );
    }

    #[test]
    fn rust_highlights_string() {
        let r = reg();
        let result = r
            .get(LanguageId("rust"))
            .unwrap()
            .parse(&snap(r#"let s = "hello";"#));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::String)
        );
    }

    #[test]
    fn rust_folds_multiline_block() {
        let r = reg();
        let result = r
            .get(LanguageId("rust"))
            .unwrap()
            .parse(&snap("fn f() {\n    let x = 1;\n}"));
        assert!(!result.features.folds.is_empty());
    }

    #[test]
    fn c_lossless_tree() {
        let r = reg();
        let src = "int main() { return 0; }";
        assert_eq!(
            r.get(LanguageId("c"))
                .unwrap()
                .parse(&snap(src))
                .tree
                .text(),
            src
        );
    }

    #[test]
    fn c_highlights_keyword() {
        let r = reg();
        let result = r.get(LanguageId("c")).unwrap().parse(&snap("int x = 0;"));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
    }

    #[test]
    fn c_highlights_string() {
        let r = reg();
        let result = r
            .get(LanguageId("c"))
            .unwrap()
            .parse(&snap(r#"char *s = "hello";"#));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::String)
        );
    }

    #[test]
    fn python_lossless_tree() {
        let r = reg();
        let src = "def foo(): pass";
        assert_eq!(
            r.get(LanguageId("python"))
                .unwrap()
                .parse(&snap(src))
                .tree
                .text(),
            src
        );
    }

    #[test]
    fn python_highlights_keyword() {
        let r = reg();
        let result = r
            .get(LanguageId("python"))
            .unwrap()
            .parse(&snap("def foo(): pass"));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
    }

    #[test]
    fn python_highlights_string() {
        let r = reg();
        let result = r
            .get(LanguageId("python"))
            .unwrap()
            .parse(&snap(r#"x = "hello""#));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::String)
        );
    }

    #[test]
    fn python_highlights_comment() {
        let r = reg();
        let result = r
            .get(LanguageId("python"))
            .unwrap()
            .parse(&snap("# a comment"));
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn python_floor_div_is_not_comment() {
        let r = reg();
        let src = "x = 10 // 3";
        let result = r.get(LanguageId("python")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            !result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn verilog_highlights_keyword_and_type() {
        let r = reg();
        let src = "module top;\n  wire a;\nendmodule";
        let result = r.get(LanguageId("verilog")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Type)
        );
    }

    #[test]
    fn systemverilog_highlights_logic_type() {
        let r = reg();
        let src = "module top;\n  logic [7:0] a;\nendmodule";
        let result = r
            .get(LanguageId("systemverilog"))
            .unwrap()
            .parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Type)
        );
    }

    #[test]
    fn vhdl_highlights_keyword_and_comment() {
        let r = reg();
        let src = "entity foo is\nend entity; -- trailing\n";
        let result = r.get(LanguageId("vhdl")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Comment)
        );
    }

    #[test]
    fn bsv_highlights_rule_keyword() {
        let r = reg();
        let src = "module mkFoo(Empty);\n  rule tick;\n  endrule\nendmodule";
        let result = r.get(LanguageId("bsv")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
    }

    #[test]
    fn bh_highlights_block_comment() {
        let r = reg();
        let src = "{- doc -}\nmodule mkFoo where\n";
        let result = r.get(LanguageId("bh")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Comment)
        );
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
    }

    // ── Corpus: handwritten RustLanguage vs compiled rust.sylven ─────────────

    fn highlights_of_kind(result: &ParseResult, kind: HighlightKind) -> Vec<TextRange> {
        let mut v: Vec<_> = result
            .features
            .highlights
            .iter()
            .filter(|h| h.kind == kind)
            .map(|h| h.range)
            .collect();
        v.sort_by_key(|r| r.start());
        v
    }

    #[test]
    fn rust_corpus_both_lossless() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let snippets = [
            "fn main() {}",
            "fn f() {\n    let x = 1;\n}",
            r#"let s = "hello";"#,
            "// comment",
            "struct Foo {}",
        ];
        for src in &snippets {
            let hw = RustLanguage.parse(&snap(src));
            let cm = compiled.parse(&snap(src));
            assert_eq!(hw.tree.text(), *src, "hw lossless: {src:?}");
            assert_eq!(cm.tree.text(), *src, "compiled lossless: {src:?}");
        }
    }

    #[test]
    fn rust_corpus_keyword_ranges_agree() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let src = "fn main() {}";
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        let hw_kw = highlights_of_kind(&hw, HighlightKind::Keyword);
        let cm_kw = highlights_of_kind(&cm, HighlightKind::Keyword);
        assert_eq!(hw_kw, cm_kw, "keyword ranges must agree for {src:?}");
    }

    #[test]
    fn rust_corpus_string_ranges_agree() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let src = r#"let s = "hello";"#;
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        let hw_s = highlights_of_kind(&hw, HighlightKind::String);
        let cm_s = highlights_of_kind(&cm, HighlightKind::String);
        assert_eq!(hw_s, cm_s, "string ranges must agree for {src:?}");
    }

    #[test]
    fn rust_corpus_type_ranges_agree() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let src = "let x: i32 = 0;";
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        let hw_t = highlights_of_kind(&hw, HighlightKind::Type);
        let cm_t = highlights_of_kind(&cm, HighlightKind::Type);
        assert_eq!(hw_t, cm_t, "type ranges must agree for {src:?}");
    }

    #[test]
    fn rust_corpus_comment_ranges_agree() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        // No trailing newline: lex_rust includes \n in comment token,
        // while Pattern::LineComment stops before \n.
        let src = "// line comment";
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        let hw_c = highlights_of_kind(&hw, HighlightKind::Comment);
        let cm_c = highlights_of_kind(&cm, HighlightKind::Comment);
        assert_eq!(hw_c, cm_c, "comment ranges must agree for {src:?}");
    }

    #[test]
    fn rust_corpus_folds_agree_multiline_block() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let src = "fn f() {\n    let x = 1;\n}";
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        assert!(
            !hw.features.folds.is_empty(),
            "hw: multiline block should fold"
        );
        assert!(
            !cm.features.folds.is_empty(),
            "compiled: multiline block should fold"
        );
    }

    #[test]
    fn rust_corpus_symbol_names_agree() {
        use sylven::lang::rust::RustLanguage;
        let r = reg();
        let compiled = r.get(LanguageId("rust")).unwrap();
        let src = "fn foo() {}
struct Bar {}
";
        let names = |res: &ParseResult| {
            res.features
                .symbols
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
        };
        let hw = RustLanguage.parse(&snap(src));
        let cm = compiled.parse(&snap(src));
        assert_eq!(names(&hw), names(&cm));
    }

    #[test]
    fn declarations_show_up_as_symbols() {
        use sylven::SymbolKind::*;
        type Want = &'static [(&'static str, sylven::SymbolKind)];
        let cases: [(&str, &str, Want); 13] = [
            (
                "rust",
                "mod m { enum E {} trait T {} const N: u8 = 1; }\nfn f() {}",
                &[
                    ("m", Module),
                    ("E", Enum),
                    ("T", Trait),
                    ("N", Constant),
                    ("f", Function),
                ],
            ),
            (
                "python",
                "class A:\n    def run(self): pass\n",
                &[("A", Struct), ("run", Function)],
            ),
            (
                "javascript",
                "class A {}\nfunction run() {}\n",
                &[("A", Struct), ("run", Function)],
            ),
            (
                "typescript",
                "interface I {}\ntype T = number;\nenum E {}\n",
                &[("I", Trait), ("T", TypeAlias), ("E", Enum)],
            ),
            (
                "go",
                "func run() {}\ntype P struct{}\n",
                &[("run", Function), ("P", TypeAlias)],
            ),
            (
                "java",
                "class A { }\ninterface I {}\n",
                &[("A", Struct), ("I", Trait)],
            ),
            ("lua", "function run() end\n", &[("run", Function)]),
            (
                "ruby",
                "module M\n  class A\n    def run; end\n  end\nend\n",
                &[("M", Module), ("A", Struct), ("run", Function)],
            ),
            ("shell", "function run { :; }\n", &[("run", Function)]),
            (
                "elixir",
                "defmodule M do\n  def run, do: 1\nend\n",
                &[("M", Module), ("run", Function)],
            ),
            (
                "protobuf",
                "message M {}\nservice S { rpc Get (M) returns (M); }\n",
                &[("M", Struct), ("S", Trait), ("Get", Function)],
            ),
            (
                "perl",
                "package P;\nsub run { }\n",
                &[("P", Module), ("run", Function)],
            ),
            ("ini", "[core]\nname = 1\n", &[("core", Section)]),
        ];
        let r = reg();
        for (lang, src, want) in cases {
            let res = r.get(LanguageId(lang)).unwrap().parse(&snap(src));
            let got: Vec<_> = res
                .features
                .symbols
                .iter()
                .map(|s| (s.name.as_str(), s.kind))
                .collect();
            assert_eq!(got, want, "{lang}");
        }
    }

    #[test]
    fn every_language_has_a_comment_syntax() {
        let r = reg();
        for id in ["rust", "python", "ocaml", "html", "latex", "asm", "batch"] {
            let c = r.get(LanguageId(id)).unwrap().comment_tokens();
            assert!(c.line.is_some() || c.block.is_some(), "{id}");
        }
        let ocaml = r.get(LanguageId("ocaml")).unwrap().comment_tokens();
        assert_eq!(ocaml.block, Some(("(*".to_string(), "*)".to_string())));
    }

    #[test]
    fn sdc_highlights_command_keyword() {
        let r = reg();
        let src = "create_clock -period 10 [get_ports clk] # main clock\n";
        let result = r.get(LanguageId("sdc")).unwrap().parse(&snap(src));
        assert_eq!(result.tree.text(), src);
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Keyword)
        );
        assert!(
            result
                .features
                .highlights
                .iter()
                .any(|h| h.kind == HighlightKind::Comment)
        );
    }

    fn engine() -> Arc<sylven::SyntaxEngine> {
        Arc::new(sylven::SyntaxEngine::with_registry(reg()))
    }

    fn parse(lang: &'static str, src: &str) -> sylven::ParseResult {
        let snap = sylven::TextSnapshot::new(sylven::DocumentId(0), sylven::RevisionId(0), src);
        engine().parse(LanguageId(lang), &snap).expect("registered")
    }

    #[test]
    fn string_ending_in_a_backslash_parses() {
        for lang in ["c", "python", "vhdl", "sdc", "verilog", "rust"] {
            for src in ["x = \"abc\\", "'\\", "\"가\\"] {
                assert_eq!(parse(lang, src).tree.text(), src, "{lang} {src:?}");
            }
        }
    }

    #[test]
    fn closers_without_openers_stay_linear() {
        let src = "[)".repeat(50_000);
        let started = std::time::Instant::now();
        let result = parse("c", &src);
        assert_eq!(result.tree.text(), src);
        // the old scan of every open bracket took seconds here
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        let mixed = parse("c", "( [ ) ]");
        assert_eq!(
            mixed.features.brackets.len(),
            2,
            "each closer finds its own kind"
        );
    }

    /// what the edit tests type at every cut: all of it for a few languages,
    /// a few for the rest, so the run stays short.
    const EVERY: &[&str] = &["(", ")", "{", "\"", "x", "\n", "\r\n"];
    const LIGHT: &[&str] = &["(", "\"", "\n"];

    /// every one char insert and delete at every cut of `src` parses on
    /// to the same tree, errors and features as a full parse.
    fn check_small_edits(lang: &'static str, src: &str, inserts: &[&str]) {
        use sylven::SyntaxSession;
        use sylven_text::{TextEdit, TextRange, TextSize};
        let snap =
            |t: &str| sylven::TextSnapshot::new(sylven::DocumentId(0), sylven::RevisionId(0), t);
        let engine = engine();
        let cuts: Vec<usize> = (0..=src.len())
            .filter(|&i| src.is_char_boundary(i))
            .collect();
        let mut edits = Vec::new();
        for &insert in inserts {
            for &at in &cuts {
                edits.push(TextEdit::insert(TextSize::from(at as u32), insert));
            }
        }
        for pair in cuts.windows(2) {
            let range = TextRange::new(
                TextSize::from(pair[0] as u32),
                TextSize::from(pair[1] as u32),
            );
            edits.push(TextEdit::replace(range, ""));
        }
        for edit in edits {
            let mut s = SyntaxSession::new(engine.clone(), LanguageId(lang));
            s.parse(snap(src)).unwrap();
            let new_src = edit.apply(src);
            let got = s.parse_edit(&edit, snap(&new_src)).unwrap().clone();
            let mut full = SyntaxSession::new(engine.clone(), LanguageId(lang));
            let want = full.parse(snap(&new_src)).unwrap();
            let at = format!("{lang} {src:?} {edit:?}");
            assert_eq!(got.tree.green(), want.tree.green(), "tree at {at}");
            assert_eq!(got.errors, want.errors, "errors at {at}");
            assert_eq!(got.features, want.features, "features at {at}");
        }
    }

    #[test]
    fn small_edits_match_full_parse_in_runtime_languages() {
        check_small_edits(
            "c",
            "int f(int a) {\n  return a; /* x */\n}\nint g() { return \"s\"; }\n",
            EVERY,
        );
        check_small_edits(
            "python",
            "def f(a):\n    return [a, \"가\"]\n\nclass B:\n    pass\n",
            EVERY,
        );
        check_small_edits(
            "verilog",
            "module m(input a);\n  assign b = (a);\nendmodule\n",
            EVERY,
        );
    }

    #[test]
    fn small_edits_match_full_parse_in_every_runtime_language() {
        let cases: [(&'static str, &str); 48] = [
            (
                "rust",
                "fn f(a: &str) -> u8 { // c\n    let s = \"x\"; (a) }\n",
            ),
            (
                "oxygen",
                "// c\nfn f(a: int) -> int { let s = \"x\"; (a) }\n",
            ),
            (
                "systemverilog",
                "// c\nmodule m(input a);\n  string s = \"x\"; assign b = (a);\nendmodule\n",
            ),
            (
                "vhdl",
                "-- c\nentity e is port (a : in string := \"x\"); end;\n",
            ),
            (
                "bsv",
                "// c\nmodule m;\n  String s = \"x\"; Reg r = (1);\nendmodule\n",
            ),
            ("bh", "-- c\n{- b -}\nmodule m (a :: Integer) = (\"x\")\n"),
            ("sdc", "# c\nset_false_path -from [get_ports a] -to \"x\"\n"),
            (
                "javascript",
                "// c\nconst s = `x${(1)}`; function f(a) { return [a, \"s\"]; }\n",
            ),
            (
                "typescript",
                "interface S { a(): number }\nconst s: S = { b: \"x\" }; // c\n",
            ),
            (
                "go",
                "package main\nfunc f(a int) int { s := \"x\"; return a } // c\n",
            ),
            (
                "java",
                "class A { /* c */ void f() { int[] s = {(1)}; String t = \"x\"; } }\n",
            ),
            ("kotlin", "// c\nfun f(a: Int) { val s = \"x\" + (a) }\n"),
            ("csharp", "// c\nclass A { string F() { return \"x\"; } }\n"),
            (
                "cpp",
                "// c\nint f(int a) { const char* s = \"x\"; return (a); }\n",
            ),
            (
                "swift",
                "// c\nfunc f(a: Int) -> Int { let s = \"x\"; return (a) }\n",
            ),
            (
                "lua",
                "-- c\nlocal function f(a) local s = \"x\" return (a) end\n",
            ),
            ("ruby", "# c\ndef f(a)\n  s = \"x\"; [a, (1)]\nend\n"),
            (
                "php",
                "<?php // c\nfunction f($a) { $s = \"x\"; return [$a]; }\n",
            ),
            ("shell", "# c\nf() { s=\"x\"; [ -f \"$1\" ] && echo $s; }\n"),
            (
                "powershell",
                "function F([int]$a) { $s = \"x\"; @($a) } # c\n",
            ),
            ("css", "/* c */\n.a { color: red; } p > a[href=\"x\"] {}\n"),
            ("html", "<!-- c -->\n<p class=\"x\">(a)</p>\n"),
            ("xml", "<!-- c -->\n<a id=\"x\"><b/></a>\n"),
            ("sql", "-- c\nSELECT name, 'x' FROM users WHERE (id) = 1;\n"),
            ("ini", "; c\n[core]\nname = \"x\"\n"),
            (
                "zig",
                "// c\npub fn main() void { const s = \"x\"; _ = (1); }\n",
            ),
            ("dockerfile", "# c\nFROM a:1\nRUN echo \"x\" (a)\n"),
            ("makefile", "# c\nall: a.o\n\t$(CC) \"x\" (a)\n"),
            ("cmake", "# c\nset(X \"a\")\n#[[ b ]]\n"),
            ("gitignore", "# c\n*.log\n!a/**\n"),
            ("haskell", "-- c\n{- b -}\nf = (\"x\", 'a')\n"),
            ("ocaml", "(* c *)\nlet f (a : 'b) = \"x\"\n"),
            ("elixir", "# c\ndef f(a), do: \"x\" <> (a)\n"),
            ("erlang", "% c\nf(A) -> \"x\", {A}.\n"),
            ("dart", "// c\nvoid f(int a) { var s = \"x\"; }\n"),
            ("scala", "// c\ndef f(a: Int) = { \"x\" + (a) }\n"),
            ("r", "# c\nf <- function(a) { \"x\" }\n"),
            ("julia", "# c\n#= b =#\nf(a) = \"x\" * (a)\n"),
            ("nix", "# c\n{ a = \"x\"; b = ''y''; }\n"),
            ("hcl", "# c\nr \"a\" { b = [\"x\"] } /* d */\n"),
            ("protobuf", "// c\nmessage M { string a = 1; }\n"),
            ("graphql", "# c\nquery Q($a: Int) { f(a: \"x\") }\n"),
            ("latex", "% c\n\\a{b}\\% $x$\n"),
            (
                "perl",
                "# c\nsub f { my ($a) = @_; \"x\" }\n=pod\nd\n=cut\n",
            ),
            ("fortran", "! c\nprogram p\n  x = (\"a\")\nend\n"),
            ("objc", "// c\n- (void)f { NSLog(@\"x\"); }\n"),
            ("batch", "REM c\nset A=\"x\"\necho %A%\n"),
            ("asm", "; c\nmov eax, [rbx]\nmsg db \"x\", 0\n"),
        ];
        // the list can't drift from what is registered
        for id in NEW_LANGS {
            assert!(cases.iter().any(|(l, _)| *l == id), "{id} has no sample");
        }
        for (lang, src) in cases {
            check_small_edits(lang, src, LIGHT);
        }
    }
}
