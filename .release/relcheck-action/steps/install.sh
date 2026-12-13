#!/usr/bin/env bash
set -euo pipefail

printf 'gh release download "v%s" --repo anttiharju/relcheck --pattern "relcheck-%s.tar.gz"\n' "$VERSION" "$TARGET"
gh release download "v$VERSION" --repo anttiharju/relcheck --pattern "relcheck-$TARGET.tar.gz"
tar -xzf "relcheck-$TARGET.tar.gz" relcheck
rm "relcheck-$TARGET.tar.gz"
