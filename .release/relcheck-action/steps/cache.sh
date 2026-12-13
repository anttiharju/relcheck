#!/usr/bin/env bash
set -euo pipefail

directory="$RUNNER_TEMP/anttiharju/relcheck/${VERSION#v}"
mkdir -p "$directory"
echo "directory=$directory" >> "$GITHUB_OUTPUT"
cd "$directory"

if [[ -f ./relcheck ]]; then
  echo 'File check passed: relcheck exists'
  if [[ -x ./relcheck ]]; then
    echo 'Execute permission check passed: relcheck is executable'
  else
    echo 'Execute permission check failed: relcheck is not executable'
    chmod +x relcheck
  fi
else
  echo 'File check failed: no relcheck found'
fi

if [[ -f ./relcheck && -x ./relcheck ]]; then
  echo "installed=true" >> "$GITHUB_OUTPUT"
fi
