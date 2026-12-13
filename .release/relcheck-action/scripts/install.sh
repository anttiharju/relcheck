#!/usr/bin/env bash
set -euo pipefail

# Local renders can refer to a Go release before the first Rust release.
if [[ "$LEGACY" == true ]]; then
  case "$TARGET" in
    aarch64-apple-darwin) TARGET=darwin-arm64 ;;
    aarch64-unknown-linux-musl) TARGET=linux-arm64 ;;
    x86_64-unknown-linux-musl) TARGET=linux-amd64 ;;
  esac
fi

printf 'gh release download "v%s" --repo anttiharju/relcheck --pattern "relcheck-%s.tar.gz"\n' "$VERSION" "$TARGET"
gh release download "v$VERSION" --repo anttiharju/relcheck --pattern "relcheck-$TARGET.tar.gz"
tar -xzf "relcheck-$TARGET.tar.gz" relcheck
rm "relcheck-$TARGET.tar.gz"
