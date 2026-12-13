#!/usr/bin/env bash
set -euo pipefail
repo_root="$(git rev-parse --show-toplevel)"
cd "$repo_root"

target="$1"
echo "$0 $target"

remote_url="$(git remote get-url origin)"
repo="$(basename --suffix .git "$remote_url")"
cargo build --locked --all-features --target "$target" --release

cd "target/$target/release"
tar -czf "$repo_root/$repo-$target.tar.gz" "$repo"

# Existing versions of the GitHub Action request these archive names.
case "$target" in
  aarch64-apple-darwin) platform=darwin-arm64 ;;
  aarch64-unknown-linux-musl) platform=linux-arm64 ;;
  x86_64-unknown-linux-musl) platform=linux-amd64 ;;
esac
cp "$repo_root/$repo-$target.tar.gz" "$repo_root/$repo-$platform.tar.gz"
