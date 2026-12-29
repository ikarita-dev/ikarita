---
type: Spec
title: "ikarita spec 38a — the change stands out in the view Change"
description: "In the view Change, the boxes that did not change and that use no changed part are quiet, at their place. What the reader sees, how strong a quiet box is, the bytes of page code that it needs, what it does not solve, and the tests."
tags: [ikarita, spec, change, view]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T15:47:00+09:00" }
---

This is step B, I43 in [the initiatives](/initiatives.md) (D1125, D1126).

# The problem

The view Change marks the changed boxes with a colour. All other boxes were as strong as before, so
the reader had to look for the marks. In the map of this repository, compared with `0.1.0-alpha.53`,
7 of 24 boxes have a mark. The page of the local server already makes the other boxes quiet when a
person selects one commit ([36a](/spec/36a-where-and-why.md)). The complete change did not have this,
and it is what the link in a pull request opens ([37a](/spec/37a-pull-request-comment.md)).

# What the reader sees

- In the view Change, each box with no mark is quiet: the strength 0.6.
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

# How strong a quiet box is

A person must still read the name of a quiet box, to find the way to the change. In ink, on four maps
at 1440 and 390 px, 0.4 was too weak for the small words. The contrast of the name of a quiet folder:

| Strength | The name | The small words |
| --- | --- | --- |
| 0.4 | 2.4 | 2.0 |
| 0.5 | 3.0 | 2.4 |
| **0.6** | **3.8** | **2.9** |

The view Impact keeps its 0.4 (D145). The two are different, because in the view Impact the person
chose one part and asks only about it. In the view Change the person chose nothing yet, and looks at
the complete picture to find the way.

# What was not chosen

- **Hide the other boxes, or draw a new small picture.** The boxes would move or go away. This breaks
  the rule of the folder tree, and the reader does not know where the change is in the app.
- **A button "Show only the change".** The reader must find it and choose, the address needs a new key,
  and it needs more bytes.

# The rule, and its bytes

It is one style rule in `marks.css`, and no script. It asks for a mark in the picture (`:has`). It is
weaker than the rules of a selected commit (36a) and of a followed address (35a), so these pictures do
not change. A browser that does not know `:has` shows all boxes strong, as before.

The limit of the style and the script of a page is 224 000 bytes. The local page in a file with the
button `Share` had 223 955 and now has 223 929, so 71 are free and no limit moved. The rule and the
words of the legend need 136 bytes. Shorter code in `paint.js` and `marks.js`, with the same function,
gave 162. The files of the phone and the data do not change.

# What it does not solve

- When most parts changed, most boxes stay strong. Compared with `0.1.0-alpha.51`, 20 of 24 boxes have a
  mark.
- A change deep in a folder shows only as `~ changed inside` until the person opens the folder. The walk
  through the change (step C, I44) is for this.
- A line between two quiet boxes, and the word on it, are as strong as before. To make them quiet needs
  a script of about 110 bytes and a style rule, and 71 bytes are free.
- It works for each language and each host, because it reads only the marks. Its quality is that of the
  relations: when the map does not see that a part uses a changed one, that part is quiet. The page
  already says what the map did not look for.

# The tests

- In the view Change, each box with no mark is quiet, and no marked box is. Back in the view Structure,
  each box has its place and its strength of before.
- With nothing to compare, no box is quiet.
- A quiet box is complete under the pointer, with the focus and when it is selected.
- With a selected commit, and with an address in it, the boxes keep the strengths of 36a and 35a.
- The first three are in `change-stands-out.spec.js`; the fourth is in `why.spec.js` and `differs.spec.js`.
