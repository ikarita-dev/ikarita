---
type: Spec
title: "ikarita v0 spec — the interactive page: the position and the keys"
description: "Specifies the position of the interactive page: its exact text in the address, the encoding, the defaults, home, the start, a position that names a part that does not exist, the history of the browser, Share position and the button Share of a local page, and the keys and the rules of accessibility."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T00:39:00+09:00" }
---

This file specifies the position of the interactive page (D81): its text,
how the page reads it and writes it, home, and the history of the browser.
It also specifies the keys and the rules of accessibility of the whole
page. The commands `ikarita open <position>` and `ikarita share
<position>` take the same text and check it strictly (see
[The commands: the common rules](/spec/10a-commands.md), "The position
text", and [Sharing](/spec/14a-sharing.md)).

# The position

The position is the view, the open part and the selected part (D81). It is
text in the address of the page, after `#`. It has the same text in the
local page and in a shared page (D81). The size of the card, the size and
the move of the picture, the expanded rows of the tree, the tree hidden or
shown and the ground are not part of the position.

## The text

```text
position = [ item *( "&" item ) ]
item     = key "=" value
key      = "view" / "open" / "sel" / "commit" / "follow"
```

| Key | Value | When the key is not there |
| --- | --- | --- |
| `view` | `structure`, `change` or `impact` | `structure` |
| `open` | the stable name of the open part; the empty value means level 1 with no automatic open | the open part of home: `homeOpen` ([The core: levels](/spec/07b-core-levels.md)) |
| `sel` | the stable name of the selected part | no part is selected |
| `commit` | the start of the hash of a commit, or `now`, only with `view=change` and only in the page of the local server ([36a](/spec/36a-where-and-why.md), D934) | the list of the changes |
| `follow` | the label of an address that the page follows ([35a](/spec/35a-follow-one-address.md), D852); with `view=change` and `commit`, inside this change ([36b](/spec/36b-address-before-after.md), D964) | no address |

- The encoding of a value: its UTF-8 bytes; each byte that is not
  `A`–`Z`, `a`–`z`, `0`–`9`, `-`, `.`, `_`, `~`, `:`, `/` or `@` is written
  as `%` and two hexadecimal digits in capitals. So a stable name is
  readable: `module:shop-api::routes`, `kv:CACHE@workers/a`. A `+` is
  `%2B`, a space `%20`, `&` `%26`, `=` `%3D`, `#` `%23`.
- To read a value, the page decodes each `%XX`. It never changes `+` to a
  space. A value that is not valid UTF-8 after the decode counts as a part
  that does not exist.
- The page writes the keys in the order `view`, `open`, `sel`, `commit`, `follow`,
  and leaves out each key that has its default. This is the **canonical text** of a
  position. The page reads the keys in any order. It ignores an item with
  an unknown key, an item with no `=`, and each repeat of a key after the
  first. The key `k` is the key of a shared page
  ([Sharing](/spec/14a-sharing.md)); it is not part of the position.
- When the App in the root folder is the first picture, there is no other
  picture of the repository (07b, D1085): `open=` in an old link is the
  picture of that App, with the selected part when it has a box there.
- `open=` (empty) is written only when the reader looks at level 1 and
  `homeOpen` is not null. With `homeOpen` null, level 1 is the default and
  `open` is left out. The open part is left out when it is `homeOpen`.

Examples in `example-shop`
([The example repository example-shop](/spec/03f-example-shop.md);
`homeOpen` is null):

| What the reader sees | Canonical text |
| --- | --- |
| home: level 1, the structure view, nothing selected | (empty) |
| level 1 in the change view | `view=change` |
| the inside of `crate:shop-api` | `open=crate:shop-api` |
| the impact of `module:shop-api::auth`, inside `crate:shop-api` | `view=impact&open=crate:shop-api&sel=module:shop-api::auth` |
| the card of the open part `crate:shop-api` | `open=crate:shop-api&sel=crate:shop-api` |

In `rust-one-crate`, where `homeOpen` is `crate:one`: home is the empty
text, and shows `crate:one` open. `open=` shows the same picture.

## From a position to what the page shows

**From `0.1.0-alpha.6`** `open` and `sel` also take the name of a folder (`dir:crates`), a `sel` of a part of level 1 in a folder shows the picture of its folder with no notice, and Escape goes to the picture that holds the open one ([The folder map](/spec/20a-folder-map.md), "The position and the links", D256).

The page reads a position in these steps. When a step changes the
position, the page shows the notice of the last column in the note under
the bar, until the next change of the position.

| # | Case | What the page does | Notice |
| --- | --- | --- | --- |
| 1 | `view` is not one of the three values | the structure view | `The position names a view that does not exist: <value>.` |
| 2 | `open` names no part of the map | home, and no part selected | `The position names a part that is not on this map: <name>. The page shows home.` |
| 3 | `open` names a part that has no level (no parts inside) | the level that the part is on, with the part selected; `sel` is not used | none |
| 4 | `open` is not there, and `sel` names a part that is not on the level of `homeOpen` | the level that the part `sel` is on | none |
| 5 | `sel` names no part of the map | no part selected | `The position names a part that is not on this map: <name>.` |
| 6 | `sel` names a part that has no box in that level and that view, and is not the open part | no part selected | `The position names a part that is not in this picture: <name>.` |

- **`follow`** comes before these steps. When the map can follow an address
  with this label, first one of the App `open`, the page shows the structure
  of its App with the address; `view` and `sel` are not used. An open folder
  whose picture has each step of the address stays open (33i, D1088). Else the page
  shows home with the notice
  `This map cannot follow the address <label>. The page shows home.`
- "Home" in step 2 is home itself: the structure view, the open part of
  home and no part selected. In a notice, a value that is not valid UTF-8
  shows as it was written (with its `%XX`). Each notice is one item of the
  note.
- A removed part (only in the map of the compared point) is a part of the
  map for these rules, with no level. Its box shows only in the change
  view (step 6). Its **level of now** is the level that its box is on;
  when its parent is also removed, it is the level of now that contains
  its highest removed ancestor, and its box there is the box of that
  ancestor.
- `open` names a removed part: in the change view, the page shows its
  level of now with its box selected; `sel` is not used; no notice. In
  the structure view and the impact view, the page shows its level of now
  with no part selected, and the notice
  `The position names a part that was removed: <name>. The page shows the place that contained it.`
- A local page can be opened with an old position, for example from an
  older link. A shared page never changes (D80), but its link can carry
  any position. Both use these steps.
- After these steps the page writes the canonical text into the address
  (see "The address and the history").

# Home and the start

- **Home** is level 1, in the structure view, with no part selected; when
  `homeOpen` is not null, that part is open (D104, D109). Its position is
  the empty text.
- A click on the name "ikarita" goes home (D104). It closes the card.
- The automatic open applies only at the start and at home (D109): a
  position with no `open` key has `homeOpen` open. The path, the tree and
  the Escape key show level 1 itself (`open=`) (D109), when it is another
  picture (D1085).
- **The start of a page of the mode `local` or `file`**
  ([The interactive page](/spec/12a-interactive-page.md)). When the
  address of the page has a `#`
  (also with nothing after it), the page reads the position of the
  address. When it has no `#`, the page reads `start` of the data
  ([The interactive page](/spec/12a-interactive-page.md)). The start
  position is in the page because the command `open` of macOS drops the
  part after `#` of a file address. The page tests `#` in
  `location.href`, not `location.hash`, which is empty in both cases.
- **The start of a shared page** (the mode `shared`). The page reads the
  position of the address only (after `k=<key>&`); an address with only
  `#k=<key>` is home.
  `start` of the snapshot is not used, because `ikarita share` already
  writes the start position into the link
  ([Sharing](/spec/14a-sharing.md)), and an address of home (only
  `k=<key>`) must stay home after a reload.

# The address and the history

The page always writes the address as the address of the page, `#`, then,
in a shared page, `k=<key>`, then `&` when the position is not empty, then
the canonical text. So the address of home in a local page ends with `#`,
and a reload shows home and not the start position.

In a frame (the page is not the top window), the address of home has no
`#`: the page writes the address of the page without its part after `#`
(D169). The reason: when a page in a frame of the same origin writes an
address with an empty fragment (`…#`), Chromium and WebKit scroll the page
around the frame to the frame, also with `history.replaceState`; a
fragment that is not empty does not do it. So a reload or Back to home in
a frame with a start position that is not home shows the start position;
the view of the share service always has `k=<key>` after `#`, so it does
not change. The test of the frame checks that the page around the frame
does not scroll (12g).

| Action | History of the browser |
| --- | --- |
| an action that changes `view` or `open` (a view tab, Open, a change of the list of the changes, an address that the page follows or leaves, a level of the path, the tree, Escape up one level, home, a link of the card to a part on a different level) | a new entry (`history.pushState`) |
| an action that changes only `sel` (a click on a box, Close, Escape that closes the card, a link of the card to a box of the same level) | the same entry (`history.replaceState`) |
| the start, and the canonical text after the steps of a position | the same entry (`history.replaceState`) |
| the reader goes back or forward, or changes the text after `#` | the page reads the address and draws it (`popstate` and `hashchange`); no new entry |
| a text of a file opens over the map ([34a](/spec/34a-read-files.md), D815) | a new entry with the same address; it goes when the text closes |

So the Back key of the browser goes back one level or one view, and a
series of selected parts does not fill the history. An action that does
not change the position writes nothing. One move of the browser can give
both `popstate` and `hashchange`; when the address already has the
canonical text of what the page shows, the page reads nothing again, so
the notice of the first event stays.

# Share position and Share

The button `Share position` (D81, D168) is in the bar of each page. It has
a share icon at the left of its words: an inline SVG of 13 × 13 px, a tray
open at the top with an arrow up out of it, 1.5 px lines with square ends
in the colour of the text, no fill, hidden from assistive technology; a
gap of 7 px. Its tooltip is `Share this position: the view, the open part
and the selected part`.

In the mode `shared`, it copies the complete link: the address of the
page, with the key and the position, and the tip has the words of
[Sharing: the shared page](/spec/14e-shared-page.md). In the mode `file`,
it copies the complete address of the page: the address without its part
after `#`, then `#` and the canonical text; the tip is `Link copied. Each
person who can open this page opens it at this position.`, its first two
words in bold. In both modes, when the browser does not copy, the tip
says `The browser did not copy the link. Copy it from here.` and the
address. The tip hides after 6 seconds.

## Share, in the mode local

In a page of the mode `local`, the script names the button `Share` (the
same icon), with the tooltip `Share a link to this map at this position:
the page locks the map and sends only the locked map to <service>`
(D192). `<service>` is the address of the share service that `open`
wrote in the page ([Sharing: the commands](/spec/14c-share-commands.md),
"Share from the page"). One click:

1. Makes the link in the browser: the lock of the snapshot of the page,
   the request to the service, and the kept delete token (14c, "Share
   from the page"). While it waits, the tip says `Locking the map and
   sending it to <service>…`, and a second click does nothing.
2. Copies the link in the click itself: `navigator.clipboard.write` with a
   `ClipboardItem` whose `text/plain` is a promise of the link, so that
   the browser keeps the activation of the click while the page waits;
   without `write` or `ClipboardItem`, `writeText` when the link is there
   (D194).
3. Shows the message under the bar. It does not hide by itself:
   - copied: `Link copied.` (bold) and `Each person who has this link can
     open the map.`;
   - not copied: `The browser did not copy the link. Copy it from here.`,
     then the link in a read-only field, which takes the focus with its
     text selected;
   - then, on a new line, `The link stops on <YYYY-MM-DD HH:MM> UTC.`
     (the `expires` of the answer, to the minute);
   - when the browser kept no delete token (a private window): `This
     browser did not keep the delete key: only this message can delete
     the link.`;
   - the buttons `Delete link` and `Close`.
4. `Delete link` sends the delete with the token. An answer `204`, `404`
   or `410` is a success: the message becomes `Link deleted.` (bold)
   `Nobody can open the map with it now.` and `Close`, and the kept token
   goes. Else it says `The link was not deleted.` (bold) and the reason,
   with `Delete link` again.
5. When the share fails, the message is `The map was not shared.` (bold),
   one short line with the reason, `To share it, run:` and the command in
   the code style: `ikarita share '<text>'`, or `ikarita share` at home,
   with ` --service <service>` when the service is not
   `https://ikarita.dev`; then `Close`. The reasons:

| Reason | The line |
| --- | --- |
| no connection, or a refusal of the browser | `The page could not reach the share service at <service>.` |
| no answer in 60 seconds | `The share service at <service> did not answer in 60 seconds.` |
| `429` | `The share service got too many requests from this address. Wait 60 seconds, then try again.` |
| another error of the API with a message | `The share service refused it: <message>` (at most 300 characters, as text) |
| an answer that is not one of the API | `The share service at <service> did not give a correct answer.` |
| more than 32 MiB of plain text, or more than 2 MiB locked | `The map is too large to share: the locked map is larger than 2 MiB.` |
| no Web Crypto API or no `CompressionStream` | `This browser cannot lock the map: it needs the Web Crypto API and CompressionStream.` |
| any other failure | `The page could not read its map.` |

The page of `open --out` and the shared page have no share service, so
their button stays `Share position` and sends nothing.

# The keys

| Key | Where | Result |
| --- | --- | --- |
| Escape | anywhere | one step, the first that applies: the legend panel shows: close it; the card is large: make it small (D102); a part is selected: remove the selection (D94); a part is open: go up one level, to its parent, or to level 1 with `open=` (D94, D109); the map in a frame is active: make it not active (D170) |
| Tab, Shift+Tab | anywhere | the next or the previous control, in the order below |
| Enter, Space | a box | select it, or remove its selection |
| Enter, Space | a button or a link | its action |
| Enter, arrow keys, Home, End | the tree | see [The tree](/spec/12d-page-tree-path.md) |

- Escape does nothing when no step applies, and when an element of the
  page already handled the key.
- The step of the map in a frame is the last one, so it never takes the
  place of the other steps: with a selected part at an open level, the
  first Escape removes the selection, the next ones go up to level 1, and
  only then Escape makes the map not active
  ([The map in a frame](/spec/12b-page-map.md)). A press outside the
  stage also makes it not active at once.
- The order of Tab: the bar (the name, `Parts`, the items of the path, the
  three view tabs, `Share position` or `Share`, `ink`, `paper`); the tree
  (one stop); the boxes of the map, row by row from the left; `Legend`; `−`, `+`,
  `Fit`; the legend panel when it shows (its button `Close`, D1075); the card when it shows. The
  button `<n> inside ›` of a box and the SVG of the map are not stops
  (`tabindex="-1"`): the box is the stop, and the keyboard opens a part
  with the button `Open` of the card or with Enter in the tree.
- When an action of the keyboard opens a level, the focus goes to the box
  of the open part. When Escape goes up one level, the focus goes to the
  box of the part that was open. When a click went through a folder that is
  alone (D243), Escape goes back to the box of that click; with no click (a
  link, a reload, Back), to the highest box from which a click comes to the
  open part, but never above home. When the card opens from the keyboard,
  the focus stays on the box; Tab reaches the card.
- When `Close` or Escape closes the legend panel and the focus is in it, the
  focus goes to the button `Legend` (D1075).
- `Fold the card` and `Show the card` are one button, so the focus stays on it
  ([12e](/spec/12e-page-card.md), D1076). Escape on a folded card removes the
  selection, as on the complete one: it does not show the card.
- The page has no other key. It never takes a key that the browser uses
  (Ctrl, Cmd or Alt with a key).

# Accessibility

- The page can be used completely with the keyboard: each action of the
  pointer has a key or a button, except the move of the picture with the
  pointer (Fit and the move to the box with the focus replace it).
- Each control has a visible focus: a 2 px outline `--accent`, 1 px out
  (`:focus-visible`); a row of the tree, a 2 px line `--text` inside; a
  box, the look "under the pointer".
- No information is given by colour only (D99): each mark has a sign and
  a word; an approximate line is dashed; a removed box has a dashed border
  and a label with a line through it; the selected tab, the open part in
  the path and the open part in the tree have a fill and a state for
  assistive technology.
- Roles and labels: the bar is a `header`; the path is `navigation`
  (`Path`); the view tabs are a `tablist` (`View`) of `tab` buttons with
  `aria-selected`; the switch of the ground is a `group` (`Ground`) of
  buttons with `aria-pressed`; the aside is `complementary` (`Parts`) with
  the `tree`; the map is a `group` (`Map`) of boxes with the role
  `button`; the card is a `region`; the legend panel is a `dialog`
  (`Legend`).
- A live region (`aria-live="polite"`, not visible) says the new level
  after each change of the open part: `<repository>, <n> parts`, or `<kind word> <label>, <n> parts inside`.
- The page follows the request of the browser for reduced motion: no
  fade, no flash, no turn of the chevron.
- `lang="en"`. The sizes of the interface are in CSS pixels, so the
  browser can scale the whole page; the layout does not break when the
  browser shows the page at 200 % in a window of 1280 px.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D80 | From a position to what the page shows |
| D81 | The position; Home and the start; Share position and Share |
| D94 | The keys (Escape) |
| D99 | Accessibility |
| D102 | The keys (Escape) |
| D104, D109 | Home and the start; The text |
| D168 | Share position and Share |
| D169 | The address and the history (home in a frame) |
| D170 | The keys (Escape) |
| D192, D194 | Share position and Share (Share, in the mode local) |
| D1075 | The keys (the focus after the legend panel) |
| D852 | The text; From a position to what the page shows |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The card](/spec/12e-page-card.md)
- [The core: levels](/spec/07b-core-levels.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The commands: the common rules](/spec/10a-commands.md)
- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
