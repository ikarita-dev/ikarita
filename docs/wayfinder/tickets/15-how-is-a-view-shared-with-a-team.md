---
type: Ticket
title: "How is a view shared with a team?"
description: "How does a developer share the interactive view with team members by a web link, and what runs behind that link?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["11"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T18:03:35+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

How does a developer share the interactive view with team members by a web link, and what runs behind that link?

The owner wants a web version, for example under `mobayilo.com` or a new domain, so that team members can exchange views by link, as PR Lens does with its hosted canvas (a link holds an identifier and the position of the viewer).

Decide:

- What the link opens: a fixed snapshot of one commit, or the current view of a branch.
- Already decided (D23): in v0 the link is read-only and opens the same view at the same part. Comments and live collaboration come later; the design keeps the door open for them.
- Who can open a link, and how the map of a private repository is protected.
- What runs behind the link: static files on a host, or a service with storage.
- How this fits an open-source tool: whether the sharing service is part of the open-source project, and whether other people can host their own.
- The domain. Links that people keep break when the domain changes, so the domain is chosen before the first public link.

Known facts: the interactive view can be one self-contained HTML file that works offline (see [Which tools can draw an interactive architecture view?](/wayfinder/tickets/04-which-tools-can-draw-an-interactive-architecture-view.md)). The owner's stack for hosted services is Rust on Cloudflare Workers with D1 and R2.

## Notes

Recorded 2026-12-11, from
[ticket 07](/wayfinder/tickets/07-which-views-does-v0-show.md).

- The link must hold the view (structure, change or impact), the open part
  and the selected part, so that the team member sees the same thing (D23,
  D38, D41).
- The change view compares with "the last time the owner looked" (D8). That
  marker belongs to one person. Decide what a team member sees when a link
  to the change view is opened.

Recorded 2026-12-12, from
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The thing to share is one page** (D61). `open` writes the interactive
  view as one page that contains everything. Sharing can put this same page
  behind a link, so a second version of the view is not necessary.
- **The page has no server behind it in v0.** So the view, the open part
  and the selected part must be in the link itself.
- **Sharing gets its command in this ticket** (D57 names only `map`,
  `check`, `open` and `skill`). The tool has no account in v0.

Recorded 2026-12-12, after the owner chose the name of the product (D62).

- **A candidate for the domain: `ikarita.dev`.** The owner proposed it. It
  was not registered on 2026-12-12. `ikarita.com` expired on 2026-12-03 and
  is not free yet. `ikarita.io` has a high price. This ticket decides the
  domain.

Recorded 2026-12-12, from
[ticket 12](/wayfinder/tickets/12-which-licence.md).

- **The tool has the licence `MIT OR Apache-2.0`** (D63), so a company can
  sell a hosted version. Decide if a hosted service of the owner has the
  same licence or a stricter one, in its own repository.
- **A shared page belongs to the owner of the repository that it shows**
  (D64).

Recorded 2026-12-12, from
[ticket 10](/wayfinder/tickets/10-how-is-freshness-enforced.md).

- **The committed map of a commit is always the map of that commit** (D66).
  So a link can name a commit, and the page behind it does not change.
- **The age of a description and the "last looked" marker are not in a
  committed file** (D69). Decide if a shared page shows them.

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO.

**A shared link opens a fixed snapshot of the map. The share service stores
it locked, and cannot read it. The page as a file is the second way, and
it needs no service.**

```text
 the developer                         the share service              the team member
┌────────────────────────┐      ┌─────────────────────────┐      ┌──────────────────────┐
│ `ikarita share`        │      │ stores data that it     │      │ opens the link       │
│ • locks the map data   │ ───► │ cannot read             │ ───► │ • the service gives  │
│   with a new key       │      │ • no account            │      │   the view           │
│ • sends the locked data│      │ • the key never arrives │      │ • the browser unlocks│
│ • prints the link, the │      │   here                  │      │   the data with the  │
│   key is inside it     │      │ • gives the view        │      │   key in the link    │
└────────────────────────┘      └─────────────────────────┘      └──────────────────────┘
```

| # | Decision |
| --- | --- |
| D80 | A shared link opens a **fixed snapshot**: exactly what the developer saw at that moment. It never changes afterwards. For the change view, the snapshot holds the two commits that the developer compared; the "last looked" marker of the team member is not used. |
| D81 | **The position is in the link.** The position is the view, the open part and the selected part. The address changes while the reader moves. The position has the same text in the local page and in the shared page. The local page has a control "copy position", and `ikarita share <position>` makes a link that opens there. |
| D82 | v0 has **two ways to share**. The file: `open` can write the page to a file, and the developer puts it on a host or sends it. The link: `ikarita share` sends the map to the share service and prints a short link. |
| D83 | **The share service cannot read the map.** The tool locks (encrypts) the map data on the developer's computer, with a new key for each share. The key is only in the part of the link after `#`, which a browser never sends to a server. The service stores only locked data. There is no account in v0. Each person who has the complete link can open the map. |
| D84 | `share` sends **only the map data, not a page**. The service gives the view, which is the same code as the view in the local page. Each share records the version of the tool, and the service keeps the view of each released version. `share` and `unshare` are the only commands that use the network. `share` prints the address and the size of what it sent. |
| D85 | **A link stops after 30 days by default.** The developer can choose a shorter time, or a longer time up to 90 days. `ikarita unshare <link>` deletes it immediately. The tool keeps the delete key of each share on the developer's computer, outside the repository. |
| D86 | The share service is **Rust on Cloudflare Workers with R2**. It holds only locked data, with a size limit and a limit of requests for each sender. It has **no database in v0**. |
| D87 | The code of the share service is **in the same repository, with the same licence** (D63). A developer can send to their own service with `ikarita share --service <address>` or with an environment variable. |
| D88 | The links are under **`ikarita.dev`**, in the form `https://ikarita.dev/s/<identifier>#<key and position>`. `/s/` stands for "share". The owner registers the domain before the first public link. |
| D89 | **A shared page says what it is.** One line shows the commit, the date of the snapshot and the date when the link stops. It also says when the snapshot includes changes that are not committed. The age of a description (D53) is shown as it was at the moment of the snapshot. `share` sends what `open` shows at that moment. |
| D90 | **The private link for a company team is after v0.** Only the signed-in members of one team can open such a link. In v0 a company can host its own share service behind its own sign-in, or put the file on an internal host. The design keeps the door open: each share is one item with its own identifier, and the form of the link does not change. |

**The domain is registered.** The owner registered `ikarita.dev` on
2026-12-12, at the registrar Cloudflare. The registration ends on
2027-12-12 unless it is renewed.

**The parts of a link:**

| Part | Example | Who sees it |
| --- | --- | --- |
| The address of the service | `https://ikarita.dev/s/` | the service |
| The identifier of the share | `<identifier>` | the service |
| The key | after `#` | only the browser |
| The position | after `#`, after the key | only the browser |

**Reasons:**

- **A fixed snapshot.** "The same view" (D23) is true only when the content
  cannot change. The committed map of a commit is the map of that commit
  (D66), so a snapshot always has a clear origin.
- **The position in the link.** A team member copies the address at any
  moment and sends the exact position to a colleague. One form of position
  for the local page and the shared page is less to learn and less to test.
  The local page has no network (D61), so the command sends and the page
  gives the position.
- **Two ways.** The file costs nothing, because the page exists already
  (D61). It serves a company that permits no outside service. The link is
  what the owner asked for in D22.
- **A service that cannot read.** The map of a private repository shows
  the names of its parts, its descriptions and its routes. A company
  accepts an outside service more easily when that service cannot read the
  data. No account is necessary, so sharing is one command (D57).
- **The data, not the page.** A first form of this decision sent the
  complete page, locked. That form was rejected: the service cannot read
  what it stores, so a bad person could put a false page, for example a
  false sign-in page, behind a link of the domain. When the service gives
  the view and the view draws the data as text and shapes only, a false
  page is not possible. Old links continue to work, because the service
  keeps the view of each released version.
- **A time limit.** The link is the secret. A link that stops limits the
  damage when it goes to a wrong person. A shared link is for a
  discussion; the record that stays is the committed map (D66).
- **Workers and R2.** This is the owner's stack. R2 can delete an item
  automatically after its time. A database becomes necessary only with
  accounts.
- **Same repository, same licence.** The view that the service gives is
  the one part that could take the key if it were changed. Open code and
  own hosting let a company check it or control it. A stricter licence
  protects nothing, because the service cannot read the data and is
  small. One repository keeps the tool and the service on the same format
  of locked data.
- **`ikarita.dev`.** The domain has the name of the product, so a reader
  does not learn a second name. A `.dev` address accepts only secure
  connections in a browser. `mobayilo.com` (D22) would tie an open-source
  tool to a company name.
- **One line on the shared page.** A team member must know that the page
  is a fixed picture of one moment and not the current state.

**The costs that the owner accepted:**

- Each person who gets the complete link can read the map, until the link
  stops or the developer deletes it.
- A person who opens a link trusts the service that gives the view. Own
  hosting is the answer for a company that does not accept this.
- Only the computer that made a share can delete it before its time.

**Named as later, not decided:**

| Thing | Note |
| --- | --- |
| The private link for a company team (D90) | It needs accounts, teams, a database and a sign-in. A candidate for the rule: who can read the repository on GitHub can open the link. |
| A link that shows the current state of a branch | It needs an owner of the link, thus an account. |
| Comments and live work together | D23. |
| The exact names of the options | The option of `open` that writes a file, the option of `share` for the time limit, the name of the environment variable. The spec decides. |
| The exact method to lock the data | A standard method that a browser has built in. The spec decides. |

**Consequences for later tickets:**

- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  prototype shows the position in the address, the control "copy
  position", and the line of a shared page. A note is on that ticket.
- The spec: the name of the product is now also in the domain and in the
  default address of the share service. The code defines that address in
  one place.

## Blocked by

- [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
