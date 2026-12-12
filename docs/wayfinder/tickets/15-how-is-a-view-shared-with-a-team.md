---
type: Ticket
title: "How is a view shared with a team?"
description: "How does a developer share the interactive view with team members by a web link, and what runs behind that link?"
x-wayfinder-type: grilling
x-wayfinder-status: open
x-wayfinder-blocked-by: ["11"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T13:46:02+09:00" }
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

## Blocked by

- [What form does the tool take?](/wayfinder/tickets/11-what-form-does-the-tool-take.md)

## Related

- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
