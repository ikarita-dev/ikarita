---
type: Spec
title: "ikarita v0 spec — the core: the tests of the change"
description: "Specifies the tests of the change data: the pairs of example repositories, the expected change data of example-shop, and the cases that the tests must cover."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-23T19:15:49+09:00" }
---

This file gives the tests of
[The core: the change](/spec/07c-core-change.md). It specifies no rule
of the change: it gives the expected results of the rules of that file.

The tests use pairs of example repositories: a `before` and a `now`
folder, with no git. The test makes the map of each, then the change data,
and compares it with an expected `change.json`, byte for byte. The pair
`example-shop-before` and `example-shop`
([Example repositories](/spec/03b-example-repositories.md)) is the main
case.

# Expected change data for `example-shop`

The pair is specified in
[The example repository example-shop](/spec/03f-example-shop.md).

| Part | `change` | `changedInside` | `descriptionNotUpdated` |
| --- | --- | --- | --- |
| `crate:shop-api` | `changed` (its `Cargo.toml` has the dependency on `shop-notify`; its `wrangler.toml` has `env.staging` of `DB`) | true | true |
| `crate:shop-core` | `changed` (doc comment) | true | false |
| `crate:shop-legacy-export` | `removed` | false | false |
| `crate:shop-notify` | `new` | false | false |
| `crate:shop-store` | null | true | false |
| `d1:shop-production` | `changed` (the new fact `environment`) | false | false |
| `module:shop-api::mcp` | `changed` (the entry point `tool place_order` is new) | false | true |
| `module:shop-api::routes` | `changed` (it declares `mod refunds;`) | true | true |
| `module:shop-api::routes::orders` | `changed` (the `use` line of `shop_notify`) | false | true |
| `module:shop-api::routes::refunds` | `new` | false | false |
| `module:shop-core::order` | `changed` (doc comment) | false | false |
| `module:shop-core::pricing` | `changed` (body) | false | true |
| `module:shop-store::files` | `changed` (the body of its span) | false | true |
| `module:shop-store::orders` | `changed` (body) | false | true |

`crate:shop-store` has `change: null`: the lines of `src/lib.rs` outside
the span of `files` are the same. `module:shop-api::mcp` has one
`ItemChange`: `{ item: <the entry point mcp, tool place_order,
rmcp-tool, crates/shop-api/src/mcp.rs line 58>, change: "new" }`.

Level 1:

| Box | Mark |
| --- | --- |
| `crate:shop-notify` | new |
| `crate:shop-api`, `crate:shop-core`, `crate:shop-store`, `d1:shop-production` | changed |
| `crate:shop-legacy-export` | removed |
| `crate:shop-admin`, `crate:shop-cli` | may be affected (they use `shop-core`) |
| `r2:shop-files` | may be affected (a changed part uses it) |
| `go-module:tools/sync` | none |

Lines of level 1: new `crate:shop-api` → `crate:shop-notify` and
`crate:shop-notify` → `crate:shop-core`; removed
`crate:shop-legacy-export` → `crate:shop-store`. Counts:
`+1 new · ~4 changed · −1 removed · !3 may be affected`.

# Cases that the tests must cover

The pair `example-shop-before` and `example-shop` covers the cases 1, 3
(without lines added above), 4 (the facts), 6, 7 and 9 (the new entry
point). The pair `change-cases-before` and `change-cases`
([The smaller examples](/spec/03d-small-examples.md)) covers the other
cases. The other pairs of that file cover the removed boxes and lines of
the places.

1. new, removed, changed by a file, changed only inside, changed and
   changed inside together;
2. each part inside a removed part is removed; each part inside a new part
   is new;
3. a module written inside a file whose body changed: it is changed, and
   the part that holds the file is only "changed inside"; lines added
   above it in that file do not change the module (its span hash is the
   same), and they change the part that holds the file;
4. a data store whose facts changed (a new environment); a data store that
   is removed while the code still writes its binding name: the line is
   removed, and the code part gets "may be affected";
5. a line that changes its relations but keeps one before and one now: no
   line mark; a new level (a part that had no parts inside before);
6. "description not updated": not for a new part, not for a part only
   "changed inside", not for a part with no description;
7. "may be affected" on an outside box; never on a part with a change mark;
   a changed reader of a content folder or a static folder: no mark on
   the folder, on each level, and the mark on a database (D546);
8. the counts with outside boxes and with the open part;
9. an entry point new on a part of both maps; an entry point removed, and
   a page new, on a part of both maps.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D44, D51, D53, D99 | Expected change data for `example-shop` |
| D77 | The introduction (pairs of example repositories) |

# Related

- [The smaller examples](/spec/03d-small-examples.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The core: the change](/spec/07c-core-change.md)
