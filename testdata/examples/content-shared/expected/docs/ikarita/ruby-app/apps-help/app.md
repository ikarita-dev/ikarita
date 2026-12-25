---
type: Part
title: "folder apps/help/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `apps/help`](../apps-help.md) › folder `apps/help/app`

# folder `apps/help/app`

- Kind: folder
- Code: [`apps/help/app/controllers/faqs_controller.rb`](../../../../apps/help/app/controllers/faqs_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /faqs` · [Ruby file `apps/help/app/controllers/faqs_controller.rb`](app/controllers/faqs_controller~2erb.md) · [`apps/help/app/controllers/faqs_controller.rb:3`](../../../../apps/help/app/controllers/faqs_controller.rb#L3)

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`apps/help/app/models/faq.rb:4`](../../../../apps/help/app/models/faq.rb#L4)

## Used by

- [settings `apps/help/config`](config.md) · exact · 1 relation of a part inside · [`apps/help/config/routes.rb:2`](../../../../apps/help/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]
  data_store__content_folder_content[("content folder content")]:::outside
  ruby_app__apps_help__app["folder app"]:::this
  ruby_app__apps_help__config --> ruby_app__apps_help__app
  ruby_app__apps_help__app -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]:::outside
  data_store__content_folder_content[("content folder content")]:::outside
  subgraph ruby_app__apps_help__app ["folder app"]
    ruby_app__apps_help__app__controllers["Rails controllers controllers"]
    ruby_app__apps_help__app__models["Rails models models"]
  end
  ruby_app__apps_help__config --> ruby_app__apps_help__app__controllers
  ruby_app__apps_help__app__controllers -.-> ruby_app__apps_help__app__models
  ruby_app__apps_help__app__models -.-> data_store__content_folder_content
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `apps/help/app/controllers`](app/controllers.md) · No description yet. · uses 1, used by 1

### Row 2

- [Rails models `apps/help/app/models`](app/models.md) · No description yet. · uses 1, used by 1
