---
type: Spec
title: "ikarita v0 spec — freshness: merges"
description: "Specifies the merge driver of the map folder, what git does with the map folder when two branches both changed the map, the one case that still gives a conflict (D122), and the repair after a conflict."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T15:58:59+09:00" }
---

This file specifies what happens to `docs/ikarita/` at a merge: the
driver that keeps git quiet, the cases of two branches that both changed
the map, the one case that still gives a conflict (D122), and the repair.

What the hooks do at a merge (the map of the index and the replacement of
the merge commit, D120) is in
[Freshness: the hooks](/spec/11a-freshness-hooks.md). The setting of the
driver is in [Freshness: the setup](/spec/11b-freshness-setup.md).

# The attribute file and the driver

`docs/ikarita/.gitattributes` is a map file. Its bytes, and the line
`* text eol=lf merge=ikarita`, are in
[The committed map](/spec/09a-committed-map.md). `map` and the hook write
it with the rest of the map.

`merge=ikarita` names the driver. When the four hooks call the tool, the
tool sets the local git setting `merge.ikarita.driver` to the driver
command, and removes it when they no longer do
([Freshness: the setup](/spec/11b-freshness-setup.md), "Installing the
hooks", step 4). A clone with the attribute and without the setting uses
the normal text merge: git ignores a driver that is not defined.

## The driver

Git runs the driver for each file of the folder that both branches
changed, also for a file that both added. The driver command
(`11b`, "The driver command") runs
`ikarita merge-driver <base> <current> <other> <path>`, where git gives
the three versions in temporary files and `<path>` is the path of the
file from the root:

1. When `<path>` is in `docs/ikarita/` (the attributes of a repository can name
   this driver for each file, D1083), and the current version and the other
   version are both **map files by their header** (the rule of "Which files are files of ikarita" in
   `09a`, for the file name of `<path>`: a `.md` with `x-ikarita-format`
   in its header, or `.gitattributes` or `.gitignore` whose first line starts with
   `# x-ikarita-format:`), it keeps the current version and exits 0. The
   content does not matter: the hook makes the whole map again from the
   merged code (D72).
2. Else (a file outside of the folder, a **foreign file**, or a map page against
   a foreign file), it
   does the normal text merge, `git merge-file -L current -L base -L other`,
   and exits 0 when it merged with no conflict, else 1. A conflict
   leaves the markers in the file and the three versions in the index,
   as a normal merge. So a change of the other branch to a foreign file
   is never lost (audit of M2, finding 5).
3. Wrong arguments, a file that cannot be read for the merge, or a
   failure of git: exit 1, a conflict. Git then keeps the current version
   in the file and the three versions in the index: nothing is lost.

`merge-driver` prints nothing, touches no hook, no setting and no other
file, and is not in the help (`10a`). With no `ikarita` on the `PATH`
and none at the path of the setting, the driver command runs
`git merge-file` itself: the normal merge, so no change is lost; map
pages can then conflict (the repair below). An older `ikarita` without
`merge-driver` (0.1.0-alpha.1) exits with a usage error (exit 2) and
does not touch the file: the driver command then goes to the binary of
the setting, else to `git merge-file`, because only exit 0 or 1 of a
tool is a result (`11b`, "The driver command"; audit of M3).

The reasons for a driver command, and not one line of `.gitattributes`
for each map file: the attributes of a merge come from the current
branch, so a page that only the other branch has, or a page that git
merges at a renamed path (case (d)), would get the normal merge; the
file would change with each new part, its own lines would conflict, and
each path would need the quoting of gitattributes patterns. The header
of the file itself is the rule that `map` and `check` already use.

# The cases (two branches that both changed the map)

| Case | Driver set | No driver (a clone with no setup) |
| --- | --- | --- |
| (a) Both changed the same page | no conflict | content conflict |
| (b) Both added the same page with different content (add/add) | no conflict | add/add conflict |
| (c) One deleted a page, the other changed it (modify/delete) | **conflict** | conflict |
| (d) One renamed a part, the other changed the old page | no conflict (git saw a rename of the page) | content conflict |
| (e) Both changed `README.md` | no conflict | content conflict |
| (f) Both changed a foreign file in `docs/ikarita/` | the normal merge: both changes, or a content conflict | the same |

So D72 ("with the hook, git reports no conflict there") is true for (a),
(b), (d) and (e), and for (d) only when git sees the rename. A foreign
file (f) is not part of the map: git merges it as any other file, and
the person moves it out of the folder (`09a`). One case
still gives a conflict in `docs/ikarita/`: one branch removed a part and
the other branch changed the same part (D122). Its pages give case (c),
or a conflict of delete against rename, or of rename against rename. No
driver and no attribute can remove a conflict of a whole file;
`post-merge` cannot help, because git stops before it. The repair is
`ikarita map` and then `git commit`; nobody edits the map by hand (D122).

# The repair after a conflict in the map folder

Nobody edits the map by hand (D72). When git stops with unmerged paths:

1. The person or the agent resolves the conflicts in the code, if any.
2. `ikarita map`. It writes the map of the working folder and, when a path
   under `docs/ikarita/` is unmerged, does "The paths that ikarita adds"
   ([Freshness: the hooks](/spec/11a-freshness-hooks.md)) on the index and prints the note `conflicts-resolved`:
   `ikarita: the conflicts in docs/ikarita/ are resolved with the new map.`
   An unmerged foreign file stays unmerged: the person moves it out of
   the folder (`09a`).
3. `git commit`. `pre-commit` makes the final map from the index.

A test showed that these three steps give a right map in each case of the
table. `map` marks nothing as resolved outside `docs/ikarita/`, and with no
unmerged path it does not change the index.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D72 | The attribute file and the driver; The cases; The repair after a conflict in the map folder |
| D122 | The cases; The repair after a conflict in the map folder |
| D1083 | The driver |

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [The committed map](/spec/09a-committed-map.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
