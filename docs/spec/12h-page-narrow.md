---
type: Spec
title: "ikarita spec — the interactive page on a phone and in a narrow window"
description: "Specifies the layout of the interactive page for a window under 1024 px: when it loads and which pages have it, the bar, the start of the picture, the panel that comes from below, the list of the parts, the fingers on the map, and its limits of size and its tests."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-31T19:42:23+09:00" }
---

This file specifies the layout of the interactive page for a phone, a
tablet and a narrow window of a computer (I41). Before it, the page had a
minimum width of 1024 px (D784): a person who opened the link of a shared
map on a phone saw a small part of a wide page, and a tap opened a card
outside the screen. The layout of a computer does not change.
The lead proposed each rule here (D1116 to D1120), and the owner confirmed the
layout on 2026-12-29.

# When a page has this layout

- A window under 1024 px, upright or on its side, has this layout. A window
  of 1024 px or more has the layout of a computer. A person who changes the
  width of a window gets each layout back, with the same view, the same open
  part and the same selected part.
- The shared maps, the live maps of the site and the page of the local
  server have it. Its style and its script are two files, `phone.css` and
  `phone.js`. The page loads them by their address, and only when the window
  is under 1024 px: a computer never loads them (D1116).
- A page in a file has no address to load from, so `open --out` and the page
  in a file that `open` writes for an agent keep the layout of a computer
  with its minimum width. A page in a frame also keeps it: the size of a
  frame is the choice of the page around it.
- When one of the two files does not come, the page keeps the layout of a
  computer. Nothing of the map is lost.
- The page shows nothing before its style is there, and the map shows when it
  has its place. So the page does not jump.

# The bar, the note and the foot

- The bar has two rows, with controls 44 px high: first the mark of the tool,
  `Parts`, the path and then the three views and `Share`. A screen on its
  side has one row. The words of the name and the switch of the colours are
  not in the bar.
- The note stays, with smaller letters. In the view Change, the numbers of
  the change are in one row, before the point of comparison.
- Until the first tap on a part, the note also has this line: `Tap a box to
  see what it does. Drag to see more.`
- `−`, `+` and `Fit` are over the map, at the bottom right. The percentage
  does not show. They go away while a panel is open.
- The foot has `Legend` and the line of facts, in three lines. A finger moves a
  longer text, and half of the fourth line says that there is more.

# The start of the picture

- A picture that the screen can show complete at 85 % or more shows
  complete, as on a computer.
- Each other picture starts at 85 % (D1117). At 360 px it is 78 %: the scale
  is the width divided by 460, and never more than 85 %. It starts at the
  word `request`, else at its first box in the middle of the width.
- A first box can say only that it passes a request on, for example a
  `middleware.ts`. So the start then moves to the right, until the box beside
  the first one shows too (D1120). The rule is the same for each map:
  - When the first box is complete at the left side and a third of the next
    one shows, the start is there: the name of the next box is on the screen.
  - Else the start moves until 60 % of the next box shows. The end of the first
    box and the word on the line, for example `runs`, stay at the left.
  - The start moves only when the screen then shows more of the boxes. A map
    with many boxes below its first one does not move. A quiet box, which says
    only that a folder is there, does not count.
- A first box that takes more than 60 % of the width of the screen starts at
  its left side (D1174). The rules above moved the start to its right end, and
  its name was outside: this is so for a first box above two columns of helpers
  ([33c](/spec/33c-request-map-rust.md)). The box beside it can then be just
  outside the screen; the arrows and the word on the line say that it is there.
- **An open folder starts at the left side of its own frame** (D1186), with the
  end of the arrows to it. Who asks it is one swipe to the left. The rules above
  are for the first picture of an App and of the repository: there, the way in
  comes first.
- `Fit` shows the complete picture, also when its words are then too small.
- A followed address keeps its own rule ([35a](/spec/35a-follow-one-address.md)).

# The panel

- A tap on a box opens its card from below. The card has the full width and
  starts at 42 % of the map. On a screen of at most 500 px high and on its
  side, the card is the right half of the map.
- The selected box is always visible next to the open card: the picture
  moves when it is not.
- The head of the card has two buttons of 44 px: one shows the card on the
  full map, and `×` closes it. The card has no button that folds it. The two
  buttons have a ground of their own, as wide as the card: when the card moves,
  its text goes below this ground and never below a button (D1171).
- On the page of the local server, the view Change opens the list of the
  changes there ([36a](/spec/36a-where-and-why.md)). This list has no `×`: its
  second button folds it to one line, at the bottom of the map and beside the
  buttons of the size. A tap on a box then opens the card of this box.
- Each link and each button of the card is 44 px high.
- An address and the file below it have 44 px each, and the two areas touch and
  never cover each other: a tap on the address follows it, a tap on the file
  opens the code. Their texts are near each other, and the free room is between
  two addresses, so a person sees which file belongs to which address (D1171).
- The legend and the message of `Share` also have the width of the screen.

# The list of the parts

- `Parts` opens the list over the complete map, with rows of 44 px. The
  button then says `Close`; `Escape` closes the list too.
- A tap on a name shows this part and closes the list. A tap on the arrow of
  a folder only opens its rows. A file with no part opens its text over the list,
  or GitHub in a new tab, and the list stays for the next file.
- `ink` and `paper` are at the bottom of the list.
- The list is closed at the start. The choice of a person for the tree on a
  computer does not change.

# The fingers on the map

- One finger moves the picture, also when it starts on a box, a line of a
  folder or the path. A finger that moves less than 8 px is a tap (D1118).
- The first finger on the screen starts from nothing. So when the page did not
  hear the end of an older finger, for example on a tablet that turned, no tap
  is lost.
- The page takes each move of a finger on the map from the browser
  (`preventDefault` on `touchmove`, after the first 8 px). Without this, Chromium
  on Linux gave no click for the next tap: up to about 50 ms after a slow move,
  and at least 600 ms after a fast one (300 px in 62 ms). The cause is
  that the browser goes on with a fast move by itself, and the next tap only
  stops that: with this rule each tap from 20 ms on gives a click, and with the rule
  taken away it does not (run 52456585115). No real Android phone was measured. The card, the list and the line
  of facts scroll as before.
- Two fingers make the picture larger or smaller around the point between
  them. The page itself does not become larger.
- A tap that hits no target takes the nearest one within 22 px: a box, the
  row for more boxes, or a name of the path. With none there, the tap closes
  the panel, as a click on the empty map does (D1119).

# The limits and the tests

- `phone.css` and `phone.js` have at most 12 000 bytes together, without
  their comments and with no minification. A test measures it. They are not
  in the limit of 224 000 bytes (D336), because no page of a computer loads
  them; the loader of them is in that limit.
- The tests use a screen of 360, 390 and 768 px, upright and on its side,
  with touch, in Chromium and WebKit. Playwright has no touch screen for
  Firefox: Firefox has the tests that need no touch.
- One test taps a part of each kind of card and checks two things: the card
  is inside the screen, and the box is visible.
- A test checks the start of the five maps of the page Examples at 360 and 390 px:
  the first box and the box beside it show, or the first box and the boxes below it.
- A test prints on each machine for which gaps between a move of the map and a
  tap the browser gives a click. It fails when a tap 200 ms or more after a move
  gives none, or when the next tap gives none.
- A test opens a map with two columns of helpers at 320, 360 and 390 px: the
  name of the first box and both columns show, a tap at the right end of this
  box opens its card, and an address with a selected part shows its name above
  the card.
- A test checks that a computer asks for none of the two files.
- A test measures the areas and the texts of the addresses and their files,
  taps both, and checks that nothing is below the two buttons of a card that
  moved and that the sign of each button is in its middle.

# Not in this layout

- A page in a file (`open --out`) on a phone.
- The keys: they work as on a computer, and nothing says them.
- The edit of a description and the text of a file have their own rules for a
  narrow window ([34a](/spec/34a-read-files.md)).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D1116 | When a page has this layout |
| D1117, D1120 | The start of the picture |
| D1118, D1119 | The fingers on the map |
| D1171 | The panel |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The map of a level](/spec/12b-page-map.md)
- [The card of a part](/spec/12e-page-card.md)
- [The grounds, the look and the tests](/spec/12g-page-grounds-tests.md)
- [The local server](/spec/23b-local-server.md)
