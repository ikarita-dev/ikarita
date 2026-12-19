---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/channels/application_cable/channel.rb`](../../../../app/channels/application_cable/channel.rb)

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

This part has 4 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__javascript["browser code javascript"]
    ruby_app___Aroot__app__channels["Rails channels channels"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [browser code `app/javascript`](app/javascript.md) · No description in the code. · uses 0, used by 0
- [Rails channels `app/channels`](app/channels.md) · No description in the code. · uses 0, used by 0
- [Rails controllers `app/controllers`](app/controllers.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 0, used by 1
