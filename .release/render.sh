#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")" # normalize working directory so caller wd does not matter

# Validate pkg as enum
pkg="${1:-}"
shift
if [[ -z "$pkg" ]] || [[ ! -d "$pkg" ]]; then
  pkgs=(*/)
  pkgs=("${pkgs[@]%/}")
  echo "Usage: $0 <package> [--no-cache] [--output|-o <path>]"
  echo "Valid packages: ${pkgs[*]}"
  exit 1
fi

# Parse flags
output=".release/$pkg/.output"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --no-cache) export NO_CACHE=1; shift ;;
    --output|-o) output="$2"; shift 2 ;;
    *) echo "Error: Unknown param: $1" >&2; exit 1 ;;
  esac
done

infer_repository() {
  #remote_url=https://example.com/owner/repository.git
  #remote_url=git@example.com:owner/repository.git
  remote_url="$(git remote get-url origin)"

  local normalized_url="${remote_url/://}"
  local temp="${normalized_url%/*}"
  owner="$(basename "$temp")"

  repo="$(basename --suffix .git "$remote_url")"
  export GITHUB_REPOSITORY="$owner/$repo"
}

# Setup env
tag="$(git for-each-ref --sort=-creatordate --count=1 --format='%(refname:strip=2)' refs/tags)"
export TAG="${tag:-v0.0.0}"
export VERSION="${RELEASE_VERSION:-${TAG#v}}"
export CHECKSUM_MODE="${CHECKSUM_MODE:-}"
if [[ -z "$CHECKSUM_MODE" && -z "$tag" ]]; then
  CHECKSUM_MODE=bootstrap
fi
if [[ "$CHECKSUM_MODE" = local || "$pkg" == relcheck-action ]]; then
  export NO_CACHE=1
fi
if [[ -z "${GITHUB_SHA:-}" ]]; then
  GITHUB_SHA="$(git rev-parse "${tag:-HEAD}^{commit}")"
  export GITHUB_SHA
fi

[[ -z "${GITHUB_REPOSITORY:-}" ]] && infer_repository

# Paths
cache_file="$pkg/values.cache"
cache_key="$pkg/template.cache"
repo_root="$(git rev-parse --show-toplevel)"

# Check if values.sh changed
calculate_key() {
  local pkg="$1"
  content=$(git log -1 --format=%H -- "$repo_root/.release/$pkg" "$repo_root/.release/render.sh")
  tag=$(git describe --tags --abbrev=0 2>/dev/null || echo "no_tag")
  if [[ "$pkg" == nur-packages ]]; then
    content="$content-$GITHUB_SHA"
  fi
  echo "$tag-$content-$CHECKSUM_MODE"
}

if [[ -f "$cache_key" ]]; then
  current_key=$(calculate_key "$pkg")
  previous_key=$(cat "$cache_key")
  [[ "$current_key" != "$previous_key" ]] && export NO_CACHE=1
else
  export NO_CACHE=1
fi

# Render
calculate_key "$pkg" > "$cache_key"
if [[ -f "$cache_file" && -z "${NO_CACHE:-}" && ! "$pkg/values.sh" -nt "$cache_file" ]]; then
  cat "$cache_file"
else
  # shellcheck source=/dev/null
  source "$pkg/values.sh" | tee "$cache_file"
fi

cd -P "$pkg"
# shellcheck source=/dev/null
source "values.cache"
[[ "$output" == /* ]] || output="$repo_root/$output"
mkdir -p "$output"
if [[ "$pkg" == relcheck-action ]]; then
  envsubst -i action.yml -no-unset -no-empty > "$output/action.yml"
  envsubst -i README.md -no-unset -no-empty > "$output/README.md"
  mkdir -p "$output/steps"
  cp -p steps/*.sh "$output/steps/"
  cp "$repo_root/LICENSE" "$output/"
  exit 0
fi
envsubst -i "template.$PKG_EXTENSION" -no-unset -no-empty > "$output/$PKG_FILENAME.$PKG_EXTENSION"
if [[ "$pkg" == nur-packages ]]; then
  cp "$repo_root/Cargo.lock" "$repo_root/LICENSE" "$output/"
fi
