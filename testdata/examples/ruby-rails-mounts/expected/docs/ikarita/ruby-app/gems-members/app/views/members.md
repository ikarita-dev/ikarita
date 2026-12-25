---
type: Part
title: "templates gems/members/app/views/members"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails engine `gems/members`](../../../gems-members.md) › [folder `gems/members/app`](../../app.md) › [templates `gems/members/app/views`](../views.md) › templates `gems/members/app/views/members`

# templates `gems/members/app/views/members`

- Kind: templates
- Code: [`gems/members/app/views/members/`](../../../../../../gems/members/app/views/members/)

## What it does

- Files: `1 .erb`
- Folders: `voices`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `gems/members/app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../../../../gems/members/app/controllers/members/voices_controller.rb#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__app__controllers["Rails controllers controllers"]:::outside
  ruby_app__gems_members__app__views__members["templates members"]:::this
  ruby_app__gems_members__app__controllers --> ruby_app__gems_members__app__views__members
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_members__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__gems_members__app__views__members ["templates members"]
    ruby_app__gems_members__app__views__members__voices["templates voices"]
  end
  ruby_app__gems_members__app__controllers --> ruby_app__gems_members__app__views__members__voices
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `gems/members/app/views/members/voices`](members/voices.md) · Templates: files `1 .erb`. · uses 0, used by 1
