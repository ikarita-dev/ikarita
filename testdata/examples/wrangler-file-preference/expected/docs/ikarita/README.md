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

- SQL tables
- UTCP entry points
- Wrangler files that a different Wrangler file in the same folder replaces
  - [`workers/site/wrangler.jsonc`](../../workers/site/wrangler.jsonc)
  - [`workers/site/wrangler.toml`](../../workers/site/wrangler.toml)
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

0 of 0 parts have no description in the code.

The description of a part is its doc comment in the code.

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  data_store__kv__Ppages[("KV namespace PAGES")]
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [KV namespace `PAGES`](data-store/kv-+pages.md) · KV namespace: binding `PAGES`. · uses 0, used by 0
