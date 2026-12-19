---
type: Part
title: "module ikarita-reader-js::browser"
description: "The browser code of an App of another reader (27a, \"One box for a Rails app\"; D423)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::browser`

# module `ikarita-reader-js::browser`

- Kind: module
- Code: [`crates/reader-js/src/browser.rs`](../../../../crates/reader-js/src/browser.rs)

## What it does

> The browser code of an App of another reader (27a, "One box for a
> Rails app"; D423). Two Apps only build the code that a different App
> runs, and the core puts their parts inside it:
>
> - a `package.json` whose scripts only build and test, for example
>   `esbuild app/javascript/*.*` or `bin/rails tailwindcss:build`, with no
>   `main`, `module`, `browser`, `exports` or `bin`, no framework, no
>   `index.html`, no Wrangler file and no other package that names it;
> - the folder `app/javascript` of a folder with `config/importmap.rb`
>   (importmap of Rails), with no package.
>
> A `package.json` with a script that starts its own program, for example
> `node server.js`, stays its own App.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/browser.rs:15`](../../../../crates/reader-js/src/browser.rs#L15)
- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-js/src/browser.rs:16`](../../../../crates/reader-js/src/browser.rs#L16)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/browser.rs:17`](../../../../crates/reader-js/src/browser.rs#L17)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/browser.rs:18`](../../../../crates/reader-js/src/browser.rs#L18)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::apps`](apps.md) · approximate · path in the code · [`crates/reader-js/src/apps.rs:243`](../../../../crates/reader-js/src/apps.rs#L243)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · path in the code · [`crates/reader-js/src/facts.rs:98`](../../../../crates/reader-js/src/facts.rs#L98)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts.rs:12`](../../../../crates/reader-js/src/parts.rs#L12)
- [module `ikarita-reader-js::word`](word.md) · approximate · path in the code · [`crates/reader-js/src/word.rs:150`](../../../../crates/reader-js/src/word.rs#L150)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__browser["module browser"]:::this
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__manifest["module manifest"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__word["module word"]
  crate__ikarita_reader_js__apps -.-> crate__ikarita_reader_js__browser
  crate__ikarita_reader_js__browser -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__browser -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__browser -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__browser -.-> crate__ikarita_reader_js__scan
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__browser
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__browser
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__browser
  classDef this stroke-width:3px
```
