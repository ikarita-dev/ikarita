---
type: Spec
title: "ikarita v0 spec — the Rust reader: relations"
description: "How the Rust reader of ikarita v0 makes the relations: Cargo dependencies, use lines and paths in Rust code with the resolution of a path by its text, binding names, and the budget of paths of one file."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:53:32+09:00" }
---

This file is the third of four files on the Rust reader. It specifies the
three facts in Rust code that make the relation "A uses B": a Cargo
dependency, a `use` line or a path, and a binding name (D45). The parts
are in [the first file](/spec/04a-rust-reader.md) and
[the second file](/spec/04b-rust-modules.md).

# Relations

The reader gives facts, not relations: each `UsesFact` has `from`, `to`
(or `toName`), `fact` and `place` (D28). `from` and `to` are the two
deepest parts that the fact names. For one `from`, one `to` (or one
`toName`), one `fact` and one file, the reader gives one `UsesFact`: the
one with the lowest line. The core merges the facts into one relation for
each pair, with `exact` and `found` (D48), as
[the content of a part](/spec/02b-part-content.md) says. The reader does
not choose between an exact and an approximate fact. The core shows the
relations on the parts that contain them.

## Cargo dependencies

Exact, `fact: "cargo-dependency"` (D45).

1. For each crate A and each entry of its `dependencies[]` with
   `kind: null` (a normal dependency):
2. If the entry has a `path`, and the folder of a crate B is that path,
   then A uses B. An entry with no `path` (a registry or a git source) is
   never a crate of this repository, also when its name is the same. A
   copy of a published crate is not a crate
   ([the first file](/spec/04a-rust-reader.md)), also when `cargo` gives
   it as a member: a path dependency on a copy gives no `UsesFact`, and
   its name is not a crate name in the code (next section).
3. Optional dependencies and dependencies under
   `[target.'cfg(...)'.dependencies]` count. `cfg` and features are not
   evaluated.
4. A renamed dependency (`x = { package = "shop-b", ... }`) counts. The
   rename matters only for the names in the code (next section).
5. Dependencies with `kind: "dev"` or `kind: "build"` do not count, because
   tests and build scripts are not parts (D35).
6. Several entries for the same B give one `UsesFact`, because they are
   in one file.
7. The `place` is `{ path: <Cargo.toml of A>, line: <line of the key> }`:
   the lowest line of a key of B in a table of normal dependencies:
   `[dependencies]` (also in the forms `[dependencies.x]` and
   `dependencies.x = ...`) or a `[target.*.dependencies]` table. The key
   is the `rename` when there is one, else `name`. The reader finds the
   line with the TOML parser `toml_edit`, which keeps the position of each
   key (see [the reader boundary](/spec/03a-reader-boundary.md)). If it
   does not find the key, `line` is `null`.

## use lines and paths in Rust code

Approximate, `fact: "use-line"` for a path in a `use` item and
`fact: "path"` for each other path (D45, D48). The reader
resolves by the text only. There is no type-check and no macro expansion.

**The names of the crates in the code.** For a target T of crate A, the
**crate names** are:

- for each normal dependency of A on a crate B of this repository (rule
  above) that has a library target: the `rename` with each `-` changed to
  `_`, or else the `name` of the library target of B (Cargo gives it with
  `_`, for example `shop_core`);
- for a `bin` target, when A has a library target: the `name` of the
  library target of A, which names A itself;
- for each `extern crate x as y;` in the root file of T, where x is a crate
  name: also y.

**The paths that the reader visits** in the code of a module M (its own
items, as in step 2 of "The module tree" in
[the modules](/spec/04b-rust-modules.md), without test items):

- each `use` item, also inside a function body;
- each path in an expression, a type, a pattern, a trait bound, an `impl`
  line (the trait and the type), a generic argument, and the path of a
  macro call (`shop_core::price!(...)`), when the path has two names or
  more, or starts with `::`.

It does not visit: the paths inside attributes and derive lists, the
path of a visibility (`pub(in a::b)`), and the tokens inside a macro
call. A path with one name outside a `use` item gives nothing new, so
the reader skips it.

**The code of a module.** A file with a syntax error gives no relation
and no binding ([the modules](/spec/04b-rust-modules.md)). A module that
a second `mod` item reaches, or that a `#[path]` loop reaches, has its
file, but the reader does not walk the file again: the code of that
file counts only for the module that walked it. A `mod x { … }` inside a
function body or a block is not a part; its code is code of M, but its
`use` items make an alias table of their own, which applies only to the
paths inside it, and they are not in the table of M.

**The place of a fact.** The `place` of a `use-line` fact is the line of
the last name of the `use` path (`d` of `a::{b, c::d}`), or of its `*`
or `self`. The `place` of a `path` fact is the line of the first token of
the path (its first name, or the leading `::`).

**`use` items** expand into paths: `use a::{b, c::d, self};` gives `a::b`,
`a::c::d` and `a`. `use a::b::*;` gives `a::b`. `use a::b as c;` gives
`a::b`.

The **alias table** of M is built first, before any path of M is
resolved:

1. Take all `use` items of M, also those inside function bodies and other
   blocks of M (not those of a `mod x { … }` there), in source order.
   For a module with several files (the rule for one module path), the
   `use` items of all its files in one target, in the order of the walk.
2. For each `use` path that does not end in `*`, the last name (or the
   name after `as`, except `_`) is an alias for that path, as written.
   When two items give the same alias, the first in source order counts.
3. Then the reader resolves each path of M, also the paths of the `use`
   items, with the steps below.

Each alias of the table is resolved one time: its path, resolved with
the steps below as the path of a `use` item (so the rule of edition 2015
applies to it), where an alias at the start of that path is replaced by
the result of that alias. When the path of an alias starts with that
alias's own name (for example `use shop_core::{self as shop_core};` or
`use log::log;`), that path is resolved without the alias table. An
alias on a cycle of aliases (`use b::x as a;` and `use a::y as b;`), and
an alias whose path starts with such an alias, gives no relation, in
each order of the items. So each path of M needs at most one
replacement, and the work grows with the number of aliases and of
paths, not with their product.

**The resolution of one path** P = s1::s2::…::sn, found in module M of
target T of crate A:

1. Find the start:
   - `crate`: the root of T in A; the rest is s2…sn.
   - `self`: M; the rest is s2…sn. When s2 is in the alias table of M
     (Rust gives `self::x` the item `x` of M, also one of a `use` item),
     resolve s2…sn as the path with the alias s2.
   - `super`: the module that contains M, one step for each `super`. Past
     the root: no relation.
   - A leading `::` in edition 2018 or later: s1 must be a crate name. In
     edition 2015: the root of T.
   - s1 is in the alias table of M: the result of that alias (resolved
     one time, above); the rest s2…sn continues at step 2 from it.
   - s1 is the name of a module inside M: that module; the rest is s2…sn.
   - s1 is a crate name: the root of that crate B; the rest is s2…sn.
   - Edition 2015 and P is in a `use` item: the root of T; the rest is
     s1…sn.
   - Else (the standard library, a third-party crate, a type, a local
     name): no relation.
2. From the start, take each next name of the rest while it is the name of
   a module inside the current one. Stop at the first name that is not.
   The result is the **deepest module that the text names and that
   exists** (D132). A test module is not a module for this walk.
3. `to` is the part of that module, or the crate when the walk stays at a
   root.
4. `from` is the part of M: the crate when M is a root, except the root
   of a `bin` target of a crate with a library, where it is the binary
   part (D367). So containment keeps the lines from the binary to the
   modules of the library and of the binary. A path to the root of the
   library (`my_crate::run`) gives the crate, which contains the binary:
   no line.
5. Give no fact when `to` is `from` (a path to an item of the same
   module), or when one of them contains the other (see below).

The edition is the `edition` of the target in the result of `cargo`. A
target with no `edition` counts as edition 2018 or later.

**Containment gives no relation.** A part and a part inside it are never on
the same level of the map, and the change view already marks a part when a
part inside it changes. A relation between them would only be a line
from a box to the frame around it. So the reader gives no fact from a
part to itself, to a module or crate that contains it, or to a module
inside it (D132). The core also drops such a fact if it gets one.

**One fact for each file.** For one `from`, one `to` and one `fact`, the
reader gives one `UsesFact` for each file: the one with the lowest line.
A `use-line` fact and a `path` fact for the same pair are two facts.

**A path into a different crate.** A path in a module of crate A that
resolves into crate B gives a fact from that module to the deepest
module of B that the text names, or to the crate B (D45). Example:
`use shop_core::money::Money;` in `module:shop-api::routes` gives
`module:shop-api::routes` uses `module:shop-core::money`.

**What this resolution misses**, which a type-check would find. The
entries `Rust relations through a re-export, a glob import or a method
call`, `which Rust code a cfg condition or a feature turns off` and
`Rust code inside macro calls` say so (see
[the patterns](/spec/04d-rust-patterns.md)):

- A re-export is not followed (D132). `shop_core::Money`, which `shop_core`
  re-exports from its module `money` with `pub use money::Money;`, gives
  a relation to `crate:shop-core`, not to `module:shop-core::money`.
- A name that comes from a glob (`use a::*;`) is not in the alias table.
- A local item or variable that has the same name as a crate name or an
  alias gives a wrong relation.
- Paths inside a macro call, and paths that a macro makes, are not seen.
- A method call (`store.save()`) has no path, so it gives no relation.

## The budget of paths

A hostile file can hold a very large number of different paths, and each
one is a fact that the reader keeps for the run (issue 02, D163). So the
reader keeps at most **10 000 code facts of one file**, over all its
scopes: each different path (above), each different `use` path with its
alias, each binding call, and each string constant (`const N: &str` or
`static N: &str` with a string literal, D363). A copy of a fact that the scope already
has takes nothing. The code of a test module is not collected and takes
nothing ([the modules](/spec/04b-rust-modules.md)).

- The order of the budget is fixed: the modules written inside the file
  first (a module inside another one before it), then the code of the
  file around them; in each scope the order of the visit of `syn`. So the
  same file keeps the same facts on each computer.
- Over the budget, the reader keeps no more facts of that file; the facts
  that it kept give their relations as usual, and the reader adds the
  entry `Rust files with paths over the limit of the map`, with the place
  of the file and a null line. A test file gives no entry. The entry says
  that the relations of that file are not complete.
- **The number.** Measured on 2026-12-15: the largest count of 55 131
  Rust files of public crates (the sources of the local registry of
  Cargo, with large generated bindings) is 3 120, in a generated file;
  the mean is 18; a file of this repository has at most 59. The budget
  is more than 3 times the largest real file, so it never applies to
  normal code, and it keeps the facts of one file at a few MB. Eight
  hostile files of 3 MB, each with 300 000 different paths, made the
  tool use 2.8 GB on macOS before the budget; with the budget and the
  parse child, 0.54 GB at the peak (the child), and 19 MB in the tool.

## Binding names

Exact, `fact: "binding"` (D45, D48). This rule applies only in a crate
with a normal dependency on `worker`. The calls are visited in the same
code as the paths (above); a file with a syntax error gives no binding.

1. Visit each method call `<receiver>.<method>(<one argument>)` in the code
   of each module and root file (without test items), where `<method>` is
   one of: `d1`, `bucket`, `kv`, `queue`, `durable_object`. The receiver is
   not checked: it is often `env`, `ctx` or `ctx.env`.
2. If the argument is a string literal, give a `UsesFact` with
   `from: <the deepest part that contains the call>` and
   `toName: { type: "binding", kind: <kind>, name: <the text of the
   literal> }`. The `kind` comes from the method: `d1` gives `d1`,
   `bucket` gives `r2`, `kv` gives `kv`, `queue` gives `queue` and
   `durable_object` gives `durable-object`. The `place` is the line of the
   literal. The core joins the name with the
   binding of a data store that the Wrangler reader gives (D78); see
   [the core](/spec/07a-core-map.md).
3. If the argument, after one `&` is removed, is a path P, P can name a
   **string constant** (D363). Resolve P by the rules above (alias table,
   `self`, `super`, `crate`, a crate name, edition 2015). The names before
   the last name N must name a module X, and the walk must not stop
   early. For a path of one name, X is the module M of the call, or, when
   N is an alias of a `use` path, the module that the names before the
   last name of that path name (`use crate::config::FILES;` gives X =
   `config` and N = `FILES`). X can be in another crate of the repository
   (by a crate name). A re-export is not followed (D132).
   X must have `const N: &str = "<text>";` or `static N: &str =
   "<text>";` (any lifetime; a normal or raw string literal) in its code:
   also inside function bodies, not inside a `mod` in a body, never in a
   test item. When all such items of N in X have **one** text, the fact
   is the fact of rule 2 with that text, and the `place` is the line of
   the first token of the argument.
3a. Else (not a literal and not such a constant: two texts for N in two
   `cfg` versions, `concat!`, a `String`, a local `let`, a field, a call,
   an associated constant such as `Self::DB`, the name of a re-export),
   give no fact and add the entry `binding names that are not a string
   literal or a string constant`, with the place of the call (the line of
   the name of the method).
4. Several calls in one file with the same `from`, the same kind and the
   same name give one `UsesFact`, with the lowest line.

The names of these methods come from `worker::Env` of the `worker` crate:
`d1` (D1 database), `bucket` (R2 bucket), `kv` (KV namespace), `queue`
(queue) and `durable_object` (Durable Object). `worker::RouteContext` has
the same names, except `queue`.

# Folders

The reader gives the paths that the code reads (`reads`) and the folders
that it serves (`served`), also of `include_dir!` and rust-embed. The
calls, the start of each path and what is no content are in
[the content folders and the static folders](/spec/28a-content-and-static-folders.md)
(D713 to D719). Each folder takes one step of the budget of paths.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D28 | Relations (`place`) |
| D35 | Cargo dependencies (no dev or build dependencies) |
| D45 | Relations |
| D48 | Relations (the core makes `exact` and `found`) |
| D78 | Binding names |
| D132 | use lines and paths in Rust code |
| D163 | The budget of paths |

# Related

- [The content of a part](/spec/02b-part-content.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, cargo, crates](/spec/04a-rust-reader.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Wrangler reader: data stores](/spec/06b-wrangler-stores.md)
- [The core](/spec/07a-core-map.md)
