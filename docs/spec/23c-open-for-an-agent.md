---
type: Spec
title: "ikarita spec — open for an agent: the server that continues after the command"
description: "How ikarita open with no terminal, or with --json, shows the page from the local server and returns: the start, when the page is a file, when the server stops, one server for each repository, what the page says when the server stopped, the output, what a sandbox can refuse and the tests."
tags: [ikarita, spec, local-server]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:50:00+09:00" }
---

A person asks a coding agent to show the map. Before `0.1.0-alpha.43` this
map was a page in a file: the view Change had colours, but no list of the
commits, no reason and no "Different now" ([36a](/spec/36a-where-and-why.md),
[36b](/spec/36b-address-before-after.md)). Only a person who typed the command
in a terminal had them. This is the main way to open the map, so it must show
the answer to question 3 of the [brief](/brief.md). The local server and its
safety are in [23b](/spec/23b-local-server.md).

# The start

**(D1021; it changes D347 and D348 for this case.)** `ikarita open` with no
terminal, or with `--json`, starts the local server, opens the browser and
returns. There is no new option.

1. The command starts the same program again, in the same folder with the same
   arguments, and waits. The second run makes the map and prints everything.
2. The second run starts the server and opens the browser on its address.
3. When the browser asked for the page, the second run also writes the page
   file of [10c](/spec/10c-commands-open-skill.md), records the look and prints
   the result.
4. It goes into its own session, closes the input and both outputs, and tells
   the command. The command returns with exit 0. The end of the agent's command
   or of its terminal does not stop the server.

When the command is stopped before step 4, the second run stops too.

## When the page is a file

The page is a file, as before, and no process continues, when:

- the server cannot start (a sandbox can refuse it), or
- no browser opens, or no browser asks for the page in 10 seconds. A computer
  in the cloud has no browser. Or
- the variable `CI` or `GITHUB_ACTIONS` is `true`: nothing is started.

The view Change of this page says: `This page has no list of commits. Run
ikarita open in a terminal to see it.`

`open --out` and a shared map do not change.

# When it stops

- **30 minutes after the last page closed.** An open page asks `GET /here` each
  minute, and when the person comes back to it. Each other request with the key
  is a sign too.
- **The sleep of the computer does not count.** The server counts steps of 5
  seconds, and a step counts for at most 10 seconds. So a person can close
  the computer in the evening and use the same map in the morning.
- **A new `open` of the same repository** with no terminal stops the old server
  and takes its port. The open page of before then says `The map server started
  again. Reload the page to …`.
- **Now**: the output has the command, `kill <process>`. There is no command of
  ikarita only for this.

## One server for each repository

The port and the key of the server are in a file beside the page file, with the
end `.server`. Only this user can read it (mode 600), and nothing is written in
the repository. A worktree has its own page file, so it has its own server.

- The new run sends `POST /ikarita/stop` with the key. It never stops a
  process by its number, because another program can have that number now.
- Another program can have the port now. It gets one request that it does not
  know, and the new run takes the next free port.
- The server deletes its file when it stops by itself. After a `kill` the file
  stays until the next `open`, or 30 days. A file of a server that is dead does
  no harm: no answer comes, and the new run replaces the file.
- A server that a person started in a terminal has no such file and refuses this
  request, so an agent never stops it.

# When the server stopped

All that is in the page continues to work: the map, the views, the card, the
marks of a change. A place that needs the server says it in one line, with the
command:

| Place | Line |
| --- | --- |
| the list of the changes, when it did not come yet | `The map server stopped. Run ikarita open again to see the changes.` |
| what is different for an address, and the card of a table | `The map server stopped. Run ikarita open again to see what is different.` |
| the text of a file, Save, Commit and Share | `The map server stopped. Run ikarita open again to …` ([34a](/spec/34a-read-files.md), [29c](/spec/29c-description-file-page.md), `23b`) |

After the first question with no answer, `/here.js` asks nothing more. A list
that came before stays. The page makes no error, but each browser writes one
line of its own in the console for a request that nothing answers, and a page
cannot stop that.

`/here.js` has at most 2 000 bytes. Like the edit part (D391), only the server
sends it.

# The output

The text is in [10c](/spec/10c-commands-open-skill.md), and the keys `address`
and `server` are in [10d](/spec/10d-commands-output.md).

# What it does not do

- **A sandbox of an agent can refuse the server, the browser or the cache
  folder.** Then the page is a file, or the command says what it could not
  write. The skill and `setup.md` tell the agent to ask the person to allow the
  command.
- **A browser can put a tab to sleep or close it to save memory.** Such a tab
  gives no sign. After 30 minutes the server stops, and when the browser loads
  the tab again, it shows its own page for an address with no answer. Run
  `ikarita open` again.
- **A program of the agent can stop each process that it started**, also one in
  its own session. Then the page says that the server stopped.

# The tests

- **`tests/commands/open_leaves.rs`**, with a stand-in for the browser: the
  command returns and the list of the commits is there; the mode of the file; the
  stop after the last sign; the words and `kill`; two repositories at one time;
  a new `open` that replaces the old server and keeps its port; a server in a
  terminal that stays; no request of a browser, so no process; a command that is
  stopped.
- **`src/commands/open/running.rs`**: another program on the port, a dead server,
  a damaged file. **`src/serve/signs.rs`**: a sleep does not count.
- **`tests/browser/open-leaves.spec.js`**: the list, and each line when the server
  stopped.
- **No test opens the browser of the person.** The `PATH` of the tests has
  stand-ins for `open` and `xdg-open`, and in a test `open` stops with exit 101
  when the program that it finds is not a stand-in.

# Related

- [The local server](/spec/23b-local-server.md)
- [Where and why the code changed](/spec/36a-where-and-why.md)
- [What is different for an address](/spec/36b-address-before-after.md)
- [The commands: open and the skill](/spec/10c-commands-open-skill.md)
- [The skill](/spec/15-skill.md)
- [Install by an agent](/spec/30b-agent-install.md)
