//! The help of `comment` (37a).

use ikarita_model::NAME;

pub(super) fn comment() -> String {
    format!(
        "\
Print the comment of a pull request: what changed, and the URLs to check.

Usage: {NAME} comment [--since <revision>] [--short] [--json]
       {NAME} comment --on [--json]

Reads the working folder of this git repository, also the changes that
are not committed, and compares it with the commit before the change.
Prints Markdown on standard output. It sends nothing and writes no file:
a CI job posts the text. {NAME} uses no LLM for it: each word comes
from the code or from the descriptions that you or your agent wrote.
When the change touches no part of the app (only tests or documents), it
prints nothing.

Options:
  --since <revision>  Compare with the commit where your work left this
                      branch (default: the first parent of HEAD, which is
                      the base in the CI job of a pull request)
  --short             Leave out the closed lists, for a host that does not
                      show <details>; their numbers stay
  --on                Write .github/workflows/{NAME}-comment.yml: from the
                      next commit, GitHub Actions keeps one comment in each
                      pull request, updated at each push. Another host has
                      no such file: its job can post what this prints
  --json              Print the same facts as one JSON document
  -h, --help          Show this help

Exit codes: 0 the text is printed or there is nothing to say, 2 an error.

Examples:
  {NAME} comment --since origin/main
  {NAME} comment > comment.md
  {NAME} comment --on
"
    )
}
