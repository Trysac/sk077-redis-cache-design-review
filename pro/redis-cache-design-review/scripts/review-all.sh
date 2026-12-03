#!/bin/sh
# Pro review: runs rules-all.awk (R01-R06) over a source directory.
# Usage: review-all.sh DIR   Exit: 0 no findings, 1 findings, 2 usage error.
if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
  echo "usage: review-all.sh DIR" >&2
  exit 2
fi
here=$(dirname "$0")
out=$(find "$1" \( -name node_modules -o -name vendor -o -name target -o -name '.?*' \) -prune -o -type f \( -name '*.go' -o -name '*.java' -o -name '*.js' -o -name '*.jsx' -o -name '*.ts' -o -name '*.tsx' -o -name '*.cs' -o -name '*.rs' \) -print | sort | while IFS= read -r file; do
  awk -f "$here/rules-all.awk" "$file"
done)
if [ -n "$out" ]; then
  printf '%s\n' "$out"
  exit 1
fi
exit 0
