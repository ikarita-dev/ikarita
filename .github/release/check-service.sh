#!/usr/bin/env bash
# The service serves the view of this version, the site of this commit and
# the view of each older version (16b, step 7). It needs SERVICE
# (https://<host>) and VERSION, and runs at the root of the checkout.
# - Each file of the view, and each file of the site that is not a page
#   (the style, the script, the fonts, the pictures): the bytes of the
#   commit.
# - Each page of the site: 200. Its body is not compared, because the
#   service puts the report line in.
# - /install.sh, /llms.txt (30a), /setup.md and /sitemap.xml (30b): 200;
#   their bytes are checked under /site/ with the other files.
set -euo pipefail

assets=share-service/assets
fetched=$(mktemp)
files=$(cd "$assets" && find "v/$VERSION" site -type f ! -path 'site/*.html' | sort)
pages="/ /privacy /example /examples /guide/ /docs/ /install.sh /llms.txt /setup.md /sitemap.xml"
for page in "$assets"/site/guide/*.html; do
  name=$(basename "$page" .html)
  if [ "$name" != start ]; then pages="$pages /guide/$name"; fi
done
for page in "$assets"/site/docs/*.html; do
  name=$(basename "$page" .html)
  if [ "$name" != index ]; then pages="$pages /docs/$name"; fi
done

code() {
  curl -sS --max-time 30 -o /dev/null -w '%{http_code}' "$SERVICE$1" || true
}

for page in "$assets"/site/examples/*.html; do
  pages="$pages /examples/$(basename "$page" .html)"
done

# An old page of the reference leads to its new place (39a).
moved() {
  [ "$(curl -sS --max-time 30 -o /dev/null -w '%{http_code} %{redirect_url}' "$SERVICE/guide/commands" || true)" = "301 $SERVICE/docs/commands" ]
}

# A new deploy can take some seconds to reach each place.
for attempt in $(seq 1 12); do
  failed=""
  for file in $files; do
    if ! curl -fsS --max-time 30 -o "$fetched" "$SERVICE/$file" \
      || ! cmp -s "$fetched" "$assets/$file"; then
      failed="$failed /$file"
    fi
  done
  for page in $pages; do
    if [ "$(code "$page")" != 200 ]; then failed="$failed $page"; fi
  done
  if ! moved; then failed="$failed /guide/commands"; fi
  if [ -z "$failed" ]; then break; fi
  echo "attempt $attempt: not served yet:$failed"
  if [ "$attempt" -lt 12 ]; then sleep 10; fi
done
if [ -n "$failed" ]; then
  echo "::error::$SERVICE does not serve the view of $VERSION and the site of this commit:$failed"
  exit 1
fi

for folder in "$assets"/v/*/; do
  old=$(basename "$folder")
  status=$(code "/v/$old/view.html")
  if [ "$status" != 200 ]; then
    echo "::error::$SERVICE/v/$old/view.html answers $status, not 200"
    exit 1
  fi
done
echo "$SERVICE serves $(wc -w <<< "$files") files, $(wc -w <<< "$pages") pages and each older view"
