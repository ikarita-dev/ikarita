---
type: Part
title: "Node.js program guide"
description: "The guide of each town, as a small web server."
x-ikarita-format: "1"
---

[Map](../README.md) › Node.js program `guide`

# Node.js program `guide`

- Kind: Node.js program
- Code: [`guide/package.json`](../../../guide/package.json)

## What it does

> The guide of each town, as a small web server.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Laravel app `travel`](../php-app/travel.md) · approximate · 1 relation of a part inside · [`travel/app/Services/Weather.php:22`](../../../travel/app/Services/Weather.php#L22)

## Neighbours

```mermaid
flowchart TB
  js_app__guide("Node.js program guide"):::this
  php_app__travel("Laravel app travel · website")
  php_app__travel -.-> js_app__guide
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph js_app__guide ["Node.js program guide"]
    js_app__guide__server_T2ejs["JavaScript file server.js"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `guide/server.js`](guide/server~2ejs.md) · The guide of each town, as a small web server. · uses 0, used by 0
