---
type: Research
title: "Mockup: the main idea of an app at first sight"
description: "A mockup with six ideas from a README picture, drawn for the public FastAPI app msgboard: the callers, the steps of one address in their order, the storage of the uploads, work in the background, and the words of the author. Nothing is decided."
tags: [ikarita, research, mockup, view]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T17:13:23+09:00" }
---

# Mockup: the main idea of an app at first sight

The ideas are in [issue 26](https://github.com/ikarita-dev/ikarita/issues/26). They are for a later discussion.
An agent drew this mockup by hand: ikarita does not make it. The files, the tables and the line
numbers are from the code of msgboard. The page to click is [index.html](map-mockup/index.html).

![The first picture](map-mockup/first-picture.png)

![One address, with its steps in their order](map-mockup/one-address.png)

## What the code gives, and what it does not give

- The code gives the order of the calls, the tables of each call, the places where a request can stop, the first
  sentence of a file or a function, and the status of the answer.
- Some sentences of the mockup are from a person, for example "It looks in messages for the same request". ikarita
  uses no LLM, so it can say only "It reads messages".
- "The main write" needs a rule. The mockup takes the first new row that has no condition before it.
