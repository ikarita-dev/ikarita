//! The help of `comment` (37a).

use ikarita_model::NAME;

use crate::sharing::address::{default_service, service_variable};

pub(super) fn comment() -> String {
    let (service, variable) = (default_service(), service_variable());
    format!(
        "\
Print the comment of a pull request: what changed, and the URLs to check.

Usage: {NAME} comment [--since <revision>] [--short] [--link] [--json]
       {NAME} comment --on [--link] [--json]

Reads the working folder of this git repository, also the changes that
are not committed, and compares it with the commit before the change.
Prints Markdown on standard output. It writes no file, and it sends
nothing without --link: a CI job posts the text. {NAME} uses no LLM for it: each word comes
from the code or from the descriptions that you or your agent wrote.
When the change touches no part of the app (only tests or documents), it
prints nothing.

Options:
  --since <revision>  Compare with the commit where your work left this
                      branch (default: the first parent of HEAD, which is
                      the base in the CI job of a pull request)
  --short             Leave out the closed lists, for a host that does not
                      show <details>; their numbers stay
  --link              Put a link to the map in the text. This sends a locked
                      map to {NAME}.dev, which cannot read it: the key is
                      only in the link. Each person who can read the pull
                      request can open the map. In a public repository, this
                      is everybody. The link works for 7 days. When no link
                      can be made, the text has the command that opens the
                      map, as without --link
  --service <address> With --link: send to your own share service (default:
                      {service}, or {variable})
  --on                Write .github/workflows/{NAME}-comment.yml: from the
                      next commit, GitHub Actions keeps one comment in each
                      pull request, updated at each push. Another host has
                      no such file: its job can post what this prints. With
                      --link, each push also makes a link to the map; run it
                      again without --link to turn only the link off
  --json              Print the same facts as one JSON document
  -h, --help          Show this help

Exit codes: 0 the text is printed or there is nothing to say, 2 an error.

Examples:
  {NAME} comment --since origin/main
  {NAME} comment > comment.md
  {NAME} comment --on
  {NAME} comment --on --link
"
    )
}
