#!/bin/sh
# Print the image that a compose file names for a program, with its digest, so that a script runs the same one (ER-8).
#
#   sh scripts/image.sh postgres [compose file]      default: compose.yaml at the repository root
#
# Exit 1, printing no image, when the file names none, or two different ones.
set -eu
file="${2:-$(dirname "$0")/../compose.yaml}"
found="$(awk -v name="${1:?usage: image.sh <name> [compose file]}" '
  $1 == "image:" {
    short = $2
    sub(/[:@].*/, "", short)
    sub(/.*\//, "", short)
    if (short == name && !($2 in seen)) { seen[$2] = 1; print $2 }
  }' "$file")"
if [ -z "$found" ] || [ "$(printf '%s\n' "$found" | wc -l)" -ne 1 ]; then
  echo "image.sh: $file does not name exactly one image called $1" >&2
  exit 1
fi
printf '%s\n' "$found"
