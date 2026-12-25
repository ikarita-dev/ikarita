---
type: Part
title: "folder gems/members/lib/members"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `gems/members`](../../gems-members.md) › [folder `gems/members/lib`](../lib.md) › folder `gems/members/lib/members`

# folder `gems/members/lib/members`

- Kind: folder
- Code: [`gems/members/lib/members/engine.rb`](../../../../../gems/members/lib/members/engine.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Ruby file `gems/members/lib/members.rb`](members~2erb.md) · approximate · 1 relation of a part inside · [`gems/members/lib/members/engine.rb:4`](../../../../../gems/members/lib/members/engine.rb#L4)

## Used by

- [Ruby file `gems/members/lib/members.rb`](members~2erb.md) · exact · 1 relation of a part inside · [`gems/members/lib/members.rb:1`](../../../../../gems/members/lib/members.rb#L1)

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__lib__members_T2erb["Ruby file members.rb"]
  ruby_app__gems_members__lib__members["folder members"]:::this
  ruby_app__gems_members__lib__members_T2erb --> ruby_app__gems_members__lib__members
  ruby_app__gems_members__lib__members -.-> ruby_app__gems_members__lib__members_T2erb
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__gems_members__lib__members_T2erb["Ruby file members.rb"]:::outside
  subgraph ruby_app__gems_members__lib__members ["folder members"]
    ruby_app__gems_members__lib__members__engine_T2erb["Ruby file engine.rb"]
  end
  ruby_app__gems_members__lib__members_T2erb --> ruby_app__gems_members__lib__members__engine_T2erb
  ruby_app__gems_members__lib__members__engine_T2erb -.-> ruby_app__gems_members__lib__members_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `gems/members/lib/members/engine.rb`](members/engine~2erb.md) · The pages of the members, for the app that mounts them. · uses 1, used by 1
