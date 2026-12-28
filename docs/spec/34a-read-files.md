---
type: Spec
title: "ikarita spec 34a — read a file in the map"
description: "A click on a file of the list Parts opens its text over the map of ikarita open: a Markdown file as a formatted document, each other text file with line numbers. How the server finds and opens the file, how a hostile file stays text, the links, the files that ikarita does not show, the limits, the history of the browser, the pages with no server, the size and the tests."
tags: [ikarita, spec, page, local-server]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T05:29:32+09:00" }
---

A person looks at the map and wants to read a file: a document that says
why, or the code of a part. Before, the list "Parts" showed the name of each
file and a click opened nothing. The owner asked for the documents on
2026-12-25 (I7 of the [initiatives](/initiatives.md)). It helps with question 2
of the [brief](/brief.md), what each part does: the person reads the
source and does not leave the map.

This file says what the person sees, how the page gets the text, and how a
hostile file stays only text. The local server is in
[23b](/spec/23b-local-server.md).

# What the person sees

**(D810, D811)**

- **A file with no card**: one click on its row in the list, or Enter,
  opens its text.
- **A part of the map with a place in a file**: a click on its row does what
  it did before (12d). The part keeps its card and its place in the picture.
  The card has one more button, `Read the file`, before `Close`. When the
  part has a line, the text starts at this line. A removed part has no
  button. A folder has the link `Open the folder on GitHub`, when it has an
  address there (D1113). Reason: a text over the
  picture at each click would hide the answer to "what does it impact".
- **A place in the code** (D1111): in each list of a card (`Uses`, `Used by`,
  `Code`, the entry points, the steps of an address, the place of a table) a
  plain click on a place of now, or Enter, opens the text at this line, and
  the line has its mark. The card is there again when the text closes, with
  the focus on the place. A click with Cmd, Ctrl or Shift, or with the middle
  button, opens the place on GitHub when it has an address there (12e). A
  place with no address opens its text too. A place of the compared point
  (a removed part, line or entry point) stays a link to GitHub, because the
  disk has another text. A folder stays as it is in 12e. The text shows some
  lines above the line with the mark.
- **Each other name of a file in a card** (D1113): the rows of `Inside`, the
  files of a change and the files of a fact open in the same way, and the
  focus is on the name again when the text closes
  ([12e](/spec/12e-page-card.md), "A name is never dead").
- **The mark of a line**: a quiet background over the number and the text, as
  wide as the text, also when it scrolls to the side. When the text gets the
  focus, a screen reader says the file, the number of the line and its words.
- **The place of the text**: it covers the picture and the card, not the
  list. So the person can click the next file. The bar at the top stays.
- **The head**: the path of the file, the quiet link `On GitHub`, `Back` when
  another text was open before, and `Close`. The link goes to the same file at
  the commit of the map, and to the line that has the mark, in a new tab; its
  title says the commit. It shows only when the file has an address (12e): not
  for a file that is in no commit, and not when the commit is not on GitHub.
- **A Markdown file** (`.md`, `.mdx`, `.markdown`): headings, lists, tables,
  task lists, code, quotes with their alert words (`Note`, `Warning`),
  footnotes and links. A line has at most 80 characters. The columns of a
  table follow their content, and a table can have 120 characters. A wide
  table and a long line of code scroll in their own box.
- **Front matter** is one closed line, `Front matter · <title>`, that the
  person can open. When the document has no heading of level 1, the title
  of the front matter is its heading.
- **Each other text file**: plain text with line numbers. There are no
  colours of a syntax. The text does not wrap. The line between the numbers and
  the text goes to the bottom of the reader, also below a short text.
- **The mark in the list**: the row of the file that shows has one look, a 1 px
  line and a background, for a file and for a part. The selected part has
  no mark in this time.
- **The text is the one of now**: the server reads the file at each click.

## How it closes

| Action | Result |
| --- | --- |
| Escape, `Close` | the map as it was; the focus goes to the row or to the button that opened the last text |
| a view, a level of the path, home, a row with a place in the picture | the text closes and the picture shows |
| Back of the browser, `Back` in the head | the text before at its place, else the map |
| Forward of the browser | the text again |

Each text has one entry in the history of the browser, with the same
address as the map (D815). When the text closes, its entries go. When the
person goes to another position from a text, the entry of the text becomes
the one of the new position. So Back never does nothing. The address never
holds the name of a file, so `Share` never sends it.

## A page with no server

A shared map, the page of `open --out` and the page in a file of `open`
([23c](/spec/23c-open-for-an-agent.md)) have no server. They never hold the text of a file, and they
have no button `Read the file`. When the map has the address of the project on
GitHub (`codeLinks.now`, 12e), the files open there (D1111):

- **A file with no part** is a link: its row has the sign `↗` after the name,
  and a screen reader says `Opens on GitHub in a new tab`. A click at any
  place of the row, or Enter, opens the file at the commit of the map in a new
  tab. It is a link of the browser, so Cmd, Ctrl and the middle button work.
- **A file with a part** keeps its card. In the place of `Read the file` the
  card has the link `Read the file on GitHub`, to the line of the part.
- **A file in the card of its folder** is the same link as its row in the list,
  with the sign `↗` (D1113).
- A removed file, and a file that is in no commit, is no link.

With no such address, a click on a file with no part gives it the focus, and a
quiet line under the list says: `To read a file, run "ikarita open" on your
own computer.`

The map covers only GitHub here: a project on another host has no address, and
its page shows the quiet line.

# How the page gets the text

**(D812)** `POST /read` with `{ "file": "<path>" }`. The rules of 23b hold:
the `Host`, the key, the `Origin`, the body of at most 16 KiB, and
`Cache-Control: no-store`. The name is in the body, so it is in no address.

| Answer | Content |
| --- | --- |
| 200, a Markdown file | `{ file, tree }` |
| 200, another text file | `{ file, text }`, with `note` when a Markdown file shows as plain text |
| 400 | the request names no file |
| 404 | the name is not in the list, or the file is not there any more |
| 422 | a secret, more than 1 MB, not text, a link, or not a file |

An error has a sentence, and the page shows it in the place of the text.

The files `/read.js` and `/read.css` hold the part of the page that shows a
text. Like the edit part (D391), only the server sends them, they hold no
data, and no delivery holds them.

## The tree

The server reads the Markdown with `pulldown-cmark`
([16d](/spec/16d-libraries.md)), without its writer of HTML, and sends a
tree of JSON. A node is a text, or `[<name>, <values>?, <node>...]`. The page
has a fixed list of names and makes one element for each. A name that the
page does not know gives only the texts inside it.

Reason for the server and not a script in the page: the parser is a kept
library with a strict type for each event; the script of the page stays small
and never sees the Markdown (D91: no library in the page).

# Safety

**(D813)** The repository can be a clone from a stranger, and the page holds a
key that can write descriptions and make commits. So each file is hostile.
Each rule has a test.

1. **Only a name of the list.** The server looks for the exact name in the
   paths that git gave when `open` started. This is the list of the map. A
   name with `..`, an absolute path, another case or another Unicode form is
   not in it: 404. The server opens the name of its list, not the one of the
   request.
2. **No link on the way.** The server opens each folder of the path from the
   root, and then the file, and follows no symbolic link. So a folder that
   becomes a link gives nothing.
3. **A listed link has one step.** It opens only when the system resolves it
   to exactly one other file of the list, with no second link on the way.
   Rules 2 and 4 hold for this file, and the page shows its real name. So a
   link `README.md` to `.env` shows nothing.
4. **No secret.** See "The files that ikarita does not show".
5. **Only a regular file**: no socket, no device, no pipe. The server never
   waits for one.
6. **HTML is never HTML.** The page makes elements and text nodes only. It
   keeps the content policy with `require-trusted-types-for 'script'`. No
   element gets an `id`, so a heading cannot take the name of an element of
   the page.
7. **Links**: `http`, `https` and `mailto` go to a new tab with
   `rel="noopener noreferrer"`. Each other scheme, an address with `//` first
   and an address with a control character are no link. The server and the page
   each check it.
8. **The page loads nothing.** An image shows its other text and its address.

## HTML in a Markdown file

**(D814)** Many README files start with HTML: a logo in the centre, badges, a
title. The reader sees the plain text in it, with each tag, comment, script
and style left out. A line of a block (`<p>`, `<li>`, `<br>`, a row of a table)
is a paragraph, and `<h1>` to `<h6>` is a heading. A block with only images
and tags shows nothing. A tag inside a line of text is left out, and `<br>` is a
new line. A link inside a block of HTML is only its words.

## Links

- A relative link is from the folder of the file. A link that starts with `/`
  is from the root of the repository, else from a folder above the file:
  the documents of an OKF bundle write their links from the folder of the
  bundle.
- `#<heading>` goes to the heading with the name that GitHub gives it, and
  `#L<n>` to a line of a text file.
- A link to a file that is not in the list is no link. It has a dotted line,
  and its title says where it goes.

## The files that ikarita does not show

A person can show the page to other people. So the page never shows a file
that usually holds a secret, also when git has it. It says: `ikarita does not
show this kind of file, because it usually holds a password or a key.` The rule
reads only the name, in any case:

- `.env`, `.env.*` and `*.env`, but not `.env.example` and `.env.sample`;
  `.envrc`; `.dev.vars` and `.dev.vars.*`, but not `*.example`;
- `*.pem`, `*.key`, `*.p8`, `*.p12`, `*.pfx`, `*.jks`, `*.keystore`, `*.ppk`,
  `*.kdbx`; `id_rsa`, `id_dsa`, `id_ecdsa`, `id_ed25519`;
- `credentials`, `secrets`, `service-account` and `client_secret`, alone or
  with the ending of a data file (`credentials.yml.enc`); not
  `credentials.rs`, which is code;
- `.netrc`, `_netrc`, `.pgpass`, `.pypirc`, `.htpasswd`, `.git-credentials`;
- `*.tfvars` and `*.tfstate`.

The rule cannot find a secret inside another file.

## Limits

- A file has at most 1 MB (1 000 000 bytes).
- A file with a zero byte, or that is not UTF-8, is not text.
- A Markdown file with more than 64 levels inside each other, or with more
  than 50 000 elements, shows as plain text, with a sentence that says why.
- The parser and the reader of HTML need a time that grows with the length of
  the file only. A test gives them files of about 1 MB that are made to be
  slow.

# The widths, the keys and a screen reader

- From 1024 px, the text is at the right of the list. Under 800 px it
  covers the complete window.
- The text is a region with the path as its name. When it opens, it gets the
  focus, so the arrow keys scroll it. The picture under it is `inert`.
- Each box that scrolls to the side has a Tab stop and a name.
- The line numbers are hidden from a screen reader and from a copy.

# The size

| What | Bytes | Limit |
| --- | --- | --- |
| `/read.js` and `/read.css`, as the server sends them | 14 107 | 16 000 |
| more in the style and script of the local page | about 900 | 1 500 |
| more in the program (release, macOS arm64) | about 350 000 (1.5 %) | none |

# The tests

- **Rust** (`src/serve/read/`): the names, the links, the secrets, the size
  and the form of the text, the tree, the addresses, the HTML, slow files;
  `src/serve/tests.rs`: the `Host`, the key, the `Origin`, `no-store`.
- **The view crate**: no delivery holds the part; its limit.
- **The browser** (`read.spec.js`, `read-hostile.spec.js`; Chromium, Firefox
  and WebKit): opening and closing, the focus, the mark, the history, the
  bar at the top, the links, a stopped server, both grounds at 1440, 1024 and
  390 px, a page with no server, a hostile document with no request and no
  violation of the content policy, large files.
- **How a file opens** (`open-file.spec.js`, the same browsers, 1440 and
  390 px): a click and the keys on a place, with and without an address on
  GitHub, the click with a key and with the middle button, the link in the
  head, a file that cannot show, and the list and the card of a page in a file
  and of a shared page. The test answers in place of GitHub.
- **No dead name** (`names.spec.js`, the same browsers): the cards of the five
  maps of the page Examples, in the three views, and the card of a change; each
  text that is a file or a folder of the map must be in a link or a button. The
  rows of the card of a folder, with a server and on GitHub, at 1440 and 390 px.
- By hand: the README files of three public repositories that start with HTML
  (fzf, bat and starship).

# Out of scope

- The colours of a syntax, a search in the text and an edit of the text.
- The images of the repository.
- An address without `<` and `>` in the text of a Markdown file is not a
  link.
- The JSX of an `.mdx` file: its tags are left out as HTML, and its `import`
  lines show as text.
- The old text of a file at the compared point.

# Related

- [The local server](/spec/23b-local-server.md)
- [The tree and the path](/spec/12d-page-tree-path.md)
- [The card](/spec/12e-page-card.md)
- [Decisions](/decisions.md)
