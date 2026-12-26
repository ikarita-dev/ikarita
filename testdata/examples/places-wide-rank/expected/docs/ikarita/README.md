---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux
- which Rust code a cfg condition or a feature turns off

## Descriptions

0 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 8 parts and 0 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `sheet-a`](crate/sheet-a.md) · library · Reads the first sheet. · uses 0, used by 0
- [crate `sheet-b`](crate/sheet-b.md) · library · Reads the second sheet. · uses 0, used by 0
- [crate `sheet-c`](crate/sheet-c.md) · library · Reads the third sheet. · uses 0, used by 0
- [crate `sheet-d`](crate/sheet-d.md) · library · Reads the fourth sheet. · uses 0, used by 0
- [crate `sheet-e`](crate/sheet-e.md) · library · Reads the fifth sheet. · uses 0, used by 0
- [crate `sheet-f`](crate/sheet-f.md) · library · Reads the sixth sheet. · uses 0, used by 0

### Row 2

- [crate `sheet-g`](crate/sheet-g.md) · library · Reads the seventh sheet. · uses 0, used by 0
- [crate `sheet-h`](crate/sheet-h.md) · library · Reads the eighth sheet. · uses 0, used by 0
