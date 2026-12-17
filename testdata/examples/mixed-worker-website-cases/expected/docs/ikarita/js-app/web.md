---
type: Part
title: "website web"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › website `web`

# website `web`

- Kind: website
- Output: website
- Code: [`web/index.html`](../../../web/index.html)

## What it does

No description in the code.

## Entry points and pages

- Page `index.html` · [`web/index.html`](../../../web/index.html)

## Uses

None at this level.

## Used by

- [crate `plain-worker`](../crate/plain-worker.md) · exact · serves `../web` · [`worker/wrangler.toml:4`](../../../worker/wrangler.toml#L4)

## Neighbours

```mermaid
flowchart TB
  crate__plain_worker("crate plain-worker · Worker")
  js_app__web("website web · website"):::this
  crate__plain_worker --> js_app__web
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__web ["website web · website"]
    js_app__web__app_T2ejs["JavaScript file app.js"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `web/app.js`](web/app~2ejs.md) · No description in the code. · uses 0, used by 0
