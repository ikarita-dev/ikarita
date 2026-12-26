set -uo pipefail
export mark='{MARK}'
folder="$RUNNER_TEMP/comment"
work=$(mktemp -d)
api="$GITHUB_API_URL/repos/$GITHUB_REPOSITORY"

# A comment that cannot be written never makes the check red.
stop() {
  echo "::warning::$1"
  echo "$1 The text is in the summary of the job that read the code." >> "$GITHUB_STEP_SUMMARY"
  exit 0
}

# call <method> <address> [<file to send>]: the answer is in $work/answer.
call() {
  local again=(--retry 3) send=() status
  # A second POST could make a second comment.
  if [ "$1" = POST ]; then again=(--retry 0); fi
  if [ $# -gt 2 ]; then send=(--data-binary "@$3"); fi
  # The token goes in on standard input: no other program sees it.
  status=$(printf 'Authorization: Bearer %s\n' "$GH_TOKEN" |
    curl --silent --max-time 60 "${again[@]}" --request "$1" --header @- \
      --header 'Accept: application/vnd.github+json' --header 'Content-Type: application/json' \
      ${send[@]+"${send[@]}"} \
      --output "$work/answer" --write-out '%{http_code}' "$2") || status=000
  case "$status" in
    2??) ;;
    403) stop "GitHub does not let this job write a comment (403): look at the settings of the repository or the organization for Actions." ;;
    *) stop "GitHub answered $status to $1, so the comment is not written." ;;
  esac
}

# Our comments: they start with the mark, and the account of this token
# wrote them. A person can copy the mark, but not the account.
ours='.[] | select(.user.login == "github-actions[bot]" and .user.type == "Bot"
  and (.body // "" | startswith(env.mark))) | .id'
page=1
: > "$work/ids"
while :; do
  call GET "$api/issues/$NUMBER/comments?per_page=100&page=$page"
  if ! jq -r "$ours" "$work/answer" >> "$work/ids" || ! count=$(jq length "$work/answer"); then
    stop "The answer of GitHub is not a list of comments."
  fi
  if [ "$count" -lt 100 ]; then break; fi
  page=$((page + 1))
done
first=$(head -n 1 "$work/ids")

commit=${HEAD:0:7}
say() { printf '%s\n**%s**\n\n<sub>{NAME}, at %s.</sub>\n' "$mark" "$1" "$commit" > "$work/body"; }
case "$(cat "$folder/state" 2> /dev/null)" in
  text)
    cp "$folder/text.md" "$work/body"
    if [ "$(head -n 1 "$work/body")" != "$mark" ]; then stop "The text does not start with the mark of {NAME}."; fi
    if [ "$(jq -n --rawfile text "$work/body" "\$text | length")" -gt 65536 ]; then
      say "The text is too long for a comment: it is in the summary of the check."
    fi
    ;;
  # With no comment there is nothing to say. An older comment has old facts.
  nothing) [ -n "$first" ] || exit 0; say "No part of the app changed." ;;
  *) [ -n "$first" ] || exit 0; say "{NAME} could not read this change: the check has the reason." ;;
esac
# Not "jq -Rs": it breaks a character of two bytes at the end of a block.
jq -n --rawfile body "$work/body" "{body: \$body}" > "$work/send"

# A newer push has its own run, with newer facts.
call GET "$api/pulls/$NUMBER"
if [ "$(jq -r '.head.sha' "$work/answer")" != "$HEAD" ]; then
  echo "The pull request has a newer commit: its own run writes the comment."
  exit 0
fi
if [ -z "$first" ]; then
  call POST "$api/issues/$NUMBER/comments" "$work/send"
else
  call PATCH "$api/issues/comments/$first" "$work/send"
fi
# Two runs at the same time can have made two comments.
tail -n +2 "$work/ids" | while read -r id; do call DELETE "$api/issues/comments/$id"; done
