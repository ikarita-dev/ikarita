---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `shop`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/tax_table.rb`](../../../../lib/tax_table.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](app.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../app/models/order.rb#L10)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]
  ruby_app___Aroot__lib["folder lib"]:::this
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::outside
  subgraph ruby_app___Aroot__lib ["folder lib"]
    ruby_app___Aroot__lib__tax_Utable_T2erb["Ruby file tax_table.rb"]
  end
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib__tax_Utable_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `lib/tax_table.rb`](lib/tax_table~2erb.md) · The tax rate of each country. · uses 0, used by 1
