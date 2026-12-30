---
type: Spec
title: "ikarita v0 spec — the interactive page: the grounds, the look and the tests"
description: "Specifies the two grounds of the interactive page with each colour token of ink and of paper, how the page starts on the kept ground with no flash, the content policy of the local page, the fonts, the look, the size and the speed of the page, and the automatic check of the page."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T21:14:31+09:00" }
---

This file specifies the colours of the two grounds of the interactive
page, the content policy of the local page, the fonts and the look, the
limits of size and speed, and the automatic check of the page. The use of each mark colour is in
[The views and the marks](/spec/12c-page-views.md).

# The two grounds

The page has two grounds: **ink**, dark, with the Tokyo Night colours,
which is the default, and **paper**, light (D97). The colours come from
the palette of the owner (D97). A ground changes the colours only: never
a size, a place, a font or the layout (D97).

## The colour tokens

The style defines each colour once, as a CSS custom property. The ink
values are on `:root`; the paper values are on `:root[data-ground="paper"]`,
so that they never apply to the button `paper` of the switch, which has
the same attribute (a defect that the test of the page found). No
other colour value is in the style or in the script. `color-mix` is
`color-mix(in srgb, …)`.

| Token | Ink | Paper | Use |
| --- | --- | --- | --- |
| `--bg` | `#1a1b26` | `#e1e2e7` | the ground of the page and of the stage; text on a fill |
| `--panel` | `#1f2335` | `rgba(31, 47, 102, 0.03)` | buttons, path items |
| `--panel-2` | `#16161e` | `rgba(31, 47, 102, 0.03)` | (source of `--chrome` and `--box-out` on ink) |
| `--panel-3` | `#1e2030` | `rgba(31, 47, 102, 0.06)` | buttons under the pointer, chips |
| `--text` | `#c0caf5` | `#1f2f66` | the main text; the border of the card and of the legend; selected |
| `--soft` | `#a9b1d6` | `#4a5687` | secondary text |
| `--muted` | `#7982a9` | `#565f8a` | the border of the icons of the tree; text only on `--bg` |
| `--faint` | `#565f89` | `#8a92b2` | the border of a box; the chip `outside` |
| `--line` | `#292e42` | `rgba(31, 47, 102, 0.15)` | the borders of the areas and of the sections |
| `--line-bright` | `#3b4261` | `rgba(31, 47, 102, 0.30)` | the borders of controls, of outside boxes and of the frame |
| `--accent` | `#22c55e` | `#2e7de9` | each line: at rest, under the pointer and of the selected part, at full strength 1 for the last two (D93, D115); the mark of the name; the focus |
| `--accent-strong` | `#4ade80` | `#1854a8` | the text of the chosen ground; the source of `--accent-fill` on paper; never a line |
| `--accent-wash` | `rgba(34, 197, 94, 0.14)` | `rgba(46, 125, 233, 0.10)` | the fill of the chosen ground |
| `--red` | `#f7768e` | `#b81d45` | (source of `--removed`) |
| `--success` | `#9ece6a` | `#4e6832` | (source of `--new`) |
| `--amber` | `#e0af68` | `#7e590d` | (source of `--changed`) |
| `--teal` | `#7dcfff` | `#016675` | (source of `--usedby`); the links to the code |
| `--earth` | `#ff9e64` | `#934a16` | "no description yet", "description not updated" |
| `--section-2` | `#bb9af7` | `#7a3fbf` | (source of `--affected`) |
| `--section-4` | `#ff77c6` | `#b02a6b` | (source of `--uses`) |
| `--dot` | `rgba(192, 202, 245, 0.16)` | `rgba(31, 47, 102, 0.20)` | the dots of the stage (D499) |
| `--frame-fill` | `rgba(255, 255, 255, 0.025)` | `rgba(255, 255, 255, 0.55)` | the fill of the frame, a soft panel (D499) |
| `--box` | `var(--panel)` | `color-mix(--bg, #fff 55%)` | the fill of a box |
| `--box-out` | `var(--panel-2)` | `color-mix(--bg, --text 5%)` | the fill of an outside box |
| `--box-line` | `var(--faint)` | `var(--faint)` | the border of a box at rest |
| `--chrome` | `var(--panel-2)` | `color-mix(--bg, --text 3%)` | the bar, the note, the aside, the line of facts, the title |
| `--raise` | `var(--panel)` | `var(--box)` | the card, the legend panel, the tip |
| `--rest` | `0.55` | `0.55` | the strength of a line at rest (D93, D115) |
| `--code-bg` | `var(--panel-3)` | `var(--panel-3)` | the code style |
| `--wash` | `16%` | `12%` | the part of the mark colour in the fill of a box with a mark |
| `--accent-fill` | `var(--accent)` | `var(--accent-strong)` | the fill of the chosen view tab and of the main button |
| `--quiet` | `color-mix(--soft 35%, --muted)` | `var(--soft)` | quiet text on any surface |
| `--new` | `var(--success)` | `var(--success)` | the mark new |
| `--changed` | `var(--amber)` | `var(--amber)` | the mark changed |
| `--removed` | `var(--red)` | `var(--red)` | the mark removed |
| `--affected` | `var(--section-2)` | `var(--section-2)` | the mark may be affected |
| `--usedby` | `var(--teal)` | `var(--teal)` | the mark used by |
| `--uses` | `var(--section-4)` | `var(--section-4)` | the mark uses |

- `color-scheme` is `dark` on ink and `light` on paper, so that the scroll
  bars follow the ground.
- The values of the six marks and of the accent are those of D115.
- The wash of a mark is `color-mix(in srgb, <mark> var(--wash), var(--box))`.

## The switch and the start on the kept ground

- The switch `ink` / `paper` is at the right end of the bar (D103,
  [The interactive page](/spec/12a-interactive-page.md)). A click sets
  `data-ground` on the `<html>` element and keeps the choice.
- The browser keeps the choice in `localStorage`, under the key
  `ikarita.ground`, with the value `ink` or `paper` (D97). The ground is
  not part of the position, so a link never changes the ground of the
  reader (D81).
- No flash of the wrong ground: the `<html>` element starts with
  `data-ground="ink"`, and a small script in `<head>`, before the style,
  runs before the first paint. It is the file `ground.js`: inline in the
  local page, and in the view of the share service the separate file
  `/v/<v>/ground.js`, loaded first in `<head>` with no `defer` and no
  `async` ([The interactive page](/spec/12a-interactive-page.md)). Its
  script text is the one line
  `try { if (localStorage.getItem('ikarita.ground') === 'paper') document.documentElement.dataset.ground = 'paper'; } catch (e) {}`.
  Inline in the local page, the `<script>` block holds only this line.
  The file `ground.js` has two lines, each ending with LF: first the
  licence line of [The interactive page](/spec/12a-interactive-page.md)
  as a script comment, `/* ` + its text between `<!-- ` and ` -->` +
  ` */`, then the script text.
  With no value, another value, or no `localStorage` (a private window),
  the page is ink.
- The page does not follow the dark or light setting of the system: ink is
  the default (D97).
- The view of the share service has no inline script and no inline
  style, so its content policy (`script-src 'self'`, `style-src 'self'`)
  needs no hash ([Sharing: the shared page](/spec/14e-shared-page.md)).

# The content policy

The local page (of `open` and of `open --out`) holds its own
Content-Security-Policy, because `--out` makes a file to put on a host,
and a host may send no policy. It is one element in `<head>`, right after
`<meta charset="utf-8">` and before each script and style
([The interactive page](/spec/12a-interactive-page.md), "The order of the
file"):

```text
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'sha256-<ground>' 'sha256-<script>' 'sha256-<later>'; style-src 'sha256-<style>'; base-uri 'none'; form-action 'none'; require-trusted-types-for 'script'; trusted-types 'none'">
```

A page of the mode `local` (of `open` without `--out`) also allows its
share service, and nothing else, for the button `Share` (D192):
`connect-src <service>;` comes right after `default-src 'none';`, where
`<service>` is the normal form of the address of 14a
(`<scheme>://<host>[:<port>]`, for example `https://ikarita.dev`). Then
the page names the same address in
`<meta name="ikarita-share-service" content="<service>">`, right after
the policy, for the script. The address is never in the snapshot. The
page of `open --out` has neither: it sends nothing.

- `<ground>`, `<script>`, `<later>` and `<style>` are the SHA-256 of the exact text
  of the inline block (the bytes between `<script>` and `</script>`, or
  `<style>` and `</style>`), in standard base64 with `=` padding. The view
  crate calculates them from the same text that it puts into the page,
  when it makes the page; so a new version of a view file never needs a
  hash written by hand.
- `<later>` is the block of the later code. The page moves this block to the
  end of `<body>` with the type of a script, and the browser then compares it
  with its hash. No text becomes a script, so `trusted-types 'none'` holds.
- The text of each inline block has LF line ends only, because the HTML
  parser turns CR LF into LF before it reads a block, and the hash must
  be of the same bytes.
- The data block (`type="application/json"`) is not a script that runs,
  so it needs no hash.
- So the page loads nothing from outside, sends a request only to its
  share service after a click on `Share`, and runs no other script: no
  inline event handler (`onclick=` and the like), no `javascript:`
  address, no `eval`, no other inline block. It applies no `style`
  attribute; a size set through the CSSOM is not a `style` attribute and
  is allowed ([The interactive page](/spec/12a-interactive-page.md)).
  `require-trusted-types-for` makes each HTML sink fail in a browser that
  supports it, as in the policy of the service.
- `'unsafe-inline'`, `'unsafe-eval'`, `'unsafe-hashes'`, a nonce and
  `'self'` are never in the policy; the one host is the share service in
  `connect-src` of a page of the mode `local`.
- A `<meta>` policy cannot hold `frame-ancestors`; the local page does
  not need it.
- The view of the share service has no `<meta>` policy: the service
  sends its own policy as a header
  ([Sharing: the shared page](/spec/14e-shared-page.md)).

# The look

- The interface uses one monospace font (D98). The font list is:
  `"Inconsolata", ui-monospace, "SF Mono", Menlo, Consolas, "DejaVu Sans Mono", monospace`.
  The page names Inconsolata and uses the monospace font of the computer
  when Inconsolata is not installed (D98). No font file is inside the page
  (D98); a font file is after v0 (D107).
- The base text is 13px, line height 1.45, `--text` on `--bg`.
- The bar, the buttons, the tree, the card, the legend and each other
  control have square corners (`border-radius: 0`), borders of 1 px, no
  shadow and no gradient (D98). The shapes of the boxes are symbols of the
  roles and keep their forms ([The map of a level](/spec/12b-page-map.md)).
- The code style: 0.92em, background `--code-bg`, padding 0 3 px.
- Each size and each colour of this section is the same on both grounds,
  except the colour tokens.

# The size and the speed

- 1 KB is 1000 bytes in each limit of this spec.
- The page of `example-fleet` (154 parts, 140 relations in the folder
  `crates/`) must have at most 285 KB (285000 bytes) of data and HTML,
  without its style and its script (D338). The accepted prototype was
  293 KB with its code.
- The style and the script together, without the data, must be at most
  224 KB (224000 bytes; D997; before it D262, D286, D336, D748, D880, D893,
  D906, D937, D941), with no minification. The bytes are
  the ones of the delivery, which has no comment lines (D785). The script has no outside
  library (D91). The limit applies to each of the three deliveries of the
  view, and the largest counts (D336): the local page of `open` (mode
  `local`), the page of `open --out` (mode `file`) and the view of the
  share service (mode `shared`). Each delivery holds only the script files
  that it can run (D335), so the three have different sizes. A local page
  counts its inline blocks (the script of the ground, the style, the later
  code and the script). The page of the local server is a local page without the button
  `Share`, which the server sends in its own file (D997). The view of the
  service counts its files `ground.js`,
  `view.css` and `view.js`.
- Style rules with the same body are one rule, where the joined rule
  stays clear (D337).
- These limits were set again after the full page existed (slice 17c
  of step 17), and the snapshot then left out the keys that the page
  never reads (D162). The limit of the style and the script went from
  150 KB to 170 KB for the button `Share` (D195): its code (about 12 KB:
  the lock, the request, the copy, the kept token, the message and its
  style) runs only after a click, so the first picture does not change.
  The folder map of `0.1.0-alpha.6` set the page to 460 KB and the style
  and the script to 176 KB, from measured needs (D261, D262).
  `0.1.0-alpha.7` sets the style and the script to 180 KB (180000 bytes,
  D286) for the card of services, databases and jobs
  ([21d](/spec/21d-services-view.md)).
  `0.1.0-alpha.8` keeps the limit at 180 KB and finds its bytes in the
  order of [22d](/spec/22d-addresses-view.md) (D317); it sets the page to
  465 KB, because a full style and script and the snapshot of
  `example-fleet` do not fit in 460 KB (D330). `0.1.0-alpha.9` gives
  each limit one thing to measure: the page limit counts only the data
  and the HTML (D338), and the code limit counts the code of each
  delivery (D336).
- The first picture of `example-fleet` must show in less than 300 ms,
  also with the CPU 4 times slower (D339).
  The measure: in CI on `ubuntu-latest`, with Playwright and Chromium,
  from the moment the file is read (`responseEnd` of the navigation) to
  the first animation frame after the first SVG of the level is in the
  page; the median of 5 runs. Each run is a new page load in a new page:
  a second `goto` to the same address only moves to its `#`. The test
  with the slower CPU uses `Emulation.setCPUThrottlingRate` with the rate
  4, and it measures against a reference page, not against the clock
  (D712): one runner of GitHub is two times faster than another one, and
  the same page took 150 ms to 406 ms there. The reference page is the
  released view of `0.1.0-alpha.22`, which never changes (D84), with a kept
  snapshot of `example-fleet`. It loads in turn with the page, 21 times
  each. The normal machine is the one where the reference page takes
  260 ms: a slow runner of GitHub, where the page takes about 250 ms. The
  mean of the fastest third of the loads of the page, divided by the one of
  the reference page, times 260 ms, is the time of the page on the normal
  machine, and it must be less than 300 ms. The slower loads show another
  process of the machine, or a wait for a frame, and not the page (D1169);
  the log has all of them, with the wait for the frame. The same
  test loads the page a third time with 40 % more work, and this page must
  be over the limit, and at least 20 % slower than the page. When it is not,
  the measurement is not valid: the test measures again, at most three times
  in all, and the log says so. A page over the limit is red at once, and so
  are three measurements that are not valid; `specs/speed-rule.spec.js` proves
  these rules with fixed numbers. A page that is slow only in some of its
  loads does not show in the fastest third: the log has the median too. The reference page is not made newer with a release:
  the small losses of many releases then add up, and the test finds them.
  The page draws in its main script, at the
  end of the body, so before the event `DOMContentLoaded`: a measure that
  starts at that event would always be 0. A change of the view, of the
  level or of the selected part must draw again in less than 100 ms: from
  the click to the next animation frame, the median of 5 runs.
- The page that the local server sends has the same limit of 300 ms, from
  the request of the browser to the first animation frame with the picture.
  It loads in turn with the reference page, 9 times each, at the usual
  speed of the CPU; the reference page takes 65 ms on the normal machine.
  The first byte must take less than 0.65 of the four calls of git that
  open a repository, measured in the same run, or less than 20 ms.
- The first picture does not wait for work that it does not show: the rows
  of the change view and the lists of the addresses to check are made when
  the first view or card asks for them. In a page of the tool, the code of
  the cards, the ways, the marks and the legend is a block of its own, with
  a type that is no script (D1142): the browser does not read it for the
  first picture. The page starts it in the task after the first frame, or
  before the first action or the first address with a position. A test draws
  each page of the tests without it. Other tests start it with a tap, a key
  and an address, in a tab in the background, and from the local server.
  When the browser refuses that block, or it stops at an error, the page
  shows the page of an error ([The interactive page](/spec/12a-interactive-page.md))
  and does nothing else. The script asks for no size before
  the boxes of the first picture are there: each such question makes the
  browser lay out the complete page one more time. A test checks this.
- At the start the page reads only the level of the first picture (D1099).
  It reads the other levels in the task after the first frame, or before:
  each event of a person, each address with a position, and each move to
  another position does this work first. So nobody can get to a level that
  is not complete. The words of a mark come into a box with the mark, and a
  row of the list outside the window has no layout. A test does each kind
  of first action before that work and after it, and compares the pages.
- The number of the boxes of the first picture is its largest cost. A change
  that adds boxes or lines to it measures this time before its merge (D1099).
- The page has no timer and does no work in the background, except the
  other levels after the first picture, the
  tip of the copy, the short entry of a new level, and the time limit of
  60 seconds of a request of `Share`.

# The tests

## The automatic check of the page

A test opens the pages of the example repositories with Playwright, in
Chromium, Firefox and WebKit, and checks them. It runs in the CI of the
repository of ikarita, for each push and each pull request. Its pages are made by `ikarita open --out` on
`example-shop` and `example-fleet`
([The example repositories](/spec/03b-example-repositories.md)), each with
a compared point, so that the change view has each mark.

For each page, for each level, for each view, the test opens the position
of that level and view; in the impact view, also with each box of the level
selected in turn on `example-shop`, and with the first box of each row on
`example-fleet`. It does this on ink and on paper, in windows of 1440 × 900
and 1280 × 800 px. The accepted prototype ran 130 combinations of level
and view. For each combination it checks:

1. No error of the script and no message of the console.
2. No request to the network.
3. No box overlaps another box or the box of the open part, in the
   drawing of the page (the boxes of the view, with their marks).
4. No text is cut without its `…`: for each line of a box, the height of
   its text fits in the box, and a line that is cut ends with `…`; no text
   of the bar, the path, the tree or the card goes out of its control.
5. Each text that the page shows has the contrast of
   [The views](/spec/12c-page-views.md) on its real background (4.5 to 1
   or more). A sign that is hidden from assistive technology (the
   chevron of the tree, the sign of a line) is a sign: 3 to 1 or more.
   The text of a box that the impact view dims (opacity 0.4), and a text
   under another opacity below 1, are not measured: the dim is their
   meaning. The real background is the fill of the shape for the text of
   a box and of the square for the sign of a line, else the backgrounds
   of the element and of its parents, mixed by their alpha.
6. The card opens on the selected part, lies inside the stage, and the
   selected box is not under it; after a fit with the small card, no box
   is under the card and no box is under the line of facts. From
   `0.1.0-alpha.8` (D331), the card keeps the zoom: after a fit with the
   small card, the selected box is not under the card, no box is under
   the line of facts, and the head of the frame is not cut at the left
   side of the stage; other boxes can be under the card.
7. The address after the steps is the canonical text of the position, and
   a reload shows the same position. The reload runs on ink in the
   window of 1440 × 900, for each level and view and for the first
   selection of each level in the impact view, to keep the test short.
8. The impact marks of the script are the marks of the reference walk of
   the core on the same level and the same selected part: the file
   `expected/impact.json` of each example
   ([The core: the impact](/spec/07d-core-impact.md)). The core crate has
   this reference implementation of the walk only for the tests.
9. A click on each box selects it and opens its card, with no error of the
   script, on the map of each example (`impact-each-box.spec.js`, D1172). On
   a picture with an open folder, this is done in the three views, and each
   step of each way in words is a line of the map.

## Other tests of the page

- The position: a table of texts and the position that each gives, with
  each case of [The position](/spec/12f-page-position-keys.md): the
  encoding, the defaults, `open=`, a part that does not exist, a part with
  no level, a part that is not on the level, an unknown key, `open` with
  a removed part in each view, and a removed part with a removed parent.
- The five roles (D204, `specs/roles.spec.js`): the page of a language that
  the tool does not read. The Rust test `roles` makes it with a throwaway reader
  (`IKARITA_ROLES_PAGE`). Each role has its shape, its word and, for an outside service and
  a job, its sign; the legend explains the signs only on this map; and the
  checks 1 to 6 pass on each level and view, on ink and on paper.
- The change view: the card of a removed part; the lists of the card
  show no removed relation; a part of now whose level exists only in the
  compared map (no button in the structure view and the impact view, the
  button in the change view).
- The keys: Escape in each of its steps; Enter and the arrow keys in the
  tree; the order of Tab.
- The rows of the list "Parts" (D750 to D757): `treeModel` runs in Node,
  with no browser, on small snapshots: the parts under a file and under a
  folder, a chain of folders, the reasons, the parts outside the folder,
  the names with a digit or a sign, and the removed rows. The list of three
  repositories has the rows of the page of GitHub: the test makes them
  from `git ls-tree`. In Rust, each example of `testdata/examples/` has the
  rows of its disk, and each part has one row. In the browser: a person
  finds each folder of a PHP app and its reason with no click, the focus
  shows the reason of a file, and a file that is in no commit is in the
  local page and in no page that leaves the computer.
- A person finds the parts (33b, `specs/find.spec.js`): for a CakePHP app and
  a Laravel app a list of questions, each with one right answer in the first
  picture or in the card after one click.
- The picture of a request (`specs/request.spec.js`): each folder at the top
  has a box, for CakePHP, Laravel, Rust and Go (D759); the click on a quiet box
  and on its row; the quiet lines; the field of the routes; an App in a
  subfolder. The automatic check also runs on the CakePHP app and the Laravel
  app: a box can be in the frame of its folder.
- The map in a frame (D169): the browser of the test serves a page with
  the map in a frame of the same origin, below the first screen; when the
  map starts, opens a level and goes home, the page around it stays at
  the scroll position 0, and the address of home in the frame has no `#`.
  The spec turns off the offline mode (Firefox refuses a routed
  navigation in it) and aborts each request that it does not serve. With
  a short window, the row of the selected part scrolls into the aside,
  and the page does not scroll.
- The wheel of a map in a frame (D170), in the same frame: not active,
  the wheel (also with Ctrl) does not change the `viewBox`, is not
  prevented and scrolls the page around it, and there is no border (the
  test reads the `viewBox` at each wheel event in the frame, because the
  page can zoom after Ctrl and the wheel); a
  click on a box makes the map active and selects the box, the border has
  the colour of `--accent`, and the wheel changes the `viewBox`, is
  prevented and does not scroll the page around it; a click in the tree,
  a click in the page around the frame, and Escape after its other steps
  make it not active. In the top window the wheel moves the picture at
  once, with no border. With a touch screen (pointer events of the type
  `touch`): in the frame a move of one finger does not change the
  `viewBox`, the map does not become active, and a tap selects a box; in
  the top window a move of one finger changes the `viewBox`.
- The fit (D171): on the page of `example-shop` with its removed part, in
  a window of 1600 × 640, after `Fit` the space between the lowest box and
  the line of facts is less than 50 px in the structure view and the
  impact view (it was 153 px), and also in the change view, which shows
  the removed part; a box keeps its place in the picture. In a window of
  1100 × 600: at the automatic fit, a switch to the change view fits
  again and shows each box, and back to the structure view and to the
  impact view gives the first `viewBox`; after a wheel, `−` or a move with
  the pointer, a switch of the view keeps the scale and the place of a
  box in the window (0.5 px), and so does a new size of the window; after
  `Fit`, a new size of the window fits again. A start with `view=change`
  and a selected removed part shows the box at the left of the card and
  above the line of facts; after a selection and a switch to the impact
  view, the selected box is still at the left of the card.
- A picture with many lines (D840 to D843, `specs/many-lines.spec.js`), on
  the 140 lines of the crates of `example-fleet`: which lines show at rest,
  under the pointer, with the focus of the keyboard and with a selection,
  in the three views; the ways of an indirect box, as lines and in words;
  the same places in the structure and the impact; a small picture keeps
  its lines.
- Share position (D168): in the modes `file` and `shared` the link, when
  the browser copies and when it refuses.
- Share in the mode `local` (D192 to D194), against the local share
  service, in the three browsers (`specs/send.spec.js`): no request
  before the click; after it, one `POST` to the service, whose body
  starts with `IKS1` and holds no name of the map and no key; the copied
  link (a stand-in of the clipboard with `ClipboardItem`, one with
  `writeText` only, and the real clipboard of Chromium) opens the map at
  its position; the kept token has only `id`, `service`, `token` and
  `expires`; `Delete link` deletes the share (the link then gives the
  page `not-found`) and its token; a refused copy shows the link in a
  selected read-only field; a browser with no storage says so; a service
  that is down, and the default service with no network, give the reason
  and the command. The page of `open --out` sends nothing.
- The history: open a level, select two parts, change the view; then Back
  goes to the view before, then to the level before.
- The links to the code: each form of `origin` and the result (accepted,
  refused), a commit that no branch of `origin` contains, a changed file,
  a removed part.
- The page of a local file: the page opens from a `file:` address with no
  network, and `localStorage` that throws an error does not stop it.
- The kept ground and tree, in two steps: a click on the switch and on
  `Parts` writes `ikarita.ground` and `ikarita.tree`; a page load with
  these keys (written before the first script of the page) starts on
  paper with the tree hidden, also after a reload. No test reloads right
  after a click: in Chromium the write reaches the store of the browser
  after the click, so such a reload can read the store before it (a
  flaky test, about 1 run in 150 under load).
- The size of the page of `example-fleet` and the speed of the first
  drawing (above). The size test makes the page with `open --out`, with
  `example-fleet-before` as the compared point, and fails when the file
  without its style and its script has more than 285000 bytes (D338). A
  test of the view crate fails when the style and the script of one of
  the three deliveries have more than 180000 bytes, and the browser test
  checks the same for the page of `open --out` and the local page (D336).
- The content policy: the page has one policy, before each script and
  style; it has only the directives above; each inline script and style
  block of the page matches one hash of it, and each hash matches a
  block; the page has no inline event handler. A page of the mode
  `local` has `connect-src` with only its share service and the `<meta>`
  of the service; the page of `open --out` has neither (also the tests of
  `open --service` in `tests/commands/open_service.rs`). In the automatic check of
  the page, the console has no report of a violation of the policy.

The test goes from one combination to the next by a new text after `#`,
as a person who changes the address does. WebKit, as Safari, ignores a
change of the address after about 100 changes in 10 seconds, so in WebKit
the test waits 110 ms after each change.

## What the test needs in the repository of ikarita

- Playwright with its three engines, Chromium, Firefox and WebKit, which
  the CI installs in a step before the tests, so that no test downloads
  a browser. Safari itself is tested by hand before each release.
- The pages of the examples, made by the tool of the same build.
- [The tests and the release](/spec/16b-tests-release.md) owns the
  tooling: where the test lives (`tests/browser/`), how it gets the
  browsers, and the command that runs it.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D81 | The switch and the start on the kept ground |
| D91 | The size and the speed |
| D93, D115 | The colour tokens |
| D97 | The two grounds; The switch and the start on the kept ground |
| D98 | The look |
| D103 | The switch and the start on the kept ground |
| D107 | The look (the font file) |
| D162 | The size and the speed (the limits of the page and of the script) |
| D167 | Other tests of the page (the rows of the tree) |
| D168 | Other tests of the page (Share position) |
| D169 | Other tests of the page (the map in a frame) |
| D170 | Other tests of the page (the wheel of a map in a frame) |
| D171 | Other tests of the page (the fit) |
| D192 | The content policy (`connect-src` of a page of the mode `local`); Other tests of the page (Share) |
| D193, D194 | Other tests of the page (Share) |
| D195 | The size and the speed (the limit of the script) |
| D335 | The size and the speed (the script files of each delivery) |
| D336 | The size and the speed (the limit of each delivery); The automatic check of the page (the size) |
| D337 | The size and the speed (style rules with the same body) |
| D338 | The size and the speed (the page limit counts the data and the HTML); The automatic check of the page (the size) |
| D339 | The size and the speed (each run is a new page load; the CPU 4 times slower) |
| D712 | The size and the speed (the reference page) |
| D1099 | The size and the speed (the first picture reads its own level) |
| D1169 | The size and the speed (the fastest third; a measurement that is not valid) |
| D1142 | The content policy; The size and the speed (the later code) |
| D499 | The colour tokens (`--dot`, `--frame-fill`) |

# Related

- [The interactive page](/spec/12a-interactive-page.md)
- [The map of a level](/spec/12b-page-map.md)
- [The views and the marks](/spec/12c-page-views.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [The example repositories](/spec/03b-example-repositories.md)
- [The core: the impact](/spec/07d-core-impact.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The tests and the release](/spec/16b-tests-release.md)
