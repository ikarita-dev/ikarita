---
type: Ticket
title: "How is freshness enforced?"
description: "What makes the view current on `development` and `main` without relying on an agent that remembers a rule?"
x-wayfinder-type: grilling
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05", "09"]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-12T13:46:02+09:00" }
verified: { by: "human:adusingi", at: "2026-12-13T10:29:16+09:00" }
---

## Question

What makes the view current on `development` and `main` without relying on an agent that remembers a rule?

Candidates: a git hook, a CI check that blocks a merge, generation at commit time. Decide the mechanism, whether generated output is committed, and what happens to the parts that a language model wrote.

## Notes

Recorded 2026-12-12, from
[ticket 09](/wayfinder/tickets/09-who-writes-what-each-part-does.md).

- **No part of the map is written by a language model in v0** (D54). The
  description is the doc comment in the code (D52). So the same commit gives
  the same map, and a check can compare exactly. The last candidate question
  above, "what happens to the parts that a language model wrote", has this
  answer: there are none in v0.
- **Two signals need the git history** (D53): when a description last
  changed, and how many commits changed the part after that. A CI job often
  has only the last commit. Decide if these signals are in the committed
  output, or only in the interactive page.
- **The change view is only in the interactive page** (D40), so the "last
  looked" marker is not in a committed file.

Recorded 2026-12-12, during
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The owner's first idea**: when a developer or an agent makes a commit,
  the tool sees the commit and updates the map. This is the candidate
  "generation at commit time". Weigh it first.
- **Two limits of a git hook to weigh**: a commit can skip a hook
  (`--no-verify`), and a hook is installed in each clone, which D18 (no
  manual setup for each repository) does not permit as a manual step.
- **The interactive page reads the code when it opens**, so it is current
  also for work that is not committed. The mechanism of this ticket is for
  the committed output only.

Recorded 2026-12-12, from the answer of
[ticket 11](/wayfinder/tickets/11-what-form-does-the-tool-take.md).

- **The commands exist** (D57): `map` writes the map, and `check` fails
  when the committed map is not the map that the code gives. A hook can run
  `map`, and a CI job can run `check`. This ticket can change `check`, and
  can add a command that installs the hook.
- **This ticket decides the folder** that the tool writes into a
  repository. The name of the product appears there. The name is now
  "ikarita" (D62).
- **The tool is fast and safe for a hook** (D59): it never builds the code
  and never uses the network. Measured: `cargo metadata --no-deps` 0.07 s,
  `go list` 0.09 s.
- **A CI job needs the `cargo` or `go` command** of the repository on its
  machine (D59). When one is missing, the tool stops and writes no partial
  map.

## Answer

Resolved 2026-12-12. The owner decided, on the advice of the lead agent as
CTO.

**The owner's idea is the base, and a check is the guard.** At each commit
the tool updates the map. A check in CI catches the cases that a hook
misses.

```text
 a commit or a local merge          a push or a pull request
┌───────────────────────────┐      ┌────────────────────────────────┐
│ git hook runs `map`       │      │ CI runs `check`                │
│ → the new map is in the   │ ───► │ → red when the map is not the  │
│   same commit as the code │      │   map of the code              │
└───────────────────────────┘      └────────────────────────────────┘
        the normal path                      the guard
```

One rule holds it together: **the map in a commit is the map of the code in
that commit.**

| # | Decision |
| --- | --- |
| D66 | The markdown map is **committed in the same branch as the code**. The map in a commit is the map of the code in that commit. |
| D67 | **A git hook runs `map` at each commit and at each local merge**, and adds the new map to that same commit. This is the normal path. |
| D68 | **CI runs `check` at each push and each pull request.** It is red when the map is old. CI does not repair the map. The repair is `ikarita map` and one commit. |
| D69 | **The committed map depends only on the code of the commit.** The date when a description last changed, the number of commits after that date (D53) and the "last looked" marker (D8) are only in the interactive page. |
| D70 | **Setup with no step to remember.** The first `map` in a repository writes the map folder, installs the git hook and writes the CI job file for GitHub Actions, and says what it did. In each other clone, the first run of any command installs the hook. The tool keeps the hooks that a repository already has. |
| D71 | The map is in the folder **`docs/ikarita/`**, and the tool owns this folder completely: each file says that ikarita made it, and the tool deletes the page of a part that no longer exists. |
| D72 | **No person solves a conflict in the map folder by hand.** With the hook, git reports no conflict there: at a merge the tool makes the map again from the merged code. With no hook, the repair is `ikarita map` and a commit. The files are written to make conflicts rare: one file for each part, one item on each line, in a fixed order. |
| D73 | **The hook never stops a commit.** When it cannot make the map, it prints one clear line and lets the commit pass with the old map. |

**How this meets the earlier decisions:**

- **D10** (no update depends on agent memory): a hook and a CI job run the
  tool. No agent has to remember a rule.
- **D13** (current on `development` and `main`): a commit that reaches these
  branches with an old map makes CI red.
- **D18** (no manual setup): the first run sets up all three things.

**Reasons:**

- **Committed, in the same branch.** Each commit then shows the change of
  the architecture as a normal diff, which is a direct answer to "what
  changed". GitHub shows the map with no tool. An agent that does not have
  the tool can still read the map.
- **A hook alone is not sufficient.** Measured on 11 repositories of the
  owner: 9 have a CI job, 1 has a git hook, and 4 have many merges by a
  pull request on GitHub. A merge on GitHub runs no hook. A commit can skip
  a hook, and a new clone has no hook.
- **CI does not repair.** A repair by CI adds a commit on the server. Then
  each local branch is behind, and the next push fails. A red mark is
  better.
- **Only the code** (D69). A value from the git history changes the file at
  each commit, two branches then always conflict, and `check` cannot
  compare exactly. A CI job with only the last commit is sufficient.
- **Git cannot install a hook at clone time**, for safety. So no design can
  give a hook to a new clone with zero actions. The first run of the tool
  installs it, and the guard covers the time before that.
- **`docs/ikarita/` and not `docs/architecture/`.** The second name is
  clearer for a new reader, but many repositories already have hand-written
  files with that name, and the tool must never delete a hand-written file.
  The first page of the folder explains what it is.
- **No conflict solved by hand.** A map that a person merged by hand can be
  wrong, and nobody sees it. A map that the tool made from the merged code
  is always correct. The owner has many agents on parallel branches.
- **The hook never stops a commit.** A hook that stops a commit of
  incomplete work makes people and agents skip all hooks. The guard still
  protects `development` and `main`.

**Consequences:**

- **A partial commit.** The hook makes the map of the content that is in the
  commit, not of other changes in the working folder (D66).
- **After a rebase**, the last commit can have an old map, because git runs
  no commit hook during a rebase. The guard catches it. The spec decides if
  a hook after a rebase updates the map.
- **The name of the product is in three places**, not two: the command, the
  folder `docs/ikarita/`, and the CI job file. The code still defines it in
  one place (D30, D62).
- **D53 is narrower for the markdown.** The age of a description is on the
  card of the interactive page only.
- **`check` stays as D57 named it.**

**Named as later, not decided:**

| Thing | Note |
| --- | --- |
| A CI job file for hosts other than GitHub | v0 writes the file for GitHub Actions only. |
| A hook of the agent tool (for example a Claude Code hook) that runs `map` | It needs no hook in each clone, but it works for one agent tool only. |
| A repair by CI, as an option | For teams that merge only on GitHub. |

**Consequences for later tickets:**

- [Ticket 13](/wayfinder/tickets/13-how-does-a-contributor-add-a-language.md):
  the support for a language must give the same output for the same code,
  in a fixed order (D69, D72).
- [Ticket 14](/wayfinder/tickets/14-what-does-the-map-look-like.md): the
  markdown pages have one item on each line in a fixed order, and they do
  not show the age of a description.
- [Ticket 15](/wayfinder/tickets/15-how-is-a-view-shared-with-a-team.md):
  the committed map of a commit is always the map of that commit, so a link
  can name a commit.

## Blocked by

- [Build or adopt?](/wayfinder/tickets/05-build-or-adopt.md)
- [Who writes what each part does?](/wayfinder/tickets/09-who-writes-what-each-part-does.md)

## Related

- [Glossary](/glossary.md)
- [Wayfinder map](/wayfinder/map.md)
- [Brief](/brief.md)
