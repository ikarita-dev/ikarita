---
type: Part
title: "Rails engine gems/members"
description: "The pages of the members"
x-ikarita-format: "1"
---

[Map](../README.md) › Rails engine `gems/members`

# Rails engine `gems/members`

- Kind: Rails engine
- Output: library
- Code: [`gems/members/members.gemspec`](../../../gems/members/members.gemspec)
- Tags: `rails`

## What it does

The `description` in `members.gemspec`: The pages of the members

## Entry points and pages

- REST `ANY /members/*` · [`gems/members/lib/members/engine.rb:3`](../../../gems/members/lib/members/engine.rb#L3)
- REST `GET /voices` · [Ruby file `gems/members/app/controllers/members/voices_controller.rb`](gems-members/app/controllers/members/voices_controller~2erb.md) · [`gems/members/app/controllers/members/voices_controller.rb:4`](../../../gems/members/app/controllers/members/voices_controller.rb#L4)
- Page `members/voices/index.html.erb` · [Ruby file `gems/members/app/controllers/members/voices_controller.rb`](gems-members/app/controllers/members/voices_controller~2erb.md) · [`gems/members/app/views/members/voices/index.html.erb`](../../../gems/members/app/views/members/voices/index.html.erb)

## Uses

None.

## Used by

- [Rails app `.`](@root.md) · exact · package dependency · [`Gemfile:5`](../../../Gemfile#L5)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  ruby_app__gems_members("Rails engine gems/members · library"):::this
  ruby_app___Aroot --> ruby_app__gems_members
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app__gems_members ["Rails engine gems/members · library"]
    ruby_app__gems_members__config["settings config"]
    ruby_app__gems_members__app["folder app"]
    ruby_app__gems_members__lib["folder lib"]
  end
  ruby_app__gems_members__config --> ruby_app__gems_members__app
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `gems/members/config`](gems-members/config.md) · Settings: files `1 .rb`. · uses 1, used by 0
- [folder `gems/members/lib`](gems-members/lib.md) · No description yet. · uses 0, used by 0

### Row 2

- [folder `gems/members/app`](gems-members/app.md) · No description yet. · uses 0, used by 1
