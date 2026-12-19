# Instructions for agents that work on ikarita

## The purpose: every piece of work must serve it

ikarita lets a person understand their own app again after agents wrote the code.
It answers four questions from the brief (`docs/brief.md`):

1. What is the architecture now?
2. What does each part do?
3. What changed?
4. What does each part impact?

Before you design, build or review anything, ask: **does this improve the
understanding of the person who reads the map?** Passing the tests, decoding
one more file format or reading one more tool is not the goal. When a feature
does not help a person answer one of the four questions, do not build it, and
say so.

## For any user, on any stack

ikarita is an open-source tool for any repository, not for one project or one
person. Design and test each feature for a repository that uses no particular
host or vendor:

- A source that belongs to one platform (for example a Wrangler file of
  Cloudflare or `vercel.json`) is one source among others. It is never the
  only way to find a kind of part.
- A repository without that platform must still get a useful map, and the
  map must say clearly what it did not look for.
- Name the platforms that a feature covers and the ones it does not, in the
  spec and in the release text.

## The rules of the repository

- The design record is in `docs/`: `docs/brief.md`, `docs/decisions.md`, the
  spec in `docs/spec/`, the words in `docs/glossary.md`.
- Docs and user-facing text use ASD-STE100 Simplified Technical English.
- The repository is public: put no private fact in a file (no personal name,
  no local path, no e-mail, no name or code of a private project).

<!-- ikarita:start 0.1.0-alpha.15 -->
## The map of this repository (ikarita)

`docs/ikarita/` is the map of the architecture of this repository. The tool
ikarita writes it from the code at each commit.

Before you change code:

1. Read `docs/ikarita/README.md`. Then read the page of each part that you
   will change, and its "Used by": these parts can break.
2. When a file that you change has no description ("No description
   in the code."), write its description at the top of the file, in the
   template of `ikarita.toml`, in the same change. In a .vue, .svelte or
   .astro file, write it at the top of the first script block (Astro: the
   --- block). In a Ruby file, write it as # lines directly above the
   class or module of the file. The first sentence says what the part
   does for the app.
   The skill `ikarita` gives the rule of each language.
3. Never edit `docs/ikarita/` by hand.

Each commit prints the changed parts with no description, and
`ikarita check` in CI fails on them. ikarita writes this block and keeps it
current: do not edit it.
<!-- ikarita:end -->
