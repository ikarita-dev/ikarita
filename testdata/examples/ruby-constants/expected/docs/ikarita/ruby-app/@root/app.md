---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/helpers/application_helper.rb`](../../../../app/helpers/application_helper.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__helpers["view helpers helpers"]
    ruby_app___Aroot__app__models["Rails models models"]
    ruby_app___Aroot__app__services["folder services"]
  end
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [view helpers `app/helpers`](app/helpers.md) · No description in the code. · uses 0, used by 0
- [folder `app/services`](app/services.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 0, used by 1
