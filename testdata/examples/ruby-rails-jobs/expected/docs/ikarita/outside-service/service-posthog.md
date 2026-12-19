---
type: Part
title: "analytics service PostHog"
description: "Analytics service."
x-ikarita-format: "1"
---

[Map](../README.md) › analytics service `PostHog`

# analytics service `PostHog`

- Kind: analytics service
- Role: outside service
- Code: [`config/importmap.rb:6`](../../../config/importmap.rb#L6)

## Used for

`. › app › javascript ›`

- [JavaScript file `app/javascript/application.js`](../ruby-app/@root/app/javascript/application~2ejs.md): The entry of the browser code. Package `posthog-js`.

## What it does

- Package: `posthog-js 1.200.0 in config/importmap.rb`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Rails app `.`](../ruby-app/@root.md) · exact · package `posthog-js`, and 1 relation of a part inside · [`config/importmap.rb:6`](../../../config/importmap.rb#L6)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  outside_service__service_posthog[/"analytics service PostHog"/]:::this
  ruby_app___Aroot --> outside_service__service_posthog
  classDef this stroke-width:3px
```
