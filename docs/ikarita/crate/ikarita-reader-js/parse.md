---
type: Part
title: "module ikarita-reader-js::parse"
description: "The parse of one code file with tree-sitter (19a, \"The parser\"; 19c, \"The imports that count\"): its imports with a fixed text, the first line of each kind of import that the reader cannot follow, and its file comment."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::parse`

# module `ikarita-reader-js::parse`

- Kind: module
- Code: [`crates/reader-js/src/parse.rs`](../../../../crates/reader-js/src/parse.rs)

## What it does

> The parse of one code file with tree-sitter (19a, "The parser"; 19c,
> "The imports that count"): its imports with a fixed text, the first
> line of each kind of import that the reader cannot follow, and its file
> comment. The tree is walked with a cursor, not by recursion.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::address`](address.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:9`](../../../../crates/reader-js/src/parse.rs#L9)
- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:88`](../../../../crates/reader-js/src/parse.rs#L88)
- [module `ikarita-reader-js::data_calls`](data_calls.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:98`](../../../../crates/reader-js/src/parse.rs#L98)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:10`](../../../../crates/reader-js/src/parse.rs#L10)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse.rs:11`](../../../../crates/reader-js/src/parse.rs#L11)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/parse.rs:12`](../../../../crates/reader-js/src/parse.rs#L12)
- [module `ikarita-reader-js::literal`](literal.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:330`](../../../../crates/reader-js/src/parse.rs#L330)
- [module `ikarita-reader-js::named`](named.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:80`](../../../../crates/reader-js/src/parse.rs#L80)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/parse/grammar.rs:136`](../../../../crates/reader-js/src/parse/grammar.rs#L136)
- [module `ikarita-reader-js::read_calls`](read_calls.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:94`](../../../../crates/reader-js/src/parse.rs#L94)
- [module `ikarita-reader-js::relations`](relations.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:102`](../../../../crates/reader-js/src/parse.rs#L102)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parse.rs:77`](../../../../crates/reader-js/src/parse.rs#L77)
- [module `ikarita-reader-js::taken`](taken.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:74`](../../../../crates/reader-js/src/parse.rs#L74)

Indirect: 30 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::address`](address.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/address.rs:14`](../../../../crates/reader-js/src/address.rs#L14)
- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line · [`crates/reader-js/src/blocks.rs:10`](../../../../crates/reader-js/src/blocks.rs#L10)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/child.rs:15`](../../../../crates/reader-js/src/child.rs#L15)
- [module `ikarita-reader-js::clients`](clients.md) · approximate · `use` line · [`crates/reader-js/src/clients.rs:6`](../../../../crates/reader-js/src/clients.rs#L6)
- [module `ikarita-reader-js::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/comments.rs:7`](../../../../crates/reader-js/src/comments.rs#L7)
- [module `ikarita-reader-js::component`](component.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/component/mask.rs:8`](../../../../crates/reader-js/src/component/mask.rs#L8)
- [module `ikarita-reader-js::data_calls`](data_calls.md) · approximate · `use` line · [`crates/reader-js/src/data_calls.rs:6`](../../../../crates/reader-js/src/data_calls.rs#L6)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/doc.rs:12`](../../../../crates/reader-js/src/doc.rs#L12)
- [module `ikarita-reader-js::env`](env.md) · approximate · `use` line · [`crates/reader-js/src/env.rs:8`](../../../../crates/reader-js/src/env.rs#L8)
- [module `ikarita-reader-js::handlers`](handlers.md) · approximate · `use` line · [`crates/reader-js/src/handlers.rs:10`](../../../../crates/reader-js/src/handlers.rs#L10)
- [module `ikarita-reader-js::inner`](inner.md) · approximate · `use` line · [`crates/reader-js/src/inner.rs:8`](../../../../crates/reader-js/src/inner.rs#L8)
- [module `ikarita-reader-js::loads`](loads.md) · approximate · `use` line · [`crates/reader-js/src/loads.rs:6`](../../../../crates/reader-js/src/loads.rs#L6)
- [module `ikarita-reader-js::named`](named.md) · approximate · `use` line · [`crates/reader-js/src/named.rs:9`](../../../../crates/reader-js/src/named.rs#L9)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · path in the code · [`crates/reader-js/src/packages.rs:188`](../../../../crates/reader-js/src/packages.rs#L188)
- [module `ikarita-reader-js::reaches`](reaches.md) · approximate · `use` line · [`crates/reader-js/src/reaches.rs:9`](../../../../crates/reader-js/src/reaches.rs#L9)
- [module `ikarita-reader-js::read_calls`](read_calls.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/read_calls.rs:12`](../../../../crates/reader-js/src/read_calls.rs#L12)
- [module `ikarita-reader-js::relations`](relations.md) · approximate · `use` line · [`crates/reader-js/src/relations.rs:7`](../../../../crates/reader-js/src/relations.rs#L7)
- [module `ikarita-reader-js::request`](request.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/reader-js/src/request.rs:14`](../../../../crates/reader-js/src/request.rs#L14)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/sign_in.rs:13`](../../../../crates/reader-js/src/sign_in.rs#L13)
- [module `ikarita-reader-js::taken`](taken.md) · approximate · `use` line · [`crates/reader-js/src/taken.rs:6`](../../../../crates/reader-js/src/taken.rs#L6)

Indirect: 9 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_js__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_js__parse ["module parse"]
    crate__ikarita_reader_js__parse__grammar["module grammar"]
    crate__ikarita_reader_js__parse__jsx_Utext["module jsx_text"]
    crate__ikarita_reader_js__parse__tagged["module tagged"]
  end
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__jsx_Utext
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__tagged
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::parse::grammar`](parse/grammar.md) · The parsers of the reader and the grammar of a text (19a, "The parser"; 25a, "The language of a block"; D378). · uses 3, used by 0

### Row 2

- [module `ikarita-reader-js::parse::jsx_text`](parse/jsx_text.md) · An `&` alone in the text of JSX: `Save & Close` (19a, D1110). · uses 0, used by 1
- [module `ikarita-reader-js::parse::tagged`](parse/tagged.md) · A template with a type before it: `` prisma.$queryRaw<Room[]>`SELECT …` `` (19a, D1109). · uses 0, used by 1
