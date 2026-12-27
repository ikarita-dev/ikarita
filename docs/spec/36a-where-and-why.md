---
type: Spec
title: "ikarita spec 36a — where and why the code changed"
description: "The view Change of the local page lists the commits since the compared point with the reason that their messages give. A person selects one and sees only its places, the way of a request to them and the addresses to check. What the page says when there is no reason, the work that is not committed, the address, the data that never leaves the computer, the rule for agents, the size and the tests."
tags: [ikarita, spec, page, local-server]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T21:25:00+09:00" }
---

An agent changed the code, and a person wants to understand it. The view
Change marked each changed box, but it added all commits together: it said
where, and not why, and not which places belong to one piece of work. This
part answers question 3 of the [brief](/brief.md), what changed, with the
reason beside the place (I10 of the [initiatives](/initiatives.md)). The
owner accepted the form from its pictures on 2026-12-25.

The view Change itself is in [12c](/spec/12c-page-views.md), the local
server in [23b](/spec/23b-local-server.md).

# What the person sees

## The list

**(D930)** In the view Change, the list of the changes stands at the right,
in the place of the card. The list "Parts" closes, and the picture is
complete at the left of the list.

- One row for each commit after the compared point, newest first, under its
  day. A merge has no row: its commits have one.
- A row has the subject, the first paragraph of the reason in two lines, and
  the places as the picture names them. A place with no box in this picture
  has the name of its folder.
- A start such as `feat(voice):` is for programs: it stays, and it is quiet.
- **A quiet row**: a commit with only documents, tests, CI or files of the
  top folder (`Cargo.lock`) has a small grey row with no line for the reason.
  Its card has the reason. The files decide this, not the word in the
  subject.
- The first 40 changes show. The row `and <n> older` opens the others.
- With no change in the list, the view Change is as before.

**(D931) Work that is not committed** has the first row, `Not committed yet`,
under `Now`, with its places and no reason. An agent often stops before the
commit, and this is the work that the person wants to see first.

## One change

A click on a row, or Enter:

- The picture stays at its place. Only the boxes of this change have a mark.
  A place with only documents or tests has a weaker one. The other boxes are
  quiet, and a person can still read them.
- **The way**: the line from `request` through the routes to the marked
  boxes is bright, with its words (`runs`, `asks`). It comes from the
  addresses to check ([33c](/spec/33c-request-map-rust.md)). With at most 10
  addresses, the code that answers them is bright too. When this code is
  behind the row `+19 more`, the line goes to this row, and the row says
  `changed inside` when a file of the change is there. A line can start at an
  open folder that holds the code that answers, such as `app/` of a Next.js
  app (D942). With more than 10 addresses, the lines of the way still show, for
  example from `controllers/` to `models/` in a Rails app. The picture hides some
  lines: one that goes from the code that answers to a marked box shows when no
  other line goes to this box.
- **(D932)** A marked box that no bright line reaches says **`no line here`**.
  A reader looks for the way to each marked box, and must know that the map
  has none. A small box shows it when it has the room; its tooltip and the
  card always say it. A picture with no request does not say it, and a box of
  an App that the map does not follow (Django) does not say it (D938). A file
  behind the row `+1 more` of an open folder has no box: the row says `changed
  inside`, and the card says that no address uses the change.
- The card has the subject, the day, the short hash, `3 of 14`, the buttons
  `All changes`, `Newer` and `Older`, and then:
  1. **Why**: the reason.
  2. **Different now**: what each address does that it did not do before
     ([36b](/spec/36b-address-before-after.md)).
  3. **Addresses to check**: the first 6 addresses, then the others behind
     a row. The words with no address are below.
  4. **Where**: the places with their files. Documents and tests are closed.
- Escape, or `All changes`, goes back to the list and to the same row.
- The list and the card of a change fold to one line, and the marks stay
  ([12e](/spec/12e-page-card.md), D1076).

## The addresses that the map does not have

**(D938)** The App of the changed files decides what the card says:

| Case | The words under "Addresses to check" |
| --- | --- |
| the map follows the App, and no address uses the change | `The map found no address that uses this change.` |
| the same, and the map of now could not read a file that says which parts there are (D1013) | `ikarita cannot read <file>:<line>, so it does not know all addresses.` |
| the map does not follow the App yet (Django, Symfony, Sinatra and each other website) | `The map does not know the addresses for this framework yet.` |
| only documents, tests, CI or files of the top folder | no such part |
| a program or a library that answers no request | no such part |

The first sentence is also for a library of Rust or Go, when an App that the map
follows is in the same repository: the map follows its routes through the
library. A change in two Apps says the sentence of each one, with its name before it
(`shop: …`); an App with addresses has its list.

**(D939)** The title, the number on a box and the row `+n more` count addresses:
the title counts only the Apps that have an address in the list. A path is one
address, also when GET and POST run different code and have a row each
([33a](/spec/33a-request-map.md)).

## Who says the reason

**(D933)** A person asked if a language model writes this text. So the page
makes the source clear:

| Case | The words under "Why" |
| --- | --- |
| the message has a text after the subject | `From the commit message · <author>`, then the text |
| git has no name for the author, or the name is an e-mail address | `From the commit message`, then the text |
| the message has only a subject | `The commit gives no reason.` |
| not committed | `This work is not committed yet, so it has no reason yet.` |

The list says at its top: `The words come from the commit messages: ikarita
writes none of them.` ikarita never makes a reason, and never guesses one from
the code. It leaves out the last lines for programs (`Signed-off-by:`) and
the block of data of a bot after `---`.

# The address

**(D934)** The position has one more key, `commit`
([12f](/spec/12f-page-position-keys.md)): the first 10 characters of the
hash, or `now` for the work that is not committed. It is there only with
`view=change`. So a new load, Back and Forward keep the change, and
`ikarita open 'view=change&commit=1a2b3c4'` opens it. A person can write
a shorter hash. When the list does not have the commit, the page shows the
list with the notice `The position names a commit that is not in this list of
changes: <value>.`

# What never leaves the computer

**(D935)** A commit message can hold the name of a customer or of a person.
So the messages, the names of the authors and the hashes of the list are in no
snapshot ([14a](/spec/14a-sharing.md)):

- **Only the local server gives them**, at `GET /reasons`, with the key of the
  page. git is asked at this request, up to the commit of the map.
- **A shared map and a page in a file** (`open --out`, or `open` with no
  server, [23c](/spec/23c-open-for-an-agent.md)) have no message and no script
  that can show one. They show the view Change as before, and ignore the key
  `commit`. The page in a file of `open` says it: `This page has no list of
  commits. Run ikarita open in a terminal to see it.`
- **`Share`, `ikarita share` and `open --out` leave out the key `commit`.**

Others wrote the messages, and the repository can be a clone from a stranger:
each text goes in as a text node, never as HTML. A text of the reason has the
forms of a description (paragraphs, lists, code between backticks).

The files `/why.js` and `/why.css` hold this part of the page. Like the edit
part (D391), only the server sends them, they hold no data, and no delivery
holds them.

# The rule for agents

**(D936)** The page can only show a reason that somebody wrote. In a study of
five repositories, 11 to 162 of the last 200 commits had a text, and often it
said what the code does. So the block of `AGENTS.md`
([10b](/spec/10b-commands-map-check.md)) and the skill
([15](/spec/15-skill.md)) ask the agent: write the reason in the body of each
commit; say what was wrong or missing for the user, in words that a person who
reads no code understands; do not say what the code does; never invent a
reason. A repository can have its own rules for a message, so the agent keeps
its style for the subject.

# The size

**(D937)**

| What | Bytes | Limit |
| --- | --- | --- |
| `/why.js` and `/why.css`, as the server sends them | 21 478 | 21 500 (D1023) |
| the style and the script of the local page | 223 703 | 224 000 (D997) |

**The time.** The page asks for the reasons while it draws, and never waits for
them: with no answer, the first picture and its marks show, and the list
comes later. The answer draws the page again in the view Change, or with a
commit in the address. It never takes away what the person does then: a press
of a button counts, the field of a description keeps the focus and its text,
and the text of a file stays open. The middle of 7 loads on a laptop with other work, on
2026-12-26:

| Repository | Commits in the list | First picture | `GET /reasons` |
| --- | --- | --- | --- |
| ikarita, nearly its complete history | 970 | 313 ms | 271 ms, at most 364 |
| ikarita | 215 | 354 ms | 240 ms, at most 316 |
| BookStack | 24 | 170 ms | 80 ms |
| miniflux | 15 | 116 ms | 53 ms |

The answer has two calls of git: the commits, and the files that are not
committed.

# The limits

- A commit names the files that it touched. A later commit can have changed the
  same lines again; the list does not say it.
- A file that many addresses can use gives a long list of addresses.
- A squash or a rebase that drops the text of the commits drops the reason.
- The list needs 390 px, so the picture is smaller beside it.

# The tests

- **Rust**: `src/commands/open/reasons.rs` (the words of a person, the lines
  for programs, no e-mail address, no file of the map), `crates/git`
  (the commits, a merge, a hostile text, names of files), `src/position/`
  (the key `commit`), `src/serve/tests.rs` and `tests/commands/served.rs` (the
  key of the page; no message in the served page and in `open --out`).
- **The browser** (`why.spec.js`; Chromium, Firefox and WebKit): the list, one
  change, the source, no reason, `no line here`, work that is not committed,
  the address, the keys, a message with HTML, a server that does not answer
  yet, and what leaves the computer. `why-check.spec.js`: each case of D938,
  also with two Apps in one repository, the numbers of D939, and a change in a
  Next.js app (D942).

# Out of scope

- The reason in a shared map, as a choice of the person who shares.
- The text of a pull request, of an issue or of a merge.
- A change of the text of a message.

# Related

- [open for an agent](/spec/23c-open-for-an-agent.md)
- [The views](/spec/12c-page-views.md)
- [What an address does now that it did not do before](/spec/36b-address-before-after.md)
- [The local server](/spec/23b-local-server.md)
- [Sharing](/spec/14a-sharing.md)
- [Decisions](/decisions.md)
