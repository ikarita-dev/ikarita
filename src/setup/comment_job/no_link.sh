    # Why the comment has no link, if so. The notes never have the link.
    if [ -n "$LINK" ] && [ -s "$notes" ]; then
      { echo; sed 's/^/    /' "$notes"; } >> "$GITHUB_STEP_SUMMARY"
    fi
