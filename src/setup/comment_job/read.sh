# The text goes to files and to the summary, never to the log: a line of the
# log can be a command for the runner, and the text has names of the code.
folder="$RUNNER_TEMP/comment"
notes="$RUNNER_TEMP/notes.txt"
mkdir -p "$folder"
if {NAME} comment{LINK} > "$folder/text.md" 2> "$notes"; then
  if [ -s "$folder/text.md" ]; then
    echo text > "$folder/state"
    cat "$folder/text.md" >> "$GITHUB_STEP_SUMMARY"
    {REASON}
  else
    echo nothing > "$folder/state"
    echo "No part of the app changed." >> "$GITHUB_STEP_SUMMARY"
  fi
else
  echo failed > "$folder/state"
  {
    echo "{NAME} could not read this change:"
    echo
    sed 's/^/    /' "$notes"
  } >> "$GITHUB_STEP_SUMMARY"
fi
