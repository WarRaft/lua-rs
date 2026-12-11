# lua-rs

Parser, linter and highlighter for Lua 5.3, the language Reforged runs map
scripts in. Built like the other language crates on
[parser-rs](../parser-rs) (its README's "Principles" are the rules every
parser here follows).

## At a glance

- **Code:** `src/lexer.rs`, `parser.rs`, `ast.rs`, `lint.rs`,
  `semantic.rs` (highlighting and `symbols` in one pass), `query.rs`,
  `html.rs`, `printer.rs`, `main.rs`.
- **Build / test:** `cargo test`; `UPDATE_SNAPSHOTS=1 cargo test --test
  html_snapshot` regenerates HTML goldens.
- **CLI:** `cargo run -- file.lua` (lint); `--ast`, `--dot`, `--html`.
- **Lint config:** rule ids, defaults (`infinite-loop` off) and `[lint]` in
  `wc3.bni` are in the [wc3-rs README](../wc3-rs/README.md#lint).

## Rules

- **Lua in a map:** `war3map.lua` is one chunk; natives (`CreateUnit` …)
  are plain globals; `FourCC('hfoo')` stands for rawcodes.
- **Precedence is Lua's:** `and` binds tighter than `or` (unlike JASS and
  Zinc); `^` tighter than unary on its left (`-x^2` is `-(x^2)`); `..` and
  `^` right-associative. `<const>`/`<close>` (5.4) are accepted.
- **Scoping is Lua's:** a local is visible from the statement after its
  declaration (`local x = x` reads the outer `x`); a `local function` sees
  itself; `goto` only to a label visible in an enclosing block of the same
  function.
- **Highlighting runs on the tolerant token stream:** broken code still
  highlights. Symbols are recorded by the same classifier, so both agree.
- **Never reported as unused:** parameters, loop variables, names starting
  with `_`.

## Quick fixes

`fix::actions(src, from, to)`: the editor's light bulb, `parser_rs::quickfix`'s with this crate's tree and lint: an empty `else`, an unused local whose value is a literal or a name, removed with its line.

## Status

Not yet: hex float literals (`0x1p4`); overflowing decimal integers are an
error rather than becoming floats.


## Blocks

`blocks::blocks(src)`: Lua's blocks (`parser_rs::blocks::Block`) by its
tokens, `function`, `if` (`elseif`, `else` its parts), `do`, `while` and `for` (from their word) to `end`, `repeat` to `until`: the editor's folds and declarations' ends come from
them. `blocks::close_after(src, line)`: what a line broken after `line`
closes (its `end`, `until`) and what the line lacks (`then` after an `if`, `do` after a `while` / `for`).

## Reference: lint

- **Errors:** `break` outside a loop (a function body isn't inside the loop
  around it); `goto` with no visible label, duplicate labels; `...`
  outside a vararg function.
- **Warnings:** unused locals and local functions; `while true` with no
  `break`/`return`/`goto`; empty `then` blocks.

## Reference: highlighting and symbols

- Declarations: locals, `local function`s, parameters (and the implicit
  `self` of `function a:m()`), loop variables, `<const>` (`decorator`),
  labels. References: globals; standard library (`print`, `pairs`,
  `string`, `math` …) `defaultLibrary`. Members: fields, field functions,
  methods, table keys. Assignments: `modification`.
- `symbols` / `semantic_tokens_and_symbols`: `parser_rs::Occurrence`s.

| names | scope |
|---|---|
| locals, parameters (and `self`), loop variables, `local function`s | each declaration its own binding (`Local(n)`); a use refers to the one Lua's scoping finds (`local x = x + 1` is two symbols) |
| globals | project: a map's Lua files share one global table; a JASS `native` of the same name is the same symbol |
| fields, methods (`t.x`, `t:m()`, `{ x = 1 }`, `function t.f()`) | `Member`: by name (no types to know the table) |

Declarations: `local`, parameter, loop variable; `function Foo()` and a
top-level `Foo = ...` for a global (inside a function or block it's a
write); `function t.f()`, `function t:m()`, `{ x = ... }`, top-level
`t.x = ...` for a field. `function foo()` with a local `foo` in scope
assigns the local. Labels aren't symbols.
