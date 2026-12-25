---
type: Part
title: "templates gems/members/app/views"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `gems/members`](../../gems-members.md) › [folder `gems/members/app`](../app.md) › templates `gems/members/app/views`

# templates `gems/members/app/views`

- Kind: templates
- Code: [`gems/members/app/views/`](../../../../../gems/members/app/views/)

## What it does

- Files: `1 .erb`
- Folders: `members`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `gems/members/app/controllers`](controllers.md) · exact · 1 relation of a part inside · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__app__controllers["Rails controllers controllers"]
  ruby_app__gems_members__app__views["templates views"]:::this
  ruby_app__gems_members__app__controllers --> ruby_app__gems_members__app__views
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_members__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__gems_members__app__views ["templates views"]
    ruby_app__gems_members__app__views__members["templates members"]
  end
  ruby_app__gems_members__app__controllers --> ruby_app__gems_members__app__views__members
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `gems/members/app/views/members`](views/members.md) · Templates: files `1 .erb`. · uses 0, used by 1
