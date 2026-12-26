---
type: Part
title: "module ikarita-reader-js::scan"
description: "What the reader takes from the list of files before a parse (19a): the files and folders of the tree, each `package.json`, the folders of a crate or a Go module, the Wrangler files and the scripts that each HTML file loads."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::scan`

# module `ikarita-reader-js::scan`

- Kind: module
- Code: [`crates/reader-js/src/scan.rs`](../../../../crates/reader-js/src/scan.rs)

## What it does

> What the reader takes from the list of files before a parse (19a): the
> files and folders of the tree, each `package.json`, the folders of a
> crate or a Go module, the Wrangler files and the scripts that each HTML
> file loads.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-js/src/scan.rs:8`](../../../../crates/reader-js/src/scan.rs#L8)
- [module `ikarita-reader-js::html`](html.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/scan.rs:10`](../../../../crates/reader-js/src/scan.rs#L10)
- [module `ikarita-reader-js::importmap`](importmap.md) · approximate · path in the code · [`crates/reader-js/src/scan.rs:43`](../../../../crates/reader-js/src/scan.rs#L43)
- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/scan.rs:11`](../../../../crates/reader-js/src/scan.rs#L11)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/scan.rs:12`](../../../../crates/reader-js/src/scan.rs#L12)
- [module `ikarita-reader-js::prisma`](prisma.md) · approximate · path in the code · [`crates/reader-js/src/scan.rs:37`](../../../../crates/reader-js/src/scan.rs#L37)
- [module `ikarita-reader-js::vercel`](vercel.md) · approximate · path in the code · [`crates/reader-js/src/scan.rs:40`](../../../../crates/reader-js/src/scan.rs#L40)
- [module `ikarita-reader-js::workers`](workers.md) · approximate · `use` line · [`crates/reader-js/src/scan.rs:13`](../../../../crates/reader-js/src/scan.rs#L13)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::alias`](alias.md) · approximate · `use` line · [`crates/reader-js/src/alias.rs:10`](../../../../crates/reader-js/src/alias.rs#L10)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line · [`crates/reader-js/src/apps.rs:13`](../../../../crates/reader-js/src/apps.rs#L13)
- [module `ikarita-reader-js::browser`](browser.md) · approximate · `use` line · [`crates/reader-js/src/browser.rs:26`](../../../../crates/reader-js/src/browser.rs#L26)
- [module `ikarita-reader-js::calls`](calls.md) · approximate · `use` line · [`crates/reader-js/src/calls.rs:17`](../../../../crates/reader-js/src/calls.rs#L17)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line · [`crates/reader-js/src/facts.rs:23`](../../../../crates/reader-js/src/facts.rs#L23)
- [module `ikarita-reader-js::host`](host.md) · approximate · `use` line · [`crates/reader-js/src/host.rs:2`](../../../../crates/reader-js/src/host.rs#L2)
- [module `ikarita-reader-js::keep`](keep.md) · approximate · `use` line · [`crates/reader-js/src/keep.rs:14`](../../../../crates/reader-js/src/keep.rs#L14)
- [module `ikarita-reader-js::loose`](loose.md) · approximate · `use` line · [`crates/reader-js/src/loose.rs:13`](../../../../crates/reader-js/src/loose.rs#L13)
- [module `ikarita-reader-js::nuxt`](nuxt.md) · approximate · `use` line · [`crates/reader-js/src/nuxt.rs:7`](../../../../crates/reader-js/src/nuxt.rs#L7)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line · [`crates/reader-js/src/packages.rs:20`](../../../../crates/reader-js/src/packages.rs#L20)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/parts.rs:17`](../../../../crates/reader-js/src/parts.rs#L17)
- [module `ikarita-reader-js::reads`](reads.md) · approximate · `use` line · [`crates/reader-js/src/reads.rs:15`](../../../../crates/reader-js/src/reads.rs#L15)
- [module `ikarita-reader-js::request`](request.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-js/src/request.rs:19`](../../../../crates/reader-js/src/request.rs#L19)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-js/src/resolve.rs:11`](../../../../crates/reader-js/src/resolve.rs#L11)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:16`](../../../../crates/reader-js/src/run.rs#L16)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · `use` line · [`crates/reader-js/src/sign_in.rs:16`](../../../../crates/reader-js/src/sign_in.rs#L16)
- [module `ikarita-reader-js::stays_out`](stays_out.md) · approximate · `use` line · [`crates/reader-js/src/stays_out.rs:12`](../../../../crates/reader-js/src/stays_out.rs#L12)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line · [`crates/reader-js/src/tsconfig.rs:14`](../../../../crates/reader-js/src/tsconfig.rs#L14)
- [module `ikarita-reader-js::vercel`](vercel.md) · approximate · `use` line · [`crates/reader-js/src/vercel.rs:18`](../../../../crates/reader-js/src/vercel.rs#L18)
- [module `ikarita-reader-js::word`](word.md) · approximate · `use` line · [`crates/reader-js/src/word.rs:12`](../../../../crates/reader-js/src/word.rs#L12)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
