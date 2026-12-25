#!/usr/bin/env bash
# Stops a release that could not be published, before the long checks start.
# Run by the build workflow.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() {
  echo "::error::$1"
  exit 1
}

version=$(packaging/version.sh)
if [ "$GITHUB_REF_TYPE" = tag ]; then
  [ "$GITHUB_REF_NAME" = "v$version" ] ||
    fail "Tag $GITHUB_REF_NAME does not match version $version in Cargo.toml."
else
  [ "$GITHUB_REF_NAME" = main ] ||
    fail "Releases are published from main, not $GITHUB_REF_NAME."
  tags=$(git ls-remote --tags origin "refs/tags/v$version")
  [ -z "$tags" ] ||
    fail "Version $version is already published. Change version in Cargo.toml first."
fi
echo "Version $version can be released."
