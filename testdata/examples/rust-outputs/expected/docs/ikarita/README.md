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
- whether a Tauri command is registered
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Descriptions

5 of 14 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [binary `crates/out-desktop/src/main.rs`](crate/out-desktop/binary-out-desktop.md) · [`crates/out-desktop/src/main.rs`](../../crates/out-desktop/src/main.rs)
- [binary `crates/out-lib-and-bin/src/main.rs`](crate/out-lib-and-bin/binary-out-lib-and-bin.md) · [`crates/out-lib-and-bin/src/main.rs`](../../crates/out-lib-and-bin/src/main.rs)
- [binary `crates/out-worker-and-bin/src/main.rs`](crate/out-worker-and-bin/binary-out-worker-and-bin.md) · [`crates/out-worker-and-bin/src/main.rs`](../../crates/out-worker-and-bin/src/main.rs)
- [binary `crates/out-worker-and-desktop/src/main.rs`](crate/out-worker-and-desktop/binary-out-worker-and-desktop.md) · [`crates/out-worker-and-desktop/src/main.rs`](../../crates/out-worker-and-desktop/src/main.rs)
- [crate `out-binary`](crate/out-binary.md) · [`crates/out-binary/src/main.rs`](../../crates/out-binary/src/main.rs)

## The top of the repository

The top of the repository has 10 parts and 0 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [crate `out-binary`](crate/out-binary.md) · binary · No description yet. · uses 0, used by 0
- [crate `out-cdylib-only`](crate/out-cdylib-only.md) · library · A cdylib with no Worker. · uses 0, used by 0
- [crate `out-desktop`](crate/out-desktop.md) · desktop app · A desktop app. · uses 0, used by 0
- [crate `out-lib-and-bin`](crate/out-lib-and-bin.md) · library, binary · A library and a binary. · uses 0, used by 0
- [crate `out-library`](crate/out-library.md) · library · A library only. · uses 0, used by 0
- [crate `out-tauri-plugin`](crate/out-tauri-plugin.md) · library · A Tauri plugin with no binary. · uses 0, used by 0

### Row 2

- [crate `out-worker`](crate/out-worker.md) · Worker · A Worker. · uses 0, used by 0
- [crate `out-worker-and-bin`](crate/out-worker-and-bin.md) · binary, Worker · A Worker with a binary. · uses 0, used by 0
- [crate `out-worker-and-desktop`](crate/out-worker-and-desktop.md) · Worker, desktop app · A Worker and a desktop app. · uses 0, used by 0
- [crate `out-worker-no-cdylib`](crate/out-worker-no-cdylib.md) · library · A Worker dependency with no cdylib. · uses 0, used by 0
