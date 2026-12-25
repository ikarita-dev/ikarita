---
type: Part
title: "Rails models app/models"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails models `app/models`

# Rails models `app/models`

- Kind: Rails models
- Code: [`app/models/faq.rb`](../../../../../app/models/faq.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/models/faq.rb:6`](../../../../../app/models/faq.rb#L6)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/faqs_controller.rb:4`](../../../../../app/controllers/faqs_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__models["Rails models models"]:::this
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models
  ruby_app___Aroot__app__models -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app___Aroot__app__models ["Rails models models"]
    ruby_app___Aroot__app__models__faq_T2erb["Ruby file faq.rb"]
    ruby_app___Aroot__app__models__setting_T2erb["Ruby file setting.rb"]
  end
  ruby_app___Aroot__app__models__faq_T2erb -.-> data_store__content_folder_content
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__models__faq_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/models/faq.rb`](models/faq~2erb.md) · One question with its answer, from the content folder. · uses 1, used by 1
- [Ruby file `app/models/setting.rb`](models/setting~2erb.md) · The settings of the app: a file of the configuration, no content. · uses 0, used by 0
