---
type: Spec
title: "ikarita v0 spec — freshness: merges"
description: "Specifies the merge driver of the map folder, what git does with the map folder when two branches both changed the map, the one case that still gives a conflict (D122), and the repair after a conflict."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T08:21:59+09:00" }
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

`merge=ikarita` names the driver. With the hooks, the tool sets the local
git setting `merge.ikarita.driver` to `true`
([Freshness: the setup](/spec/11b-freshness-setup.md)). This driver keeps
the page of the current branch and always succeeds. The content does not
matter: the hook makes the whole map again from the merged code (D72). A
clone with the attribute and without the setting uses the normal text
merge: git ignores a driver that is not defined.

# The cases (two branches that both changed the map)

| Case | Driver set | No driver (a clone with no setup) |
| --- | --- | --- |
| (a) Both changed the same page | no conflict | content conflict |
| (b) Both added the same page with different content (add/add) | no conflict | add/add conflict |
| (c) One deleted a page, the other changed it (modify/delete) | **conflict** | conflict |
| (d) One renamed a part, the other changed the old page | no conflict (git saw a rename of the page) | content conflict |
| (e) Both changed `README.md` | no conflict | content conflict |

So D72 ("with the hook, git reports no conflict there") is true for (a),
(b), (d) and (e), and for (d) only when git sees the rename. One case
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

# Related

- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
- [Freshness: the setup](/spec/11b-freshness-setup.md)
- [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md)
- [The committed map](/spec/09a-committed-map.md)
- [The commands: map and check](/spec/10b-commands-map-check.md)
