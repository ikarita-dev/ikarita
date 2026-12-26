//! The help of `describe` (29b, D521).

use ikarita_model::NAME;

pub(super) fn describe() -> String {
    format!(
        "\
Write the description of a part in its description file, in
docs/{NAME}/descriptions/. No code file changes.

Usage: {NAME} describe <part> <text> [--by <writer>] [--dry-run] [--json]
       {NAME} describe <part> --remove [--dry-run] [--json]
       {NAME} describe --stale | --import | --prune [--dry-run] [--json]

The first sentence says what the part does for the app: the map shows it
on the box. The entry keeps the text, its writer, the time and a hash of
the code, so the map can say that the code changed after the text. Run
the command again with the same text when it still fits the new code.
Commit the file with your change; the hook updates the map.

Arguments:
  part             The path of its file or folder from the root, or its
                   stable name (from its page in docs/{NAME}/)
  text             The description, at most 2000 bytes; - reads it from
                   standard input

Options:
  --by <writer>    Who wrote the text: <tool>/<model> for an agent. In a
                   terminal, the default is human:<your name in git>;
                   with no terminal, it is required
  --remove         Remove the description of the part; also of a part
                   that is not on the map, by its stable name
  --stale          List the texts whose code changed after them
  --import         Copy each doc comment of a part with no entry into the
                   description files; no code file changes
  --prune          Remove each entry whose part is not on the map
  --dry-run        Write nothing; print what would change
  --json           Print the result as one JSON document
  -h, --help       Show this help

Exit codes: 0 success, 2 an error.

Examples:
  {NAME} describe src/pay.ts 'Pays an order with the card of the user.'
  {NAME} describe src/pay.ts - --by claude-code/claude-opus-5-5 < text.md
  {NAME} describe --stale
"
    )
}
