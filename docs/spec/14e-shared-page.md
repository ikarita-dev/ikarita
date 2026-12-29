---
type: Spec
title: "ikarita v0 spec — sharing: the shared page"
description: "Specifies what the browser does when it opens a shared link, each message, the line of a shared page, Share position in a shared page, the safety rules of the view and the headers, and the site of the share service: its pages, its guide and its live map."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T17:50:55+09:00" }
---

This file specifies the shared page: what the browser does from a shared
link to the map, each message when it cannot open the map, the line that
says what the page is (D89), "Share position" in a shared page, the safety
rules of the view and the headers of each page, and the home page and the
error pages of the share service (D180).

The view is the view code of the local page (D84). Its areas, its views
and the position are in
[The interactive page](/spec/12a-interactive-page.md). The unlock is in
[Sharing: the lock](/spec/14d-share-lock.md). The routes of the service
are in [The share service](/spec/14b-share-service.md).

# What the browser does

1. `GET /s/<identifier>`. The service answers with the view of the version
   of that share, or with its own page for a share that does not exist or
   that stopped ([The share service](/spec/14b-share-service.md)). The
   view loads `/v/<v>/ground.js` first in its head (no `defer`), which
   sets the ground before the first paint, then `/v/<v>/view.css` and
   `/v/<v>/view.js`. It has no inline script and no inline style.
2. The script of the view checks the features it needs: `crypto.subtle`
   (`importKey`, `decrypt`), `DecompressionStream` with `deflate-raw` (it
   makes one in a `try`), `TextDecoder` and `fetch`. When one is missing,
   it shows the message `no-feature`.
3. It reads `k` from the part after `#`. When `k` is missing, it shows
   `no-key`. When `k` is not 43 characters of base64url, it shows
   `wrong-key`.
4. It reads the identifier from the path (its last segment), and sends
   `fetch("/api/v1/shares/<identifier>", { cache: "no-store", credentials: "omit" })`.
   `404` gives `not-found`, `410` gives `stopped` (with the date of
   `expires` of the JSON error, as `YYYY-MM-DD` in UTC, the same form as
   the page `stopped` of the service), a failure of the network gives `no-network`, each other
   answer gives `service-error`.
5. It unlocks the bytes (the steps of the view in
   [Sharing: the lock](/spec/14d-share-lock.md)).
   A failure gives `wrong-key`. An unknown `snapshot` or `now.format`
   gives `unknown-format`.
6. It draws the snapshot with the view code of the local page (D84), in
   the mode `shared`, whatever the value `mode` of the snapshot. It starts
   at the position of the address only: an address with only `#k=<key>`
   is home, and `start` is not used
   ([The position](/spec/12f-page-position-keys.md)). The address keeps
   the key while the reader moves (D81), so the key is also
   in the history of the browser of each reader. This follows from D83:
   the complete link is the secret.

The view draws each value of the snapshot as text and shapes only, never
as HTML (D84, "Safety").

# The messages

A message fills the stage, under the heading `The map cannot be opened`.
The bar and the aside stay (D103). The heading and the message are
centred in the stage, in a column at most 560 px wide.
[The interactive page](/spec/12a-interactive-page.md) draws a message in
the same way.

| Name | Message |
| --- | --- |
| `no-key` | `This link is not complete: the key after # is missing, so the map cannot be opened. Ask the person who shared it for the complete link.` |
| `wrong-key` | `This link is not correct: its key does not open this map, or the data is damaged. Ask the person who shared it for the complete link.` |
| `not-found` | `This shared map does not exist. Its link may have stopped, or the person who shared it deleted it.` |
| `stopped` | `This shared link stopped on <date> UTC. The person who shared it can share the map again.` (`<date>` as `YYYY-MM-DD`, for example `2027-01-12`) |
| `no-feature` | `This browser cannot open a shared map. It needs the Web Crypto API and DecompressionStream with deflate-raw: Chrome or Edge 103, Firefox 113, Safari 16.4, or a newer version.` |
| `no-network` | `The map could not be loaded. Check the network, then load the page again.` |
| `service-error` | `The share service had an error. Load the page again later.` |
| `unknown-format` | `This map has a format that this page does not know. Load the page again; if the message stays, report it.` |

The service writes `not-found` and `stopped` with the same words on its
own pages.

# The line of a shared page

A shared page shows one line under the bar (D89):

```text
Shared snapshot · commit 3f2a9c1 · made 2026-12-13 08:15 UTC · this link stops on 2027-01-12 08:15 UTC
Shared snapshot · commit 3f2a9c1, with changes that are not committed · made 2026-12-13 08:15 UTC · this link stops on 2027-01-12 08:15 UTC
```

- The commit is the short commit. With no commit, the part is
  `no commit yet` in place of `commit 3f2a9c1`.
- `made` is the `made` of the snapshot. The stop date is the header
  `Ikarita-Expires` of the answer of step 4. Both are in UTC, to the
  minute.
- The ages of the descriptions are the `ages` of the snapshot, as they
  were (D89), never calculated again.
- A page that `open --out` wrote (the mode `file`) shows the line without
  the stop date:
  `Snapshot · commit 3f2a9c1 · made 2026-12-13 08:15 UTC`.

# Share position

In a shared page, "Share position" copies the full link: the address of
the page with `#k=<key>&<position>`. The tip says
`Link copied. Each person who has this link can open the map.` A shared
page has no share service, so it never has the button `Share` of a local
page. In the other modes, see
[The position](/spec/12f-page-position-keys.md).

# Safety

## The view draws no HTML

The view draws each value of the snapshot as text and shapes only: it uses
`textContent`, `createElement`, `createElementNS` and `setAttribute` with
values that are not `on…` names, and never `innerHTML`, `outerHTML`,
`insertAdjacentHTML`, `document.write`, `eval` or a link with a
`javascript:` address (D84). The reason: the service cannot read what it
stores, so a false page (for example a false sign-in page) must not be
possible under the domain of the service.

## The headers

Each answer has:

```text
Referrer-Policy: no-referrer
X-Content-Type-Options: nosniff
Strict-Transport-Security: max-age=63072000; includeSubDomains
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
Cross-Origin-Resource-Policy: same-origin
```

`Cross-Origin-Embedder-Policy` goes with `Cross-Origin-Opener-Policy`:
each file of a page is of the same origin, so the page is isolated, and
WebKit writes no console note that it is not (found at step 19).

The view of a share, the files of a view and each answer of the API have
the content policy below:

```text
Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'
```

The other answers have this policy with these differences only (D180):

| Answer | Difference | Why |
| --- | --- | --- |
| a page of the site, an error page, `/site/<path>`, `/robots.txt` | `font-src 'self'` is added; `connect-src` is left out | the two fonts of the site; the site has no `fetch` |
| `/` | as a page of the site, and `frame-src 'self'` | the live map in a frame |
| `/example`, `/example/rails`, `/examples/<name>` | `frame-ancestors 'self'` in place of `'none'`; `connect-src` is left out | only a page of the same origin can show the live map in a frame |

A shared map keeps `frame-ancestors 'none'`: no page, also of the same
origin, can show it in a frame. `/example` and `/example/rails` hold only the made-up
bike workshop of the examples. The frame needs no other header: both pages
have `Cross-Origin-Embedder-Policy: require-corp` and
`Cross-Origin-Resource-Policy: same-origin`.

So the page runs only its own scripts and style from the same origin, and
fetches only from the same origin. The view has no inline script and no
inline style, so the policy needs no hash: the script of the ground is
the file `ground.js` ([The grounds](/spec/12g-page-grounds-tests.md)),
and the script sets sizes only through the CSSOM
([The interactive page](/spec/12a-interactive-page.md)). `require-trusted-types-for` makes each
HTML sink fail in a browser that supports it. No answer has `Set-Cookie`.
No answer has an `Access-Control-Allow-Origin` header, except the answers
of `POST /api/v1/shares` and `DELETE /api/v1/shares/<id>` (and their
preflights) to a request with `Origin: null`, which get
`Access-Control-Allow-Origin: null` for the button `Share` of a local page
([The share service](/spec/14b-share-service.md), "A share from a local
page"; D193). No page loads anything from a third party.

| Route | `Cache-Control` |
| --- | --- |
| `/s/<id>`, each page of an error, each answer of `/api/` | `no-store` |
| `/v/<v>/<file>` | `public, max-age=31536000, immutable` |
| the pages of the site, `/example`, `/site/<path>`, `/robots.txt` | `public, max-age=3600` |

Each page of the site loads its style and its script with the version in
the address: `/site/site.css?v=<version>` and `/site/site.js?v=<version>`
(D201). The service serves the file of the path and does not read the
query. So after a release a browser fetches the new style and script,
and does not use the files of the release before it from its cache.

# The script of the view in a shared page

The view of the service has no data block. Its joined script has the
same source files as the local page (D84), but it holds `js/shared.js`
and not `js/start.js` or `js/sendshare.js` (D335): it starts the shared
page. The live map of the site uses the same view with a data block, so
the view starts from the data block when the page has one. It keeps the item `k=<key>` and
writes it first after `#` at each move
([The position](/spec/12f-page-position-keys.md)); the line of the page
uses the header `Ikarita-Expires` of the answer of step 4. A local page
does not hold `js/shared.js`, so this `fetch` is never in a local page.
The other `fetch` of the view, of the button `Share`
(`js/sendshare.js`), runs only after a click in a page of the mode
`local` that names its share service (D192); the view of the service and
the page of `open --out` do not hold that file (D335).

# The pages of the service

The site of the service (D180) has its own look: a white ground and a
flat look with no glow and no gradient (D499), the
fonts DM Sans and Inconsolata as files of the same origin (D181), a bar
with the name and the links, and a footer. The terminal windows stay
dark; the live map keeps the grounds of a map (D97). D98, D103 and D107 apply to the
pages of a map only. Each page fits a window from 360 px with no sideways
scroll, and works without JavaScript, except the tabs of the live map and
the `Copy` buttons, which show only with the script.

| Address | Page |
| --- | --- |
| `/` | the home page: what ikarita is, the live map of an example app with four questions as tabs, the sharing of a map, the install, what is on the map, and what is not on the map yet. Below the live map: a link to its code on GitHub, only for the app in Next.js, whose code has a public repository, and a line with links to the maps of three known public projects and to `Examples` |
| `/privacy` | that the service cannot read a shared map, what Cloudflare records, how long a link lives, how to report a shared map, the licence |
| `/guide/` | the guide, page 1 `Start`; `/guide` goes there with `301` |
| `/guide/<page>` | the short pages `the-architecture-now`, `what-each-part-does`, `see-a-change` (`What changed`), `what-a-change-impacts`, `share-with-your-team`, `use-it-with-your-agent`; and seven old pages which have only the links to the new places: `install-and-set-up`, `marks-and-words`, `languages-and-frameworks`, `keep-it-current`, `agents-and-json`, `limits`, `read-the-map` |
| `/docs/`, `/docs/<page>` | the Docs: 27 pages in six groups, one page for each question ([39a](/spec/39a-two-doors.md)); `/docs` goes to `/docs/` with `301` |
| `/example` | the live map: the view of this version with the snapshot of the bike workshop in Next.js (`js-next-workshop`) in its data block, in the mode `file` |
| `/example/rails` | the same app in Rails (`ruby-rails-workshop`) (D925) |
| `/examples` | the page `Examples` (the home page and the foot link to it), with a picture, the link to its code at the commit of the map, the date, the stack and the licence for each of five known public projects, Campfire first, what a person learns from its map and what is not on it. It says that the projects have no relation to ikarita |
| `/examples/<name>` | the map of one project: `miniflux`, `once-campfire`, `laravel-io`, `saas-starter`, `docs-rs` |
| `/robots.txt` | no search engine reads `/s/`, `/api/`, `/example` and the maps under `/examples/`; it names the sitemap |
| `/sitemap.xml` | the home page, the page `Examples`, the privacy page, the pages of the guide and the pages of the Docs (30b, D696, 39a) |
| `/setup.md` | the runbook that a coding agent follows, as markdown (30b, D692) |
| `/install.sh` | the install script, as text (30a, D531 to D534, D539) |
| `/llms.txt` | the page for agents, as text (30a, D536) |
| `/s/<id>` with no share | the page `not-found`, with `404` |
| each other address | the page `no-page`, with `404` |

- **The live map** is a page of a map: it has the look and the script of
  the view, from `/v/<v>/`. The home page shows it in a frame, as a bare map
  ([12b](/spec/12b-page-map.md), "A bare map"; D926), so that a person reads
  the words of the boxes with no zoom. The data
  block is not a script that runs, so the content policy needs no hash for
  it. In a frame the map follows D169 and D170. In a window under
  1080 px, the home page shows a picture of each view in place of the frame,
  because a page of a map in a frame has a minimum width of 1024 px (D784), and loads no live map.
- **The same app in Next.js and in Rails** (D925). Next.js shows first, with
  no choice. The choice is in the dark frame, in a column
  of its own at the left of the map: two small names, one above the other, and the
  selected one has a thin green border and green text (D943). So it covers no box,
  no line, no card and no bar of the map, at each place and size of the picture.
  Under 1180 px it is a row over the map, so that the map keeps its 1024 px; the
  target of each name is 44 px high there. They
  are two radio buttons in a group with the name `The same app in` for a screen
  reader, and the arrow keys work. The page loads one live map at a
  time, and the change of the app makes no step in the history. The commit
  that `What changed?` shows adds the payments with Stripe in the two apps.
- With no script, the picture of the first tab in Next.js shows, with no
  switch and no frame.
- A tab first fits the live map (its button `Fit`), then sets the
  position. A selected part can move the picture and end the automatic fit
  (D171); so each tab shows what a new load of its position shows, and the
  change view always shows the removed part.
- The live map starts on the ink ground with its tree hidden. The view
  reads both from `localStorage`, which the shared maps of the same origin
  also read. So `site.js` sets the two keys before it gives the frame its address, and
  gives back the values of the visitor when the frame has loaded.
- **The error pages** `not-found`, `stopped` and `service-error` have the
  heading `The map cannot be opened`, the message of "The messages", and
  the link `What is ikarita?` to `/`. They are about a shared map.
- **The page `no-page`** is for an unknown address outside `/s/` and
  `/api/`: the heading `This page does not exist`, the line `No page of
  ikarita has this address.`, and links to the home page and to the guide.
- The ways to install (30a, D530, D711), on the home page and on `Start`, in
  this order: `curl -fsSL https://ikarita.dev/install.sh | sh`;
  `cargo install ikarita --locked --version <version>` with "needs Rust
  1.89 or later and a C compiler"; on `Start` also
  `cargo binstall ikarita@<version>`, "an extra tool of cargo" (the home
  page links to it). Each has
  the version of the site: cargo finds a pre-release only by its exact
  version, and the install script installs the version of the site
  (D531). Before them, the home page and `Start` show the way with an
  agent: the line of the part `parts/prompt.html`, with `Copy` (30b, D690,
  D691). So the site goes live only with the release of its version
  ([The tests and the release](/spec/16b-tests-release.md), "The version of
  the site").
- **The hero of the home page** (D240) has the title `Understand any
  codebase at a glance.` (the one `<h1>`). Under it, the subtitle `The map
  of your code` is a paragraph, not a heading: smaller, in the accent
  colour. The lede says what the visitor gets, and one quiet line below it
  names the languages that ikarita reads (D246, D927). The owner said yes to
  the page on 2026-12-26, with its first sentence as it is. The hero has one column, with the title on one line at 1000 px and more,
  and no button: `Install` is in the bar (30b, D943). There is no window with commands: Install, Share and the guide
  have them. So the tabs and the start of the map are in the first screen at
  1440 x 900; on a phone, the tabs start there. The `og:image:alt` of each page names the title.
- **What ikarita needs** (D247) is at Install (`In your terminal`), and in
  the page `Start`: git 2.31 or later; `cargo` to read Rust code; `go` to
  read Go code; nothing more for TypeScript and JavaScript.
- **Where ikarita runs** (D108, D202) is at Install, on the line of the
  title, one row with no card: `macOS`,
  `Supported`; `Linux`, `Supported`; `Windows`, `Not yet`, in the quiet
  colour. Each platform has its own icon, drawn for the site, and its
  status is a text, not only a colour. Its detail is a tooltip, on hover
  and on focus of the keyboard, and is its description for a screen
  reader. At 560 px or less, the row is three columns, with the name over
  the status. The page `Start` shows the same row, smaller, under the
  sentence about the binary: the two pages use one part,
  `parts/platforms.html`.
- **The page `Commands`** shows the help of each command exactly as the
  program prints it, except `hook` (D183). The test `tests/site.rs` fails
  when the help changes and the page does not; `cargo xtask docs --write`
  writes the help into the page (39a).
- **The pictures** and the snapshot of the live map come from one script
  (D182): `node tests/browser/pictures/make.js`. It writes
  `site/example/next.json`, `site/example/rails.json` and the files of `site/img/`.
  Only with the word `projects` it makes the maps of the page `Examples`
  (`site/examples/<name>.json`) and their pictures, from the public
  repositories on GitHub; it runs nothing of a project. Each map is of one
  fixed commit and stays as it is until someone makes it again. So its page
  loads the view of the version that made it (`PROJECTS_VERSION` in
  `xtask/src/site/projects.rs`), which the service keeps (D84), and a new
  version of ikarita cannot break it. The preview of a
  link (`preview.png`, 1200 × 630) is the top of the home page.
  In the guide, a picture of the map is close (760 px wide, the width of
  the text column) and links to the picture of the complete window: it shows at its own size, so the text of a box is at
  least 11 px. In a narrower column it keeps its size and moves sideways
  in its frame.
- The sources are in `share-service/site/`. `cargo xtask view` writes
  `assets/site/` (`xtask/src/site.rs`): each page with the parts of
  `parts/` (the head, the bar, the footer, the platforms), the menu of the guide and the
  link to its next page; `site.css`, the files of `css/` joined in a fixed
  order; `site.js`; the fonts with their licence texts, the pictures and the
  icon as they are; `install.sh`, `llms.txt`, `setup.md` and `robots.txt`
  with their tokens replaced; `sitemap.xml`; `example.html` and `example-rails.html`; and `examples/<name>.html`. Only the tokens
  `{{DATE}}` and `{{REPORT}}` stay for the Worker
  ([The share service](/spec/14b-share-service.md)).

# Tests

1. The shared page with Playwright in Chromium, Firefox and WebKit, on
   each push, against the local service (`wrangler dev`;
   `tests/browser/specs/shared.spec.js`); Safari by hand
   before each release ([The tests and the release](/spec/16b-tests-release.md)): a link opens at its position; the line
   shows the dates of the answer; each message of "The messages"; a page
   with no `DecompressionStream` (the test removes it) shows `no-feature`.
   `no-key`, `wrong-key` and `unknown-format` come from real shares and
   links; `not-found`, `stopped`, `service-error` and `no-network` of the
   view come from answers of the API that the test gives in place of the
   service (or aborts). The pages `not-found`, `stopped` and
   `service-error` of the service come from the real service: the global
   setup stores the shares with the time offset 0, removes the view of
   one version, and starts the service again two days later. A share of each
   older version in `assets/v/`, with map data of format 1, opens with the
   view of its version (D84, D214).
2. The page draws a snapshot whose words, labels, descriptions and facts hold
   `<img src=x onerror=alert(1)>` and `<script>` as text, and no element
   other than those of the view is made.
3. The Content-Security-Policy reports no violation on each page, and
   `require-trusted-types-for` reports none in Chrome.
4. The headers of each route, and no `Set-Cookie` and no request to a
   third party (the test records each request of the browser).
5. "Share position" in a shared page copies the full link, with the key.

6. The site, in the three browsers (`tests/browser/specs/site.spec.js`):
   each route with its headers, no error, no violation and no request to
   another origin; each link inside the site and its fragment; the tabs,
   with the live map at their position and no jump of the page, each view complete after each other tab; the
   close pictures at their own size; `Copy`;
   the title, the subtitle and the lede of the hero in the first screen
   (D240); no button in the hero, and each platform with its name, its status and
   its tooltip on focus and on hover, at each width below (D202);
   the menu of the guide with the keyboard, and without JavaScript; no
   sideways scroll and nothing cut off at 360, 390, 768, 1024 and 1440 px;
   the contrast of AA (4.5, or 3 for a large text) of each text; the
   order of the ways to install, `/install.sh` and `/llms.txt` as text
   with the version of the site, the way with an agent
   (30b, "Tests"), and no inline code that breaks over
   two lines at 360 and 390 px.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D64 | The pages of the service |
| D80, D89 | The line of a shared page |
| D81 | What the browser does (6); Share position |
| D83 | What the browser does |
| D84 | What the browser does; Safety |
| D103, D104 | The messages; The pages of the service (the pages of a map only) |
| D144, D180 to D183 | The headers; The pages of the service; Tests (6) |
| D168 | Share position |
| D192, D193 | Share position; The headers (`Access-Control-Allow-Origin`); The script of the view in a shared page |
| D201 | The headers (the version in the address of the style and the script) |
| D202 | The pages of the service (where ikarita runs); Tests (6) |

# Related

- [Sharing: the snapshot and the link](/spec/14a-sharing.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [The share service](/spec/14b-share-service.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The position and the keys](/spec/12f-page-position-keys.md)
- [The grounds and the tests](/spec/12g-page-grounds-tests.md)
- [The tests and the release](/spec/16b-tests-release.md)
