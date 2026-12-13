#!/usr/bin/env bash
set -euo pipefail

echo 'export PKG_FILENAME=action'
echo 'export PKG_EXTENSION=yml'
printf 'export PKG_VERSION=%q\n' "$VERSION"
printf 'export PKG_MAJOR_VERSION=%q\n' "${VERSION%%.*}"

repo_root="$(git rev-parse --show-toplevel)"

checksum() {
  local target="$1"
  if [[ "$CHECKSUM_MODE" == local ]]; then
    sha256sum "$repo_root/target/$target/${CARGO_PROFILE:-release}/relcheck" | cut -d ' ' -f1
  else
    gh release download "$TAG" --repo "$GITHUB_REPOSITORY" --pattern "relcheck-$target.tar.gz" --output - |
      tar -xzO relcheck | sha256sum | cut -d ' ' -f1
  fi
}

macos_arm_sha="$(checksum aarch64-apple-darwin)"
linux_arm_sha="$(checksum aarch64-unknown-linux-musl)"
linux_x64_sha="$(checksum x86_64-unknown-linux-musl)"
printf 'export PKG_MACOS_ARM_SHA=%s\n' "$macos_arm_sha"
printf 'export PKG_LINUX_ARM_SHA=%s\n' "$linux_arm_sha"
printf 'export PKG_LINUX_X64_SHA=%s\n' "$linux_x64_sha"
