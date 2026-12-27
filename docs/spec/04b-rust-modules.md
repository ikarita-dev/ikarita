---
type: Spec
title: "ikarita v0 spec — the Rust reader: modules, descriptions and files"
description: "How the Rust reader of ikarita v0 finds the module tree of each crate, makes the module parts, reads the descriptions of crates and modules, and gives the files of each part."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T03:52:53+09:00" }
---

This file is the second of four files on the Rust reader. It specifies the
module tree of a crate, the module parts, the descriptions, and the files
of each part. [The first file](/spec/04a-rust-reader.md) gives the rules
for the whole reader, the crates and the words "test item" and
"candidate" that this file uses.

# Modules

## The module tree

The reader finds the modules of a crate from the root file of each target
that counts, by `mod` items (D31). It runs these steps for each such
target, in the order of [the stable names](/spec/02d-stable-names.md):
the library target first, then the `bin` targets in byte order of `name`.

1. Parse the root file. The root module of a target is the crate itself:
   it is not a module part.
2. Visit the items of the file in source order. Visit also the items inside
   an inline module (`mod x { ... }`). Do not visit the items inside a
   function body, an `impl` block, a trait or a macro call: a `mod` item
   there is not a module of the tree, and its code belongs to the module
   that contains the function.
3. For each `mod` item that is not a test item and not a test module
   (next section), make a module with the name of its identifier, without
   a `r#` prefix. Its path is the path of the containing module and this
   name. A module in its own file and a module written inside a file
   (`mod x { ... }`) are both parts (D118).
4. For a `mod x;` item (with no body), find its file with the table below.
   If the file is in the tree, parse it and continue at step 2 with that
   file. If no file is found, the module is not a part; add the entry
   `Rust modules with no file`, with the place of the `mod` item.
5. For a `mod x { ... }` item, continue at step 2 with its items, in the
   same file.
6. Do not follow a file that is already on the chain of files from the root
   to this point (a loop by `#[path]`). The module is still a part.
7. Walk each file at most one time in each target. A second `mod` item of
   the target that reaches a file that the target already walked still
   makes its module a part, with that file, but the reader does not walk
   the file again: the modules inside it are not parts of this second
   path. The reader adds the entry `Rust files that more than one mod
   item declares`, with the place of the second `mod` item. So the work
   grows with the number of files, also for a chain of `#[path]` items
   that doubles at each file.
8. A module more than **64 levels** below the crate (a module path of
   more than 64 names) is not a part. The reader adds the entry `Rust
   modules more than 64 deep`, with the place of each `mod` item of
   level 65. The walk goes on below it with no other part and no other
   entry: the code of these modules counts for the module of level 64.
   Real code is far from this limit; it keeps the pages small, because a
   page links each part above it.

The reader walks the tree with a stack of its own, not with recursion,
and it parses and walks the files on a thread with a large stack (1 GiB
of virtual memory), because `syn` parses by recursion: a deep expression
or deeply nested modules must not stop the tool. Before the parse, the
limits of depth below keep each parse far inside that stack.

The file of `mod x;`. Let F be the file that holds the item, D the folder of
F, and i1…ik the inline modules around the item inside F, from the outside
in (k = 0 when there is none). Let M be the **module folder** of F: M = D
when F is a root file of a target, a file named `mod.rs`, or a file that a
`#[path]` attribute gave; else M = D/`<file name of F without .rs>`. Let I
= M/s1/…/sk, where each sj is the value of the `#[path]` attribute of the
inline module ij, or else its name.

| Item | File |
| --- | --- |
| `#[path = "p"] mod x;`, k = 0 | D/p |
| `#[path = "p"] mod x;`, k > 0 | I/p |
| `mod x;` | I/x.rs if it is in the tree, else I/x/mod.rs |

Examples: in `src/lib.rs`, `mod orders;` gives `src/orders.rs` or
`src/orders/mod.rs`. In `src/routes.rs`, `mod orders;` gives
`src/routes/orders.rs`. In `src/routes.rs`, `mod admin { mod users; }`
gives `src/routes/admin/users.rs`. In `src/a/b.rs`,
`#[path = "c.rs"] mod c;` gives `src/a/c.rs`.

The reader removes `.` and `..` from a path. A path that leaves the root of
the tree, or an absolute path, gives no file (the entry `Rust modules with
no file`). When both `x.rs` and `x/mod.rs` exist, the reader
uses `x.rs`. The attribute `#[cfg_attr(..., path = "...")]` is not read.

## Test modules

A `mod` item is a **test module** when it has a `#[cfg(...)]` attribute
whose condition needs `test`. The name of the module does not matter: a
module with the name `tests` and no such attribute is in the real program,
so it is a normal module (D124). A condition needs `test` by these rules: `test`
needs `test`; `all(a, b, …)` needs `test` when one of its parts needs it; `any(a, b, …)` needs `test` when
each of its parts needs it; `not(…)` and each other form do not.

A test module is not a part (D35, D118). The reader still finds its files
with the table above, and puts each of them, and the files of the modules
inside it, in `notOwned` as **test files**. It gives no other fact from
them.

## cfg conditions

The reader does not evaluate `cfg` (D25). It treats each `mod` item as if
its condition is true. So two items with the same name give one module
path:

```rust
#[cfg(unix)]
#[path = "imp_unix.rs"]
mod imp;
#[cfg(windows)]
#[path = "imp_windows.rs"]
mod imp;
```

The rule for one module path inside one target: **all `mod` items of the
target that give the same module path are one part.** The part has the
files of all of them. Its `code` and its description come from the first
item, in the order of the steps above, that has one. The modules inside
them are joined by the same rule. The example above gives one part
`module:<crate key>::imp` with the files `src/imp_unix.rs` and
`src/imp_windows.rs`.

Across targets, the reader first joins the items of each target by
module path (the rule above), with all their files; then it compares each
module with the modules of the earlier targets with the same path. The
rules 5 and 6 of "Crates with a library and binaries"
in [the stable names](/spec/02d-stable-names.md) apply: two modules with
the same module path and a file in common are one part (a module `cli`
that the library and a binary both declare with the file `src/cli.rs`);
with no file in common, the module of the later target takes the crate
key `<crate key>~<target name>`, and so does each module inside it. For
this rule, a module written inside a file has that file as its file. When
modules of several targets are one part, its `code` and its description
come from the first target, in the order of the targets, that gives one.

## Other cases

- **A `mod` line inside a macro call** (for example inside
  `cfg_if::cfg_if! { ... }`): the reader does not see it, because a macro
  call is a token tree that `syn` does not parse. Its file is not a
  module. The entry `Rust code inside macro calls` says so.
- **A file that no `mod` item reaches:** not a part. It belongs to the
  part with the deepest folder that contains it (see "The files of each
  part" below).
- **A file that does not parse:** see the next section.
- **A file larger than 8 MiB:** the reader does not parse it and does not
  scan its tokens. It is a **file that a limit refuses** (below), with no
  module from it.
- **A file over a limit of depth:** before the parse, the reader reads
  the tokens with `proc-macro2`, with a stack of its own, and counts at
  each token the nestings that can make `syn` recurse. The count is
  **monotone**: it never goes down on a guess about the grammar. It is
  the sum, over the open groups `()`, `[]`, `{}`, of 1 and the count of
  the group. In a group, each operator adds 1 (`&&` adds 2), each `<` and
  each `|` adds 1 (a `>` that closes a `<` adds nothing), and the words
  `if`, `match`, `while`, `in`, `let`, `return`, `break`, `yield`, `box`,
  `become` and `as` add 1; a `!` of a macro, `:`, `::`, `=>` and `#` add
  nothing, except one case of `::`: after the word `use`, up to the `;`
  that ends the item, each `::` adds 1, also inside the `{}` groups of
  that use tree (a `{}` group right after `use` or after such a `::`),
  because `syn` parses a use tree by recursion (`UseTree::parse`). A
  `{}` group that is not a group of the use tree ends this for its level
  (the body after `impl Sized + use<'a>`). A `::` elsewhere adds nothing:
  `syn` reads the segments of a path in a loop, and the paths of normal
  code must not add up. A joined operator applies the rule of each of its characters,
  in order (`|a||b|` ends one closure and starts the next; the `=` of
  `A::<u8>=` ends a pattern), except the tokens that `syn` always reads
  whole: `->` (`ReturnType::parse`), `=>` (`Arm::parse`), and `||` or
  `|=` after an operand (`BinOp::parse`). The count of a group ends with the group, because the recursion
  of `syn` inside it ends there. In a group the count goes down only
  where `syn` is surely back: at `;` to 0, at `,` to the count after
  the last mark that is still open, or to 0, and at the end of an item
  to 0. The end of an item is a `}` that ends a `{}` group at an **item
  level** when no `<` is open, no `=` was read outside a `<…>` since
  the count was last 0, and the group is not the body of a macro call:
  `syn` parses the items of a level in a loop
  (`File::parse`, the items of an `impl`), and a braced item ends with
  its `{}` group. An item level is the file, and the body of an item
  whose header (since the count was last 0, with no `<` open) has `impl`,
  `trait`, `mod` or `extern` and none of `fn`, `struct`, `enum` and
  `union`; the body of a macro call is never an item level. The body of
  a macro call is a `{}` group right after a `!` that does not follow a
  token after which an operand starts (`->`, an operator, `,`, `=`,
  `return`, …): `m!{}`, `a::m!{}`, `self!{}`, and also `impl ! {}`,
  where the rule takes too much, never too little. In `syn` 3.0.10 the
  body of a type macro is the only `{}` group of the header of an item
  outside `<…>`, `()` and `[]` (bounds, generics, where clauses, an ABI
  and a visibility have none). So in `fn f() -> m!{} where impl A: B {
  … }` the `{}` of the macro does not end the item, the word `fn` stays,
  and the body of the function is a block. A `!` after `->` is the
  never type: the body of `fn f() -> ! { … }` ends its item. A macro
  call with braces at an item level (`m! { … }`) is an item that resets
  nothing. A block (the body of a function, a closure, an arm of a
  `match`) is never an item level: there an expression goes on after a
  `{}` group (`|| {a} + b`, `-{a}.f(…)`), and so it does after a `=` of a
  `const` or a `static` (a `=` that ends a joined `>=` counts); a `{}`
  group inside `<…>` is a const argument of the header
  (`impl A<{1}> for B {}`). So a file of 40 000 flat functions, methods
  of one `impl`, structs or `impl` blocks passes, and a `match` of 20 000
  arms `A | B => {…}` with no `,` still passes the limit. Each `<` marks, and a `>`
  takes off the mark of a `<`. A `|` marks as `syn` reads it: at the
  start of a group or after a token that an operand follows (an
  operator, `,`, `=`, `=>`, `return`, `move`, …), it opens the parameters
  of a closure, which mark up to the next `|` (`expr_closure`: a
  parameter has no `|`; that `|` adds 1), or it is the leading `|` of a pattern (its mark
  goes at `=>`, `if`, `in` or `=`); after an operand (a word, a literal,
  `)`, `]`), it is a binary `|` or a `|` of a pattern, which `syn` reads in
  a loop (`parse_expr`, `multi_pat_impl`): no mark; after any other
  token (`>`, `}`, `?`, `..`, a label), it can be any of them: it marks,
  and up to the `;` each `|` marks. The count can be too high, never too
  low. A test is the gate: on random texts with fixed seeds (pieces with
  and with no space between them), the largest count times 4 is at least
  the depth of the tree of `syn`. A chain of calls or of indexes
  (`f()()`, `a[0][0]`) is outside this claim: `syn` parses it in a loop
  (`trailer_helper`), and the reader walks a chain of 8 MiB (a test
  walks 1 900 000 calls). Each token counts for the limit of
  tokens, also each character of a joined operator and each part of a
  lifetime. A file whose count passes the limit, or that has more than
  **2 000 000** tokens (`syn` needs about 120 bytes for each token; the
  largest real file has 1 313 128), is a **file that a limit refuses**;
  the token scan of its modules still runs, on the same tokens, and does
  not read an attribute whose count passes the limit.
  The parse child parses on a thread with a stack of **1 GiB** (and the
  reader walks on one too), and the limit is **20 000** in each build: the debug build (and the tests)
  optimizes `syn`, `proc-macro2` and the reader (`opt-level = 3` in the
  root `Cargo.toml`), so that a level of the tree takes the same stack as
  in the release build. No file of 43 750 Rust files of public crates
  passes it (the largest count is 2 726). Times 4, it is 2 times below
  the depth that overflows the stack (measured with `syn` 3.0.10: nested
  generics from 165 000 in the release build and 162 000 in the debug
  build, `impl Fn() ->` from 192 000, nested modules from 205 000).
  **The stack of 1 GiB stays with the parse child (D163).** It is virtual
  memory: only the pages that a parse uses are taken, so it costs nothing
  for a normal file. The limit of the guard and its proof are relative to
  it: a smaller stack would need a lower limit, which would refuse more
  real files. The child does not replace the guard: a stack overflow in
  the child loses the file, as the guard does, but only after a crash, a
  second try and two new children, and its depth differs between
  builds and versions of `syn`, so the guard keeps the result the same
  on each computer. So one long function that is not deep is refused
  when its arms or items hold tokens that count and have no `,` or `;`
  (about 20 000 arms `1 | 7 => { x }`, or about 6 660 branches
  `else if x == 1 { }`; plain arms are read): a known limit (D165;
  [the Rust reader](/spec/04a-rust-reader.md), "Known limit: one very
  large function").
- **A module deeper than 64 levels:** see "The module tree".

## A file with a syntax error

When `syn` cannot parse a file (a syntax error), the reader does not stop
(see [the reader boundary](/spec/03a-reader-boundary.md)):

1. The module of that file stays a part, with its file and its `code`, but
   with no description, and with no relation, entry point, page or binding
   from the content of the file.
2. The reader reads the file as a token stream (`proc-macro2`). If that
   works, it takes the `mod` items from the tokens: at the top level, and
   inside the braces of a top-level `mod name { … }`, each sequence
   `mod <identifier> ;` or `mod <identifier> { … }`, after optional
   visibility tokens (`pub`, `pub(…)`). The attributes `#[…]` directly
   before it are read by the normal rules (`cfg` for a test module,
   `path`). The modules found this way are parts, by the normal rules, and
   their files are parsed as usual. A `mod <identifier> { … }` found this
   way is a module written inside a file, with its `span`; its doc
   comments are not read.
3. If the token stream also fails (a bracket that is not closed), or the
   file is not UTF-8, the reader finds no module in that file. If it is a
   root file, the crate has no modules from that target.
4. In both cases the reader adds the entry `files with a syntax error`,
   with the place of the file and a null line. A test file (see "Test
   modules") gives no entry: the reader gives no fact from it.

A **file that a limit refuses** (larger than 8 MiB, more than 2 000 000
tokens, a count of the guard over its limit, or a file whose parse child
stopped: 03e, D163) counts as a file with a
syntax error by the steps above, except its entry: the file may be valid
Rust, so the reader adds the entry `files too large or too deeply nested to read`, with the place of the file and a
null line, and not `files with a syntax error`. A test file gives no entry.
A file whose parse child stopped gives no module: the token scan runs in
the child too.

A `mod x;` that the token scan finds has no doc comment from its item: its
description comes only from the inner doc attributes of its file.

## The memory of the reader

The syntax tree of a file needs much more memory than its text: `syn`
needs about 280 bytes for each token, and about 360 while it parses, so a
hostile file of 3 MB with 2 000 000 tokens needs about 700 MB. The reader
parses in the parse child (next section), which ends after its work and
gives its memory back (D156); the reader itself keeps only the facts of
each file. The peak memory of the parse depends on the largest file, not
on the sum of the files of a crate:

- The walk of the modules parses one file at a time, takes its facts as
  plain data (its `mod` items, its doc attributes, the code of 04c) and
  drops its syntax tree. The code of a scope keeps each path one time,
  and each `use` path with the same alias one time, with its lowest line:
  each copy resolves in the same way, and a fact keeps the lowest line
  (04c). So the facts of a file of many copies of one path stay small,
  and the budget of paths of 04c keeps the facts of a file of many
  different paths small too. The code of a test module, and of each
  module inside it, is not collected: the walk never uses it.
- The patterns of a crate (04d) keep no syntax tree. While the reader
  walks a crate that uses a pattern library, it gives the tree of each
  file that it parses (without its test items) to each pattern of the
  crate, and keeps only what the pattern takes from the file: a small
  **summary**. For most patterns the summary is the list of the steps of
  the budget of 03c in the order of the file: each item, each entry, and
  each text that costs bytes (a prefix of `axum`). A summary holds at
  most what one budget allows, and then an end: the budget of the crate
  is never larger, so it ends there too, or before. For `clap` the
  summary is the list of the structs and the enums of the file. After
  the walk, each pattern finds its items from the summaries of the files
  in the order of the unit, with the budget of the crate, so the result
  is the same as from the trees.
- A file that the walk of another crate parsed before has no summaries
  for this crate: it is parsed one more time (one request to the parse
  child, before the patterns of the crate run), for all the patterns of
  the crate together, and its tree is dropped at once. So a file is
  parsed at most two times, whatever the number of patterns, and in most
  trees one time.
- With the feature `span-locations`, `proc_macro2` keeps the text and the
  line offsets of each file that it parses, for the life of the thread,
  so they would add up over the files of a tree (and its byte offsets,
  32-bit numbers, would overflow after 4 GiB of text). The facts of a
  file and the summaries hold their lines as numbers, so the reader
  forgets these texts after each parse, when the tree is dropped.

So the peak memory is about that of the largest file, for any number of
files. Tests check that the summaries are taken only for the patterns of
the crate, that a summary stays within one budget, that the patterns
give the same result from the summaries, that a file is parsed one time
for all the patterns, and that the texts of the parsed files do not add
up.

## The parse child

The reader parses each Rust file in its parse child
([the command runner](/spec/03e-command-runner.md), "The parse child";
D156, D163), one request for each file. The walk finds its files one after
the other, because a file names the files below it. So that more than one
child can work, the reader first **walks ahead** (D1100): it walks all the
crates with the files that it has, notes each file that it does not have,
parses all these files together, and starts again with the crates that
missed a file, at most 16 times. The walk that makes the facts then has its
files, and asks alone for a file that is not there. No file is parsed that
the walk does not need, for example one that only a macro names:

- **The request** is `{"path": <the path of the file>, "patterns":
  [<identifier>, …], "file": <bool>, "outline": <bool>}`: the patterns of the crate whose
  summaries the reply holds (in the order of 04d), and `file` true when
  the walk needs the facts of the file (false for a file that the walk of
  another crate parsed before, for its summaries only). `outline` is true
  in a crate that the reader follows for the path of a request
  ([33d](/spec/33d-request-map-rust-work.md)).
- **The child** reads the file from the root of the tree (a file larger
  than 8 MiB is refused with no read), parses it as the sections above
  say, takes the summary of each pattern of the request from the tree
  without its test items, forgets the texts of `proc_macro2`, and gives
  the reply. Its work is the count of tokens of the guard.
- **The reply** holds the facts of the file (`file`, when the request
  asks for them: its flags, its inner doc attributes, its `mod` items
  with the bodies of the modules written inside it, and the code of each
  scope of 04c) and the summaries (`summaries`, or null when the request
  has no pattern or `syn` did not parse the file), and the outline of the
  functions of the file (`outline`, or null).
- **When the child stops** on a file, the file is a file that a limit
  refuses (above), with no module and no summary, and the walk goes on.
  The run of the reader stops with `Internal` only when a child fails
  (03e): the reader finishes its walk, then gives the first failure.

With no parse child (a program that calls the library, the tests of the
crate), the reader serves the same requests itself, with the same code,
and gives the same facts.

## Module parts

- **Kind:** `module`.
- **Stable name:** `module:<crate key>::<module path>`, with `::` between
  the names, for example `module:shop-api::routes::orders` (D34). A module
  of a `bin` target has the same form: the name of the target is not in
  it, except in the one case with `~` above
  ([the stable names](/spec/02d-stable-names.md) owns this rule).
- **Label:** the last name of the path, for example `orders`.
- **Parent:** the module that contains it, or the crate.
- **`code`:** for a module in its own file, `{ path: <file of its first
  mod item>, line: null }`. For a module written inside a file,
  `{ path: <file>, line: <line of the word mod> }` (D28).
- **`span`:** null for a module in its own file. For a module written
  inside a file: `{ path: <file>, firstLine, lastLine }`, from the first
  line of its attributes and doc comments to the line of its closing brace
  (see "The span of a module written inside a file" in
  [the parts](/spec/02a-parts.md)).

# Descriptions

The description is the doc comment as written in the code (D52). The
reader reads the doc attributes that `syn` gives: `///` and `/** */` are
outer `#[doc]` attributes, `//!` and `/*! */` are inner `#![doc]`
attributes. An explicit `#[doc = "..."]` or `#![doc = "..."]` counts when
its value is a string literal. A value that is a macro call, for example
`#![doc = include_str!("../README.md")]`, does not count.

**A module:** the inner doc attributes at the top of its file, or inside
its braces for an inline module. If it has none: the outer doc attributes
on its `mod` item. Else no description.

**A crate:** two texts, both given by the reader (D117):

- the **Cargo description**: `package.description` ([the first file](/spec/04a-rust-reader.md)), with the place
  `{ path: <Cargo.toml>, line: <line of the key description> }`. When the
  crate has `description.workspace = true` (or `description = { workspace
  = true }`), `place` is the line of the key `description`
  in the table `[workspace.package]` of the root `Cargo.toml` of the
  workspace (`workspace_root`), its path is that file, and `lastLine` is
  the last line of the value there (as in
  [the content of a part](/spec/02b-part-content.md)).
  When the reader cannot find the line of the key, the Cargo description
  stays, with the place `{ path: <Cargo.toml of the crate>, line: null }`
  and `lastLine` 1;
- the **root doc comment**: the inner doc attributes at the top of the
  root file of its main target.

The reader gives them in `manifestDescription` and `docComment`. The box
shows the Cargo description, or the first sentence of the root doc comment
when there is no Cargo description. The card shows both (D117). The core
cuts the first sentence (see
[the content of a part](/spec/02b-part-content.md)).

To make one text from a set of doc attributes:

1. Take the string values of the attributes, in source order.
2. Split each value into lines at each `\n`, and put all lines in one list.
3. For a value from a block comment (`/** */`, `/*! */`): when every
   non-blank line of that value starts with spaces or tabs (zero or more)
   and then one `*`, remove from each of its lines the leading spaces and
   tabs, then that one `*`, then one space if there is one. Else change
   nothing.
4. Remove the white space that all non-blank lines have at their start
   (the same number of characters in each line).
5. Remove the white space at the end of each line. Remove blank lines at
   the start and at the end.
6. Join the lines with `\n`. If the text is empty, there is no
   description (`null`).

The `place` of a description is the file and the line of its first doc
attribute.

# The files of each part

The core computes the `files` of each part (see "The files of a part" in
[the content of a part](/spec/02b-part-content.md), which also gives the
rule for each other file of a folder). The reader gives only these facts:

| Part | `ownFiles` | `folder` |
| --- | --- | --- |
| a module in its own file | its files (one file, or more by the rule for one module path) | the module folder M of its first file (the file of its first `mod` item, as in `code`): the folder where the files of its child modules are (`src/routes/` for `src/routes.rs` or `src/routes/mod.rs`); null when that first file comes from a `#[path]` attribute |
| a module written inside a file | none | null |
| a crate | its `Cargo.toml` and the `src_path` of each library and `bin` target | the folder of its `Cargo.toml` |

`notOwned` holds the test files, the `src_path` of each `test`,
`example`, `bench` and `custom-build` target, and each file in the folders
`tests`, `examples`, `benches`, `target` and `vendor` directly in a crate
folder (`<crate>/tests/`, …). A module folder inside `src/` with one of
these names, or with a name of the list of skipped folders of
[the reader boundary](/spec/03a-reader-boundary.md), is read normally: its
files are the files of its module. Paths are relative,
in byte order.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D25 | Modules (no `cfg`, no macro expansion) |
| D28 | Module parts (`code`); Descriptions (`place`) |
| D31 | The module tree |
| D34 | Module parts (stable name) |
| D35 | Test modules; The files of each part (`notOwned`) |
| D52 | Descriptions |
| D117 | Descriptions (a crate) |
| D118 | The module tree; Test modules; Module parts (`span`) |
| D124 | Test modules |
| D156 | The memory of the reader; The parse child |
| D163 | A file that a limit refuses; The parse child |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The stable names](/spec/02d-stable-names.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, manifests, crates](/spec/04a-rust-reader.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The change view: the compared point](/spec/13a-compared-point.md)
