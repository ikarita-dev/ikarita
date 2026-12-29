---
type: Spec
title: "ikarita spec 38a — the change stands out in the view Change"
description: "A draft, not built: in the view Change, the boxes that did not change and that use no changed part become quiet, at their place. What the reader sees, what stays, the bytes of page code that it needs and where they come from, what it does not solve, and the tests."
tags: [ikarita, spec, change, view]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T15:35:55+09:00" }
---

This is the draft of step B, I43 in [the initiatives](/initiatives.md). No code exists. It waits for a yes.

# The problem

The view Change marks the changed boxes with a colour. All other boxes stay as strong as before, so
the reader must look for the marks. In the map of this repository, compared with `0.1.0-alpha.53`,
7 of 24 boxes have a mark. The page of the local server already makes the other boxes quiet when a
person selects one commit ([36a](/spec/36a-where-and-why.md)). The complete change does not have this,
and it is what the link in a pull request opens ([37a](/spec/37a-pull-request-comment.md)).

# What the reader sees

- In the view Change, each box with no mark is quiet: the strength 0.4, the same as in the view Impact.
- Strong are the boxes that are new, changed, changed inside or removed, and those that may be affected:
  they directly use a changed part, or they are a data store that a changed part uses.
- No box moves and no box goes away. The map follows the folder tree, and a person still sees where the
  change is.
- A quiet box is complete again under the pointer, with the focus, and when it is selected. Its card
  does not change.
- An open folder keeps its strength, because its rows can have a mark. Each row follows the rule by itself.
- With no mark in the picture (nothing to compare, or no change here), nothing is quiet.
- It is always on, with no button. The view Structure shows all boxes with the same strength.
- The legend says it in the line that it has: `a part or a relation that did not change: quieter, or
  hidden in a picture with many lines`.

# What was not chosen

- **Hide the other boxes, or draw a new small picture.** The boxes would move or go away. This breaks
  the rule of the folder tree, and the reader does not know where the change is in the app.
- **A button "Show only the change".** The reader must find it and choose, the address needs a new key,
  and it needs more bytes.

# The bytes

The limit of the style and the script of a page is 224 000 bytes. The local page in a file with the
button `Share` has 223 955, so 45 are free. The numbers below are counted on the text of the files, and
not on a built page.

| What it needs | Bytes |
| --- | --- |
| `paint.js`: a box with no mark is quiet | 105 |
| `marks.css`: complete again under the pointer or selected | 39 |
| `legend.js`: the words | 10 |
| **Together** | **154** |

| Shorter code, with the same function | Bytes |
| --- | --- |
| `paint.js`, `signPoint`: one search in place of a loop and a second return | −50 |
| `paint.js`, `paintImpact`: the box of the open part is left out one time, not twice | −49 |
| `paint.js`: the class of a line comes from the word of its change | −27 |
| `paint.js` and `marks.js`: `stale: false`, which nobody needs | −36 |
| **Together** | **−162** |

So the page becomes 8 bytes smaller, and no limit moves. The files of the phone do not change. The data
does not change.

# What it does not solve

- When most parts changed, most boxes stay strong. Compared with `0.1.0-alpha.51`, 20 of 24 boxes have a
  mark.
- A change deep in a folder shows only as `~ changed inside` until the person opens the folder. The walk
  through the change (step C, I44) is for this.
- It works for each language and each host, because it reads only the marks. Its quality is that of the
  relations: when the map does not see that a part uses a changed one, that part is quiet. The page
  already says what the map did not look for.

# The tests

- In the view Change, each box with no mark is quiet, and no marked box is. No box moves: the places
  are the same as in the view Structure for the same picture.
- With nothing to compare, no box is quiet.
- A quiet box is complete with the focus and when it is selected.
- With a selected commit, and with a followed address, the picture is the same as before.
- The four existing size tests, the three browsers, ink and paper, 390 and 1440 px, and the time of the
  first picture.
