---
type: Part
title: "crate reach"
description: "A program that reaches services over the network."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `reach`

# crate `reach`

- Kind: crate
- Output: binary
- Code: [`src/main.rs`](../../../src/main.rs)
- Tags: `reqwest`, `worker`

## What it does

The `description` in `Cargo.toml`: A program that reaches services over the network.

The doc comment:

> A program that reaches services over the network.

## Entry points and pages

None.

## Uses

- [AI service `OpenAI`](../outside-service/service-openai.md) · approximate · 1 relation of a part inside · [`src/ai.rs:4`](../../../src/ai.rs#L4)
- [chat service `Slack`](../outside-service/service-slack.md) · approximate · 1 relation of a part inside · [`src/edge.rs:8`](../../../src/edge.rs#L8)
- [chat service `Telegram`](../outside-service/service-telegram.md) · approximate · 1 relation of a part inside · [`src/edge.rs:4`](../../../src/edge.rs#L4)
- [email service `ZeptoMail`](../outside-service/service-zeptomail.md) · approximate · 1 relation of a part inside · [`src/mail.rs:3`](../../../src/mail.rs#L3)
- [web address `api.agify.io`](../outside-service/web-address-agify.io.md) · approximate · 1 relation of a part inside · [`src/age.rs:17`](../../../src/age.rs#L17)
- [web address `api.nasa.gov`](../outside-service/web-address-nasa.gov.md) · approximate · 1 relation of a part inside · [`src/space.rs:1`](../../../src/space.rs#L1)
- [web address `api.zippopotam.us`](../outside-service/web-address-zippopotam.us.md) · approximate · 1 relation of a part inside · [`src/zip.rs:2`](../../../src/zip.rs#L2)

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 7 related parts outside and 7 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `reach::age`](reach/age.md) · No description in the code. · uses 1, used by 0
- [module `reach::ai`](reach/ai.md) · No description in the code. · uses 1, used by 0
- [module `reach::card`](reach/card.md) · No description in the code. · uses 0, used by 0
- [module `reach::edge`](reach/edge.md) · No description in the code. · uses 2, used by 0
- [module `reach::mail`](reach/mail.md) · No description in the code. · uses 1, used by 0
- [module `reach::space`](reach/space.md) · No description in the code. · uses 1, used by 0

### Row 2

- [module `reach::zip`](reach/zip.md) · No description in the code. · uses 1, used by 0
