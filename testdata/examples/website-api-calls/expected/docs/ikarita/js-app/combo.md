---
type: Part
title: "Worker combo"
description: "A website and its Worker in one package."
x-ikarita-format: "1"
---

[Map](../README.md) › Worker `combo`

# Worker `combo`

- Kind: Worker
- Output: website
- Code: [`combo/package.json`](../../../combo/package.json)
- Tags: `vite`

## What it does

The `description` in `package.json`: A website and its Worker in one package.

Not on the map: 1 configuration file.

## Entry points and pages

- Worker `fetch` · [TypeScript file `combo/worker/index.ts`](combo/worker/index~2ets.md) · [`combo/worker/index.ts:2`](../../../combo/worker/index.ts#L2)
- Page `index.html` · [`combo/index.html`](../../../combo/index.html)

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph js_app__combo ["Worker combo · website"]
    js_app__combo__src["folder src"]
    js_app__combo__worker["folder worker"]
  end
  js_app__combo__src -.-> js_app__combo__worker
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `combo/src`](combo/src.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `combo/worker`](combo/worker.md) · No description in the code. · uses 0, used by 1
