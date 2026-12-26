#!/bin/bash
# For the first job of check.yml: the lines build= and trial= of its outputs, with all of the history there.
#   build   the number of commits up to this one. It rises with every commit on main, and a trial has the same.
#   trial   on main, the run on a branch try/… that tried this very commit, if every job of it succeeded and all that
#           is published of it is still there. Else nothing, also when GitHub does not answer: then main tries all itself.
set -euo pipefail
echo "build=$(git rev-list --count HEAD)"
[ "$GITHUB_REF" = refs/heads/main ] || exit 0
ask() { bash .github/gh.sh api "repos/$GH_REPO/actions/$1" --jq "$2"; }
# Only what was pushed here: a pull request can come from a branch of any name in somebody else's copy.
runs=$(ask "workflows/check.yml/runs?head_sha=$GITHUB_SHA&event=push&status=completed" \
  '.workflow_runs[] | select(.head_branch | startswith("try/")) | .id') || exit 0
for run in $runs; do
  # The run itself succeeds also when a job of it did not. Of a job that ran more than once, the last time counts.
  # When GitHub had no Mac to try the signature on, that job is cancelled: main signs for itself, and sees then.
  good=$(ask "runs/$run/jobs?filter=all&per_page=100" '.total_count <= 100 and ([.jobs | group_by(.name)[]
    | max_by(.run_attempt) | select(.conclusion != "skipped" and [.name, .conclusion] != ["publish-mac", "cancelled"])
    | .conclusion] | length > 0 and all(. == "success"))') || continue
  # Twice the same name is from such a job as well, and who knows which is the good one.
  there=$(ask "runs/$run/artifacts?per_page=100" '["app", "flatpak", "package", "web", "windows-package"] as $all
    | [.artifacts[] | select(.expired | not).name | select(IN($all[]))] | sort == $all') || continue
  echo "run $run: succeeded $good, all there $there" >&2
  if [ "$good $there" = "true true" ]; then echo "trial=$run"; break; fi
done
