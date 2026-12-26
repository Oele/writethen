#!/bin/bash
# The newest release that people get, by its tag release-N; nothing when there is none yet. (GH_REPO says of what.)
set -euo pipefail
bash "$(dirname "$0")/gh.sh" api "repos/$GH_REPO/releases?per_page=100" --jq '[.[]
  | select((.draft or .prerelease | not) and (.tag_name | test("^release-[0-9]+$")))] | max_by(.tag_name[8:] | tonumber).tag_name // empty'
