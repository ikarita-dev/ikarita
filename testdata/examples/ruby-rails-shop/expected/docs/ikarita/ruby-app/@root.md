---
type: Part
title: "Rails app ."
description: "The shop: orders, payments and receipts for small sellers."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `@hotwired/stimulus`, `jsbundling-rails`, `pg`, `rails`, `sidekiq`, `stimulus-rails`, `turbo-rails`
- Module: `Shop`

## What it does

> The shop: orders, payments and receipts for small sellers.

Not on the map: 1 test, 2 scripts, 2 configuration files, 1 packaging file.

## Entry points and pages

None.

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
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__app["folder app"]
    ruby_app___Aroot__lib["folder lib"]
  end
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description in the code. · uses 0, used by 1
