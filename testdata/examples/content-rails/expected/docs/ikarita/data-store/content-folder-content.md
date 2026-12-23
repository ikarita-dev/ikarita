---
type: Part
title: "content folder content"
description: "Content folder: files `1 .yml`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`. › app › models ›`

- [Ruby file `app/models/faq.rb`](../ruby-app/@root/app/models/faq~2erb.md): One question with its answer, from the content folder. Reads `content`.

## What it does

- Files: `1 .yml`
- Shown at (approximate): `GET /faqs`

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · approximate · reads `content`, 1 relation of a part inside · [`app/models/faq.rb:6`](../../../app/models/faq.rb#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  ruby_app___Aroot("Rails app . · website")
  ruby_app___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
