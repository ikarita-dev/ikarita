---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/application_controller.rb`](../../../../app/controllers/application_controller.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `lib`](lib.md) · approximate · 1 relation of a part inside · [`app/models/order.rb:10`](../../../../app/models/order.rb#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::this
  ruby_app___Aroot__lib["folder lib"]
  ruby_app___Aroot__app -.-> ruby_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 1 related part outside and 5 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__lib["folder lib"]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__controllers["folder controllers"]
    ruby_app___Aroot__app__jobs["folder jobs"]
    ruby_app___Aroot__app__models["folder models"]
    ruby_app___Aroot__app__services["folder services"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__services
  ruby_app___Aroot__app__models -.-> ruby_app___Aroot__lib
  ruby_app___Aroot__app__services -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/controllers`](app/controllers.md) · No description in the code. · uses 3, used by 0

### Row 2

- [folder `app/jobs`](app/jobs.md) · No description in the code. · uses 0, used by 1
- [folder `app/models`](app/models.md) · No description in the code. · uses 1, used by 2
- [folder `app/services`](app/services.md) · No description in the code. · uses 1, used by 1
