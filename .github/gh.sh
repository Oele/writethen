#!/bin/bash
# For the jobs of check.yml: gh, up to three times, as GitHub sometimes does not answer. What a try that failed has
# written is left out.
for wait in 5 20 0; do
  if said=$(gh "$@"); then
    echo "$said"; exit
  fi
  sleep $wait
done
exit 1
