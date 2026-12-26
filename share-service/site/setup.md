---
type: Runbook
title: "Set up {{NAME}} for a person"
description: "What a coding agent does to install {{NAME}} and open the map, with the approval of the person."
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:50:00+09:00" }
---

# Set up {{NAME}} for a person

You are a coding agent. A person gave you this page so that you install {{NAME}} {{VERSION}}
and show them the map of their repository: its apps, services and databases, and what uses what.
{{NAME}} itself uses no LLM. It reads your code and draws the map. If your tool gave you only a summary, get the full text: `curl -fsSL https://{{NAME}}.dev/setup.md`

The person is a software engineer. Be short, teach nothing, and show no raw output. Write in
the language of the person. All the commands of {{NAME}}: https://{{NAME}}.dev/llms.txt

## Rules

1. Show the list of step 2, then stop. Install and change nothing before the person says yes.
2. Never use `sudo`, and never ask for a password.
3. Install only with the script of step 3. Change no setting but its `PATH` line.
4. In a repository, change no file, write no map and make no commit, unless the person asks.
5. `{{NAME}} share` sends a locked map to {{NAME}}.dev. Run it only after a yes to a link.
6. Report each failure. Do not hide it, and do not go around it.
7. If your tool saved a copy of this page, delete it at the end.

## Step 1: look, and change nothing

```sh
uname -sm; git --version
"${SHELL:-sh}" -lic 'echo "$PATH"; command -v {{NAME}} && {{NAME}} --version' </dev/null
~/.local/bin/{{NAME}} --version; ls -d ~/.claude
grep {{NAME}}-version ~/.claude/skills/{{NAME}}/SKILL.md ~/.agents/skills/{{NAME}}/SKILL.md
git rev-parse --show-toplevel && ls docs/{{NAME}}/README.md
git ls-files | grep -E '(Cargo.toml|go.mod|package.json|composer.json|Gemfile|pyproject.toml|setup.py|requirements.txt|manage.py)$' | head -20
command -v go
```

- **System:** macOS or Linux, on arm64 or x86-64, with git 2.31 or later. If not, see the end.
- **{{NAME}}:** {{VERSION}} or newer: install nothing. Older: update it in the folder where it is.
- **`PATH`:** the second line shows what a new terminal finds. Your own shell can differ. The file
  to change: `~/.zshrc`; for bash `~/.bashrc`, or `~/.bash_profile` on macOS; fish needs no file.
- **Repository:** the current folder. If it is in no git repository, ask which one.
- **Languages:** {{NAME}} reads Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python. Only Go
  code uses a tool: `go`. With no `go`, the map comes from the files alone. Say it in the list, and do not install it.

## Step 2: show the list and stop

Use this shape, with what you found. Leave out a heading with nothing under it.

```text
ALREADY HERE
  git 2.50.1

I INSTALL WHEN YOU SAY YES
  {{NAME}} {{VERSION}}, in ~/.local/bin
  its skill for agents, in ~/.claude/skills
  and ~/.agents/skills

I CHANGE
  ~/.zshrc: one line, to add it to your PATH

THEN I OPEN THE MAP
  of bike-workshop (TypeScript),
  in your browser

I DO NOT
  use sudo or ask for a password
  change a file or make a commit
  send the map, unless you ask for a link

Say yes to start, or say what to leave out.
```

- The script writes the skill in `~/.claude/skills` only when `~/.claude` is there.
- When `docs/{{NAME}}/` is there, `{{NAME}} open` also adds the git hooks and the merge driver of
  {{NAME}} inside `.git`, when they are missing. Say so under "I CHANGE".
- With nothing to install and nothing to change, say so and go to step 4.

## Step 3: install

Run `curl -fsSL https://{{NAME}}.dev/install.sh | sh`

- Another folder: end with `| {{NAME_UPPER}}_INSTALL_DIR=<folder> sh`. No skill: end with
  `| {{NAME_UPPER}}_NO_SKILL=1 sh`. Only the skill is missing: run `{{NAME}} skill`, not the script.
- Check that `~/.local/bin/{{NAME}} --version` prints `{{NAME}} {{VERSION}}`. Use this full path in
  the next steps, because your shell keeps its old `PATH`.
- When the script prints a `PATH` line and the list had it, add it as a new last line of the file
  that the script names (with fish, run it). Then run the second line of step 1 again: it must find `{{NAME}}`.

## Step 4: open the map

1. In the repository, run `{{NAME}} open --json`. It opens the browser and ends. The map is at
   `address`: its server continues, and stops by itself 30 minutes after the last page closed.
   When `address` is null, the map is the file in `page`, with no list of commits. When `browser` is
   false, give the person at this computer that path. In the cloud, offer the link of step 5.
2. Run `{{NAME}} map --dry-run --json` into a temporary file outside the repository. It writes no map.
   In `map.data.parts`, read `label` and `word` of the parts whose `role` is not `inside`: `app`,
   `outside` (a service), `data` or `job`. Then delete the file.
3. Say in two or three sentences what the map shows. Name only parts that are in this data.

## Step 5: ask one question, with two offers, and wait for the answer

- **A link for a colleague:** `{{NAME}} share --days 7 --json`, then give the `link`. It stops after
  7 days, and each person who has it can open the map.
- **The map in the repository**, when `docs/{{NAME}}/` is not there: `{{NAME}} map`. Say in the question
  what it writes: the pages in `docs/{{NAME}}/`, a block of rules in `AGENTS.md` (also in a `CLAUDE.md`
  that does not import it), the CI job `.github/workflows/{{NAME}}.yml`, and four git hooks and a
  merge driver inside `.git`. After it, show the new files. Commit only when the person asks.

## The report

Leave out an empty heading: **Installed**, **Already here**, **Changed** (each file), **Not done**
(what, and why), **Next step** (one: a new session of the agent, to ask what a change can break).

## When it fails

- **Windows** is not supported yet. For another system or CPU, the script names a `cargo install`
  command: give it to the person. Stop, and look for no other way.
- **An old git:** the person updates it. **No network:** ask to allow it.
- **A sandbox:** when `{{NAME}} open` fails or `address` is null, your sandbox perhaps blocks the local
  server or the browser. Ask the person to allow this command, then run it again.
- **A wrong checksum:** nothing was installed. Do not download it from another place.
- **A warning about the skill, or an error of `open`:** say what it says. Do not repair the code.
