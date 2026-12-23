---
type: Part
title: "folder app"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/controllers/faqs_controller.rb`](../../../../app/controllers/faqs_controller.rb)

## What it does

No description in the code.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `app/controllers/faqs_controller.rb`](app/controllers/faqs_controller~2erb.md) · [`app/controllers/faqs_controller.rb:3`](../../../../app/controllers/faqs_controller.rb#L3)

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/models/faq.rb:6`](../../../../app/models/faq.rb#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app___Aroot__app["folder app"]:::this
  ruby_app___Aroot__app -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  subgraph ruby_app___Aroot__app ["folder app"]
    ruby_app___Aroot__app__controllers["Rails controllers controllers"]
    ruby_app___Aroot__app__models["Rails models models"]
  end
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `app/controllers`](app/controllers.md) · No description in the code. · uses 1, used by 0

### Row 2

- [Rails models `app/models`](app/models.md) · No description in the code. · uses 1, used by 1
