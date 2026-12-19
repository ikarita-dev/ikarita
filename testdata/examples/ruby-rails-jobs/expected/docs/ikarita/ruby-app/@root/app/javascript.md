---
type: Part
title: "browser code app/javascript"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › browser code `app/javascript`

# browser code `app/javascript`

- Kind: browser code
- Code: [`app/javascript/application.js`](../../../../../app/javascript/application.js)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Rails controllers `app/controllers`](controllers.md) · approximate · 2 relations of parts inside · [`app/javascript/controllers/reading_controller.js:4`](../../../../../app/javascript/controllers/reading_controller.js#L4)
- [analytics service `PostHog`](../../../outside-service/service-posthog.md) · exact · 1 relation of a part inside · [`app/javascript/application.js:3`](../../../../../app/javascript/application.js#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__javascript["browser code javascript"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  ruby_app___Aroot__app__javascript -.-> ruby_app___Aroot__app__controllers
  ruby_app___Aroot__app__javascript --> outside_service__service_posthog
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 2 related parts outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  outside_service__service_posthog[/"analytics service PostHog"/]:::outside
  subgraph ruby_app___Aroot__app__javascript ["browser code javascript"]
    ruby_app___Aroot__app__javascript__application_T2ejs["JavaScript file application.js"]
    ruby_app___Aroot__app__javascript__controllers["folder controllers"]
  end
  ruby_app___Aroot__app__javascript__application_T2ejs --> ruby_app___Aroot__app__javascript__controllers
  ruby_app___Aroot__app__javascript__application_T2ejs --> outside_service__service_posthog
  ruby_app___Aroot__app__javascript__controllers -.-> ruby_app___Aroot__app__controllers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [JavaScript file `app/javascript/application.js`](javascript/application~2ejs.md) · The entry of the browser code. · uses 2, used by 0

### Row 2

- [folder `app/javascript/controllers`](javascript/controllers.md) · Registers the Stimulus controllers. · uses 1, used by 1
