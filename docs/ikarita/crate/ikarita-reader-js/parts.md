---
type: Part
title: "module ikarita-reader-js::parts"
description: "The parts of the reader (19a, \"The Apps\"; 19b, \"Folders and files\", \"Descriptions\"): one App, its folders between the App folder and a kept code file, and each kept code file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::parts`

# module `ikarita-reader-js::parts`

- Kind: module
- Code: [`crates/reader-js/src/parts.rs`](../../../../crates/reader-js/src/parts.rs)

## What it does

> The parts of the reader (19a, "The Apps"; 19b, "Folders and files",
> "Descriptions"): one App, its folders between the App folder and a
> kept code file, and each kept code file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:8`](../../../../crates/reader-js/src/parts.rs#L8)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:11`](../../../../crates/reader-js/src/parts.rs#L11)
- [module `ikarita-reader-js::browser`](browser.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parts.rs:12`](../../../../crates/reader-js/src/parts.rs#L12)
- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:13`](../../../../crates/reader-js/src/parts.rs#L13)
- [module `ikarita-reader-js::doc`](doc.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:14`](../../../../crates/reader-js/src/parts.rs#L14)
- [module `ikarita-reader-js::framework`](framework.md) · approximate · path in the code · [`crates/reader-js/src/parts.rs:182`](../../../../crates/reader-js/src/parts.rs#L182)
- [module `ikarita-reader-js::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:15`](../../../../crates/reader-js/src/parts.rs#L15)
- [module `ikarita-reader-js::leave`](leave.md) · approximate · path in the code · [`crates/reader-js/src/parts.rs:267`](../../../../crates/reader-js/src/parts.rs#L267)
- [module `ikarita-reader-js::nuxt`](nuxt.md) · approximate · path in the code · [`crates/reader-js/src/parts.rs:181`](../../../../crates/reader-js/src/parts.rs#L181)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:16`](../../../../crates/reader-js/src/parts.rs#L16)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/parts.rs:17`](../../../../crates/reader-js/src/parts.rs#L17)
- [module `ikarita-reader-js::word`](word.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:18`](../../../../crates/reader-js/src/parts.rs#L18)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line · [`crates/reader-js/src/facts.rs:20`](../../../../crates/reader-js/src/facts.rs#L20)
- [module `ikarita-reader-js::stays_out`](stays_out.md) · approximate · `use` line · [`crates/reader-js/src/stays_out.rs:10`](../../../../crates/reader-js/src/stays_out.rs#L10)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__apps["module apps"]:::outside
  crate__ikarita_reader_js__child["module child"]:::outside
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__scan["module scan"]:::outside
  subgraph crate__ikarita_reader_js__parts ["module parts"]
    crate__ikarita_reader_js__parts__files["module files"]
  end
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_model
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__child
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__parts__files -.-> crate__ikarita_reader_js__scan
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::parts::files`](parts/files.md) · The helpers of the file parts: the word of a file, the files that a framework owns, and the handlers of a Worker (19b, 22c, 21c, 25a). · uses 5, used by 0
