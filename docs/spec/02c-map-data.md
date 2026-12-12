---
type: Spec
title: "ikarita v0 spec — the map data"
description: "Specifies the exact JSON format of the map data: each object and field, the order of keys and lists, the encoding, the version field, and one complete example."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T07:45:56+09:00" }
---

This file is the third of four files on the model of ikarita v0. It
specifies the map data: the one JSON document that holds the model, byte
by byte. The meaning of each value and the rules of sameness are in
[The parts](/spec/02a-parts.md) and
[The content of a part](/spec/02b-part-content.md). The map data is what
`--json` prints and what a snapshot holds. The committed map is markdown
([The committed map](/spec/09a-committed-map.md)).

# The map data

The map data is one JSON document.

```text
Map  { format, parts: [Part], relations: [Relation], notLookedFor: [NotLookedFor] }
Part { name, kind, label, parent, outputs, description, facts, tags,
       entryPoints, pages, code, span, files }
```

| Object | Field | Type | Null or empty |
| --- | --- | --- | --- |
| Map | `format` | integer, `1` in v0 | never |
| Map | `parts` | list of Part | can be empty |
| Map | `relations` | list of Relation | can be empty |
| Map | `notLookedFor` | list of NotLookedFor | never empty |
| Part | `name` | string, the stable name | never |
| Part | `kind` | string, a machine value of a kind | never |
| Part | `label` | string | never |
| Part | `parent` | string, a stable name | null on level 1 |
| Part | `outputs` | list of strings | empty when no output |
| Part | `description` | Description | null when none |
| Part | `facts` | list of Fact | empty for a code part |
| Part | `tags` | list of strings | can be empty |
| Part | `entryPoints` | list of EntryPoint | can be empty |
| Part | `pages` | list of Page | can be empty |
| Part | `code` | Place | never |
| Part | `span` | Span | null, except for a module written inside a file (D118) |
| Part | `files` | list of strings (paths) | can be empty |
| Description | `summary` | string | never |
| Description | `docComment`, `cargoDescription` | Text | null when none; not both null |
| Text | `text` | string | never empty |
| Text | `place` | Place | never |
| Fact | `name`, `value` | string | never |
| EntryPoint | `interface`, `label`, `pattern` | string | never |
| EntryPoint, Page | `place` | Place | never |
| Page | `label`, `pattern` | string | never |
| Relation | `from`, `to` | string, a stable name | never |
| Relation | `exact` | boolean | never |
| Relation | `found` | list of Found | never empty |
| Found | `fact` | string | never |
| Found | `place` | Place | never |
| Place | `path`; `line` | string; integer from 1 | never; `line` is null for a whole file |
| Span | `path`; `firstLine`, `lastLine` | string; integers from 1 | never |
| NotLookedFor | `text`; `place` | string; Place | never; `place` is null when not about one place |

## Order and form

- The keys of each object are in the order of its listing: `Map` and
  `Part` above; `Place`, `Span` and `Fact` in
  [The parts](/spec/02a-parts.md); `EntryPoint`, `Page`, `Description`,
  `Text`, `Relation`, `Found` and `NotLookedFor` in
  [The content of a part](/spec/02b-part-content.md). Each key is always
  present, also when its value is null or an empty list.
- `parts` is sorted by `name`, `relations` by `from` then `to`. The other
  lists have the order that their section gives. "Byte order" is the order
  of the UTF-8 bytes. Each name in `parent`, `from` and `to` is the name of
  a part in `parts`.
- The encoding is UTF-8 with no byte order mark. The text is indented with
  two spaces for each level, with one key or one item on each line. An
  empty list is `[]`. After `:` there is one space. Each line ends with LF
  (never CR LF), and the document ends with one LF (D69, D72).
- In a string, only `"`, `\` and the control characters U+0000 to U+001F
  are escaped: `\"`, `\\`, `\n`, `\t`, `\r`, `\b`, `\f`, and `\u00XX`
  with lowercase hexadecimal digits for the others. `/` and each other
  character are written as they are.
- Numbers are integers, with no sign, no fraction and no exponent.

## The version field

`format` is `1` in v0. Each change of the shape or of the meaning of the
map data (a new, removed or renamed field, a new value of a closed list, a
new rule of order) adds 1 to `format`. A program that reads map data (for
example the view of the share service, D84) refuses a value of `format`
that it does not know, with a clear message. The committed map is markdown,
so a new `format` does not by itself change the committed map.

## Example

Valid map data: an excerpt of `example-shop`, as if the repository had
only these parts. `notLookedFor` holds the general entries and the Rust
entries for these crates (`shop-store` uses `worker`). The Wrangler file
`crates/shop-api/wrangler.toml` has `name = "shop-api"` and no unread key.

```json
{
  "format": 1,
  "parts": [
    {
      "name": "crate:shop-core",
      "kind": "crate",
      "label": "shop-core",
      "parent": null,
      "outputs": [
        "library"
      ],
      "description": {
        "summary": "The rules of the shop: what an order is and how a price is calculated.",
        "docComment": {
          "text": "The rules of the shop: what an order is and how a price is calculated.\nIt has no knowledge of HTTP or of the database.",
          "place": {
            "path": "crates/shop-core/src/lib.rs",
            "line": 1
          }
        },
        "cargoDescription": null
      },
      "facts": [],
      "tags": [],
      "entryPoints": [],
      "pages": [],
      "code": {
        "path": "crates/shop-core/src/lib.rs",
        "line": null
      },
      "span": null,
      "files": [
        "crates/shop-core/Cargo.toml",
        "crates/shop-core/src/lib.rs"
      ]
    },
    {
      "name": "crate:shop-store",
      "kind": "crate",
      "label": "shop-store",
      "parent": null,
      "outputs": [
        "library"
      ],
      "description": {
        "summary": "Reads and writes orders, products and files.",
        "docComment": {
          "text": "Reads and writes orders, products and files. It is the only crate that\nknows the tables of the database.",
          "place": {
            "path": "crates/shop-store/src/lib.rs",
            "line": 1
          }
        },
        "cargoDescription": {
          "text": "Reads and writes orders, products and files.",
          "place": {
            "path": "crates/shop-store/Cargo.toml",
            "line": 5
          }
        }
      },
      "facts": [],
      "tags": [
        "worker"
      ],
      "entryPoints": [],
      "pages": [],
      "code": {
        "path": "crates/shop-store/src/lib.rs",
        "line": null
      },
      "span": null,
      "files": [
        "crates/shop-store/Cargo.toml",
        "crates/shop-store/src/lib.rs"
      ]
    },
    {
      "name": "d1:shop-production",
      "kind": "d1",
      "label": "shop-production",
      "parent": null,
      "outputs": [],
      "description": null,
      "facts": [
        {
          "name": "binding",
          "value": "DB"
        },
        {
          "name": "database-name",
          "value": "shop-production"
        },
        {
          "name": "environment",
          "value": "staging: shop-staging"
        },
        {
          "name": "worker",
          "value": "shop-api"
        },
        {
          "name": "wrangler-file",
          "value": "crates/shop-api/wrangler.toml"
        }
      ],
      "tags": [],
      "entryPoints": [],
      "pages": [],
      "code": {
        "path": "crates/shop-api/wrangler.toml",
        "line": 9
      },
      "span": null,
      "files": []
    },
    {
      "name": "module:shop-store::orders",
      "kind": "module",
      "label": "orders",
      "parent": "crate:shop-store",
      "outputs": [],
      "description": null,
      "facts": [],
      "tags": [],
      "entryPoints": [],
      "pages": [],
      "code": {
        "path": "crates/shop-store/src/orders.rs",
        "line": null
      },
      "span": null,
      "files": [
        "crates/shop-store/src/orders.rs"
      ]
    }
  ],
  "relations": [
    {
      "from": "crate:shop-store",
      "to": "crate:shop-core",
      "exact": true,
      "found": [
        {
          "fact": "cargo-dependency",
          "place": {
            "path": "crates/shop-store/Cargo.toml",
            "line": 9
          }
        }
      ]
    },
    {
      "from": "module:shop-store::orders",
      "to": "crate:shop-core",
      "exact": false,
      "found": [
        {
          "fact": "use-line",
          "place": {
            "path": "crates/shop-store/src/orders.rs",
            "line": 2
          }
        }
      ]
    },
    {
      "from": "module:shop-store::orders",
      "to": "d1:shop-production",
      "exact": true,
      "found": [
        {
          "fact": "binding",
          "place": {
            "path": "crates/shop-store/src/orders.rs",
            "line": 14
          }
        }
      ]
    }
  ],
  "notLookedFor": [
    {
      "text": "Rust code inside macro calls",
      "place": null
    },
    {
      "text": "Rust relations through a re-export, a glob import or a method call",
      "place": null
    },
    {
      "text": "SQL tables",
      "place": null
    },
    {
      "text": "UTCP entry points",
      "place": null
    },
    {
      "text": "calls over the network",
      "place": null
    },
    {
      "text": "calls through a trait",
      "place": null
    },
    {
      "text": "entry points of frameworks with no pattern",
      "place": null
    },
    {
      "text": "external services and databases outside Cloudflare",
      "place": null
    },
    {
      "text": "routes of worker::Router",
      "place": null
    },
    {
      "text": "tests, examples, benchmarks and build scripts",
      "place": null
    },
    {
      "text": "the difference between a read and a write",
      "place": null
    },
    {
      "text": "which Rust code a cfg condition or a feature turns off",
      "place": null
    }
  ]
}
```

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D69, D72 | Order and form |
| D84 | The version field |
| D118 | The map data (`span`) |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The commands](/spec/10-commands.md)
- [Sharing](/spec/14-sharing.md)
