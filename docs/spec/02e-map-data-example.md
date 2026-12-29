---
type: Spec
title: "ikarita v0 spec — the map data: an example"
description: "Gives one complete example of valid map data, an excerpt of example-shop, in the exact byte form of the map data."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T18:51:00+09:00" }
---

This file is the fifth of five files on the model of ikarita v0. It gives
one example of valid map data, byte for byte, in the form of
[The map data](/spec/02c-map-data.md). It specifies no rule of its own.

# Example

The example is an excerpt of `example-shop` (see
[The example repository example-shop](/spec/03f-example-shop.md)), as if
the repository had only these four parts. The texts, the lines and the
stable names are those of `example-shop`, and the committed map of
[The committed map: examples](/spec/09d-committed-map-examples.md) uses
the same texts.

- `notLookedFor` holds the general entries and the Rust entries for these
  crates (`shop-store` uses `worker`).
- The Wrangler file `crates/shop-api/wrangler.toml` has
  `name = "shop-api"` and no unread key.
- The `description` of `shop-store` in its `Cargo.toml` is equal to the
  first sentence of its doc comment.
- The relation `module:shop-store::orders` → `d1:shop-production` has
  `name: "DB"` in `found`; the other facts have `name: null`.

```json
{
  "format": 10,
  "parts": [
    {
      "name": "crate:shop-core",
      "kind": "crate",
      "role": "app",
      "form": "plain",
      "word": "crate",
      "label": "shop-core",
      "parent": null,
      "outputs": [
        "library"
      ],
      "description": {
        "summary": "The rules of the shop: what an order is, how a price is calculated, and when a product is in stock.",
        "descriptionFile": null,
        "docComment": {
          "text": "The rules of the shop: what an order is, how a price is calculated, and\nwhen a product is in stock. It has no knowledge of HTTP or of the database.",
          "place": {
            "path": "crates/shop-core/src/lib.rs",
            "line": 1
          },
          "lastLine": 2
        },
        "manifestDescription": null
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
      "role": "app",
      "form": "plain",
      "word": "crate",
      "label": "shop-store",
      "parent": null,
      "outputs": [
        "library"
      ],
      "description": {
        "summary": "Reads and writes orders, products and files.",
        "descriptionFile": null,
        "docComment": {
          "text": "Reads and writes orders, products and files. It is the only crate that\nknows the tables of the database.",
          "place": {
            "path": "crates/shop-store/src/lib.rs",
            "line": 1
          },
          "lastLine": 2
        },
        "manifestDescription": {
          "text": "Reads and writes orders, products and files.",
          "place": {
            "path": "crates/shop-store/Cargo.toml",
            "line": 5
          },
          "lastLine": 5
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
      "role": "data",
      "form": "plain",
      "word": "D1 database",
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
      "role": "inside",
      "form": "plain",
      "word": "module",
      "label": "orders",
      "parent": "crate:shop-store",
      "outputs": [],
      "description": {
        "summary": "Reads and writes the orders.",
        "descriptionFile": null,
        "docComment": {
          "text": "Reads and writes the orders.",
          "place": {
            "path": "crates/shop-store/src/orders.rs",
            "line": 1
          },
          "lastLine": 1
        },
        "manifestDescription": null
      },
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
          },
          "name": null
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
            "line": 3
          },
          "name": null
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
          },
          "name": "DB"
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
      "text": "UTCP entry points",
      "place": null
    },
    {
      "text": "calls over the network with no fixed address or path in the code",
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
      "text": "outside services and databases that no package of the catalog names",
      "place": null
    },
    {
      "text": "services at an address that the code gives to a function of its own, which sends the request",
      "place": null
    },
    {
      "text": "services that the code reaches by an address from configuration or a variable",
      "place": null
    },
    {
      "text": "tests, examples, benchmarks and build scripts",
      "place": null
    },
    {
      "text": "the path of a request through the code",
      "place": null
    },
    {
      "text": "the tables of a database, and the code that reads or writes them",
      "place": null
    },
    {
      "text": "which Rust code a cfg condition or a feature turns off",
      "place": null
    },
    {
      "text": "worker::Router routes that are not in one chain from Router::new",
      "place": null
    }
  ],
  "leftOut": [],
  "notRead": []
}
```

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D52, D117 | Example (the descriptions of `shop-core` and `shop-store`) |
| D69 | Example (the exact bytes) |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The map data](/spec/02c-map-data.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
