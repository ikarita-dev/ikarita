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
- Code: [`web/src/track.ts:2`](../../../web/src/track.ts#L2)

## Used for

`web › src ›`

- [TypeScript file `web/src/track.ts`](../js-app/web/src/track~2ets.md): Counts the visits of the shop. Package `posthog-js`.

## What it does

- Package: `posthog-js ^1.150.0 in web/package.json`

## Not known from the code

- Whether a key of this service is set in production. The map reads the names of variables, never their values.
- Why the app needs this service, beyond what the descriptions of its users say.
- What the app does when this service fails or has no key, and which other service can do the same job.
- How important this service is for the people who use the app.

## Uses

None.

## Used by

- [Vite website `web`](../js-app/web.md) · exact · 1 relation of a part inside · [`web/src/track.ts:2`](../../../web/src/track.ts#L2)

## Neighbours

```mermaid
flowchart TB
  js_app__web("Vite website web")
  outside_service__service_posthog[/"analytics service PostHog"/]:::this
  js_app__web --> outside_service__service_posthog
  classDef this stroke-width:3px
```
